//! M3E Canvas ⇄ FigCraft.
//!
//! A plugin that reads a sketch from [M3E Canvas](https://lnkiai.github.io/m3e-canvas/) — the link it
//! hands out in its URL fragment — and rebuilds it in FigCraft as real layers: one frame per screen,
//! one frame per part, Material 3 shapes and the sketch's own colour scheme. It also goes the other
//! way: the page keeps the sketch it came from, so `Export a share link…` writes the designer's
//! changes back into that sketch and hands back a link the canvas opens again.
//!
//! Everything a run does is one undo step, so an import or an export can be taken back with a single
//! Edit ▸ Undo.
//!
//! The commands:
//!
//! * **Import a share link…** (`import`): the link, and what to do with it.
//! * **Export a share link…** (`export`): the page's sketch with the changes on it, and its link.
//! * **Open the importer** (`panel`): a docked panel with the link field and the options.
//! * **Colours as variables…** (`palette`): the scheme's roles as a FigCraft variable collection.
//! * **What's in this link?** (`inspect`): a report, without touching the document.

// The importer mirrors the canvas' own tables (`metrics`, `palette`) and the host ABI: a constant
// or a helper that no branch of this build reaches is still the documented shape of the thing it
// describes, and the unit tests read several of them.
#![allow(dead_code)]

mod abi;
mod catalog;
mod export;
mod icons;
mod kit;
mod link;
mod metrics;
mod model;
mod palette;
mod render;

use serde_json::{json, Value};

use kit::Node;
use metrics::{estimated_widths, frame_length, frame_radius, frame_w, layout_of};
use model::{Doc, Palette, Theme};
use palette::palette_of;
use render::Ctx;

/// The panel's controls, remembered between runs.
const SETTING_LINK: &str = "link";
const SETTING_ICONS: &str = "icons";
const SETTING_COLOURS: &str = "colours";

fn main() {}

// ------------------------------------------------------------------- input

/// What FigCraft hands the plugin: the command, its parameters, the selection, and — for a panel
/// callback — the control that was used and every field's value.
struct Input {
    command: String,
    params: Value,
    selection: Vec<u64>,
    event: Option<Event>,
}

struct Event {
    control: String,
    values: Value,
}

impl Input {
    fn parse(text: &str) -> Result<Input, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("运行输入：{e}"))?;
        let selection = v
            .get("selection")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default();
        let event = v.get("event").map(|e| Event {
            control: e.get("control").and_then(Value::as_str).unwrap_or_default().to_string(),
            values: v.get("values").cloned().unwrap_or(Value::Null),
        });
        Ok(Input {
            command: v
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            params: v.get("params").cloned().unwrap_or(Value::Null),
            selection,
            event,
        })
    }

    fn text(&self, name: &str) -> Option<&str> {
        self.params.get(name).and_then(Value::as_str)
    }

    fn number(&self, name: &str) -> Option<f64> {
        self.params.get(name).and_then(Value::as_f64).filter(|v| v.is_finite())
    }

    fn flag(&self, name: &str) -> bool {
        self.params.get(name).and_then(Value::as_bool).unwrap_or(false)
    }

    /// A field's value in a panel callback, falling back to the run's parameters.
    fn field(&self, name: &str) -> Option<Value> {
        self.event
            .as_ref()
            .and_then(|e| e.values.get(name).cloned())
            .or_else(|| self.params.get(name).cloned())
    }

    fn field_text(&self, name: &str) -> Option<String> {
        self.field(name).and_then(|v| match v {
            Value::String(s) => Some(s),
            Value::Null => None,
            other => Some(other.to_string()),
        })
    }
}

// ------------------------------------------------------------------ the run

fn run(input: &Input) -> Result<Value, String> {
    match input.command.as_str() {
        "import" => import(input),
        "export" => export_command(input),
        "inspect" => inspect(input),
        "palette" => palette_command(input),
        "kit" => kit(input),
        "insert" => insert(input),
        "parts" => parts(input),
        "panel" => panel(input),
        "" => Err(String::from(
            "请选一个命令：导入分享链接…、导出分享链接…、链接里有什么？",
        )),
        other => Err(format!("`{other}` isn't one of this plugin's commands")),
    }
}

/// Read the sketch the run names, with the scheme it should be drawn in.
fn sketch(input: &Input) -> Result<(Doc, Palette, Theme), String> {
    let text = input
        .field_text("link")
        .or_else(|| input.text("link").map(String::from))
        .unwrap_or_default();
    let doc = link::read(&text)?;
    let theme = doc.theme.clone().unwrap_or_default();
    let pal = palette_of(&doc.palette_key, doc.custom_palette.as_ref(), Some(&theme));
    Ok((doc, pal, theme))
}

