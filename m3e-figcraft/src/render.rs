//! Draws one m3e part as a FigCraft layer tree.
//!
//! Every kind in `tokens.ts` becomes a frame at the place and size the canvas gave it, with the
//! part's own layers inside: its container, text, icons, picture and indicator. Colours are the
//! scheme's roles, so a sketch keeps the palette it was drawn with, and shapes follow the
//! document's corner scale.
//!
//! The parts that are pure M3 (a button, a chip, a FAB, a list item) are built with FigCraft's auto
//! layout, so they stay editable the way M3 describes them; the ones with a fixed keyline of their
//! own (bars, cards, pickers) place their layers at the measured coordinates instead.

use serde_json::json;

use crate::icons;
use crate::kit::{label, Node};
use crate::metrics::{
    self, button_height_of, button_metrics, chip_height_of, chip_metrics, extended_fab_metrics, layout_of,
    radii_of, rail_width, size_of, split_metrics, text_width, top_bar_font_of, top_bar_height_of, Placed,
    CONTENT_W, GAP, PHONE_W,
};
use crate::model::{Group, Item, NavTab, Palette, Radii, Theme};

pub struct Ctx<'a> {
    pub pal: &'a Palette,
    pub theme: &'a Theme,
    /// Draw icons as vectors (off: leave them out, for a quieter file).
    pub icons: bool,
    /// Place the pictures the sketch carries (off: draw placeholders only).
    pub images: bool,
}

impl<'a> Ctx<'a> {
    pub fn new(pal: &'a Palette, theme: &'a Theme, icons: bool, images: bool) -> Ctx<'a> {
        Ctx {
            pal,
            theme,
            icons,
            images,
        }
    }

    fn shape(&self) -> &str {
        if self.theme.shape.is_empty() {
            "rounded"
        } else {
            &self.theme.shape
        }
    }

    /// A colour role by the token name the canvas uses.
    pub fn role(&self, token: &str) -> String {
        self.pal
            .role(token)
            .map(String::from)
            .unwrap_or_else(|| String::from("#000000"))
    }

    fn emph(&self) -> bool {
        self.theme.emphasized
    }

    /// A part's background, ink and hairline, by variant (`variantStyle`).
    fn variant(&self, it: &Item) -> (Option<String>, String, Option<String>) {
        match it.variant() {
            "tonal" => (
                Some(self.role("secondaryContainer")),
                self.role("onSecondaryContainer"),
                None,
            ),
            "elevated" => (
                Some(self.role("surfaceContainerLow")),
                self.role("primary"),
                None,
            ),
            "outlined" => (None, self.role("primary"), Some(self.role("outline"))),
            "text" => (None, self.role("primary"), None),
            _ => (Some(self.role("primary")), self.role("onPrimary"), None),
        }
    }

    fn corner(&self, r: f64) -> f64 {
        metrics::scale_r(r, self.shape())
    }

    fn icon(&self, name: &str, size: f64, color: &str) -> Option<Node> {
        if !self.icons || name.trim().is_empty() {
            return None;
        }
        Some(icons::icon(name, size, color))
    }
}

/// Whether a part is a surface whose contents must stop at its own outline.
fn clips_itself(kind: &str) -> bool {
    matches!(
        kind,
        "card" | "image" | "carousel" | "box" | "bottomSheet" | "dialog" | "snackbar" | "searchBar"
            | "textField" | "select" | "carouselCard"
    )
}

/// Draw one part at `pl` (page coordinates), as a frame holding the part's layers.
pub fn part(ctx: &Ctx, it: &Item, group: &Group, index: usize, pl: &Placed) -> Node {
    let radii = radii_of(it, group, index, ctx.shape());
    let (bg, fg, line) = ctx.variant(it);
    let mut node = Node::frame(&part_name(it))
        .at(pl.x, pl.y)
        .size(pl.w, pl.h)
        .radius(radii.clone())
        .no_clip();
    // Only a part that is a surface of its own wears the variant's background: a text line, a
    // progress bar or a picture sits on the screen, and painting them would bury them.
    // A part that is a surface keeps its own outline: an image band inside a rounded card has to
    // stop at the corner, or the card looks broken. Text and bars stay unclipped, so a slightly
    // long line is still read in full.
    if clips_itself(it.kind()) {
        node.set("clip", json!(true));
    }
    if paints_background(it.kind()) {
        if let Some(b) = bg.as_deref() {
            node.set("fills", json!([b]));
        }
        if let Some(l) = line.as_deref() {
            node.set("strokes", json!([l]));
            node.set("strokeWeight", json!(1));
        }
    }
    match it.kind() {
        "button" => draw_button(ctx, it, &fg, &mut node),
        "iconButton" => draw_icon_button(ctx, it, pl, &fg, &mut node),
        "fab" => draw_fab(ctx, it, pl, &fg, &mut node),
        "extendedFab" => draw_extended_fab(ctx, it, pl, &fg, &mut node),
        "splitButton" => draw_split_button(ctx, it, pl, &radii, &mut node),
        "fabMenu" => draw_fab_menu(ctx, it, pl, &mut node),
        "chip" => draw_chip(ctx, it, &fg, &mut node),
        "topAppBar" => draw_top_bar(ctx, it, pl, &radii, &mut node),
        "bottomNav" => draw_bottom_nav(ctx, it, pl, &mut node),
        "navRail" => draw_rail(ctx, it, &mut node),
        "toolbar" => draw_toolbar(ctx, it, &fg, &mut node),
        "tabs" => draw_tabs(ctx, it, pl, &mut node),
        "searchBar" => draw_search_bar(ctx, it, pl, &radii, &mut node),
        "card" => draw_card(ctx, it, pl, &mut node),
        "listItem" => draw_list_item(ctx, it, pl, &mut node),
        "box" => {}
        "bottomSheet" => draw_bottom_sheet(ctx, it, pl, &mut node),
        "dialog" => draw_dialog(ctx, it, pl, &mut node),
        "snackbar" => draw_snackbar(ctx, it, pl, &mut node),
        "textField" => draw_field(ctx, it, pl, &radii, &mut node, false),
        "select" => draw_field(ctx, it, pl, &radii, &mut node, true),
        "switch" => draw_switch(ctx, it, pl, &mut node),
        "checkbox" => draw_checkbox(ctx, it, pl, &mut node),
        "radio" => draw_radio(ctx, it, pl, &mut node),
        "slider" => draw_slider(ctx, it, pl, &mut node),
        "datePicker" => draw_date_picker(ctx, it, pl, &mut node),
        "timePicker" => draw_time_picker(ctx, it, pl, &mut node),
        "text" => draw_text(ctx, it, pl, &mut node),
        "image" => draw_image(ctx, it, pl, &mut node),
        "camera" | "map" => draw_placeholder_picture(ctx, it, pl, &mut node),
        "carousel" => draw_carousel(ctx, it, pl, &mut node),
        "divider" => draw_divider(ctx, pl, &mut node),
        "loadingIndicator" => draw_loading(ctx, pl, &mut node),
        "linearProgress" => draw_linear_progress(ctx, it, pl, &mut node),
        "circularProgress" => draw_circular_progress(ctx, it, pl, &mut node),
        _ => draw_unknown(ctx, it, pl, &mut node),
    }
    node
}

