//! Part geometry, ported from `m3e-canvas-main/lib/tokens.ts` and `lib/widths.ts`.
//!
//! The canvas lays a sketch out without a DOM: a part's size comes from its kind's spec and the
//! author's measures, and a part that is as wide as its own text is estimated from a table of glyph
//! advances. A run of parts (a `Group`) lays them out along its axis one `GAP` apart. The importer
//! needs the same numbers to put layers where the canvas showed them.

use std::collections::HashMap;

use crate::model::{Frame, Group, Item, Radii};

// ------------------------------------------------------------------- tokens

pub const H: f64 = 56.0;
pub const GAP: f64 = 3.0;
pub const R_FULL: f64 = 28.0;
pub const R_INNER: f64 = 8.0;
pub const PHONE_W: f64 = 412.0;
pub const PHONE_H: f64 = 892.0;
pub const PHONE_R: f64 = 40.0;
pub const DESKTOP_W: f64 = 1280.0;
pub const DESKTOP_H: f64 = 800.0;
pub const DESKTOP_R: f64 = 28.0;
pub const PHONE_MARGIN: f64 = 16.0;
pub const STATUS_BAR_H: f64 = 24.0;
pub const NAV_BAR_H: f64 = 24.0;
pub const RAIL_W: f64 = 80.0;
pub const RAIL_TOP: f64 = 44.0;
pub const RAIL_ITEM_H: f64 = 52.0;
pub const RAIL_GAP: f64 = 12.0;
pub const RAIL_COLLAPSED_W: f64 = 96.0;
pub const RAIL_EXPANDED_W: f64 = 220.0;
pub const FAB_MENU_ITEM_H: f64 = 56.0;
pub const FAB_MENU_GAP: f64 = 8.0;
pub const SPLIT_GAP: f64 = 2.0;
pub const SPLIT_MENU_ITEM_H: f64 = 48.0;
pub const SPLIT_MENU_PAD: f64 = 8.0;
pub const SPLIT_MENU_SHEET_GAP: f64 = 4.0;
pub const CARD_PADDING: f64 = 20.0;
pub const CARD_TEXT_GAP: f64 = 4.0;
pub const CARD_MEDIA_GAP: f64 = 12.0;
pub const CARD_SIDE_IMAGE_W: f64 = 80.0;
pub const SCROLL_TAB_W: f64 = 96.0;
pub const FIXED_TABS_MAX: usize = 5;
pub const TIME_INLINE_MIN: f64 = 264.0;
pub const TIME_HORIZONTAL_W: f64 = 572.0;
pub const BUTTON_H_MIN: f64 = 32.0;
pub const BUTTON_H_MAX: f64 = 136.0;
pub const CHIP_H_MIN: f64 = 32.0;
pub const CHIP_H_MAX: f64 = 56.0;
pub const FAB_H_MIN: f64 = 40.0;
pub const FAB_H_MAX: f64 = 96.0;
pub const TRACK_DEFAULT: f64 = 4.0;
pub const TRACK_MIN: f64 = 2.0;
pub const TRACK_MAX: f64 = 16.0;
pub const SLIDER_DEFAULT_VALUE: f64 = 40.0;
pub const PROGRESS_DEFAULT_VALUE: f64 = 60.0;
pub const CARD_GAP: f64 = 8.0;

/// The width of a part that spans the screen with a margin on either side.
pub const CONTENT_W: f64 = PHONE_W - PHONE_MARGIN * 2.0;
/// One of two parts sharing a row, with a margin-sized gutter between them.
pub const HALF_W: f64 = (CONTENT_W - PHONE_MARGIN) / 2.0;

pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn content_width(width: f64) -> f64 {
    width - PHONE_MARGIN * 2.0
}

pub fn half_width(width: f64) -> f64 {
    (content_width(width) - PHONE_MARGIN) / 2.0
}

/// A default corner radius under the document's shape scale.
pub fn scale_r(r: f64, shape: &str) -> f64 {
    match shape {
        "square" => (r * 0.35).round(),
        "full" => (r * 1.6).round(),
        _ => r,
    }
}

// -------------------------------------------------------------- button scale