/// Import: rebuild every screen of the sketch on a page.
fn import(input: &Input) -> Result<Value, String> {
    let (doc, pal, theme) = sketch(input)?;
    let icons = input.params.get("icons").and_then(Value::as_bool).unwrap_or(true);
    let images = input.params.get("pictures").and_then(Value::as_bool).unwrap_or(false);
    let colours = input.params.get("variables").and_then(Value::as_bool).unwrap_or(false);
    let where_to = input.text("place").unwrap_or("new-page");
    let scale = input.number("scale").unwrap_or(1.0).clamp(0.25, 4.0);

    let ctx = Ctx::new(&pal, &theme, icons, images);
    let widths = estimated_widths(&doc.groups, theme.emphasized);

    // Every screen, with the runs whose centre it holds.
    let screens = build_screens(&doc, &ctx, &widths, scale);
    if screens.is_empty() {
        return Err(String::from(
            "这份草图没有屏幕：先在 m3e Canvas 里把部件放到屏幕上，再复制一次链接",
        ));
    }

    let page = match where_to {
        "current" | "当前页" => None,
        _ => {
            let name = if doc.title.trim().is_empty() {
                String::from("M3E Canvas")
            } else {
                format!("M3E {}", doc.title.trim())
            };
            let added = abi::call("page.add", &json!({ "name": name }))?;
            added.get("id").cloned()
        }
    };
    if let Some(id) = page.as_ref() {
        abi::call("page.select", &json!({ "id": id }))?;
    }
    // The page keeps the whole sketch it was built from, so `Export a share link…` can write the
    // designer's changes back into it: the canvas' own document, plus how it was drawn here.
    stamp_page(&doc, input.text("base").unwrap_or(export::CANVAS), scale)?;

    let mut made = Vec::new();
    let mut parts = 0usize;
    let mut pictures = 0usize;
    let mut created_screens: Vec<Value> = Vec::new();
    for screen in &screens {
        parts += screen.part_count;
        let pictures_of_screen = picture_paths(&screen.node);
        let params = screen.node.clone().into_params();
        let created = abi::call("node.create", &params)?;
        if let Some(id) = created.get("id").and_then(Value::as_u64) {
            made.push(id);
        }
        // The sketch's own pictures are placed into the boxes that waited for them: an image is
        // its own layer, so FigCraft places it with a command of its own.
        for (path, (data, w, h)) in pictures_of_screen {
            if let Some(parent) = id_at(&created, &path) {
                if place_picture(parent, &data, w, h).is_ok() {
                    pictures += 1;
                }
            }
        }
        created_screens.push(created);
    }

    // The sketch's own words for "go there" become FigCraft prototype interactions: a tap on the
    // part navigates with the canvas' transition, goes back, or opens the page it names.
    let mut screen_ids: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
    for (i, frame) in doc.frames.iter().enumerate() {
        if let Some(id) = made.get(i) {
            screen_ids.insert(frame.id.clone(), *id);
        }
    }
    let mut links = 0usize;
    for (i, screen) in screens.iter().enumerate() {
        if let Some(created) = created_screens.get(i) {
            links += apply_links(created, &screen.links, &screen_ids, theme.emphasized)?;
        }
    }

    let mut variables = 0usize;
    if colours {
        variables = create_variables(&pal)?;
    }

    if !made.is_empty() {
        abi::call("select.set", &json!({ "ids": made.clone() }))?;
        abi::call("view.zoomSelection", &json!({}))?;
    }

    abi::notify(&format!(
        "已从 m3e Canvas 导入 {} 屏、{} 个部件",
        made.len(),
        parts
    ));
    abi::log(&format!(
        "m3e：{} 屏、{} 部件、{} 个交互，配色 {}，{}主题{}",
        made.len(),
        parts,
        links,
        pal.label,
        if theme.dark { "暗色" } else { "亮色" },
        if variables > 0 {
            format!(", {variables} colour variables")
        } else {
            String::new()
        }
    ));
    Ok(json!({
        "screens": made.len(),
        "parts": parts,
        "ids": made,
        "links": links,
        "palette": pal.label,
        "dark": theme.dark,
        "variables": variables,
        "pictures": pictures,
        "title": doc.title,
    }))
}

