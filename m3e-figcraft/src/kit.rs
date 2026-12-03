//! A small builder for `node.create` parameter trees.
//!
//! FigCraft makes a layer — and, in the same undo step, everything inside it — from one
//! `node.create` call: `{type, x, y, width, height, path?, characters?, props?, children?}`.
//! `props` carries `node.set` keys (fills, corner radii, auto layout, typography); the rest are
//! parameters of the call itself. These helpers keep the importer readable: each part is a [`Node`]
//! whose children are its layers.

use serde_json::{json, Map, Value};

#[derive(Clone, Debug)]
pub struct Node {
    kind: &'static str,
    name: String,
    x: f64,
    y: f64,
    w: Option<f64>,
    h: Option<f64>,
    /// Parameters of `node.create` itself (`path`, `characters`, `closed`…).
    params: Map<String, Value>,
    /// `node.set` keys, sent as `props`.
    props: Map<String, Value>,
    pub children: Vec<Node>,
    /// A picture to place once the layers exist: the sketch's own bytes as a data URL, and the box
    /// it fills. FigCraft places images with their own command, over a layer that already holds the
    /// box, so the size goes with the data.
    pub picture: Option<(String, f64, f64)>,
    /// Whether the layer was given a fill. A frame FigCraft makes is white until it is told
    /// otherwise, and a container that only holds other layers must not paint anything.
    filled: bool,
}

impl Node {
    pub fn new(kind: &'static str, name: &str) -> Node {
        Node {
            kind,
            name: String::from(name),
            x: 0.0,
            y: 0.0,
            w: None,
            h: None,
            params: Map::new(),
            props: Map::new(),
            children: Vec::new(),
            picture: None,
            filled: false,
        }
    }

    pub fn frame(name: &str) -> Node {
        Node::new("frame", name)
    }

    pub fn rect(name: &str) -> Node {
        Node::new("rectangle", name)
    }

    pub fn ellipse(name: &str) -> Node {
        Node::new("ellipse", name)
    }

    /// A text layer; `characters` is the call's own parameter, not a property.
    pub fn text(name: &str, body: &str) -> Node {
        let mut n = Node::new("text", name);
        n.params
            .insert(String::from("characters"), Value::String(String::from(body)));
        n
    }

    /// A vector layer drawn from SVG path data, scaled to its size.
    pub fn vector(name: &str, path: &str) -> Node {
        let mut n = Node::new("vector", name);
        n.params.insert(String::from("path"), Value::String(String::from(path)));
        n
    }

    pub fn at(mut self, x: f64, y: f64) -> Node {
        self.x = x;
        self.y = y;
        self
    }

    pub fn size(mut self, w: f64, h: f64) -> Node {
        self.w = Some(w);
        self.h = Some(h);
        self
    }

    pub fn width(mut self, w: f64) -> Node {
        self.w = Some(w);
        self
    }

    pub fn height(mut self, h: f64) -> Node {
        self.h = Some(h);
        self
    }

    /// A property (`node.set` key).
    pub fn prop(mut self, key: &str, value: Value) -> Node {
        self.set(key, value);
        self
    }

    pub fn set(&mut self, key: &str, value: Value) {
        if key == "fills" || key == "fill" {
            self.filled = true;
        }
        self.props.insert(String::from(key), value);
    }

    /// A parameter of the `node.create` call itself.
    pub fn param(mut self, key: &str, value: Value) -> Node {
        self.params.insert(String::from(key), value);
        self
    }

    pub fn fill(mut self, hex: &str) -> Node {
        self.set("fills", json!([hex]));
        self
    }

    pub fn stroke(mut self, hex: &str, weight: f64) -> Node {
        self.set("strokes", json!([hex]));
        self.set("strokeWeight", json!(weight));
        self
    }

    /// Corner radii in FigCraft's order: top-left, top-right, bottom-right, bottom-left.
    pub fn radius(mut self, r: crate::model::Radii) -> Node {
        self.set("cornerRadius", json!([r.tl, r.tr, r.br, r.bl]));
        self
    }

    pub fn radius1(mut self, r: f64) -> Node {
        self.set("cornerRadius", json!(r));
        self
    }

    pub fn layout(mut self, direction: &str) -> Node {
        self.set("layout", json!(direction));
        self
    }

    pub fn gap(mut self, g: f64) -> Node {
        self.set("gap", json!(g));
        self
    }