/// The five button sizes M3 Expressive names: height, side padding, icon–label gap, icon, label.
const BUTTON_SIZES: [(f64, f64, f64, f64, f64); 5] = [
    (32.0, 12.0, 8.0, 20.0, 14.0),
    (40.0, 16.0, 8.0, 20.0, 14.0),
    (56.0, 24.0, 8.0, 24.0, 16.0),
    (96.0, 48.0, 12.0, 32.0, 24.0),
    (136.0, 64.0, 16.0, 40.0, 32.0),
];

/// What a button of this height is made of; between two named sizes the parts are mixed in
/// proportion, so a scale stays M3-shaped the whole way.
#[derive(Clone, Copy, Debug)]
pub struct ButtonMetrics {
    pub h: f64,
    pub pad_x: f64,
    pub gap: f64,
    pub icon: f64,
    pub font: f64,
}

pub fn button_metrics(height: f64) -> ButtonMetrics {
    let h = clamp(height.round(), BUTTON_SIZES[0].0, BUTTON_SIZES[4].0);
    let mut lo = BUTTON_SIZES[0];
    let mut hi = BUTTON_SIZES[4];
    for i in 0..4 {
        if h >= BUTTON_SIZES[i].0 && h <= BUTTON_SIZES[i + 1].0 {
            lo = BUTTON_SIZES[i];
            hi = BUTTON_SIZES[i + 1];
            break;
        }
    }
    let f = if (hi.0 - lo.0).abs() < f64::EPSILON {
        0.0
    } else {
        (h - lo.0) / (hi.0 - lo.0)
    };
    let mix = |a: f64, b: f64| lerp(a, b, f).round();
    ButtonMetrics {
        h,
        pad_x: mix(lo.1, hi.1),
        gap: mix(lo.2, hi.2),
        icon: mix(lo.3, hi.3),
        font: mix(lo.4, hi.4),
    }
}

/// M3's chip sizes: 32, 40 and 56; `lead` is the tighter padding on the side an icon sits on.
#[derive(Clone, Copy, Debug)]
pub struct ChipMetrics {
    pub h: f64,
    pub pad_x: f64,
    pub lead: f64,
    pub gap: f64,
    pub icon: f64,
    pub font: f64,
}

pub fn chip_metrics(height: f64) -> ChipMetrics {
    const CHIPS: [(f64, f64, f64, f64, f64, f64); 3] = [
        (32.0, 16.0, 8.0, 8.0, 18.0, 14.0),
        (40.0, 20.0, 12.0, 8.0, 20.0, 14.0),
        (56.0, 24.0, 16.0, 8.0, 24.0, 16.0),
    ];
    let h = clamp(height.round(), CHIPS[0].0, CHIPS[2].0);
    let mut lo = CHIPS[0];
    let mut hi = CHIPS[2];
    for i in 0..2 {
        if h >= CHIPS[i].0 && h <= CHIPS[i + 1].0 {
            lo = CHIPS[i];
            hi = CHIPS[i + 1];
            break;
        }
    }
    let f = if (hi.0 - lo.0).abs() < f64::EPSILON {
        0.0
    } else {
        (h - lo.0) / (hi.0 - lo.0)
    };
    let mix = |a: f64, b: f64| lerp(a, b, f).round();
    ChipMetrics {
        h,
        pad_x: mix(lo.1, hi.1),
        lead: mix(lo.2, hi.2),
        gap: mix(lo.3, hi.3),
        icon: mix(lo.4, hi.4),
        font: mix(lo.5, hi.5),
    }
}

/// A split button is a button cut in two: the action, and the arrow that opens its menu.
#[derive(Clone, Copy, Debug)]
pub struct SplitMetrics {
    pub button: ButtonMetrics,
    pub trail_pad_x: f64,
    pub trail_w: f64,
}

pub fn split_metrics(height: f64) -> SplitMetrics {
    let button = button_metrics(height);
    let trail_pad_x = (button.pad_x * 0.6).round();
    SplitMetrics {
        button,
        trail_pad_x,
        trail_w: button.icon + trail_pad_x * 2.0,
    }
}

pub fn button_height_of(it: &Item) -> f64 {
    let raw = if it.kind() == "iconButton" {
        it.size.unwrap_or(H)
    } else {
        it.size2.unwrap_or(H)
    };
    clamp(raw.round(), BUTTON_H_MIN, BUTTON_H_MAX)
}