/// Whether a kind is a surface of its own, wearing its variant's fill and hairline. The parts that
/// paint their own container (a card, a bar, a field, a dialog) are not in this list: they set their
/// fill where they draw it.
fn paints_background(kind: &str) -> bool {
    matches!(
        kind,
        "button" | "iconButton" | "fab" | "extendedFab" | "chip" | "fabMenu" | "toolbar"
    )
}

fn part_name(it: &Item) -> String {    let text = it.label.trim();
    if text.is_empty() {
        String::from(it.kind())
    } else {
        let short: String = text.chars().take(28).collect();
        format!("{} {}", it.kind(), short)
    }
}

// ------------------------------------------------------------------ actions

fn draw_button(ctx: &Ctx, it: &Item, fg: &str, node: &mut Node) {
    let m = button_metrics(button_height_of(it));
    node.set("layout", json!("horizontal"));
    node.set("mainAlign", json!("center"));
    node.set("crossAlign", json!("center"));
    node.set("gap", json!(m.gap));
    node.set("padding", json!([0, m.pad_x, 0, m.pad_x]));
    if let Some(i) = it.icon.as_deref().and_then(|n| ctx.icon(n, m.icon, fg)) {
        node.children.push(i);
    }
    if !it.label.trim().is_empty() {
        node.children.push(
            Node::text("label", it.label.trim())
                .type_style(m.font, if ctx.emph() { 700.0 } else { 500.0 }, fg)
                .tracking(0.1)
                .hug_text(),
        );
    }
}

fn draw_icon_button(ctx: &Ctx, it: &Item, pl: &Placed, fg: &str, node: &mut Node) {
    let d = pl.w.min(pl.h);
    node.set("layout", json!("horizontal"));
    node.set("mainAlign", json!("center"));
    node.set("crossAlign", json!("center"));
    let size = (d * 0.5).round().clamp(20.0, 32.0);
    if let Some(i) = it.icon.as_deref().and_then(|n| ctx.icon(n, size, fg)) {
        node.children.push(i);
    }
}

fn draw_fab(ctx: &Ctx, it: &Item, pl: &Placed, fg: &str, node: &mut Node) {
    let d = pl.w.min(pl.h);
    node.set("layout", json!("horizontal"));
    node.set("mainAlign", json!("center"));
    node.set("crossAlign", json!("center"));
    let size = (d * 0.43).round().clamp(20.0, 40.0);
    if let Some(i) = it.icon.as_deref().and_then(|n| ctx.icon(n, size, fg)) {
        node.children.push(i);
    }
}

fn draw_extended_fab(ctx: &Ctx, it: &Item, pl: &Placed, fg: &str, node: &mut Node) {
    let m = extended_fab_metrics(pl.h);
    node.set("layout", json!("horizontal"));
    node.set("mainAlign", json!("center"));
    node.set("crossAlign", json!("center"));
    node.set("gap", json!(m.gap));
    node.set("padding", json!([0, m.pad_x, 0, m.pad_x]));
    if let Some(i) = it.icon.as_deref().and_then(|n| ctx.icon(n, m.icon, fg)) {
        node.children.push(i);
    }
    if !it.label.trim().is_empty() {
        node.children.push(
            Node::text("label", it.label.trim())
                .type_style(m.font, 500.0, fg)
                .hug_text(),
        );
    }
}

fn draw_split_button(ctx: &Ctx, it: &Item, pl: &Placed, radii: &Radii, node: &mut Node) {
    let m = split_metrics(pl.h);
    let b = m.button;
    let (bg, fg, line) = ctx.variant(it);
    let main_w = (pl.w - m.trail_w - metrics::SPLIT_GAP).max(1.0);
    let mut main = Node::frame("action").at(0.0, 0.0).size(main_w, pl.h).radius(Radii {
        tl: radii.tl,
        tr: 0.0,
        bl: radii.bl,
        br: 0.0,
    });
    let mut trail = Node::frame("menu")
        .at(main_w + metrics::SPLIT_GAP, 0.0)
        .size(m.trail_w, pl.h)
        .radius(Radii {
            tl: 0.0,
            tr: radii.tr,
            bl: 0.0,
            br: radii.br,
        });
    for piece in [&mut main, &mut trail] {
        if let Some(b) = bg.as_deref() {
            piece.set("fills", json!([b]));
        }
        if let Some(l) = line.as_deref() {
            piece.set("strokes", json!([l]));
            piece.set("strokeWeight", json!(1));
        }
        piece.set("layout", json!("horizontal"));
        piece.set("mainAlign", json!("center"));
        piece.set("crossAlign", json!("center"));
    }
    main.set("gap", json!(b.gap));
    if let Some(i) = it.icon.as_deref().and_then(|n| ctx.icon(n, b.icon, &fg)) {
        main.children.push(i);
    }
    if !it.label.trim().is_empty() {
        main.children
            .push(Node::text("label", it.label.trim()).type_style(b.font, 500.0, &fg).hug_text());
    }
    if let Some(i) = ctx.icon("arrow_drop_down", b.icon, &fg) {
        trail.children.push(i);
    }
    node.children.push(main);
    node.children.push(trail);
}

fn draw_fab_menu(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let d = 56.0_f64.min(pl.w.min(pl.h));
    let (bg, fg, _) = ctx.variant(it);
    let mut fab = Node::frame("fab").at(0.0, 0.0).size(d, d).radius1(ctx.corner(16.0));
    if let Some(b) = bg.as_deref() {
        fab.set("fills", json!([b]));
    }
    fab.set("layout", json!("horizontal"));
    fab.set("mainAlign", json!("center"));
    fab.set("crossAlign", json!("center"));
    if let Some(i) = it.icon.as_deref().and_then(|n| ctx.icon(n, 24.0, &fg)) {
        fab.children.push(i);
    }
    node.children.push(fab);
    let row_w = pl.w.max(220.0);
    let mut y = d + metrics::FAB_MENU_GAP;
    for tab in it.tabs() {
        let mut row = Node::frame(&format!("item {}", tab.label))
            .at(0.0, y)
            .size(row_w, metrics::FAB_MENU_ITEM_H)
            .radius1(ctx.corner(16.0))
            .fill(&ctx.role("surfaceContainer"));
        row.set("layout", json!("horizontal"));
        row.set("crossAlign", json!("center"));
        row.set("gap", json!(12.0));
        row.set("padding", json!([0, 16.0, 0, 16.0]));
        if let Some(i) = ctx.icon(&tab.icon, 24.0, &ctx.role("onSurfaceVariant")) {
            row.children.push(i);
        }
        row.children.push(
            Node::text("label", &tab.label)
                .type_style(14.0, 500.0, &ctx.role("onSurface"))
                .hug_text(),
        );
        node.children.push(row);
        y += metrics::FAB_MENU_ITEM_H + metrics::FAB_MENU_GAP;
    }
}