fn plural(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

/// Where the pictures in a screen's tree sit: each one's path from the screen (the indices of the
/// layers to walk through) and the data URL it carries.
fn picture_paths(root: &Node) -> Vec<(Vec<usize>, (String, f64, f64))> {
    fn walk(node: &Node, path: &mut Vec<usize>, out: &mut Vec<(Vec<usize>, (String, f64, f64))>) {
        if let Some(data) = node.picture.as_ref() {
            out.push((path.clone(), data.clone()));
        }
        for (i, child) in node.child_nodes().iter().enumerate() {
            path.push(i);
            walk(child, path, out);
            path.pop();
        }
    }
    let mut out = Vec::new();
    walk(root, &mut Vec::new(), &mut out);
    out
}

/// The id `node.create` gave the layer at `path` in the tree it returned.
fn id_at(created: &Value, path: &[usize]) -> Option<u64> {
    let mut here = created;
    for step in path {
        here = here.get("children")?.get(*step)?;
    }
    here.get("id").and_then(Value::as_u64)
}

/// Place a picture on the box that holds it, filling it.
fn place_picture(parent: u64, data: &str, _w: f64, _h: f64) -> Result<(), String> {
    let body = data
        .split_once(',')
        .filter(|(head, _)| head.contains("base64"))
        .map(|(_, body)| body)
        .unwrap_or(data);
    // The picture goes on the box's own fills, so it keeps the box's rounded corners instead of
    // being a square layer laid over them.
    abi::call(
        "image.place",
        &json!({
            "data": body,
            "target": parent,
            "mode": "fill",
        }),
    )
    .map(|_| ())
}

/// How an m3e transition name maps to FigCraft's, and how long the canvas runs it.
fn transition_of(name: Option<&str>) -> (Value, f64) {
    match name.unwrap_or("slide") {
        "fade" => (json!({ "type": "dissolve" }), 300.0),
        "expand" => (json!({ "type": "smartAnimate" }), 420.0),
        "none" => (json!({ "type": "instant" }), 0.0),
        "slideLeft" => (json!({ "type": "push", "direction": "right" }), 420.0),
        "slideUp" => (json!({ "type": "push", "direction": "top" }), 420.0),
        "slideDown" => (json!({ "type": "push", "direction": "bottom" }), 420.0),
        _ => (json!({ "type": "push", "direction": "left" }), 420.0),
    }
}

/// The canvas' motion: `cubic-bezier(0.2, 0, 0, 1)`, or the expressive spring when the theme
/// asks for it.
fn motion_easing(expressive: bool) -> Value {
    if expressive {
        json!({ "customSpring": { "mass": 1.0, "stiffness": 360.0, "damping": 26.0 } })
    } else {
        json!({ "customBezier": { "x1": 0.2, "y1": 0.0, "x2": 0.0, "y2": 1.0 } })
    }
}

/// Turn the taps a sketch drew into prototype interactions. A tap that points at another screen
/// navigates there with the canvas' transition; `back` and `link` become FigCraft's own actions;
/// `menu` opens a menu inside the part, so it stays a plain tap.
fn apply_links(
    created: &Value,
    links: &[(usize, model::Action)],
    screens: &std::collections::HashMap<String, u64>,
    expressive: bool,
) -> Result<usize, String> {
    let mut made = 0usize;
    for (slot, link) in links {
        let id = match id_at(created, &[*slot]) {
            Some(id) => id,
            None => continue,
        };
        let target = link.to.trim();
        let (action, transition) = if target == "back" {
            // The canvas plays a back tap as the entry transition in reverse; FigCraft's `back`
            // uses the transition it is given, so it gets the reverse of the default slide.
            (
                json!({ "type": "back" }),
                Some((json!({ "type": "push", "direction": "right" }), 420.0)),
            )
        } else if target == "link" {
            let url = link.url.as_deref().unwrap_or("").trim();
            if url.is_empty() {
                continue;
            }
            (json!({ "type": "openUrl", "url": url }), None)
        } else if let Some(dest) = screens.get(target) {
            (
                json!({ "type": "navigate", "dest": dest }),
                Some(transition_of(link.transition.as_deref())),
            )
        } else {
            // A screen that isn't in this sketch, or `menu` (the part's own menu).
            continue;
        };
        let mut params = json!({
            "id": id,
            "trigger": { "type": "onClick" },
            "action": action,
        });
        if let Some((transition, duration)) = transition {
            params["transition"] = transition;
            params["durationMs"] = json!(duration);
            if duration > 0.0 {
                params["easing"] = motion_easing(expressive);
            }
        }
        abi::call("proto.interaction.add", &params)?;
        made += 1;
    }
    Ok(made)
}

/// One screen's layers, built ahead of the calls that make them.
struct Screen {
    node: Node,
    part_count: usize,
    /// The taps on this screen's parts: the part's slot among the screen's children, and what it
    /// does. A link can only be made once every screen exists, so the ids are resolved later.
    links: Vec<(usize, model::Action)>,
}

fn build_screens(doc: &Doc, ctx: &Ctx, widths: &std::collections::HashMap<String, f64>, scale: f64) -> Vec<Screen> {
    // Runs belong to the screen that holds their centre; one with no screen of its own goes to the
    // first, so nothing is dropped silently.
    let mut per_screen: Vec<Vec<usize>> = vec![Vec::new(); doc.frames.len()];
    let mut homeless: Vec<usize> = Vec::new();
    for (i, g) in doc.groups.iter().enumerate() {
        match metrics::frame_of_group(g, &doc.frames, widths) {
            Some(f) => per_screen[f].push(i),
            None => homeless.push(i),
        }
    }
    if let Some(first) = per_screen.first_mut() {
        first.extend(homeless);
    }

    let mut out = Vec::with_capacity(doc.frames.len());
    for (index, frame) in doc.frames.iter().enumerate() {
        let w = frame_w(frame) * scale;
        let h = frame_length(frame) * scale;
        let fill = render::screen_fill(ctx, frame.bg.as_deref());
        let name = if frame.name.trim().is_empty() {
            format!("Screen {}", index + 1)
        } else {
            frame.name.trim().to_string()
        };
        let mut node = Node::frame(&name)
            .at(frame.x * scale, frame.y * scale)
            .size(w, h)
            .radius1(frame_radius(frame) * scale)
            .fill(&fill)
            .clip();
        // Which frame of the sketch this screen stands for, and what the author wrote about it.
        let mut tag = json!({ export::FRAME: frame.id });
        if let Some(note) = frame.note.as_deref().filter(|n| !n.trim().is_empty()) {
            tag["m3e.screenNote"] = json!(note.trim());
        }
        node.set("pluginData", tag);

        let mut count = 0usize;
        let mut links: Vec<(usize, model::Action)> = Vec::new();
        for gi in &per_screen[index] {
            let g = &doc.groups[*gi];
            for pl in layout_of(g, widths) {
                let item = &g.items[pl.index];
                if item.kind() == "text" && item.label.trim().is_empty() {
                    continue;
                }
                let mut placed = pl;
                placed.x = (pl.x - frame.x) * scale;
                placed.y = (pl.y - frame.y) * scale;
                placed.w = pl.w * scale;
                placed.h = pl.h * scale;
                let mut part = render::part(ctx, item, g, pl.index, &placed);
                // Every part says which item it stands for, so the export can find it again.
                part.set(
                    "pluginData",
                    json!({ export::ITEM: item.id, export::KIND: item.kind() }),
                );
                // A tap becomes a FigCraft prototype interaction; the part is a direct child of
                // the screen, so its slot is where it lands.
                if !item.links().is_empty() {
                    let slot = node.children.len();
                    for link in item.links() {
                        links.push((slot, link.clone()));
                    }
                }
                node.children.push(part);
                count += 1;
            }
        }
        out.push(Screen {
            node,
            part_count: count,
            links,
        });
    }
    out
}

/// Write the whole sketch on the page, so an export can patch it and write the link again.
fn stamp_page(doc: &Doc, base: &str, scale: f64) -> Result<(), String> {
    let (page_id, _) = export::current_page_id()?;
    let sketch = export::doc_text(doc)?;
    abi::call(
        "node.set",
        &json!({
            "ids": [page_id],
            "props": { "pluginData": {
                export::DOC: sketch,
                export::BASE: base,
                export::SCALE: format!("{scale}"),
            }},
        }),
    )
    .map(|_| ())
}

/// The scheme's roles as a variable collection, so a designer can bind new layers to them.
fn create_variables(pal: &Palette) -> Result<usize, String> {
    let name = if pal.label.trim().is_empty() {
        String::from("M3E")
    } else {
        format!("M3E {}", pal.label.trim())
    };
    let collection = abi::call("variable.createCollection", &json!({ "name": name }))?;
    let collection_id = collection
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| String::from("FigCraft 没有给新变量集合命名"))?;
    let roles = [
        "primary",
        "onPrimary",
        "primaryContainer",
        "onPrimaryContainer",
        "secondaryContainer",
        "onSecondaryContainer",
        "tertiaryContainer",
        "onTertiaryContainer",
        "surface",
        "surfaceContainerLow",
        "surfaceContainer",
        "surfaceContainerHigh",
        "surfaceContainerHighest",
        "onSurface",
        "onSurfaceVariant",
        "outline",
        "outlineVariant",
        "inverseSurface",
        "inverseOnSurface",
        "error",
        "onError",
    ];
    let mut made = 0usize;
    for role in roles {
        if let Some(hex) = pal.role(role) {
            let ok = abi::call(
                "variable.create",
                &json!({
                    "collection": collection_id,
                    "name": role,
                    "type": "color",
                    "value": hex,
                    "description": format!("m3e Canvas 角色 `{role}`（{}）", pal.label),
                }),
            );
            if ok.is_ok() {
                made += 1;
            }
        }
    }
    if made == 0 {
        return Err(format!(
            "集合 `{}` 建好了，但一个颜色也没加进去",
            pal.label
        ));
    }
    Ok(made)
}