pub fn chip_height_of(it: &Item) -> f64 {
    clamp(it.size2.unwrap_or(CHIP_H_MIN).round(), CHIP_H_MIN, CHIP_H_MAX)
}

/// The FAB shape tokens by container size: 40dp is 12, 56dp is 16, 80dp is 20, 96dp is 28.
pub fn fab_corner_radius(size: f64) -> f64 {
    const CORNERS: [(f64, f64); 4] = [(40.0, 12.0), (56.0, 16.0), (80.0, 20.0), (96.0, 28.0)];
    if size <= CORNERS[0].0 {
        return CORNERS[0].1;
    }
    let mut prev = CORNERS[0];
    for c in CORNERS {
        if size <= c.0 {
            return lerp(prev.1, c.1, (size - prev.0) / (c.0 - prev.0)).round();
        }
        prev = c;
    }
    prev.1
}

#[derive(Clone, Copy, Debug)]
pub struct ExtendedFabMetrics {
    pub h: f64,
    pub pad_x: f64,
    pub gap: f64,
    pub icon: f64,
    pub font: f64,
    pub radius: f64,
}

pub fn extended_fab_height(it: &Item) -> f64 {
    clamp(it.size2.unwrap_or(56.0).round(), 56.0, FAB_H_MAX)
}

pub fn extended_fab_metrics(h: f64) -> ExtendedFabMetrics {
    let k = (h - 56.0) / (FAB_H_MAX - 56.0);
    ExtendedFabMetrics {
        h,
        pad_x: lerp(20.0, 28.0, k).round(),
        gap: lerp(12.0, 16.0, k).round(),
        icon: lerp(24.0, 32.0, k).round(),
        font: lerp(14.0, 20.0, k).round(),
        radius: fab_corner_radius(h),
    }
}

// ------------------------------------------------------------------ the bars

/// M3's three top app bars: small, medium and large, by the height under the status bar.
pub fn top_bar_height_of(it: &Item) -> f64 {
    clamp(it.size2.unwrap_or(64.0).round(), 64.0, 152.0)
}

pub fn top_bar_font_of(it: &Item) -> f64 {
    let h = top_bar_height_of(it);
    let mut font = 22.0;
    for (bar, size) in [(64.0, 22.0), (112.0, 24.0), (152.0, 28.0)] {
        if h >= bar {
            font = size;
        }
    }
    font
}

pub fn rail_width(it: &Item) -> f64 {
    if it.rail_expanded == Some(true) {
        RAIL_EXPANDED_W
    } else if it.rail_expanded.is_some() || it.rail_modal == Some(true) {
        RAIL_COLLAPSED_W
    } else {
        RAIL_W
    }
}

pub fn rail_layout_width(it: &Item) -> f64 {
    if it.rail_modal == Some(true) {
        RAIL_COLLAPSED_W
    } else {
        rail_width(it)
    }
}

pub fn toolbar_width(it: &Item) -> f64 {
    let n = it.tabs().len().max(1) as f64;
    16.0 + n * 48.0 + (n - 1.0) * 4.0
}

pub fn split_menu_height(it: &Item) -> f64 {
    it.tabs().len() as f64 * SPLIT_MENU_ITEM_H + SPLIT_MENU_PAD * 2.0
}

pub fn menu_height(it: &Item, fab_h: f64) -> f64 {
    fab_h + it.tabs().len() as f64 * (FAB_MENU_ITEM_H + FAB_MENU_GAP)
}

// --------------------------------------------------------------------- text

/// A glyph's advance as a share of the font size, by the class it falls in.
fn advance(ch: char) -> f64 {
    let code = ch as u32;
    if code >= 0x1100
        && (code <= 0x11ff
            || (0x2e80..=0xa4cf).contains(&code)
            || (0xac00..=0xd7af).contains(&code)
            || (0xf900..=0xfaff).contains(&code)
            || (0xfe30..=0xfe4f).contains(&code)
            || (0xff00..=0xff60).contains(&code)
            || (0xffe0..=0xffe6).contains(&code)
            || code >= 0x1f000)
    {
        return 1.0;
    }
    match ch {
        ' ' => 0.25,
        'i' | 'j' | 'l' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' => 0.25,
        'f' | 't' | 'r' | 'I' | '(' | ')' | '[' | ']' | '-' | '"' | '/' | '\\' => 0.34,
        'm' | 'M' | 'W' | '@' => 0.88,
        'w' => 0.76,
        '0'..='9' => 0.55,
        'A'..='Z' => 0.62,
        'a'..='z' => 0.52,
        _ => 0.55,
    }
}