fn draw_chip(ctx: &Ctx, it: &Item, fg: &str, node: &mut Node) {
    let m = chip_metrics(chip_height_of(it));
    let lead = it.checked() || it.icon.as_deref().is_some_and(|n| !n.is_empty());
    let left = if lead { m.lead } else { m.pad_x };
    node.set("layout", json!("horizontal"));
    node.set("mainAlign", json!("center"));
    node.set("crossAlign", json!("center"));
    node.set("gap", json!(m.gap));
    node.set("padding", json!([0, m.pad_x, 0, left]));
    let glyph = if it.checked() {
        Some("check")
    } else {
        it.icon.as_deref()
    };
    if let Some(name) = glyph {
        if let Some(i) = ctx.icon(name, m.icon, fg) {
            node.children.push(i);
        }
    }
    if !it.label.trim().is_empty() {
        node.children.push(
            Node::text("label", it.label.trim())
                .type_style(m.font, 500.0, fg)
                .hug_text(),
        );
    }
}

// ------------------------------------------------------------- navigation

fn draw_top_bar(ctx: &Ctx, it: &Item, pl: &Placed, radii: &Radii, node: &mut Node) {
    let w = pl.w;
    let bar = top_bar_height_of(it);
    let font = top_bar_font_of(it);
    let status = if w > PHONE_W { 0.0 } else { metrics::STATUS_BAR_H };
    let ink = ctx.role("onSurface");
    let muted = ctx.role("onSurfaceVariant");
    node.set("fills", json!([ctx.role("surface")]));
    node.set("cornerRadius", json!([radii.tl, radii.tr, radii.br, radii.bl]));
    let icon_y = status + 8.0;
    if let Some(i) = it.icon.as_deref().and_then(|n| ctx.icon(n, 24.0, &muted)) {
        node.children.push(i.at(16.0, icon_y));
    }
    if let Some(i) = it.icon2.as_deref().and_then(|n| ctx.icon(n, 24.0, &muted)) {
        node.children.push(i.at(w - 40.0, icon_y));
    }
    if !it.label.trim().is_empty() {
        if bar <= 64.0 {
            node.children.push(
                Node::text("title", it.label.trim())
                    .at(72.0, status + (bar - font * 1.32) / 2.0)
                    .width((w - 72.0 - 56.0).max(40.0))
                    .type_style(font, if ctx.emph() { 500.0 } else { 400.0 }, &ink)
                    .wrap_text(),
            );
        } else {
            node.children.push(
                Node::text("title", it.label.trim())
                    .at(16.0, status + bar - font * 1.32 - 12.0)
                    .width(w - 32.0)
                    .type_style(font, if ctx.emph() { 500.0 } else { 400.0 }, &ink)
                    .wrap_text(),
            );
        }
    }
}

fn draw_bottom_nav(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let w = pl.w;
    let tabs = it.tabs();
    let n = tabs.len().max(1) as f64;
    let slot = w / n;
    let selected = it.selected.unwrap_or(0.0).max(0.0) as usize;
    node.set("fills", json!([ctx.role("surfaceContainer")]));
    let top = metrics::STATUS_BAR_H;
    for (i, tab) in tabs.iter().enumerate() {
        let cx = slot * i as f64 + slot / 2.0;
        let is_sel = i == selected;
        if is_sel {
            let mut pill = Node::frame(&format!("indicator {}", tab.label))
                .at(cx - 32.0, top + 12.0)
                .size(64.0, 32.0)
                .radius1(16.0)
                .fill(&ctx.role("secondaryContainer"));
            pill.set("layout", json!("horizontal"));
            pill.set("mainAlign", json!("center"));
            pill.set("crossAlign", json!("center"));
            if let Some(icon) = ctx.icon(&tab.icon, 24.0, &ctx.role("onSecondaryContainer")) {
                pill.children.push(icon);
            }
            node.children.push(pill);
        } else if let Some(icon) = ctx.icon(&tab.icon, 24.0, &ctx.role("onSurfaceVariant")) {
            node.children.push(icon.at(cx - 12.0, top + 16.0));
        }
        if !tab.label.trim().is_empty() {
            let color = if is_sel {
                ctx.role("onSurface")
            } else {
                ctx.role("onSurfaceVariant")
            };
            let tw = text_width(tab.label.trim(), 12.0, 500.0, 0.0);
            node.children.push(label(
                &format!("label {}", tab.label),
                tab.label.trim(),
                cx - tw / 2.0,
                top + 50.0,
                12.0,
                500.0,
                &color,
            ));
        }
    }
}

fn draw_rail(ctx: &Ctx, it: &Item, node: &mut Node) {
    let w = rail_width(it);
    let expanded = it.rail_expanded == Some(true);
    node.set("fills", json!([ctx.role("surface")]));
    let mut header = Node::frame("menu button").at((w - 48.0) / 2.0, 8.0).size(48.0, 48.0);
    header.set("layout", json!("horizontal"));
    header.set("mainAlign", json!("center"));
    header.set("crossAlign", json!("center"));
    if let Some(i) = ctx.icon("menu", 24.0, &ctx.role("onSurfaceVariant")) {
        header.children.push(i);
    }
    node.children.push(header);
    let selected = it.selected.unwrap_or(0.0).max(0.0) as usize;
    let mut y = metrics::RAIL_TOP + if expanded { 56.0 } else { 0.0 };
    for (i, tab) in it.tabs().iter().enumerate() {
        let is_sel = i == selected;
        let item_h = if expanded { 56.0 } else { metrics::RAIL_ITEM_H };
        let ind_w = if expanded { w - 24.0 } else { 56.0 };
        let ind_x = if expanded { 12.0 } else { (w - 56.0) / 2.0 };
        if is_sel {
            let mut pill = Node::frame(&format!("indicator {}", tab.label))
                .at(ind_x, y)
                .size(ind_w, 32.0)
                .radius1(16.0)
                .fill(&ctx.role("secondaryContainer"));
            pill.set("layout", json!("horizontal"));
            pill.set("mainAlign", json!(if expanded { "min" } else { "center" }));
            pill.set("crossAlign", json!("center"));
            if expanded {
                pill.set("padding", json!([0, 16.0, 0, 12.0]));
                pill.set("gap", json!(12.0));
            }
            if let Some(icon) = ctx.icon(&tab.icon, 24.0, &ctx.role("onSecondaryContainer")) {
                pill.children.push(icon);
            }
            if expanded && !tab.label.trim().is_empty() {
                pill.children.push(
                    Node::text("label", tab.label.trim())
                        .type_style(14.0, 600.0, &ctx.role("onSecondaryContainer"))
                        .hug_text(),
                );
            }
            node.children.push(pill);
        } else if let Some(icon) = ctx.icon(&tab.icon, 24.0, &ctx.role("onSurfaceVariant")) {
            node.children.push(icon.at(ind_x + 16.0, y + 4.0));
        }
        if !expanded && !tab.label.trim().is_empty() {
            let color = if is_sel {
                ctx.role("onSurface")
            } else {
                ctx.role("onSurfaceVariant")
            };
            let tw = text_width(tab.label.trim(), 12.0, 500.0, 0.0).min(w - 8.0);
            node.children.push(label(
                &format!("label {}", tab.label),
                tab.label.trim(),
                (w - tw) / 2.0,
                y + 36.0,
                12.0,
                500.0,
                &color,
            ));
        }
        y += item_h + metrics::RAIL_GAP;
    }
}