/// A report on what a link holds, without touching the document.
fn inspect(input: &Input) -> Result<Value, String> {
    let (doc, pal, theme) = sketch(input)?;
    let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut icons_unknown: Vec<String> = Vec::new();
    let mut parts = 0usize;
    let mut links = 0usize;
    for g in &doc.groups {
        for it in &g.items {
            parts += 1;
            links += it.links().len();
            *kinds.entry(String::from(it.kind())).or_insert(0) += 1;
            for icon in [it.icon.as_deref(), it.icon2.as_deref()].into_iter().flatten() {
                if !icon.trim().is_empty() && !icons::known(icon) {
                    icons_unknown.push(String::from(icon));
                }
            }
            for tab in it.tabs() {
                if !tab.icon.trim().is_empty() && !icons::known(&tab.icon) {
                    icons_unknown.push(tab.icon.clone());
                }
            }
        }
    }
    icons_unknown.sort();
    icons_unknown.dedup();
    let screens: Vec<Value> = doc
        .frames
        .iter()
        .map(|f| {
            json!({
                "name": f.name,
                "width": frame_w(f),
                "height": frame_length(f),
                "x": f.x,
                "y": f.y,
            })
        })
        .collect();
    let summary = format!(
        "{} 屏、{} 部件{}，配色 {}（{}）{}",
        doc.frames.len(),
        parts,
        if links > 0 {
            format!("，{links} 个交互")
        } else {
            String::new()
        },
        pal.label,
        if theme.dark { "暗色" } else { "亮色" },
        if icons_unknown.is_empty() {
            String::new()
        } else {
            format!("，{} 个图标画成了占位", icons_unknown.len())
        }
    );
    abi::notify(&summary);
    abi::log(&summary);
    Ok(json!({
        "title": doc.title,
        "brief": doc.brief,
        "screens": screens,
        "parts": parts,
        "links": links,
        "kinds": kinds,
        "palette": pal.label,
        "paletteKey": doc.palette_key,
        "dark": theme.dark,
        "contrast": theme.contrast,
        "shape": theme.shape,
        "platform": doc.platform,
        "iconsWithoutGlyph": icons_unknown,
    }))
}

// -------------------------------------------------------------- the panel

/// The importer's panel: a link field, the options, a button that runs the import, and one that
/// writes the link back.
fn panel(input: &Input) -> Result<Value, String> {
    let link = input
        .field_text("link")
        .or_else(|| abi::setting_get(SETTING_LINK).and_then(|v| v.as_str().map(String::from)))
        .unwrap_or_default();
    let place = input
        .field_text("place")
        .filter(|p| p == "new-page" || p == "current" || p == "新页面" || p == "当前页")
        .unwrap_or_else(|| String::from("新页面"));
    let icons = input
        .field("icons")
        .and_then(|v| v.as_bool())
        .or_else(|| abi::setting_get(SETTING_ICONS).and_then(|v| v.as_bool()))
        .unwrap_or(true);
    let colours = input
        .field("colours")
        .and_then(|v| v.as_bool())
        .or_else(|| abi::setting_get(SETTING_COLOURS).and_then(|v| v.as_bool()))
        .unwrap_or(false);

    let control = input.event.as_ref().map(|e| e.control.as_str()).unwrap_or("");
    let mut report = String::new();
    let mut link_out: Option<String> = None;
    match control {
        "run" => {
            let _ = abi::setting_set(SETTING_LINK, &json!(link));
            let _ = abi::setting_set(SETTING_ICONS, &json!(icons));
            let _ = abi::setting_set(SETTING_COLOURS, &json!(colours));
            // A failed import keeps the panel open with the reason in it, rather than closing the
            // run: the link is usually one paste away from working.
            match import(&Input {
                command: String::from("import"),
                params: json!({
                    "link": link,
                    "place": place,
                    "icons": icons,
                    "variables": colours,
                }),
                selection: input.selection.clone(),
                event: None,
            }) {
                Ok(result) => {
                    report = format!(
                        "已导入 {} 屏、{} 个部件。",
                        result["screens"], result["parts"]
                    );
                }
                Err(e) => report = e,
            }
        }
        "export" => match export_command(&Input {
            command: String::from("export"),
            params: json!({}),
            selection: Vec::new(),
            event: None,
        }) {
            Ok(result) => {
                link_out = result["link"].as_str().map(String::from);
                report = format!(
                    "已写回 {} 屏、{} 部件（{} 处文字、{} 处尺寸）。{}",
                    result["screens"],
                    result["parts"],
                    result["labels"],
                    result["sizes"],
                    match result["notes"].as_array().map(Vec::len) {
                        Some(0) | None => String::new(),
                        Some(n) => format!(" {n} notes: {}", first_notes(&result["notes"])),
                    }
                );
            }
            Err(e) => report = e,
        },
        "check" => {
            let _ = abi::setting_set(SETTING_LINK, &json!(link));
            match inspect(&Input {
                command: String::from("inspect"),
                params: json!({ "link": link }),
                selection: Vec::new(),
                event: None,
            }) {
                Ok(result) => {
                    report = format!(
                        "{}：{} 屏、{} 部件。",
                        if result["title"].as_str().unwrap_or("").is_empty() {
                            "Sketch"
                        } else {
                            result["title"].as_str().unwrap_or("Sketch")
                        },
                        result["screens"].as_array().map(Vec::len).unwrap_or(0),
                        result["parts"]
                    );
                }
                Err(e) => report = e,
            }
        }
        "close" => {
            abi::ui_close();
            return Ok(json!({ "closed": true }));
        }
        _ => {}
    }

    let mut controls = vec![
        json!({
            "type": "text",
            "name": "link",
            "label": "m3e Canvas 分享链接或项目 JSON",
            "value": link,
        }),
        json!({
            "type": "select",
            "name": "place",
            "label": "屏幕放到哪里",
            "options": ["新页面", "当前页"],
            "value": place,
        }),
        json!({
            "type": "boolean",
            "name": "icons",
            "label": "图标画成矢量",
            "value": icons,
        }),
        json!({
            "type": "boolean",
            "name": "colours",
            "label": "把配色加成颜色变量",
            "value": colours,
        }),
        json!({
            "type": "note",
            "label": "在 m3e Canvas 里点 Share、Copy link，或者直接粘项目 JSON。插件读不了本机文件：粘文件路径没用——要选文件先运行 tools/import-json.ps1，它会把链接复制到剪贴板。设计放在链接的片段里，不会上传到任何服务器。",
        }),
        json!({ "type": "button", "name": "run", "label": "导入" }),
        json!({ "type": "button", "name": "export", "label": "导出链接" }),
        json!({ "type": "button", "name": "check", "label": "检查" }),
        json!({ "type": "button", "name": "close", "label": "关闭" }),
    ];
    if !report.is_empty() {
        controls.push(json!({ "type": "note", "label": report }));
    }
    if let Some(link) = link_out.as_deref() {
        // The new link is a field, so it can be selected and copied like any other.
        controls.push(json!({
            "type": "text",
            "name": "out",
            "label": "写回画布的链接",
            "value": link,
        }));
    }
    abi::ui_show(&json!({
        "title": "M3E Canvas",
        "placement": "sidebar",
        "controls": controls,
    }))?;
    Ok(json!({
        "panel": true,
        "link": link,
        "place": place,
        "icons": icons,
        "colours": colours,
        "report": report,
        "out": link_out,
    }))
}