/// How wide a line of text comes out, in the units the font size is given in.
pub fn text_width(text: &str, font_size: f64, weight: f64, letter_spacing: f64) -> f64 {
    let mut ems = 0.0;
    let mut glyphs = 0.0;
    for ch in text.chars() {
        ems += advance(ch);
        glyphs += 1.0;
    }
    let heavier = if weight >= 800.0 {
        1.07
    } else if weight >= 700.0 {
        1.05
    } else if weight >= 600.0 {
        1.035
    } else if weight >= 500.0 {
        1.02
    } else {
        1.0
    };
    ems * font_size * heavier + glyphs * letter_spacing
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a part is as wide as its own content.
fn is_measured(it: &Item) -> bool {
    matches!(
        it.kind(),
        "button" | "extendedFab" | "chip" | "switch" | "checkbox" | "text" | "splitButton" | "radio" | "fabMenu"
    ) && !((it.kind() == "switch" || it.kind() == "button") && it.size.is_some())
}

/// How wide a measured part comes out, or `None` when its width is not a matter of its text.
pub fn estimated_width(it: &Item, emphasized: bool) -> Option<f64> {
    if !is_measured(it) {
        return None;
    }
    let label = one_line(&it.label);
    let has_label = !label.is_empty();
    let border = if it.variant() == "outlined" && matches!(it.kind(), "button" | "chip" | "extendedFab") {
        2.0
    } else {
        0.0
    };
    let w = |normal: f64, strong: f64| if emphasized { strong } else { normal };
    match it.kind() {
        "button" => {
            let m = button_metrics(button_height_of(it));
            let pad_x = if has_label {
                m.pad_x
            } else {
                ((m.h - m.icon) / 2.0).round()
            };
            let icon = if it.icon.is_some() { m.icon } else { 0.0 };
            let gap = if it.icon.is_some() && has_label { m.gap } else { 0.0 };
            let text = if has_label {
                text_width(&label, m.font, w(500.0, 700.0), 0.1)
            } else {
                0.0
            };
            Some((pad_x * 2.0 + icon + gap + text + border).ceil())
        }
        "extendedFab" => {
            let m = extended_fab_metrics(extended_fab_height(it));
            let icon = if it.icon.is_some() { m.icon } else { 0.0 };
            let gap = if it.icon.is_some() && has_label { m.gap } else { 0.0 };
            let text = if has_label {
                text_width(&label, m.font, w(500.0, 700.0), 0.0)
            } else {
                0.0
            };
            Some((m.pad_x * 2.0 + icon + gap + text + border).ceil())
        }
        "chip" => {
            let m = chip_metrics(chip_height_of(it));
            let lead = it.checked() || it.icon.is_some();
            let start = if lead { m.lead + m.icon + m.gap } else { m.pad_x };
            Some((start + text_width(&label, m.font, 500.0, 0.0) + m.pad_x + border).ceil())
        }
        "switch" => Some(
            (if has_label {
                text_width(&label, 16.0, 400.0, 0.0) + 14.0
            } else {
                0.0
            } + 52.0)
                .ceil(),
        ),
        "checkbox" | "radio" => Some(
            (40.0
                + if has_label {
                    4.0 + text_width(&label, 16.0, 400.0, 0.0) + 8.0
                } else {
                    0.0
                })
            .ceil(),
        ),
        "text" => {
            let size = it.size.unwrap_or(28.0);
            let weight = if it.bold.unwrap_or(false) {
                w(700.0, 800.0)
            } else {
                w(400.0, if size >= 22.0 { 600.0 } else { 500.0 })
            };
            let spacing = if size >= 28.0 { -0.25 } else { 0.0 };
            let body = if label.is_empty() { " " } else { label.as_str() };
            Some((text_width(body, size, weight, spacing) + 4.0).ceil())
        }
        "splitButton" => {
            let m = split_metrics(button_height_of(it));
            let b = m.button;
            let pad_x = if has_label {
                b.pad_x
            } else {
                ((b.h - b.icon) / 2.0).round()
            };
            let icon = if it.icon.is_some() { b.icon } else { 0.0 };
            let gap = if it.icon.is_some() && has_label { b.gap } else { 0.0 };
            let text = if has_label {
                text_width(&label, b.font, w(500.0, 700.0), 0.0)
            } else {
                0.0
            };
            let main = pad_x * 2.0 + icon + gap + text;
            let edge = if it.variant() == "outlined" { 4.0 } else { 0.0 };
            Some((main + SPLIT_GAP + m.trail_w + edge).ceil())
        }
        "fabMenu" => Some(220.0),
        _ => None,
    }
}

/// The widths of every measured part, keyed by id (`estimatedWidths`).
pub fn estimated_widths(groups: &[Group], emphasized: bool) -> HashMap<String, f64> {
    let mut out = HashMap::new();
    for g in groups {
        for it in &g.items {
            if let Some(w) = estimated_width(it, emphasized) {
                out.insert(it.id.clone(), w);
            }
        }
    }
    out
}

// ---------------------------------------------------------------- part sizes

fn spec_w(kind: &str) -> f64 {
    match kind {
        "box" | "bottomSheet" | "card" | "carousel" | "listItem" | "searchBar" | "slider" | "textField"
        | "select" | "linearProgress" | "divider" | "bottomNav" | "topAppBar" | "tabs" | "camera" | "map" => CONTENT_W,
        "image" => 200.0,
        "iconButton" | "circularProgress" | "loadingIndicator" | "fab" => 48.0,
        "navRail" => RAIL_W,
        "dialog" => 312.0,
        "snackbar" => 344.0,
        "datePicker" => 328.0,
        "timePicker" => 304.0,
        "button" | "splitButton" | "chip" | "extendedFab" | "switch" | "checkbox" | "radio" | "text" => 128.0,
        "fabMenu" => 220.0,
        _ => 120.0,
    }
}

fn spec_h(kind: &str) -> f64 {
    match kind {
        "box" => 220.0,
        "bottomSheet" => 320.0,
        "card" => 223.0,
        "carousel" => 180.0,
        "listItem" => 72.0,
        "searchBar" | "textField" | "select" => 56.0,
        "slider" => 44.0,
        "linearProgress" => 24.0,
        "divider" => 16.0,
        "bottomNav" => 80.0 + NAV_BAR_H,
        "topAppBar" => 64.0 + STATUS_BAR_H,
        "tabs" => 48.0,
        "navRail" => PHONE_H,
        "dialog" => 220.0,
        "snackbar" => 48.0,
        "switch" => 48.0,
        "checkbox" | "radio" => 40.0,
        "iconButton" => 48.0,
        "loadingIndicator" | "circularProgress" => 48.0,
        "fab" => 56.0,
        "chip" => 32.0,
        "button" | "splitButton" | "extendedFab" => H,
        "text" => 40.0,
        _ => 48.0,
    }
}

/// A part's drawn size, `sizeOf` in `tokens.ts`.
pub fn size_of(it: &Item, widths: &HashMap<String, f64>) -> (f64, f64) {
    let kind = it.kind();
    let measured_w = || widths.get(&it.id).copied();
    let n = it.size.unwrap_or_else(|| measured_w().unwrap_or_else(|| spec_w(kind)));
    match kind {
        "switch" => (n, 48.0),
        "button" => (n, button_height_of(it)),
        "extendedFab" => (n, extended_fab_height(it)),
        "chip" => (n, chip_height_of(it)),
        "splitButton" => (n, button_height_of(it)),
        "checkbox" | "radio" => (n, 40.0),
        "fabMenu" => (n, 56.0 + it.tabs().len() as f64 * (FAB_MENU_ITEM_H + FAB_MENU_GAP)),
        "toolbar" => (toolbar_width(it), 64.0),
        "tabs" => (n, 48.0),
        "text" => {
            // a text part`s `size` is its font size, not its width: its width is what its own
            // words come to, and 120dp when nothing measured it
            let size = it.size.unwrap_or(28.0);
            (measured_w().unwrap_or(120.0), (size * 1.3).round())
        }
        "fab" => (n, n),
        "iconButton" | "circularProgress" | "loadingIndicator" => (n, n),
        "image" => (n, it.size2.unwrap_or(n)),
        "camera" => (n, it.size2.unwrap_or((n * 4.0 / 3.0).round())),
        "map" => (n, it.size2.unwrap_or((n * 3.0 / 4.0).round())),
        "topAppBar" => {
            let w = n;
            (w, top_bar_height_of(it) + if w > PHONE_W { 0.0 } else { STATUS_BAR_H })
        }
        "carousel" => (n, it.size2.unwrap_or(spec_h(kind))),
        "datePicker" => {
            let cell = ((n - 24.0 * 2.0) / 7.0).round();
            let h = match it.layout.as_deref() {
                Some("input") => 96.0,
                Some("docked") => 120.0 + cell * 7.0,
                _ => 164.0 + cell * 7.0,
            };
            (n, h)
        }
        "timePicker" => {
            let dial = !matches!(it.layout.as_deref(), Some("input") | Some("scroll"));
            if dial {
                if it.horizontal == Some(true) {
                    (TIME_HORIZONTAL_W, 376.0)
                } else {
                    (304.0, 472.0)
                }
            } else if it.inline == Some(true) {
                (n.max(TIME_INLINE_MIN), 140.0)
            } else {
                (if it.clock24 == Some(true) { 240.0 } else { 304.0 }, 200.0)
            }
        }
        "card" => (n, it.size2.unwrap_or((n * 0.5875).round())),
        "box" | "bottomSheet" => (n, it.size2.unwrap_or(spec_h(kind))),
        "navRail" => (rail_width(it), it.size2.unwrap_or(PHONE_H)),
        "dialog" => (n, it.size2.unwrap_or(220.0)),
        _ => (n, spec_h(kind)),
    }
}

// ---------------------------------------------------------------- placement

/// Where one part of a run sits, in page space.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub index: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `layoutOf`: a connected run lays its parts out along its axis, a free group keeps the offsets it
/// was grouped with.
pub fn layout_of(g: &Group, widths: &HashMap<String, f64>) -> Vec<Placed> {
    let mut out = Vec::with_capacity(g.items.len());
    let mut off = 0.0;
    let free = g.free.unwrap_or(false);
    let along_x = g.axis != "y";
    for (index, it) in g.items.iter().enumerate() {
        let (w, h) = size_of(it, widths);
        if free {
            let (dx, dy) = g
                .pos
                .as_ref()
                .and_then(|p| p.get(&it.id))
                .map(|p| {
                    (
                        p.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0),
                        p.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0),
                    )
                })
                .unwrap_or((0.0, 0.0));
            out.push(Placed {
                index,
                x: g.x + dx,
                y: g.y + dy,
                w,
                h,
            });
            continue;
        }
        out.push(Placed {
            index,
            x: if along_x { g.x + off } else { g.x },
            y: if along_x { g.y } else { g.y + off },
            w,
            h,
        });
        off += (if along_x { w } else { h }) + GAP;
    }
    out
}