fn draw_toolbar(ctx: &Ctx, it: &Item, fg: &str, node: &mut Node) {
    let mut x = 8.0;
    for tab in it.tabs() {
        let mut cell = Node::frame(&format!("button {}", tab.label))
            .at(x, 8.0)
            .size(48.0, 48.0)
            .radius1(24.0);
        cell.set("layout", json!("horizontal"));
        cell.set("mainAlign", json!("center"));
        cell.set("crossAlign", json!("center"));
        if let Some(i) = ctx.icon(&tab.icon, 24.0, fg) {
            cell.children.push(i);
        }
        node.children.push(cell);
        x += 48.0 + 4.0;
    }
}

fn draw_tabs(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let tabs = it.tabs();
    let n = tabs.len().max(1) as f64;
    let slot = pl.w / n;
    let selected = it.selected.unwrap_or(0.0).max(0.0) as usize;
    node.set("fills", json!([ctx.role("surface")]));
    for (i, tab) in tabs.iter().enumerate() {
        let is_sel = i == selected;
        let color = if is_sel {
            ctx.role("primary")
        } else {
            ctx.role("onSurfaceVariant")
        };
        let tw = text_width(tab.label.trim(), 14.0, 500.0, 0.1);
        let cx = slot * i as f64 + slot / 2.0;
        node.children.push(label(
            &format!("tab {}", tab.label),
            tab.label.trim(),
            cx - tw / 2.0,
            16.0,
            14.0,
            500.0,
            &color,
        ));
        if is_sel {
            let bar_w = (tw + 32.0).min(slot);
            node.children.push(
                Node::rect("indicator")
                    .at(cx - bar_w / 2.0, pl.h - 3.0)
                    .size(bar_w, 3.0)
                    .radius1(1.5)
                    .fill(&ctx.role("primary")),
            );
        }
    }
}

fn draw_search_bar(ctx: &Ctx, it: &Item, pl: &Placed, radii: &Radii, node: &mut Node) {
    let filled = it.variant() != "outlined";
    if filled {
        node.set("fills", json!([ctx.role("surfaceContainerHigh")]));
    } else {
        node.set("strokes", json!([ctx.role("outline")]));
        node.set("strokeWeight", json!(1));
    }
    node.set("cornerRadius", json!([radii.tl, radii.tr, radii.br, radii.bl]));
    let ink = if filled {
        ctx.role("onSurface")
    } else {
        ctx.role("onSurfaceVariant")
    };
    if let Some(i) = it.icon.as_deref().and_then(|n| ctx.icon(n, 24.0, &ink)) {
        node.children.push(i.at(16.0, (pl.h - 24.0) / 2.0));
    }
    if !it.label.trim().is_empty() {
        node.children.push(
            Node::text("text", it.label.trim())
                .at(56.0, (pl.h - 16.0 * 1.32) / 2.0)
                .type_style(16.0, 400.0, &ctx.role("onSurfaceVariant"))
                .hug_text(),
        );
    }
    if let Some(i) = it.icon2.as_deref().and_then(|n| ctx.icon(n, 24.0, &ink)) {
        node.children.push(i.at(pl.w - 40.0, (pl.h - 24.0) / 2.0));
    }
}

// ------------------------------------------------------------- containment

fn draw_card(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let (variant_bg, variant_fg, _) = ctx.variant(it);
    let bg = it
        .fill
        .as_deref()
        .map(|t| ctx.role(t))
        .or(variant_bg)
        .unwrap_or_else(|| ctx.role("surfaceContainerLow"));
    node.set("fills", json!([bg]));
    let pos = it.image_pos.as_deref().unwrap_or("top");
    let show_image = !it.no_image.unwrap_or(false);
    let media = it.image_size.unwrap_or(if pos == "top" {
        (pl.w * 0.28).round()
    } else {
        metrics::CARD_SIDE_IMAGE_W
    });
    let mut text_x = metrics::CARD_PADDING;
    let mut text_y = metrics::CARD_PADDING;
    let mut text_w = pl.w - metrics::CARD_PADDING * 2.0;
    if show_image {
        match pos {
            "side" => {
                picture(ctx, it, node, 0.0, 0.0, media, pl.h, 0.0);
                text_x += media + metrics::CARD_MEDIA_GAP;
                text_w -= media + metrics::CARD_MEDIA_GAP;
            }
            "background" => picture(ctx, it, node, 0.0, 0.0, pl.w, pl.h, 0.0),
            _ => {
                // the band sits at the card`s top edge: only its top corners are round, and the
                // card`s own clip trims what spills past them
                picture_top_band(ctx, it, node, 0.0, 0.0, pl.w, media, ctx.corner(20.0));
                text_y = media + metrics::CARD_MEDIA_GAP;
            }
        }
    }
    let on_media = pos == "background";
    if on_media {
        text_y = (pl.h - metrics::CARD_PADDING - 44.0).max(metrics::CARD_PADDING);
    }
    if !it.label.trim().is_empty() {
        let color = if on_media {
            String::from("#FFFFFF")
        } else {
            variant_fg.clone()
        };
        node.children.push(
            Node::text("headline", it.label.trim())
                .at(text_x, text_y)
                .width(text_w.max(24.0))
                .type_style(16.0, 600.0, &color)
                .wrap_text(),
        );
    }
    if let Some(support) = it.supporting.as_deref().filter(|s| !s.trim().is_empty()) {
        let color = if on_media {
            String::from("#FFFFFF")
        } else {
            ctx.role("onSurfaceVariant")
        };
        node.children.push(
            Node::text("supporting", support.trim())
                .at(text_x, text_y + 24.0)
                .width(text_w.max(24.0))
                .type_style(14.0, 400.0, &color)
                .line_height(20.0)
                .wrap_text(),
        );
    }
}

/// A card's or an image's picture: the sketch's own data URL, or a quiet placeholder. The data URL
/// waits on the box's `picture` field until the importer places it (an image is placed by its own
/// command, over a layer that already holds the box).
fn picture(ctx: &Ctx, it: &Item, node: &mut Node, x: f64, y: f64, w: f64, h: f64, radius: f64) {
    let mut box_node = Node::frame("picture").at(x, y).size(w, h).radius1(radius).clip();
    box_node.set("fills", json!([ctx.role("surfaceContainerHighest")]));
    if let Some(src) = it.src.as_deref().filter(|s| !s.trim().is_empty()) {
        if ctx.images {
            box_node.picture = Some((String::from(src), w, h));
            node.children.push(box_node);
            return;
        }
    }
    box_node.set("layout", json!("horizontal"));
    box_node.set("mainAlign", json!("center"));
    box_node.set("crossAlign", json!("center"));
    let icon_size = (h.min(w) * 0.28).clamp(16.0, 48.0);
    if let Some(icon) = ctx.icon("image", icon_size, &ctx.role("onSurfaceVariant")) {
        box_node.children.push(icon);
    }
    node.children.push(box_node);
}

/// A card`s top image band: rounded on its top corners only.
fn picture_top_band(ctx: &Ctx, it: &Item, node: &mut Node, x: f64, y: f64, w: f64, h: f64, radius: f64) {
    let mut box_node = Node::frame("picture").at(x, y).size(w, h).radius(Radii {
        tl: radius,
        tr: radius,
        bl: 0.0,
        br: 0.0,
    });
    box_node.set("fills", json!([ctx.role("surfaceContainerHighest")]));
    if let Some(src) = it.src.as_deref().filter(|s| !s.trim().is_empty()) {
        if ctx.images {
            box_node.picture = Some((String::from(src), w, h));
            node.children.push(box_node);
            return;
        }
    }
    box_node.set("layout", json!("horizontal"));
    box_node.set("mainAlign", json!("center"));
    box_node.set("crossAlign", json!("center"));
    if let Some(icon) = ctx.icon("image", (h.min(w) * 0.28).clamp(16.0, 48.0), &ctx.role("onSurfaceVariant")) {
        box_node.children.push(icon);
    }
    node.children.push(box_node);
}