/// The first few notes an export wrote, for the panel's one-line report.
fn first_notes(notes: &Value) -> String {
    notes
        .as_array()
        .map(|a| {
            a.iter()
                .take(2)
                .filter_map(|n| n.as_str())
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default()
}

/// Colours as variables: the scheme, on its own, for a file that already holds the layers.
fn palette_command(input: &Input) -> Result<Value, String> {
    let (_doc, pal, _) = sketch(input)?;
    let made = create_variables(&pal)?;
    abi::notify(&format!("已加 {made} 个颜色变量（{}）", pal.label));
    Ok(json!({ "variables": made, "palette": pal.label }))
}

// ---------------------------------------------------------------- the M3 kit

/// The theme a kit part is drawn in: m3e's defaults (rounded shapes, standard contrast), light or
/// dark, so a part made here matches what the canvas shows.
fn preset_theme(dark: bool) -> Theme {
    Theme {
        dark,
        contrast: String::from("standard"),
        shape: String::from("rounded"),
        ..Default::default()
    }
}

/// The scheme a kit or an inserted part is drawn with, and the theme it belongs to.
fn preset_palette(key: &str, dark: bool) -> (Palette, Theme) {
    let theme = preset_theme(dark);
    let pal = palette_of(key, None, Some(&theme));
    (pal, theme)
}

/// 配色在界面上的名字；清单和面板的选项用它，代码里仍用 key。
fn palette_label(key: &str) -> &'static str {
    match key {
        "blue" => "蓝色",
        "green" => "绿色",
        "coral" => "珊瑚",
        "amber" => "琥珀",
        "teal" => "青色",
        "mono" => "单色",
        _ => "紫色",
    }
}

/// 变体在界面上的名字；代码里仍用 `filled` 这些值。
fn variant_label(value: &str) -> &'static str {
    match value {
        "tonal" => "色调",
        "elevated" => "浮起",
        "outlined" => "描边",
        "text" => "文字",
        _ => "填充",
    }
}

/// 界面上的变体名换回代码里的值（也接受英文值本身）。
fn variant_value(label: &str) -> &str {
    let label = label.trim();
    match label {
        "色调" | "tonal" => "tonal",
        "浮起" | "elevated" => "elevated",
        "描边" | "outlined" => "outlined",
        "文字" | "text" => "text",
        _ => "filled",
    }
}

/// 一个命名的配色，或者字段没给时的默认值。
fn palette_key(input: &Input, name: &str) -> String {
    let wanted = input.field_text(name).unwrap_or_default();
    let wanted = wanted.trim();
    for key in palette::preset_keys() {
        if key.eq_ignore_ascii_case(wanted) || palette_label(key) == wanted {
            return String::from(key);
        }
    }
    String::from("purple")
}

/// Draw one preset with the renderer the importer uses: the layer tree and the size it takes.
fn preset_node(
    ctx: &Ctx,
    preset: &catalog::Preset,
    variant: &str,
    label: Option<&str>,
    icon: Option<&str>,
) -> (Node, f64, f64) {
    let group = catalog::group(catalog::item(preset, Some(variant), label, icon));
    let widths = estimated_widths(std::slice::from_ref(&group), ctx.theme.emphasized);
    let placed = layout_of(&group, &widths);
    let pl = &placed[0];
    let node = render::part(ctx, &group.items[0], &group, 0, pl);
    (node, pl.w, pl.h)
}

/// Put one M3 part in the middle of the view, selected, as part of the run's one undo step.
fn insert_part(
    preset: &catalog::Preset,
    variant: Option<&str>,
    label: Option<&str>,
    icon: Option<&str>,
    key: &str,
    dark: bool,
) -> Result<Value, String> {
    let (pal, theme) = preset_palette(key, dark);
    let ctx = Ctx::new(&pal, &theme, true, false);
    let variant = variant.unwrap_or(preset.variants[0]);
    let (node, w, h) = preset_node(&ctx, preset, variant, label, icon);
    let view = abi::call("view.get", &json!({}))?;
    let cx = view.get("cx").and_then(Value::as_f64).unwrap_or(0.0);
    let cy = view.get("cy").and_then(Value::as_f64).unwrap_or(0.0);
    let created = abi::call(
        "node.create",
        &node.at(cx - w / 2.0, cy - h / 2.0).into_params(),
    )?;
    let id = created.get("id").and_then(Value::as_u64);
    if let Some(id) = id {
        abi::call("select.set", &json!({ "ids": [id] }))?;
    }
    abi::notify(&format!("已插入 {}（{variant}）", preset.display));
    Ok(json!({
        "id": id,
        "kind": preset.kind,
        "variant": variant,
        "width": w,
        "height": h,
        "palette": pal.label,
        "dark": theme.dark,
    }))
}

