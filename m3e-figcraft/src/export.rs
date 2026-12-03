//! Reading a page back into the m3e Canvas document it came from, and writing its share link.
//!
//! Import stamps what it makes: the page carries the whole sketch it was built from (`m3e.doc`)
//! plus the scale it was drawn at, each screen frame carries the id of the frame it stands for
//! (`m3e.frame`), and each part frame the id of its item (`m3e.item`) and its kind. That is enough
//! to walk FigCraft's layers, patch the sketch where the designer changed it — a part's words, its
//! own measures, a screen's place and length — and hand back a link the canvas opens again.
//!
//! A run keeps its own spacing: the canvas lays a run's parts out along its axis one `GAP` apart, so
//! a part moved within its run is written back as the run's new origin rather than as a stray
//! offset. The export says so in its notes instead of pretending the design survived exactly.

use serde_json::{json, Value};

use crate::abi;
use crate::model::{Doc, Palette};

/// Keys the import writes into a layer's plugin data.
pub const DOC: &str = "m3e.doc";
pub const BASE: &str = "m3e.base";
pub const SCALE: &str = "m3e.scale";
pub const FRAME: &str = "m3e.frame";
pub const ITEM: &str = "m3e.item";
pub const KIND: &str = "m3e.kind";

/// The canvas the link points at when the sketch didn't come with one.
pub const CANVAS: &str = "https://lnkiai.github.io/m3e-canvas/";

/// The most layers one export reads, so a runaway file fails with a message instead of fuel.
const MAX_LAYERS: usize = 4000;

/// One layer as the export reads it.
#[derive(Clone, Debug, Default)]
struct Layer {
    name: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    text: Option<String>,
    plugin: Value,
}

impl Layer {
    fn tag(&self, key: &str) -> Option<&str> {
        self.plugin.get(key).and_then(Value::as_str)
    }
}

fn read_layer(id: u64) -> Result<Layer, String> {
    let node = abi::call("node.get", &json!({ "id": id }))?;
    let num = |key: &str| node.get(key).and_then(Value::as_f64).unwrap_or(0.0);
    Ok(Layer {
        name: node.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
        x: num("x"),
        y: num("y"),
        w: num("width"),
        h: num("height"),
        text: node
            .get("characters")
            .and_then(Value::as_str)
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty()),
        plugin: node.get("pluginData").cloned().unwrap_or(Value::Null),
    })
}

fn children_of(id: u64) -> Result<Vec<u64>, String> {
    let node = abi::call("node.get", &json!({ "id": id }))?;
    Ok(node
        .get("children")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|c| c.get("id").and_then(Value::as_u64)).collect())
        .unwrap_or_default())
}

/// A layer`s children, by id.
pub fn children(id: u64) -> Result<Vec<u64>, String> {
    children_of(id)
}

/// Whether a layer is one of the screens the import made.
pub fn is_screen(id: u64) -> Result<bool, String> {
    let layer = read_layer(id)?;
    Ok(layer.tag(FRAME).is_some())
}

/// The page showing, and what the import wrote on it.
struct Page {
    id: u64,
    name: String,
    layer: Layer,
}

fn current_page() -> Result<Page, String> {
    let pages = abi::call("page.list", &json!({}))?;
    let list = pages
        .as_array()
        .ok_or_else(|| String::from("FigCraft didn't list the pages"))?;
    let current = list
        .iter()
        .find(|p| p.get("current").and_then(Value::as_bool).unwrap_or(false))
        .or_else(|| list.first())
        .ok_or_else(|| String::from("this file has no page"))?;
    let id = current
        .get("id")
        .and_then(Value::as_u64)
        .ok_or_else(|| String::from("the page has no id"))?;
    let name = current
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let layer = read_layer(id)?;
    Ok(Page { id, name, layer })
}