/// World-space bounds of a whole run.
pub fn group_bounds(g: &Group, widths: &HashMap<String, f64>) -> (f64, f64, f64, f64) {
    let mut l = g.x;
    let mut t = g.y;
    let mut r = g.x;
    let mut b = g.y;
    for p in layout_of(g, widths) {
        l = l.min(p.x);
        t = t.min(p.y);
        r = r.max(p.x + p.w);
        b = b.max(p.y + p.h);
    }
    (l, t, r, b)
}

/// The screen a run belongs to: the one containing the run's centre.
pub fn frame_of_group(g: &Group, frames: &[Frame], widths: &HashMap<String, f64>) -> Option<usize> {
    let (l, t, r, b) = group_bounds(g, widths);
    let cx = (l + r) / 2.0;
    let cy = (t + b) / 2.0;
    frames.iter().position(|f| {
        let (w, length) = (frame_w(f), frame_length(f));
        cx >= f.x && cx <= f.x + w && cy >= f.y && cy <= f.y + length
    })
}

pub fn frame_w(f: &Frame) -> f64 {
    f.w.unwrap_or(PHONE_W)
}

pub fn frame_h(f: &Frame) -> f64 {
    f.h.unwrap_or(PHONE_H)
}

pub fn frame_length(f: &Frame) -> f64 {
    f.length.unwrap_or(0.0).max(frame_h(f))
}