fn draw_list_item(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let bg = it
        .fill
        .as_deref()
        .map(|t| ctx.role(t))
        .unwrap_or_else(|| ctx.role("surfaceContainerLow"));
    node.set("fills", json!([bg]));
    let disc_token = it.icon_fill.as_deref().unwrap_or("primaryContainer");
    let leading = it.icon.as_deref().unwrap_or("");
    if !leading.is_empty() && disc_token != "none" {
        let mut disc = Node::frame("leading icon")
            .at(16.0, (pl.h - 40.0) / 2.0)
            .size(40.0, 40.0)
            .radius1(20.0)
            .fill(&ctx.role(disc_token));
        disc.set("layout", json!("horizontal"));
        disc.set("mainAlign", json!("center"));
        disc.set("crossAlign", json!("center"));
        if let Some(i) = ctx.icon(leading, 24.0, ctx.pal.on_role(disc_token)) {
            disc.children.push(i);
        }
        node.children.push(disc);
    } else if !leading.is_empty() {
        if let Some(i) = ctx.icon(leading, 24.0, &ctx.role("onSurfaceVariant")) {
            node.children.push(i.at(16.0, (pl.h - 24.0) / 2.0));
        }
    }
    let text_x = if !leading.is_empty() { 72.0 } else { 16.0 };
    let has_support = it.supporting.as_deref().is_some_and(|s| !s.trim().is_empty());
    if !it.label.trim().is_empty() {
        let y = if has_support {
            pl.h / 2.0 - 22.0
        } else {
            pl.h / 2.0 - 10.0
        };
        node.children.push(label(
            "headline",
            it.label.trim(),
            text_x,
            y,
            16.0,
            400.0,
            &ctx.role("onSurface"),
        ));
    }
    if let Some(support) = it.supporting.as_deref().filter(|s| !s.trim().is_empty()) {
        node.children.push(label(
            "supporting",
            support.trim(),
            text_x,
            pl.h / 2.0 + 2.0,
            14.0,
            400.0,
            &ctx.role("onSurfaceVariant"),
        ));
    }
    if it.switch_at_trail.unwrap_or(false) {
        node.children.push(switch_node(
            ctx,
            pl.w - 16.0 - 52.0,
            (pl.h - 32.0) / 2.0,
            it.checked(),
        ));
    } else if let Some(name) = it.icon2.as_deref().filter(|n| !n.is_empty()) {
        if let Some(i) = ctx.icon(name, 24.0, &ctx.role("onSurfaceVariant")) {
            node.children.push(i.at(pl.w - 40.0, (pl.h - 24.0) / 2.0));
        }
    }
}

fn draw_bottom_sheet(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let bg = it
        .fill
        .as_deref()
        .map(|t| ctx.role(t))
        .unwrap_or_else(|| ctx.role("surfaceContainerLow"));
    node.set("fills", json!([bg]));
    node.children.push(
        Node::rect("drag handle")
            .at((pl.w - 32.0) / 2.0, 12.0)
            .size(32.0, 4.0)
            .radius1(2.0)
            .fill(&ctx.role("onSurfaceVariant")),
    );
    if !it.label.trim().is_empty() {
        node.children.push(label(
            "headline",
            it.label.trim(),
            24.0,
            40.0,
            22.0,
            400.0,
            &ctx.role("onSurface"),
        ));
    }
}

fn draw_dialog(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    node.set("fills", json!([ctx.role("surfaceContainerHigh")]));
    let mut y = 24.0;
    if let Some(name) = it.icon.as_deref().filter(|n| !n.is_empty()) {
        if let Some(i) = ctx.icon(name, 24.0, &ctx.role("secondary")) {
            node.children.push(i.at(24.0, y));
        }
        y += 32.0;
    }
    if !it.label.trim().is_empty() {
        node.children.push(
            Node::text("headline", it.label.trim())
                .at(24.0, y)
                .width((pl.w - 48.0).max(40.0))
                .type_style(24.0, 400.0, &ctx.role("onSurface"))
                .wrap_text(),
        );
        y += 40.0;
    }
    if let Some(support) = it.supporting.as_deref().filter(|s| !s.trim().is_empty()) {
        node.children.push(
            Node::text("supporting", support.trim())
                .at(24.0, y)
                .width((pl.w - 48.0).max(40.0))
                .type_style(14.0, 400.0, &ctx.role("onSurfaceVariant"))
                .line_height(20.0)
                .wrap_text(),
        );
    }
    let actions_y = (pl.h - 24.0 - 40.0).max(0.0);
    for (i, name) in ["Cancel", "OK"].iter().enumerate() {
        let tw = text_width(name, 14.0, 500.0, 0.0);
        node.children.push(label(
            &format!("action {name}"),
            name,
            pl.w - 24.0 - tw - (1 - i) as f64 * 76.0,
            actions_y + 10.0,
            14.0,
            500.0,
            &ctx.role("primary"),
        ));
    }
}

fn draw_snackbar(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    node.set("fills", json!([ctx.role("inverseSurface")]));
    if !it.label.trim().is_empty() {
        node.children.push(label(
            "message",
            it.label.trim(),
            16.0,
            (pl.h - 20.0) / 2.0,
            14.0,
            400.0,
            &ctx.role("inverseOnSurface"),
        ));
    }
    if let Some(action) = it.supporting.as_deref().filter(|s| !s.trim().is_empty()) {
        let tw = text_width(action.trim(), 14.0, 500.0, 0.0);
        node.children.push(label(
            "action",
            action.trim(),
            pl.w - 16.0 - tw,
            (pl.h - 20.0) / 2.0,
            14.0,
            500.0,
            &ctx.role("inversePrimary"),
        ));
    }
}

// ------------------------------------------------------------------ inputs

fn draw_field(ctx: &Ctx, it: &Item, pl: &Placed, radii: &Radii, node: &mut Node, dropdown: bool) {
    let outlined = it.variant() == "outlined";
    if outlined {
        node.set("strokes", json!([ctx.role("outline")]));
        node.set("strokeWeight", json!(1));
        node.set("cornerRadius", json!([radii.tl, radii.tr, radii.br, radii.bl]));
    } else {
        node.set("fills", json!([ctx.role("surfaceContainerHighest")]));
        node.set("cornerRadius", json!([ctx.corner(4.0), ctx.corner(4.0), 0.0, 0.0]));
        node.children.push(
            Node::rect("underline")
                .at(0.0, pl.h - 1.0)
                .size(pl.w, 1.0)
                .fill(&ctx.role("outline")),
        );
    }
    let mut x = 16.0;
    if let Some(name) = it.icon.as_deref().filter(|n| !n.is_empty()) {
        if let Some(i) = ctx.icon(name, 24.0, &ctx.role("onSurfaceVariant")) {
            node.children.push(i.at(x, (pl.h - 24.0) / 2.0));
        }
        x += 32.0;
    }
    if !it.label.trim().is_empty() {
        node.children.push(
            Node::text("label", it.label.trim())
                .at(x, (pl.h - 16.0 * 1.32) / 2.0)
                .type_style(16.0, 400.0, &ctx.role("onSurfaceVariant"))
                .hug_text(),
        );
    }
    let trailing = if dropdown {
        Some("arrow_drop_down")
    } else {
        it.icon2.as_deref().filter(|n| !n.is_empty())
    };
    if let Some(name) = trailing {
        if let Some(i) = ctx.icon(name, 24.0, &ctx.role("onSurfaceVariant")) {
            node.children.push(i.at(pl.w - 40.0, (pl.h - 24.0) / 2.0));
        }
    }
}