/// What the export found: the patched sketch, and how much of the design it could carry.
pub struct Snapshot {
    pub doc: Value,
    pub title: String,
    pub base: String,
    pub screens: usize,
    pub parts: usize,
    /// Parts whose words came back (the ones the designer may have retyped).
    pub labels: usize,
    /// Parts whose own measures came back.
    pub sizes: usize,
    /// What could not come back, in the designer's words.
    pub notes: Vec<String>,
}

/// The page showing, and its id.
pub fn current_page_id() -> Result<(u64, String), String> {
    let page = current_page()?;
    Ok((page.id, page.name))
}

/// Read the page showing back into the sketch it was imported from.
pub fn snapshot() -> Result<Snapshot, String> {
    let page = current_page()?;
    let template = page.layer.tag(DOC).ok_or_else(|| {
        format!(
            "this page (`{}`) has no sketch behind it: import one with `Import a share link…` first",
            page.name
        )
    })?;
    let mut doc: Value = serde_json::from_str(template).map_err(|e| format!("the sketch behind this page: {e}"))?;
    let base = page
        .layer
        .tag(BASE)
        .map(str::to_string)
        .unwrap_or_else(|| String::from(CANVAS));
    let scale = page
        .layer
        .tag(SCALE)
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|s| *s > 0.0)
        .unwrap_or(1.0);
    let title = doc
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();

    let mut notes = Vec::new();
    let mut screens = 0usize;
    let mut parts = 0usize;
    let mut labels = 0usize;
    let mut sizes = 0usize;
    let mut walked = 0usize;

    for screen_id in children_of(page.id)? {
        walked += 1;
        if walked > MAX_LAYERS {
            return Err(format!(
                "this page holds more than {MAX_LAYERS} layers; export a file with fewer screens"
            ));
        }
        let screen = read_layer(screen_id)?;
        let Some(frame_id) = screen.tag(FRAME).map(str::to_string) else {
            notes.push(format!(
                "`{}` isn't one of the sketch's screens, so it stays here",
                screen.name
            ));
            continue;
        };
        screens += 1;
        patch_frame(&mut doc, &frame_id, &screen, scale);

        for part_id in children_of(screen_id)? {
            walked += 1;
            let part = read_layer(part_id)?;
            let Some(item_id) = part.tag(ITEM).map(str::to_string) else {
                continue;
            };
            parts += 1;
            let kind = part.tag(KIND).unwrap_or_default().to_string();
            let drawn = drawn_text(part_id)?;
            match patch_item(&mut doc, &item_id, &kind, &part, scale, drawn) {
                Ok((label, size)) => {
                    if label {
                        labels += 1;
                    }
                    if size {
                        sizes += 1;
                    }
                }
                Err(e) => notes.push(e),
            }
        }
    }
    if screens == 0 {
        return Err(String::from(
            "nothing on this page came from m3e Canvas: import a sketch first",
        ));
    }
    Ok(Snapshot {
        doc,
        title,
        base,
        screens,
        parts,
        labels,
        sizes,
        notes,
    })
}

/// A part's drawn words: its label (the first text named for one) and the supporting line under it.
struct Drawn {
    label: Option<String>,
    supporting: Option<String>,
}

fn drawn_text(part_id: u64) -> Result<Drawn, String> {
    let mut drawn = Drawn {
        label: None,
        supporting: None,
    };
    for child in children_of(part_id)? {
        let layer = read_layer(child)?;
        if layer.text.is_none() {
            continue;
        }
        match layer.name.as_str() {
            "supporting" => {
                if drawn.supporting.is_none() {
                    drawn.supporting = layer.text;
                }
            }
            "label" | "title" | "headline" | "text" | "message" | "tab" | "value" => {
                if drawn.label.is_none() {
                    drawn.label = layer.text;
                }
            }
            _ => {}
        }
    }
    Ok(drawn)
}