/// Build the M3 kit: one component per kind (one per variant when asked), laid out by category on
/// a page of their own. The components land in the Assets panel under `M3/<category>`; publish the
/// file as a library to drag them into other files.
fn kit(input: &Input) -> Result<Value, String> {
    let key = palette_key(input, "palette");
    let (pal, theme) = preset_palette(&key, input.flag("dark"));
    let ctx = Ctx::new(&pal, &theme, true, false);
    let per_variant = input
        .params
        .get("variants")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    let page = if matches!(input.text("place"), Some("current") | Some("当前页")) {
        None
    } else {
        let added = abi::call("page.add", &json!({ "name": "M3 Kit" }))?;
        let id = added.get("id").cloned();
        if let Some(id) = id.as_ref() {
            abi::call("page.select", &json!({ "id": id }))?;
        }
        id
    };

    let mut names: Vec<String> = Vec::new();
    let mut y = 48.0_f64;
    let mut category = "";
    for preset in catalog::presets() {
        if preset.category != category {
            category = preset.category;
            let header = Node::text(category, category)
                .at(48.0, y)
                .type_style(28.0, 600.0, &ctx.role("onSurface"))
                .hug_text();
            abi::call("node.create", &header.into_params())?;
            y += 64.0;
        }
        let variants: &[&str] = if per_variant {
            preset.variants
        } else {
            &["filled"]
        };
        let mut ids: Vec<u64> = Vec::new();
        let mut x = 48.0_f64;
        let mut row_h = 0.0_f64;
        for variant in variants {
            let (node, w, h) = preset_node(&ctx, preset, variant, None, None);
            // A variant set names its members `property=value`; a lone component is the part.
            let node = if variants.len() > 1 {
                node.named(&format!("variant={variant}"))
            } else {
                node.named(preset.display)
            };
            let created = abi::call("node.create", &node.at(x, y).into_params())?;
            if let Some(id) = created.get("id").and_then(Value::as_u64) {
                ids.push(id);
            }
            x += w + 48.0;
            row_h = row_h.max(h);
        }
        if ids.is_empty() {
            continue;
        }
        let name = format!("M3/{}/{}", preset.category, preset.display);
        // `component.create` wraps several layers in one component, so every variant becomes a
        // component of its own first; the set is combined from those.
        for id in &ids {
            abi::call("component.create", &json!({ "ids": [id] }))?;
        }
        if ids.len() > 1 {
            let set = abi::call("component.combineVariants", &json!({ "ids": ids }))?;
            if let Some(id) = set.get("id").and_then(Value::as_u64) {
                abi::call("object.rename", &json!({ "ids": [id], "name": name }))?;
            }
        } else {
            abi::call("object.rename", &json!({ "ids": ids, "name": name }))?;
        }
        names.push(name);
        y += row_h + 120.0;
    }

    abi::call("select.set", &json!({ "ids": [] }))?;
    abi::notify(&format!(
        "已生成 M3 组件库：{} 个组件",
        names.len()
    ));
    abi::log(&format!(
        "m3e 组件库：{} 个组件，配色 {}{}",
        names.len(),
        pal.label,
        if theme.dark { "，暗色" } else { "" }
    ));
    Ok(json!({
        "components": names.len(),
        "names": names,
        "page": page,
        "palette": pal.label,
        "dark": theme.dark,
        "perVariant": per_variant,
    }))
}

/// Insert a part at the centre of the view, chosen from the catalogue.
fn insert(input: &Input) -> Result<Value, String> {
    let name = input.text("kind").unwrap_or("button");
    let preset = catalog::find(name).ok_or_else(|| {
        format!(
            "`{name}` 不是 M3 部件；可选：{}",
            catalog::names()
        )
    })?;
    insert_part(
        preset,
        Some(variant_value(input.text("variant").unwrap_or("填充"))),
        input.text("label"),
        input.text("icon"),
        &palette_key(input, "palette"),
        input.flag("dark"),
    )
}

/// The parts panel: pick a part (and its variant, words and icon), then put it in the view.
fn parts(input: &Input) -> Result<Value, String> {
    let preset = catalog::find(&input.field_text("kind").unwrap_or_default())
        .or_else(|| catalog::find("button"))
        .expect("the catalogue always has a button");
    let wanted = variant_value(&input.field_text("variant").unwrap_or_default()).to_string();
    let variant = if preset.variants.contains(&wanted.as_str()) {
        wanted
    } else {
        String::from(preset.variants[0])
    };
    let label = input.field_text("label").unwrap_or_default();
    let icon = input.field_text("icon").unwrap_or_default();
    let key = palette_key(input, "palette");
    let dark = input
        .field("dark")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let control = input.event.as_ref().map(|e| e.control.as_str()).unwrap_or("");
    let mut report = String::new();
    let mut inserted: Option<Value> = None;
    match control {
        "insert" => {
            match insert_part(
                preset,
                Some(&variant),
                Some(&label),
                Some(&icon),
                &key,
                dark,
            ) {
                Ok(result) => {
                    report = format!("已插入 {}（{}）。", preset.display, variant_label(&variant));
                    inserted = Some(result);
                }
                Err(e) => report = e,
            }
        }
        "close" => {
            abi::ui_close();
            return Ok(json!({ "closed": true }));
        }
        _ => {}
    }

    let mut controls = vec![
        json!({
            "type": "select",
            "name": "kind",
            "label": "部件",
            "options": catalog::presets().iter().map(|p| p.display).collect::<Vec<_>>(),
            "value": preset.display,
        }),
        json!({
            "type": "select",
            "name": "variant",
            "label": "变体",
            "options": preset.variants.iter().map(|v| variant_label(v)).collect::<Vec<_>>(),
            "value": variant_label(&variant),
        }),
        json!({
            "type": "text",
            "name": "label",
            "label": "文字（留空用预设的）",
            "value": label,
        }),
        json!({
            "type": "text",
            "name": "icon",
            "label": "图标名（留空用预设的）",
            "value": icon,
        }),
        json!({
            "type": "select",
            "name": "palette",
            "label": "配色",
            "options": palette::preset_keys().iter().map(|k| palette_label(k)).collect::<Vec<_>>(),
            "value": palette_label(&key),
        }),
        json!({
            "type": "boolean",
            "name": "dark",
            "label": "暗色主题",
            "value": dark,
        }),
        json!({
            "type": "note",
            "label": "放到当前视口中心并选中，算一个撤销步。",
        }),
        json!({ "type": "button", "name": "insert", "label": "插入" }),
        json!({ "type": "button", "name": "close", "label": "关闭" }),
    ];
    if !report.is_empty() {
        controls.push(json!({ "type": "note", "label": report }));
    }
    abi::ui_show(&json!({
        "title": "M3 部件",
        "placement": "sidebar",
        "controls": controls,
    }))?;
    Ok(json!({
        "panel": true,
        "kind": preset.kind,
        "variant": variant,
        "palette": key,
        "dark": dark,
        "report": report,
        "inserted": inserted,
    }))
}