fn switch_node(ctx: &Ctx, x: f64, y: f64, on: bool) -> Node {
    let mut track = Node::frame("switch").at(x, y).size(52.0, 32.0).radius1(16.0);
    if on {
        track.set("fills", json!([ctx.role("primary")]));
    } else {
        track.set("fills", json!([ctx.role("surfaceContainerHighest")]));
        track.set("strokes", json!([ctx.role("outline")]));
        track.set("strokeWeight", json!(2));
    }
    let (d, tx) = if on { (24.0, 26.0) } else { (16.0, 8.0) };
    let color = if on {
        ctx.role("onPrimary")
    } else {
        ctx.role("outline")
    };
    track.children.push(
        Node::ellipse("thumb")
            .at(tx, (32.0 - d) / 2.0)
            .size(d, d)
            .fill(&color),
    );
    track
}

fn draw_switch(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let on = it.checked();
    node.children.push(switch_node(ctx, 0.0, (pl.h - 32.0) / 2.0, on));
    if !it.label.trim().is_empty() {
        node.children.push(label(
            "label",
            it.label.trim(),
            66.0,
            (pl.h - 20.0) / 2.0,
            16.0,
            400.0,
            &ctx.role("onSurface"),
        ));
    }
}

fn draw_checkbox(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let on = it.checked();
    let mut box_node = Node::frame("checkbox")
        .at(11.0, (pl.h - 18.0) / 2.0)
        .size(18.0, 18.0)
        .radius1(ctx.corner(2.0));
    if on {
        box_node.set("fills", json!([ctx.role("primary")]));
        if let Some(i) = ctx.icon("check", 16.0, &ctx.role("onPrimary")) {
            box_node.children.push(i.at(1.0, 1.0));
        }
    } else {
        box_node.set("strokes", json!([ctx.role("onSurfaceVariant")]));
        box_node.set("strokeWeight", json!(2));
    }
    node.children.push(box_node);
    if !it.label.trim().is_empty() {
        node.children.push(label(
            "label",
            it.label.trim(),
            40.0,
            (pl.h - 20.0) / 2.0,
            16.0,
            400.0,
            &ctx.role("onSurface"),
        ));
    }
}

fn draw_radio(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let on = it.checked();
    let mut ring = Node::frame("radio")
        .at(10.0, (pl.h - 20.0) / 2.0)
        .size(20.0, 20.0)
        .radius1(10.0);
    ring.set(
        "strokes",
        json!([if on {
            ctx.role("primary")
        } else {
            ctx.role("onSurfaceVariant")
        }]),
    );
    ring.set("strokeWeight", json!(2));
    if on {
        ring.children.push(
            Node::ellipse("dot")
                .at(5.0, 5.0)
                .size(10.0, 10.0)
                .fill(&ctx.role("primary")),
        );
    }
    node.children.push(ring);
    if !it.label.trim().is_empty() {
        node.children.push(label(
            "label",
            it.label.trim(),
            40.0,
            (pl.h - 20.0) / 2.0,
            16.0,
            400.0,
            &ctx.role("onSurface"),
        ));
    }
}

fn draw_slider(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let value = it.value.unwrap_or(metrics::SLIDER_DEFAULT_VALUE).clamp(0.0, 100.0);
    let handle = 20.0;
    let travel = (pl.w - handle).max(1.0);
    let cx = handle / 2.0 + travel * value / 100.0;
    let y = pl.h / 2.0 - 2.0;
    node.children.push(
        Node::rect("track")
            .at(0.0, y)
            .size(pl.w, 4.0)
            .radius1(2.0)
            .fill(&ctx.role("outlineVariant")),
    );
    node.children.push(
        Node::rect("active")
            .at(0.0, y)
            .size(cx, 4.0)
            .radius1(2.0)
            .fill(&ctx.role("primary")),
    );
    node.children.push(
        Node::ellipse("handle")
            .at(cx - handle / 2.0, pl.h / 2.0 - handle / 2.0)
            .size(handle, handle)
            .fill(&ctx.role("primary")),
    );
}

fn draw_date_picker(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    node.set("fills", json!([ctx.role("surfaceContainerHigh")]));
    let ink = ctx.role("onSurface");
    let dim = ctx.role("onSurfaceVariant");
    if it.layout.as_deref() == Some("input") {
        node.children.push(label("label", "Date", 24.0, 20.0, 12.0, 500.0, &dim));
        node.children
            .push(label("value", "2026-12-03", 24.0, 40.0, 22.0, 400.0, &ink));
        return;
    }
    let mut y = 20.0;
    node.children.push(label("label", "Select date", 24.0, y, 12.0, 500.0, &dim));
    y += 20.0;
    node.children.push(label("value", "Dec 3, 2026", 24.0, y, 28.0, 400.0, &ink));
    y += 48.0;
    let cell = ((pl.w - 48.0) / 7.0).max(24.0);
    for (i, day) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
        let tw = text_width(day, 12.0, 500.0, 0.0);
        node.children.push(label(
            &format!("weekday {i}"),
            day,
            24.0 + cell * i as f64 + (cell - tw) / 2.0,
            y,
            12.0,
            500.0,
            &dim,
        ));
    }
    y += 20.0;
    for row in 0..6 {
        for col in 0..7 {
            let day = row * 7 + col;
            if !(1..=31).contains(&day) {
                continue;
            }
            let x = 24.0 + cell * col as f64;
            let cy = y + cell * row as f64;
            if day == 3 {
                node.children.push(
                    Node::ellipse("today")
                        .at(x + (cell - 32.0) / 2.0, cy + (cell - 32.0) / 2.0)
                        .size(32.0, 32.0)
                        .fill(&ctx.role("primary")),
                );
            }
            let color = if day == 3 {
                ctx.role("onPrimary")
            } else {
                ink.clone()
            };
            let tw = text_width(&day.to_string(), 14.0, 400.0, 0.0);
            node.children.push(label(
                &format!("day {day}"),
                &day.to_string(),
                x + (cell - tw) / 2.0,
                cy + (cell - 18.0) / 2.0,
                14.0,
                400.0,
                &color,
            ));
        }
    }
    let actions_y = (pl.h - 24.0 - 40.0).max(0.0);
    for (i, name) in ["Cancel", "OK"].iter().enumerate() {
        let tw = text_width(name, 14.0, 500.0, 0.0);
        node.children.push(label(
            &format!("action {name}"),
            name,
            pl.w - 24.0 - tw - (1 - i) as f64 * 76.0,
            actions_y + 10.0,
            14.0,
            500.0,
            &ctx.role("primary"),
        ));
    }
}