    pub fn padding(self, top: f64, right: f64, bottom: f64, left: f64) -> Node {
        let mut n = self;
        n.set("padding", json!([top, right, bottom, left]));
        n
    }

    pub fn main_align(mut self, a: &str) -> Node {
        self.set("mainAlign", json!(a));
        self
    }

    pub fn cross_align(mut self, a: &str) -> Node {
        self.set("crossAlign", json!(a));
        self
    }

    /// Let the layers inside spill past this one, as they do on a canvas. FigCraft clips a frame
    /// by default; most of the frames this plugin makes are holding boxes, not windows.
    pub fn no_clip(mut self) -> Node {
        self.set("clip", json!(false));
        self
    }

    pub fn clip(mut self) -> Node {
        self.set("clip", json!(true));
        self
    }

    pub fn rotate(mut self, degrees: f64) -> Node {
        self.set("rotation", json!(degrees));
        self
    }

    /// A text layer's typography.
    pub fn type_style(mut self, size: f64, weight: f64, color: &str) -> Node {
        self.set("fontSize", json!(size));
        self.set("fontWeight", json!(weight));
        self.set("fill", json!(color));
        self
    }

    pub fn tracking(mut self, px: f64) -> Node {
        self.set("letterSpacing", json!(px));
        self
    }

    pub fn line_height(mut self, px: f64) -> Node {
        self.set("lineHeight", json!(px));
        self
    }

    /// Let the text hug its own box, so it grows with what it says.
    pub fn hug_text(mut self) -> Node {
        self.set("textAutoResize", json!("widthAndHeight"));
        self
    }

    /// A text box of a fixed width whose height follows the lines it wraps to.
    pub fn wrap_text(mut self) -> Node {
        self.set("textAutoResize", json!("height"));
        self
    }

    pub fn child(mut self, child: Node) -> Node {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: Vec<Node>) -> Node {
        self.children.extend(children);
        self
    }

    pub fn len(&self) -> usize {
        self.children.len()
    }

    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    pub fn child_nodes(&self) -> &[Node] {
        &self.children
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Give the layer another name (a component is named after the layer it was made from).
    pub fn named(mut self, name: &str) -> Node {
        self.name = String::from(name);
        self
    }

    pub fn pos(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    pub fn dims(&self) -> (Option<f64>, Option<f64>) {
        (self.w, self.h)
    }

    /// The `node.create` parameters. A frame that was given no fill is told to paint nothing: a
    /// new frame is white, and the containers this plugin makes are mostly holding boxes.
    pub fn into_params(self) -> Value {
        let mut m = Map::new();
        let transparent = self.kind == "frame" && !self.filled;
        let mut props = self.props;
        if transparent && !props.contains_key("fills") {
            props.insert(String::from("fill"), Value::String(String::from("none")));
        }
        m.insert(String::from("type"), json!(self.kind));
        m.insert(String::from("name"), json!(self.name));
        m.insert(String::from("x"), json!(round(self.x)));
        m.insert(String::from("y"), json!(round(self.y)));
        if let Some(w) = self.w {
            m.insert(String::from("width"), json!(round(w)));
        }
        if let Some(h) = self.h {
            m.insert(String::from("height"), json!(round(h)));
        }
        for (k, v) in self.params {
            m.insert(k, v);
        }
        if !props.is_empty() {
            m.insert(String::from("props"), Value::Object(props));
        }
        if !self.children.is_empty() {
            m.insert(
                String::from("children"),
                Value::Array(self.children.into_iter().map(Node::into_params).collect()),
            );
        }
        Value::Object(m)
    }
}

/// Coordinates and sizes to two decimals: dp is whole, but a proportionally mixed measure can land
/// on a fraction, and rounding it there would move a part off its keyline.
pub fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// A text layer laid out at a point, sized to its own box.
pub fn label(name: &str, body: &str, x: f64, y: f64, size: f64, weight: f64, color: &str) -> Node {
    Node::text(name, body)
        .at(x, y)
        .type_style(size, weight, color)
        .hug_text()
}

/// A text layer that wraps inside `width`.
pub fn wrapped(name: &str, body: &str, x: f64, y: f64, width: f64, size: f64, weight: f64, color: &str) -> Node {
    Node::text(name, body)
        .at(x, y)
        .width(width)
        .type_style(size, weight, color)
        .wrap_text()
}