// --------------------------------------------------------------- the way back

/// Export: write the designer's changes back into the sketch behind the page, and hand back a
/// share link the canvas opens again.
///
/// It reports what it could carry: the words on the parts, the measures the author had set, the
/// screens' places. Anything the canvas cannot hold (a layer added here, a part dragged out of its
/// run) is named in `notes` rather than silently dropped.
fn export_command(input: &Input) -> Result<Value, String> {
    let snapshot = export::snapshot()?;
    let base = input
        .text("base")
        .filter(|b| !b.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| snapshot.base.clone());
    let json = serde_json::to_string(&snapshot.doc).map_err(|e| e.to_string())?;
    let link = export::share_link(&snapshot.doc, &base)?;

    // Redrawing the board is optional: a designer may only want the link.
    let redrawn = if input.flag("board") {
        write_board(&snapshot.doc)?
    } else {
        0
    };
    if input.flag("file") {
        let name = file_name(&snapshot.title);
        let _ = abi::save_file(&name, "application/json", json.as_bytes());
    }
    abi::notify(&format!(
        "已把 {} 屏、{} 部件写回草图",
        snapshot.screens, snapshot.parts
    ));
    abi::log(&format!(
        "m3e 导出：{} 屏、{} 部件、{} 处文字、{} 处尺寸{}",
        snapshot.screens,
        snapshot.parts,
        snapshot.labels,
        snapshot.sizes,
        if snapshot.notes.is_empty() {
            String::new()
        } else {
            format!(", {} notes", snapshot.notes.len())
        }
    ));
    Ok(json!({
        "link": link,
        "json": json,
        "title": snapshot.title,
        "base": base,
        "screens": snapshot.screens,
        "parts": snapshot.parts,
        "labels": snapshot.labels,
        "sizes": snapshot.sizes,
        "redrawn": redrawn,
        "notes": snapshot.notes,
    }))
}

/// A file name for an exported sketch: the canvas' own naming, without the characters a file
/// system refuses.
fn file_name(title: &str) -> String {
    let clean: String = title
        .trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean: String = clean.chars().take(80).collect();
    let clean = clean.trim_end_matches(['.', ' ']).to_string();
    if clean.is_empty() {
        String::from("m3e-canvas.json")
    } else {
        format!("m3e-canvas {clean}.json")
    }
}

/// Draw the sketch on the current page again, so the board matches what the link now says. The
/// screens the import made are replaced, and the whole thing is one undo step.
fn write_board(doc: &Value) -> Result<usize, String> {
    let parsed: Doc = serde_json::from_value(doc.clone()).map_err(|e| format!("草图：{e}"))?;
    let theme = parsed.theme.clone().unwrap_or_default();
    let pal = palette_of(&parsed.palette_key, parsed.custom_palette.as_ref(), Some(&theme));
    // The board is drawn the way the import draws it: with its icons, and with the pictures the
    // sketch carries, so what the designer sees is what the link says.
    let ctx = Ctx::new(&pal, &theme, true, true);
    let widths = estimated_widths(&parsed.groups, theme.emphasized);
    let screens = build_screens(&parsed, &ctx, &widths, 1.0);
    let (page_id, _) = export::current_page_id()?;

    let mut old = Vec::new();
    for child in export::children(page_id)? {
        if export::is_screen(child)? {
            old.push(child);
        }
    }
    if !old.is_empty() {
        abi::call("edit.delete", &json!({ "ids": old }))?;
    }
    let mut made = 0usize;
    for screen in &screens {
        let pictures_of_screen = picture_paths(&screen.node);
        let params = screen.node.clone().into_params();
        let created = abi::call("node.create", &params)?;
        for (path, (data, w, h)) in pictures_of_screen {
            if let Some(parent) = id_at(&created, &path) {
                let _ = place_picture(parent, &data, w, h);
            }
        }
        made += 1;
    }
    // The page keeps the sketch as it now is, so a second export starts from this one.
    let text = serde_json::to_string(doc).map_err(|e| e.to_string())?;
    let scale = 1.0;
    abi::call(
        "node.set",
        &json!({
            "ids": [page_id],
            "props": { "pluginData": { export::DOC: text, export::SCALE: format!("{scale}") } },
        }),
    )?;
    Ok(made)
}