fn draw_time_picker(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    node.set("fills", json!([ctx.role("surfaceContainerHigh")]));
    let ink = ctx.role("onSurface");
    let dim = ctx.role("onSurfaceVariant");
    let dial = !matches!(it.layout.as_deref(), Some("input") | Some("scroll"));
    if dial {
        node.children.push(label("label", "Select time", 24.0, 20.0, 12.0, 500.0, &dim));
        node.children.push(label("value", "10:24", 24.0, 36.0, 45.0, 400.0, &ink));
        let d = 256.0_f64.min(pl.w - 48.0);
        let cx = (pl.w - d) / 2.0;
        let cy = 110.0;
        node.children.push(
            Node::ellipse("dial")
                .at(cx, cy)
                .size(d, d)
                .fill(&ctx.role("surfaceContainerHighest")),
        );
        let r = d / 2.0 - 28.0;
        for i in 0..12 {
            let rad = ((i as f64) * 30.0 - 90.0_f64).to_radians();
            let num = if i == 0 { 12 } else { i };
            let tw = text_width(&num.to_string(), 14.0, 400.0, 0.0);
            node.children.push(label(
                &format!("hour {num}"),
                &num.to_string(),
                cx + d / 2.0 + rad.cos() * r - tw / 2.0,
                cy + d / 2.0 + rad.sin() * r - 8.0,
                14.0,
                400.0,
                &ink,
            ));
        }
        node.children.push(
            Node::rect("hand")
                .at(cx + d / 2.0 - 2.0, cy + d / 2.0 - r * 0.7)
                .size(4.0, r * 0.7)
                .radius1(2.0)
                .fill(&ctx.role("primary")),
        );
        return;
    }
    node.children.push(label("label", "Hour / minute", 24.0, 20.0, 12.0, 500.0, &dim));
    let field_w = ((pl.w - 48.0 - 12.0) / 2.0).max(60.0);
    for (i, value) in ["10", "24"].iter().enumerate() {
        let x = 24.0 + i as f64 * (field_w + 12.0);
        let mut f = Node::frame(&format!("field {i}"))
            .at(x, 48.0)
            .size(field_w, 72.0)
            .radius1(ctx.corner(8.0))
            .fill(&ctx.role("surfaceContainerHighest"));
        f.set("layout", json!("horizontal"));
        f.set("mainAlign", json!("center"));
        f.set("crossAlign", json!("center"));
        f.children.push(
            Node::text("value", value)
                .type_style(45.0, 400.0, &ctx.role("onSurface"))
                .hug_text(),
        );
        node.children.push(f);
    }
}

// ----------------------------------------------------------------- content

fn draw_text(ctx: &Ctx, it: &Item, _pl: &Placed, node: &mut Node) {
    let size = it.size.unwrap_or(28.0);
    let weight = if it.bold.unwrap_or(false) {
        700.0
    } else if ctx.emph() && size >= 22.0 {
        600.0
    } else {
        400.0
    };
    node.children.push(
        Node::text("text", it.label.trim())
            .at(0.0, 0.0)
            .type_style(size, weight, &ctx.role("onSurface"))
            .tracking(if size >= 28.0 { -0.25 } else { 0.0 })
            .hug_text(),
    );
}

fn draw_image(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    picture(ctx, it, node, 0.0, 0.0, pl.w, pl.h, ctx.corner(20.0));
}

fn draw_placeholder_picture(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    node.set("fills", json!([ctx.role("surfaceContainerHighest")]));
    let mut ph = Node::frame("placeholder").at(0.0, 0.0).size(pl.w, pl.h);
    ph.set("layout", json!("vertical"));
    ph.set("mainAlign", json!("center"));
    ph.set("crossAlign", json!("center"));
    ph.set("gap", json!(8.0));
    let name = it
        .icon
        .as_deref()
        .filter(|n| !n.is_empty())
        .unwrap_or(if it.kind() == "map" { "map" } else { "photo_camera" });
    if let Some(i) = ctx.icon(name, 32.0, &ctx.role("onSurfaceVariant")) {
        ph.children.push(i);
    }
    if !it.label.trim().is_empty() {
        ph.children.push(
            Node::text("label", it.label.trim())
                .type_style(14.0, 400.0, &ctx.role("onSurfaceVariant"))
                .hug_text(),
        );
    }
    node.children.push(ph);
}

fn draw_carousel(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let count = it.count.unwrap_or(4.0).clamp(2.0, 8.0) as usize;
    let layout = it.layout.as_deref().unwrap_or("multiBrowse");
    let large = (pl.w * 0.56).round();
    let small = (pl.w * 0.14).max(24.0).round();
    let widths: Vec<f64> = match layout {
        "fullScreen" => vec![pl.w; count],
        "uncontained" => vec![((pl.w - 16.0) / 2.2).round(); count],
        _ => {
            let mut v = vec![large];
            v.extend(std::iter::repeat_n(small, count.saturating_sub(1)));
            v
        }
    };
    let mut x = if layout == "fullScreen" { 0.0 } else { 16.0 };
    for (i, w) in widths.iter().enumerate() {
        let card = it.tabs().get(i);
        let mut c = Node::frame(&format!("card {i}"))
            .at(x, 0.0)
            .size(*w, pl.h)
            .radius1(ctx.corner(16.0))
            .fill(&ctx.role("surfaceContainerHigh"));
        let media_h = (pl.h * 0.66).round();
        let mut pic = Node::frame("picture").at(0.0, 0.0).size(*w, media_h);
        pic.set("fills", json!([ctx.role("surfaceContainerHighest")]));
        if let Some(src) = card.and_then(|t| t.src.as_deref()).filter(|s| !s.trim().is_empty()) {
            if ctx.images {
                pic.picture = Some((String::from(src), *w, media_h));
            }
        } else {
            pic.set("layout", json!("horizontal"));
            pic.set("mainAlign", json!("center"));
            pic.set("crossAlign", json!("center"));
            if let Some(icon) = ctx.icon("image", 24.0, &ctx.role("onSurfaceVariant")) {
                pic.children.push(icon);
            }
        }
        c.children.push(pic);
        if let Some(tab) = card {
            if !tab.label.trim().is_empty() {
                c.children.push(
                    Node::text("label", tab.label.trim())
                        .at(12.0, media_h + 10.0)
                        .width((w - 24.0).max(20.0))
                        .type_style(14.0, 500.0, &ctx.role("onSurface"))
                        .wrap_text(),
                );
            }
        }
        node.children.push(c);
        x += w + metrics::CARD_GAP;
    }
}

fn draw_divider(ctx: &Ctx, pl: &Placed, node: &mut Node) {
    node.children.push(
        Node::rect("line")
            .at(0.0, pl.h / 2.0 - 0.5)
            .size(pl.w, 1.0)
            .fill(&ctx.role("outlineVariant")),
    );
}

// ---------------------------------------------------------------- progress

fn draw_loading(ctx: &Ctx, pl: &Placed, node: &mut Node) {
    let d = pl.w.min(pl.h);
    let weight = (d * 0.11).clamp(2.0, 10.0);
    let mut arc = Node::vector("arc", "M12 3a9 9 0 11-6.36 2.64").size(d, d).at(0.0, 0.0);
    arc.set("stroke", json!(ctx.role("primary")));
    arc.set("strokeWeight", json!(weight));
    arc.set("strokeCap", json!("round"));
    node.children.push(arc);
}