pub fn frame_is_phone(f: &Frame) -> bool {
    frame_w(f) == PHONE_W && frame_h(f) == PHONE_H
}

pub fn frame_radius(f: &Frame) -> f64 {
    if frame_is_phone(f) {
        PHONE_R
    } else {
        DESKTOP_R
    }
}

// ------------------------------------------------------------------- corners

pub fn uniform(r: f64) -> Radii {
    Radii {
        tl: r,
        tr: r,
        bl: r,
        br: r,
    }
}

/// A part's own corners, away from a run (`baseRadii` in `tokens.ts`).
pub fn base_radii(it: &Item, shape: &str) -> Radii {
    match it.kind() {
        "button" => uniform(scale_r(button_height_of(it) / 2.0, shape)),
        "timePicker" => uniform(if it.inline == Some(true) { 0.0 } else { scale_r(28.0, shape) }),
        "bottomSheet" => {
            let t = it.radius_top.unwrap_or(28.0);
            Radii {
                tl: t,
                tr: t,
                bl: 0.0,
                br: 0.0,
            }
        }
        "box" if it.corners.is_some() => it.corners.clone().unwrap_or_else(|| uniform(0.0)),
        "box" | "bottomNav" | "topAppBar" | "tabs" => {
            let t = it.radius_top.unwrap_or(0.0);
            let b = it.radius_bottom.unwrap_or(0.0);
            Radii {
                tl: t,
                tr: t,
                bl: b,
                br: b,
            }
        }
        "navRail" => {
            let modal = if it.rail_expanded == Some(true) && it.rail_modal == Some(true) {
                16.0
            } else {
                0.0
            };
            let l = it.radius_top.unwrap_or(modal);
            let r = it.radius_bottom.unwrap_or(modal);
            Radii {
                tl: l,
                tr: r,
                bl: l,
                br: r,
            }
        }
        "fab" => uniform(scale_r(fab_corner_radius(it.size.unwrap_or(56.0)), shape)),
        "extendedFab" => uniform(scale_r(extended_fab_metrics(extended_fab_height(it)).radius, shape)),
        "fabMenu" => uniform(0.0),
        "iconButton" => uniform(scale_r(it.size.unwrap_or(48.0) / 2.0, shape)),
        "circularProgress" | "loadingIndicator" => uniform(it.size.unwrap_or(48.0) / 2.0),
        "card" | "image" if it.corners.is_some() => it.corners.clone().unwrap_or_else(|| uniform(0.0)),
        "card" => uniform(it.radius_top.unwrap_or(scale_r(20.0, shape))),
        "image" | "camera" | "map" => uniform(it.radius_top.unwrap_or(scale_r(20.0, shape))),
        "carousel" => uniform(it.radius_top.unwrap_or(0.0)),
        "splitButton" => uniform(scale_r(button_height_of(it) / 2.0, shape)),
        "radio" => uniform(20.0),
        "checkbox" => uniform(scale_r(2.0, shape)),
        "chip" => uniform(scale_r(chip_height_of(it) / 2.0, shape)),
        "switch" => uniform(16.0),
        "snackbar" => uniform(scale_r(8.0, shape)),
        "dialog" | "datePicker" => uniform(scale_r(28.0, shape)),
        "listItem" => uniform(scale_r(R_FULL, shape)),
        "searchBar" => uniform(scale_r(28.0, shape)),
        "textField" | "select" => uniform(scale_r(16.0, shape)),
        "slider" => uniform(22.0),
        "divider" => uniform(0.0),
        "toolbar" => uniform(scale_r(32.0, shape)),
        "iconButtonBox" => uniform(scale_r(24.0, shape)),
        _ => uniform(scale_r(28.0, shape)),
    }
}