// -------------------------------------------------------------------- entry

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn figcraft_run(input_len: i32) -> i32 {
    let bytes = abi::reply_bytes();
    let text = String::from_utf8_lossy(&bytes);
    let input = text
        .get(..usize::try_from(input_len).unwrap_or(0))
        .unwrap_or(&text)
        .to_string();
    let result = Input::parse(&input).and_then(|i| run(&i));
    match result {
        Ok(value) => {
            abi::set_output(&serde_json::to_string(&value).unwrap_or_default());
            0
        }
        Err(message) => {
            abi::set_output(&message);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_without_a_link_says_what_to_do() {
        let input = Input {
            command: String::from("import"),
            params: json!({}),
            selection: Vec::new(),
            event: None,
        };
        let err = run(&input).unwrap_err();
        assert!(err.contains("分享链接"), "{err}");
    }

    #[test]
    fn an_unknown_command_is_named() {
        let input = Input {
            command: String::from("nope"),
            params: json!({}),
            selection: Vec::new(),
            event: None,
        };
        assert!(run(&input).unwrap_err().contains("nope"));
    }

    #[test]
    fn a_sketch_becomes_one_screen_frame_with_its_parts() {
        let json = r#"{
            "title":"Pantry","paletteKey":"purple",
            "frames":[{"id":"f1","name":"Pantry","x":0,"y":0}],
            "groups":[
              {"id":"g1","x":0,"y":0,"axis":"y","items":[
                 {"id":"a","kind":"topAppBar","label":"Pantry","icon":"menu","icon2":"more_vert","variant":"filled"}
              ]},
              {"id":"g2","x":16,"y":120,"axis":"y","items":[
                 {"id":"b","kind":"card","label":"Roast chicken","supporting":"45 min","variant":"tonal","fill":"surfaceContainerLow"},
                 {"id":"c","kind":"button","label":"Cook","icon":"play_arrow","variant":"filled"}
              ]}
            ]
        }"#;
        let doc: Doc = serde_json::from_str(json).expect("the sketch should parse");
        let theme = doc.theme.clone().unwrap_or_default();
        let pal = palette_of(&doc.palette_key, doc.custom_palette.as_ref(), Some(&theme));
        let ctx = Ctx::new(&pal, &theme, true, false);
        let widths = estimated_widths(&doc.groups, false);
        let screens = build_screens(&doc, &ctx, &widths, 1.0);
        assert_eq!(screens.len(), 1);
        assert_eq!(screens[0].part_count, 3);
        let params = screens[0].node.clone().into_params();
        assert_eq!(params["type"], "frame");
        assert_eq!(params["width"].as_f64(), Some(412.0));
        assert_eq!(params["props"]["pluginData"]["m3e.frame"], "f1");
        let children = params["children"].as_array().expect("the screen holds its parts");
        assert_eq!(children.len(), 3);
        assert_eq!(children[0]["props"]["pluginData"]["m3e.item"], "a");
    }

    #[test]
    fn a_file_name_is_something_windows_accepts() {
        assert_eq!(file_name("  Pantry: list/draft*  "), "m3e-canvas Pantry list draft.json");
        assert_eq!(file_name(""), "m3e-canvas.json");
    }

    #[test]
    fn every_part_draws_a_layer_tree() {
        let theme = preset_theme(false);
        let pal = palette_of("purple", None, Some(&theme));
        let ctx = Ctx::new(&pal, &theme, true, false);
        for preset in catalog::presets() {
            for variant in preset.variants {
                let (node, w, h) = preset_node(&ctx, preset, variant, None, None);
                assert!(w > 0.0 && h > 0.0, "{} ({variant}) has no size", preset.kind);
                let params = node.into_params();
                assert_eq!(
                    params["type"], "frame",
                    "{} ({variant}) should be a frame",
                    preset.kind
                );
                assert!(
                    preset.kind == "box"
                        || params["children"].as_array().is_some_and(|c| !c.is_empty()),
                    "{} ({variant}) drew nothing inside",
                    preset.kind
                );
            }
        }
    }

    #[test]
    fn the_manifest_offers_every_part() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/figcraft-plugin.json"
        ))
        .expect("the manifest sits beside Cargo.toml");
        let manifest: Value = serde_json::from_str(&text).expect("the manifest is JSON");
        let insert = manifest["commands"]
            .as_array()
            .expect("commands")
            .iter()
            .find(|c| c["id"] == "insert")
            .expect("an insert command");
        let options = insert["params"]
            .as_array()
            .expect("params")
            .iter()
            .find(|p| p["name"] == "kind")
            .expect("a kind parameter")["options"]
            .as_array()
            .expect("kind options");
        assert_eq!(options.len(), catalog::presets().len());
        for option in options {
            let name = option.as_str().expect("a part name");
            assert!(
                catalog::find(name).is_some(),
                "the manifest names `{name}`, which the catalogue doesn't have"
            );
        }
    }

    #[test]
    fn transitions_follow_the_canvas() {
        assert_eq!(transition_of(None).0["type"], "push");
        assert_eq!(transition_of(None).0["direction"], "left");
        assert_eq!(transition_of(Some("fade")).0["type"], "dissolve");
        assert_eq!(transition_of(Some("fade")).1, 300.0);
        assert_eq!(transition_of(Some("expand")).0["type"], "smartAnimate");
        assert_eq!(transition_of(Some("none")).1, 0.0);
        assert_eq!(transition_of(Some("slideLeft")).0["direction"], "right");
        assert_eq!(transition_of(Some("slideUp")).0["direction"], "top");
        assert_eq!(transition_of(Some("slideDown")).0["direction"], "bottom");
        assert_eq!(motion_easing(false)["customBezier"]["x1"], 0.2);
        assert_eq!(motion_easing(true)["customSpring"]["stiffness"], 360.0);
    }

    #[test]
    fn a_part_reads_the_taps_it_answers() {
        let it: crate::model::Item = serde_json::from_str(
            r#"{
                "id":"b1","kind":"button","label":"Open",
                "action":{"to":"f2","transition":"slide"},
                "actions":[{"to":"back"},{"to":"link","url":"https://example.com"}]
            }"#,
        )
        .expect("the item parses");
        let links = it.links();
        assert_eq!(links.len(), 3);
        assert_eq!(links[0].to, "f2");
        assert_eq!(links[0].transition.as_deref(), Some("slide"));
        assert_eq!(links[2].url.as_deref(), Some("https://example.com"));
    }
}