fn draw_linear_progress(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let thickness = it
        .track_thickness
        .unwrap_or(metrics::TRACK_DEFAULT)
        .clamp(metrics::TRACK_MIN, metrics::TRACK_MAX);
    let y = (pl.h - thickness) / 2.0;
    node.children.push(
        Node::rect("track")
            .at(0.0, y)
            .size(pl.w, thickness)
            .radius1(thickness / 2.0)
            .fill(&ctx.role("secondaryContainer")),
    );
    let value = it.value.unwrap_or(metrics::PROGRESS_DEFAULT_VALUE).clamp(0.0, 100.0) / 100.0;
    node.children.push(
        Node::rect("active")
            .at(0.0, y)
            .size((pl.w * value).max(thickness), thickness)
            .radius1(thickness / 2.0)
            .fill(&ctx.role("primary")),
    );
}

fn draw_circular_progress(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    let d = pl.w.min(pl.h);
    let thickness = it
        .track_thickness
        .unwrap_or(metrics::TRACK_DEFAULT)
        .clamp(metrics::TRACK_MIN, metrics::TRACK_MAX)
        .min(d / 6.0);
    let mut track = Node::vector("track", "M12 3a9 9 0 100 18 9 9 0 100-18")
        .size(d, d)
        .at(0.0, 0.0);
    track.set("stroke", json!(ctx.role("secondaryContainer")));
    track.set("strokeWeight", json!(thickness));
    node.children.push(track);
    let value = it.value.unwrap_or(metrics::PROGRESS_DEFAULT_VALUE).clamp(0.0, 100.0);
    let mut active = Node::vector("active", &arc_path(360.0 * value / 100.0))
        .size(d, d)
        .at(0.0, 0.0);
    active.set("stroke", json!(ctx.role("primary")));
    active.set("strokeWeight", json!(thickness));
    active.set("strokeCap", json!("round"));
    node.children.push(active);
}

/// A 24-unit arc of `sweep` degrees from the top of the circle, as SVG path data.
pub fn arc_path(sweep: f64) -> String {
    let r = 9.0;
    let sweep = sweep.clamp(0.5, 359.5);
    let end = (sweep - 90.0_f64).to_radians();
    let ex = 12.0 + r * end.cos();
    let ey = 12.0 + r * end.sin();
    let large = if sweep > 180.0 { 1 } else { 0 };
    format!("M12 3A{r} {r} 0 {large} 1 {ex:.2} {ey:.2}")
}

fn draw_unknown(ctx: &Ctx, it: &Item, pl: &Placed, node: &mut Node) {
    node.set("fills", json!([ctx.role("surfaceContainerHigh")]));
    if !it.label.trim().is_empty() {
        node.children.push(
            Node::text("label", it.label.trim())
                .at(16.0, 16.0)
                .width((pl.w - 32.0).max(20.0))
                .type_style(14.0, 400.0, &ctx.role("onSurfaceVariant"))
                .wrap_text(),
        );
    }
}

// ------------------------------------------------------------------ screen

/// A screen's own background: the frame's `bg` token, else the surface.
pub fn screen_fill(ctx: &Ctx, bg: Option<&str>) -> String {
    bg.map(|t| ctx.role(t)).unwrap_or_else(|| ctx.role("surface"))
}

/// Where a run's parts sit in page space.
pub fn placements(g: &Group, widths: &std::collections::HashMap<String, f64>) -> Vec<Placed> {
    layout_of(g, widths)
}

/// A part's drawn size.
pub fn part_size(it: &Item, widths: &std::collections::HashMap<String, f64>) -> (f64, f64) {
    size_of(it, widths)
}

/// A tab's label, trimmed.
pub fn tab_label(tab: &NavTab) -> &str {
    tab.label.trim()
}

/// The content box of a screen: what M3's 16dp margin leaves.
pub fn content_width_of(width: f64) -> f64 {
    if width > CONTENT_W + 32.0 {
        CONTENT_W
    } else {
        width
    }
}

/// The gap the canvas leaves between two parts of a run.
pub fn run_gap() -> f64 {
    GAP
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx<'a>(pal: &'a Palette, theme: &'a Theme) -> Ctx<'a> {
        Ctx::new(pal, theme, true, true)
    }

    fn item(kind: &str) -> Item {
        Item {
            id: String::from("i1"),
            kind: String::from(kind),
            label: String::from("Hello"),
            icon: Some(String::from("add")),
            variant: String::from("filled"),
            ..Default::default()
        }
    }

    fn group_with(items: Vec<Item>) -> Group {
        Group {
            id: String::from("g"),
            x: 16.0,
            y: 100.0,
            axis: String::from("x"),
            items,
            ..Default::default()
        }
    }

    #[test]
    fn a_button_carries_its_icon_and_label() {
        let pal = crate::palette::palette_of("purple", None, None);
        let theme = Theme::default();
        let c = ctx(&pal, &theme);
        let it = item("button");
        let g = group_with(vec![it.clone()]);
        let widths = crate::metrics::estimated_widths(std::slice::from_ref(&g), false);
        let (w, h) = size_of(&it, &widths);
        let pl = Placed {
            index: 0,
            x: 16.0,
            y: 100.0,
            w,
            h,
        };
        let params = part(&c, &it, &g, 0, &pl).into_params();
        assert_eq!(params["type"], "frame");
        let children = params["children"].as_array().expect("a button holds layers");
        assert_eq!(children.len(), 2, "an icon and a label");
        assert_eq!(children[0]["type"], "frame");
        assert_eq!(children[1]["type"], "text");
        assert_eq!(children[1]["characters"], "Hello");
    }

    #[test]
    fn a_run_rounds_its_ends_only() {
        let pal = crate::palette::palette_of("purple", None, None);
        let theme = Theme::default();
        let c = ctx(&pal, &theme);
        let g = group_with(vec![item("button"), item("button")]);
        let first = radii_of(&g.items[0], &g, 0, c.shape());
        let last = radii_of(&g.items[1], &g, 1, c.shape());
        assert!(first.tl > first.tr, "the first part is round on its left");
        assert!(last.tr > last.tl, "and the last on its right");
    }

    #[test]
    fn an_arc_covers_its_share_of_the_circle() {
        assert!(arc_path(180.0).starts_with("M12 3A9 9 0 0 1"));
        assert!(arc_path(270.0).contains(" 1 1 "));
    }

    #[test]
    fn a_card_with_a_picture_keeps_the_data_url_for_the_importer() {
        let pal = crate::palette::palette_of("purple", None, None);
        let theme = Theme::default();
        let c = ctx(&pal, &theme);
        let mut it = item("card");
        it.src = Some(String::from("data:image/png;base64,AAA"));
        let g = group_with(vec![it.clone()]);
        let widths = crate::metrics::estimated_widths(std::slice::from_ref(&g), false);
        let (w, h) = size_of(&it, &widths);
        let pl = Placed {
            index: 0,
            x: 0.0,
            y: 0.0,
            w,
            h,
        };
        let node = part(&c, &it, &g, 0, &pl);
        assert!(
            node.child_nodes().iter().any(|n| n.picture.is_some()),
            "the card's picture should wait for the importer"
        );
    }
}