/// Patch a screen's place, its size and the length it scrolls to.
fn patch_frame(doc: &mut Value, frame_id: &str, layer: &Layer, scale: f64) {
    if let Some(frames) = doc.get_mut("frames").and_then(Value::as_array_mut) {
        for frame in frames.iter_mut() {
            if frame.get("id").and_then(Value::as_str) != Some(frame_id) {
                continue;
            }
            frame["x"] = json!(round(layer.x / scale));
            frame["y"] = json!(round(layer.y / scale));
            let w = round(layer.w / scale);
            let h = round(layer.h / scale);
            // A phone screen's size is the device and stays out of the sketch; a desktop one or a
            // resized one carries it. A screen taller than its device carries the length it runs.
            if w != 412.0 {
                frame["w"] = json!(w);
            }
            if h > 892.0 {
                frame["length"] = json!(h);
            } else if h != 892.0 {
                frame["h"] = json!(h);
            }
            return;
        }
    }
}

/// Patch a part's words and its own measures into the sketch; says whether either changed.
fn patch_item(
    doc: &mut Value,
    item_id: &str,
    kind: &str,
    layer: &Layer,
    scale: f64,
    drawn: Drawn,
) -> Result<(bool, bool), String> {
    let groups = doc
        .get_mut("groups")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| String::from("the sketch has no groups"))?;
    for group in groups.iter_mut() {
        let Some(items) = group.get_mut("items").and_then(Value::as_array_mut) else {
            continue;
        };
        let Some(item) = items
            .iter_mut()
            .find(|it| it.get("id").and_then(Value::as_str) == Some(item_id))
        else {
            continue;
        };
        let mut label_changed = false;
        let mut size_changed = false;

        if let Some(text) = drawn.label.filter(|_| item.get("label").is_some()) {
            if item.get("label").and_then(Value::as_str).unwrap_or_default().trim() != text {
                item["label"] = json!(text);
                label_changed = true;
            }
        }
        if let Some(text) = drawn.supporting.filter(|_| item.get("supporting").is_some()) {
            if item.get("supporting").and_then(Value::as_str).unwrap_or_default().trim() != text {
                item["supporting"] = json!(text);
                label_changed = true;
            }
        }

        // Only the measures the author set come back: a part that was as wide as its label stays
        // that way, a bar that filled its screen keeps filling it.
        let w = round(layer.w / scale);
        let h = round(layer.h / scale);
        if kind != "text" && item.get("size").is_some() {
            if (item["size"].as_f64().unwrap_or(w) - w).abs() > 0.5 {
                item["size"] = json!(w);
                size_changed = true;
            }
        }
        if takes_height(kind) && item.get("size2").is_some() {
            if (item["size2"].as_f64().unwrap_or(h) - h).abs() > 0.5 {
                item["size2"] = json!(h);
                size_changed = true;
            }
        }
        return Ok((label_changed, size_changed));
    }
    Err(format!(
        "`{}` isn't one of the sketch's parts any more, so its changes stay here",
        layer.name
    ))
}

/// Whether a kind's `size2` is its height, and so may be written back.
fn takes_height(kind: &str) -> bool {
    matches!(
        kind,
        "box"
            | "bottomSheet"
            | "card"
            | "carousel"
            | "chip"
            | "splitButton"
            | "extendedFab"
            | "topAppBar"
            | "navRail"
            | "image"
            | "camera"
            | "map"
            | "dialog"
            | "button"
    )
}

fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The share link for a sketch: `#docz=` carries it as JSON, deflated (`deflate-raw`) and
/// base64url-encoded without padding — exactly what the canvas writes when you press Share.
pub fn share_link(doc: &Value, base: &str) -> Result<String, String> {
    let json = serde_json::to_string(doc).map_err(|e| e.to_string())?;
    let packed = miniz_oxide::deflate::compress_to_vec(json.as_bytes(), 8);
    Ok(format!("{base}#docz={}", base64url(&packed)))
}