/// The corners of a part inside its run: round outside, small where it meets a neighbour.
pub fn run_corners(axis: &str, first: bool, last: bool, outer: f64, inner: f64) -> Radii {
    let a = if first { outer } else { inner };
    let b = if last { outer } else { inner };
    if axis == "y" {
        Radii {
            tl: a,
            tr: a,
            bl: b,
            br: b,
        }
    } else {
        Radii {
            tl: a,
            tr: b,
            bl: a,
            br: b,
        }
    }
}

/// Whether a part fuses with its neighbours into one run.
pub fn connect_spec(it: &Item) -> Option<(&'static str, f64, f64)> {
    match it.kind() {
        "button" | "iconButton" => Some(("x", button_height_of(it) / 2.0, R_INNER)),
        "chip" => Some(("x", chip_height_of(it) / 2.0, R_INNER)),
        "listItem" => Some(("y", R_FULL, R_INNER)),
        _ => None,
    }
}

/// The corners a part takes in its run, or its own when it isn't part of one.
pub fn radii_of(it: &Item, g: &Group, index: usize, shape: &str) -> Radii {
    match connect_spec(it) {
        Some((axis, outer, inner)) if g.items.len() > 1 && !g.free.unwrap_or(false) => {
            let first = index == 0;
            let last = index == g.items.len() - 1;
            run_corners(axis, first, last, scale_r(outer, shape), scale_r(inner, shape))
        }
        _ => base_radii(it, shape),
    }
}