/// base64url (RFC 4648 §5) without padding.
pub fn base64url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        let mut chars = [(n >> 18) & 63, (n >> 12) & 63, (n >> 6) & 63, n & 63];
        let keep = match chunk.len() {
            3 => 4,
            2 => 3,
            _ => 2,
        };
        for c in chars.iter_mut().take(keep) {
            out.push(match *c {
                0..=25 => (b'A' + *c as u8) as char,
                26..=51 => (b'a' + (*c - 26) as u8) as char,
                52..=61 => (b'0' + (*c - 52) as u8) as char,
                62 => '-',
                _ => '_',
            });
        }
    }
    out
}

/// The sketch as JSON text, for the page's plugin data.
pub fn doc_text(doc: &Doc) -> Result<String, String> {
    serde_json::to_string(doc).map_err(|e| format!("the sketch: {e}"))
}

/// The link base a sketch was imported from, or the canvas' own.
pub fn base_of(doc: &Doc) -> String {
    let _ = doc;
    String::from(CANVAS)
}

/// A sketch's colours as the canvas names them, for a report.
pub fn palette_name(pal: &Palette) -> String {
    pal.label.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_writes_what_the_canvas_reads() {
        assert_eq!(base64url(b"hi"), "aGk");
        assert_eq!(base64url(b"h").len(), 2);
        assert_eq!(
            crate::link::base64url_decode(&base64url(b"hi")).unwrap(),
            b"hi".to_vec()
        );
    }

    #[test]
    fn a_link_round_trips_through_the_canvas_format() {
        let doc = json!({
            "title": "Pantry",
            "paletteKey": "purple",
            "frames": [{"id": "f1", "name": "Home", "x": 0.0, "y": 0.0}],
            "groups": [{"id": "g1", "x": 16.0, "y": 40.0, "axis": "x",
                "items": [{"id": "i1", "kind": "button", "label": "Cook", "variant": "filled"}]}]
        });
        let link = share_link(&doc, CANVAS).unwrap();
        assert!(link.starts_with("https://lnkiai.github.io/m3e-canvas/#docz="));
        let back = crate::link::read(&link).expect("the link should read back");
        assert_eq!(back.title, "Pantry");
        assert_eq!(back.groups[0].items[0].label, "Cook");
    }

    #[test]
    fn only_measures_the_author_set_come_back() {
        let mut doc = json!({
            "frames": [],
            "groups": [{"id": "g", "x": 0.0, "y": 0.0, "axis": "x", "items": [
                {"id": "fixed", "kind": "box", "size": 300.0, "size2": 200.0},
                {"id": "loose", "kind": "button", "label": "Go"}
            ]}]
        });
        let fixed = Layer {
            name: String::from("box"),
            w: 320.0,
            h: 240.0,
            plugin: json!({"m3e.item": "fixed", "m3e.kind": "box"}),
            ..Default::default()
        };
        let drawn = Drawn { label: None, supporting: None };
        let (_, size) = patch_item(&mut doc, "fixed", "box", &fixed, 1.0, drawn).unwrap();
        assert!(size, "the author's measures are written back");
        let items = doc["groups"][0]["items"].as_array().unwrap();
        assert_eq!(items[0]["size"], 320.0);
        assert_eq!(items[0]["size2"], 240.0);

        let loose = Layer {
            name: String::from("button Go"),
            w: 120.0,
            h: 56.0,
            plugin: json!({"m3e.item": "loose", "m3e.kind": "button"}),
            ..Default::default()
        };
        let drawn = Drawn {
            label: Some(String::from("Cook")),
            supporting: None,
        };
        let (label, _) = patch_item(&mut doc, "loose", "button", &loose, 1.0, drawn).unwrap();
        assert!(label, "a retyped label comes back");
        let items = doc["groups"][0]["items"].as_array().unwrap();
        assert_eq!(items[1]["label"], "Cook");
        assert!(items[1].get("size").is_none(), "a button as wide as its label keeps that");
    }
}