/// Whether two parts of a run fuse (same axis and family: buttons and icon buttons mix).
pub fn can_join(a: &Item, b: &Item) -> bool {
    let family = |it: &Item| match it.kind() {
        "button" | "iconButton" => Some("button"),
        "chip" => Some("chip"),
        "listItem" => Some("list"),
        _ => None,
    };
    match (connect_spec(a), connect_spec(b)) {
        (Some((ax, _, _)), Some((bx, _, _))) => ax == bx && family(a) == family(b),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_scale_mixes_between_named_sizes() {
        let m = button_metrics(56.0);
        assert_eq!((m.pad_x, m.icon, m.font), (24.0, 24.0, 16.0));
        let between = button_metrics(76.0);
        assert!(between.pad_x > 24.0 && between.pad_x < 48.0);
    }

    #[test]
    fn a_chip_is_as_wide_as_its_label() {
        let mut it = Item {
            id: String::from("c"),
            kind: String::from("chip"),
            label: String::from("Shared with me"),
            variant: String::from("outlined"),
            ..Default::default()
        };
        let wide = estimated_width(&it, false).unwrap();
        it.label = String::from("All");
        let narrow = estimated_width(&it, false).unwrap();
        assert!(wide > narrow + 40.0, "{wide} should be well over {narrow}");
    }

    #[test]
    fn a_run_places_its_parts_one_gap_apart() {
        let g = Group {
            id: String::from("g"),
            x: 16.0,
            y: 100.0,
            axis: String::from("x"),
            items: vec![
                Item {
                    id: String::from("a"),
                    kind: String::from("button"),
                    label: String::from("One"),
                    variant: String::from("filled"),
                    ..Default::default()
                },
                Item {
                    id: String::from("b"),
                    kind: String::from("button"),
                    label: String::from("Two"),
                    variant: String::from("filled"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let widths = estimated_widths(std::slice::from_ref(&g), false);
        let placed = layout_of(&g, &widths);
        assert_eq!(placed[0].x, 16.0);
        assert_eq!(placed[1].x, 16.0 + placed[0].w + GAP);
        assert_eq!(placed[0].y, placed[1].y);
    }

    #[test]
    fn a_screen_owns_the_runs_whose_centre_it_holds() {
        let frame = Frame {
            id: String::from("f"),
            name: String::from("Home"),
            x: 0.0,
            y: 0.0,
            ..Default::default()
        };
        let inside = Group {
            id: String::from("g"),
            x: 16.0,
            y: 100.0,
            axis: String::from("x"),
            items: vec![Item {
                id: String::from("a"),
                kind: String::from("button"),
                label: String::from("Go"),
                ..Default::default()
            }],
            ..Default::default()
        };
        let widths = estimated_widths(std::slice::from_ref(&inside), false);
        assert_eq!(frame_of_group(&inside, std::slice::from_ref(&frame), &widths), Some(0));
    }
}
