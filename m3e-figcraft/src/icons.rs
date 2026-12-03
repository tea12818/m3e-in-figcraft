//! Material-style icons, drawn as vectors.
//!
//! The canvas names its icons after Material Symbols and draws them with a webfont. FigCraft has no
//! such font, so the importer draws the shapes itself: a small table of 24×24 outlines, stroked with
//! round caps, covering the icons the canvas' defaults use and the ones sketches reach for most. An
//! icon the table doesn't know becomes a tidy placeholder, never a missing glyph.
//!
//! A glyph is a list of parts, each drawn on its own: an SVG path in a 24-unit box, or `@x y` for a
//! dot (Material draws its dots as zero-length strokes, which no path can carry). The drawings are
//! our own: simple geometry in the spirit of each name.

use serde_json::json;

use crate::kit::Node;

type Glyph = &'static [(&'static str, bool)];

fn glyph(name: &str) -> Option<Glyph> {
    const MENU: Glyph = &[("M4 7H20M4 12H20M4 17H20", false)];
    const MORE_VERT: Glyph = &[("@12 6", false), ("@12 12", false), ("@12 18", false)];
    const MORE_HORIZ: Glyph = &[("@6 12", false), ("@12 12", false), ("@18 12", false)];
    const ADD: Glyph = &[("M12 5V19M5 12H19", false)];
    const CLOSE: Glyph = &[("M6 6L18 18M18 6L6 18", false)];
    const CHECK: Glyph = &[("M5 13L10 18L19 6", false)];
    const SEARCH: Glyph = &[("M10.5 4A6.5 6.5 0 1 0 10.5 17A6.5 6.5 0 1 0 10.5 4M15.4 15.4L20.5 20.5", false)];
    const HOME: Glyph = &[("M4 11L12 4L20 11V20H4Z", false)];
    const PERSON: Glyph = &[
        ("M12 11.5A3.75 3.75 0 1 0 12 4A3.75 3.75 0 1 0 12 11.5", false),
        ("M5 20C5 16.6 8.1 14.4 12 14.4S19 16.6 19 20", false),
    ];
    const CHEVRON_RIGHT: Glyph = &[("M9 6L15 12L9 18", false)];
    const CHEVRON_LEFT: Glyph = &[("M15 6L9 12L15 18", false)];
    const EXPAND_MORE: Glyph = &[("M6 9.5L12 15.5L18 9.5", false)];
    const ARROW_BACK: Glyph = &[("M20 12H4M10 6L4 12L10 18", false)];
    const ARROW_FORWARD: Glyph = &[("M4 12H20M14 6L20 12L14 18", false)];
    const EDIT: Glyph = &[("M4 20L4.6 15.4L15.6 4.4L19.6 8.4L8.6 19.4Z", false)];
    const DELETE: Glyph = &[("M5 7H19M9.5 7V4.6H14.5V7M7 7L8 20H16L17 7", false)];
    const FAVORITE: Glyph = &[(
        "M12 20.2C4.6 15.2 2.6 10.6 5.6 7.6C8.1 5.1 12 6.6 12 9.6C12 6.6 15.9 5.1 18.4 7.6C21.4 10.6 19.4 15.2 12 20.2Z",
        true,
    )];
    const STAR: Glyph = &[(
        "M12 3.4L14.65 9.15L20.9 9.85L16.2 14.1L17.55 20.3L12 17.1L6.45 20.3L7.8 14.1L3.1 9.85L9.35 9.15Z",
        true,
    )];
    const SETTINGS: Glyph = &[
        ("M12 8.6A3.4 3.4 0 1 0 12 15.4A3.4 3.4 0 1 0 12 8.6", false),
        (
            "M12 2.6V5M12 19V21.4M2.6 12H5M19 12H21.4M5.3 5.3L7 7M17 17L18.7 18.7M18.7 5.3L17 7M7 17L5.3 18.7",
            false,
        ),
    ];
    const SHARE: Glyph = &[
        ("M6.5 14.5A2.5 2.5 0 1 0 6.5 9.5A2.5 2.5 0 1 0 6.5 14.5", false),
        ("M17.5 7.5A2.5 2.5 0 1 0 17.5 2.5A2.5 2.5 0 1 0 17.5 7.5", false),
        ("M17.5 21.5A2.5 2.5 0 1 0 17.5 16.5A2.5 2.5 0 1 0 17.5 21.5", false),
        ("M8.8 10.6L15.2 6.9M8.8 13.4L15.2 17.1", false),
    ];
    const MIC: Glyph = &[
        ("M12 4A3 3 0 0 1 15 7V11.2A3 3 0 0 1 9 11.2V7A3 3 0 0 1 12 4", false),
        ("M6 11.2A6 6 0 0 0 18 11.2M12 17.4V21M9 21H15", false),
    ];
    const SEND: Glyph = &[("M3.5 20L21 12L3.5 4L6.4 12Z", true)];
    const IMAGE: Glyph = &[
        ("M4 5H20V19H4Z", false),
        ("M4 15.2L9 10.2L13 14.2L16 11.2L20 15.2", false),
        ("@8.6 7.6", false),
    ];
    const PHOTO_CAMERA: Glyph = &[
        ("M4 8H8L9.6 5.4H14.4L16 8H20V19H4Z", false),
        ("M12 16.4A3.6 3.6 0 1 0 12 9.2A3.6 3.6 0 1 0 12 16.4", false),
    ];
    const MAP: Glyph = &[("M3 6.5L9 4.5L15 6.5L21 4.5V17.5L15 19.5L9 17.5L3 19.5ZM9 4.5V17.5M15 6.5V19.5", false)];
    const INFO: Glyph = &[
        ("M12 3.5A8.5 8.5 0 1 0 12 20.5A8.5 8.5 0 1 0 12 3.5", false),
        ("M12 11V16.6", false),
        ("@12 7.8", false),
    ];
    const LIST: Glyph = &[("M4 7H20M4 12H14M4 17H20", false)];
    const CHECK_CIRCLE: Glyph = &[
        ("M12 3.5A8.5 8.5 0 1 0 12 20.5A8.5 8.5 0 1 0 12 3.5", false),
        ("M8 12.4L11 15.4L16.4 9.4", false),
    ];
    const RADIO_OFF: Glyph = &[("M12 3.5A8.5 8.5 0 1 0 12 20.5A8.5 8.5 0 1 0 12 3.5", false)];
    const RADIO_ON: Glyph = &[
        ("M12 3.5A8.5 8.5 0 1 0 12 20.5A8.5 8.5 0 1 0 12 3.5", false),
        ("M12 7.5A4.5 4.5 0 1 0 12 16.5A4.5 4.5 0 1 0 12 7.5", true),
    ];
    const CHECK_BOX: Glyph = &[("M4 4H20V20H4Z", false), ("M7.6 12.2L10.6 15.2L16.4 9.4", false)];
    const CHECK_BOX_OFF: Glyph = &[("M4 4H20V20H4Z", false)];
    const CALENDAR: Glyph = &[
        ("M4 6H20V20H4ZM4 10H20M8 3.6V7M16 3.6V7", false),
        ("@8 13", false),
        ("@12 13", false),
        ("@16 13", false),
        ("@8 16.6", false),
        ("@12 16.6", false),
    ];
    const SCHEDULE: Glyph = &[
        ("M12 3.5A8.5 8.5 0 1 0 12 20.5A8.5 8.5 0 1 0 12 3.5", false),
        ("M12 7.4V12L15.4 14.2", false),
    ];
    const NOTIFICATIONS: Glyph = &[
        ("M12 3A5 5 0 0 1 17 8V12L19 15H5L7 12V8A5 5 0 0 1 12 3", false),
        ("M10 19A2 2 0 0 0 14 19", false),
    ];
    const PLAY: Glyph = &[("M8 5L19 12L8 19Z", true)];
    const CLOUD: Glyph = &[("M7 18A4 4 0 0 1 7 10A5.5 5.5 0 0 1 17.4 11A3.5 3.5 0 0 1 17 18Z", false)];
    const LOCK: Glyph = &[("M6 11H18V20H6Z", false), ("M9 11V8A3 3 0 0 1 15 8V11", false)];
    const VISIBILITY: Glyph = &[
        ("M2.6 12C5 7.6 8.6 5.5 12 5.5S19 7.6 21.4 12C19 16.4 15.4 18.5 12 18.5S5 16.4 2.6 12Z", false),
        ("M12 15A3 3 0 1 0 12 9A3 3 0 1 0 12 15", false),
    ];
    const FILTER_LIST: Glyph = &[("M4 6H20L14 13V19.4L10 17.2V13Z", false)];
    const SHOPPING_CART: Glyph = &[
        ("M3 5H6L8.6 15H18L20.6 8H7", false),
        ("@9.4 19.4", false),
        ("@17 19.4", false),
    ];
    const LOCATION: Glyph = &[
        ("M12 3A6 6 0 0 1 18 9C18 14.2 12 21 12 21S6 14.2 6 9A6 6 0 0 1 12 3", false),
        ("M12 11A2.2 2.2 0 1 0 12 6.6A2.2 2.2 0 1 0 12 11", false),
    ];
    const MAIL: Glyph = &[("M3 6H21V18H3Z", false), ("M3.4 6.4L12 13L20.6 6.4", false)];
    const PHONE: Glyph = &[(
        "M6 3.4H9.4L11 8.4L8.4 9.8A11.4 11.4 0 0 0 14.2 15.6L15.6 13L20.6 14.6V18A2.2 2.2 0 0 1 18.4 20.2A16.2 16.2 0 0 1 3.8 5.6A2.2 2.2 0 0 1 6 3.4Z",
        false,
    )];
    const REFRESH: Glyph = &[("M20 12A8 8 0 1 1 17.6 6.3", false), ("M20 4V9.2H14.8", false)];
    const FOLDER: Glyph = &[("M3 6H10L12 9H21V19H3Z", false)];
    const DESCRIPTION: Glyph = &[
        ("M6 3H14L19 8V21H6Z", false),
        ("M14 3V8H19", false),
        ("M9 12.4H16M9 16.2H16", false),
    ];
    const TEXT_FIELDS: Glyph = &[("M3 7V5H17V7M10 5V19M7 19H13", false)];
    const TOGGLE_ON: Glyph = &[
        ("M8 7H16A5 5 0 0 1 16 17H8A5 5 0 0 1 8 7", false),
        ("M16 9.6A2.4 2.4 0 1 0 16 14.4A2.4 2.4 0 1 0 16 9.6", false),
    ];
    const HORIZONTAL_RULE: Glyph = &[("M4 12H20", false)];
    const TITLE: Glyph = &[("M4 6V4H20V6", false), ("M12 4V20M8 20H16", false)];
    const WEB_ASSET: Glyph = &[("M3 6H21V18H3Z", false), ("M3 9.6H21", false)];
    const CALL_TO_ACTION: Glyph = &[("M3 6H21V18H3Z", false), ("M6 14H13", false)];
    const CHAT_BUBBLE: Glyph = &[("M4 5H20V16H9.4L4 20Z", false)];
    const LABEL: Glyph = &[("M4 6H14L20 12L14 18H4Z", false)];
    const ADD_CIRCLE: Glyph = &[
        ("M12 3.5A8.5 8.5 0 1 0 12 20.5A8.5 8.5 0 1 0 12 3.5", false),
        ("M12 8V16M8 12H16", false),
    ];
    const ADD_BOX: Glyph = &[("M4 4H20V20H4Z", false), ("M12 8V16M8 12H16", false)];
    const BUTTONS_ALT: Glyph = &[("M3 8H21V16H3Z", false), ("@8 12", false)];
    const BOTTOM_NAVIGATION: Glyph = &[("M3 16H21", false), ("@8 19.4", false), ("@16 19.4", false)];
    const SIDE_NAVIGATION: Glyph = &[("M4 5H20V19H4Z", false), ("M9 5V19", false)];
    const TOOLBAR: Glyph = &[
        ("M4 8H20V16H4Z", false),
        ("@8.4 12", false),
        ("@12 12", false),
        ("@15.6 12", false),
    ];
    const TAB: Glyph = &[("M3 8H21", false), ("M6 8V16H18V8", false)];
    const VIEW_CAROUSEL: Glyph = &[("M6 5H18V19H6Z", false), ("M2.6 7V17M21.4 7V17", false)];
    const VIEW_WEEK: Glyph = &[("M3 5H8V19H3Z", false), ("M9.5 5H14.5V19H9.5Z", false), ("M16 5H21V19H16Z", false)];
    const VIEW_SIDEBAR: Glyph = &[("M3 5H21V19H3Z", false), ("M9 5V19", false)];
    const CROP_DIN: Glyph = &[("M4 4H20V20H4Z", false)];
    const SWIPE_VERTICAL: Glyph = &[("M12 3V21M12 3L9 6M12 3L15 6M12 21L9 18M12 21L15 18", false)];
    const PROGRESS_ACTIVITY: Glyph = &[
        ("M12 3.5A8.5 8.5 0 0 1 20.5 12", false),
        ("M12 3.5A8.5 8.5 0 0 0 3.5 12A8.5 8.5 0 0 0 7.7 19.3", false),
    ];
    const LINEAR_SCALE: Glyph = &[("M3 12H21", false), ("@8 12", false), ("@16 12", false)];
    const MOTION_BLUR: Glyph = &[
        ("M4 8.5A7.5 7.5 0 0 1 4 15.5", false),
        ("M7.5 6.5A10 10 0 0 1 7.5 17.5", false),
        ("M11 4.5A12.5 12.5 0 0 1 11 19.5", false),
    ];
    const FORMAT_SIZE: Glyph = &[
        ("M3 18L8 6L13 18M5.2 13.4H10.8", false),
        ("M15 18L18.4 10L21.8 18M16.4 15H20.4", false),
    ];
    const OPEN_IN_FULL: Glyph = &[("M4 10V4H10M14 4H20V10M20 14V20H14M10 20H4V14", false)];
    const EVENT: Glyph = &[
        ("M4 6H20V20H4Z", false),
        ("M4 10H20M8 3.6V7M16 3.6V7", false),
        ("@9 13.6", false),
    ];
    const KEYBOARD: Glyph = &[
        ("M3 7H21V17H3Z", false),
        ("@6.2 10.2", false),
        ("@9.4 10.2", false),
        ("@12.6 10.2", false),
        ("@15.8 10.2", false),
        ("M7 14H17", false),
    ];
    const FORMAT_BOLD: Glyph = &[
        ("M7 5H13A3.5 3.5 0 0 1 13 12H7Z", false),
        ("M7 12H14A3.5 3.5 0 0 1 14 19H7Z", false),
    ];
    const FORMAT_ITALIC: Glyph = &[("M10 5H18M6 19H14M14 5L10 19", false)];
    const FORMAT_UNDERLINED: Glyph = &[("M7 4V11A5 5 0 0 0 17 11V4", false), ("M5 20H19", false)];
    const ATTACH_FILE: Glyph = &[("M17.5 7.5L9 16A3 3 0 0 0 13.2 20.2L20 13.4A5 5 0 0 0 13 6.4L5.6 13.8", false)];
    const FORMAT_COLOR_TEXT: Glyph = &[("M6 15L10.5 4H13.5L18 15", false), ("M8 11.4H16M5 20H19", false)];
    const ARROW_DROP_DOWN: Glyph = &[("M7 10H17L12 15.5Z", true)];

    Some(match name.trim() {
        "menu" => MENU,
        "more_vert" => MORE_VERT,
        "more_horiz" => MORE_HORIZ,
        "add" => ADD,
        "close" => CLOSE,
        "check" => CHECK,
        "search" => SEARCH,
        "home" => HOME,
        "person" => PERSON,
        "chevron_right" => CHEVRON_RIGHT,
        "chevron_left" => CHEVRON_LEFT,
        "expand_more" | "keyboard_arrow_down" => EXPAND_MORE,
        "arrow_back" => ARROW_BACK,
        "arrow_forward" => ARROW_FORWARD,
        "edit" => EDIT,
        "delete" => DELETE,
        "favorite" => FAVORITE,
        "star" => STAR,
        "settings" => SETTINGS,
        "share" => SHARE,
        "mic" => MIC,
        "send" => SEND,
        "image" => IMAGE,
        "photo_camera" | "camera" => PHOTO_CAMERA,
        "map" => MAP,
        "info" => INFO,
        "list" => LIST,
        "check_circle" => CHECK_CIRCLE,
        "radio_button_unchecked" => RADIO_OFF,
        "radio_button_checked" => RADIO_ON,
        "check_box" => CHECK_BOX,
        "check_box_outline_blank" => CHECK_BOX_OFF,
        "calendar_month" => CALENDAR,
        "schedule" | "timer" => SCHEDULE,
        "notifications" => NOTIFICATIONS,
        "play_arrow" => PLAY,
        "cloud" => CLOUD,
        "lock" => LOCK,
        "visibility" => VISIBILITY,
        "filter_list" | "sort" => FILTER_LIST,
        "shopping_cart" => SHOPPING_CART,
        "location_on" | "place" => LOCATION,
        "mail" | "email" => MAIL,
        "phone" => PHONE,
        "refresh" => REFRESH,
        "folder" => FOLDER,
        "description" => DESCRIPTION,
        "text_fields" => TEXT_FIELDS,
        "toggle_on" => TOGGLE_ON,
        "horizontal_rule" => HORIZONTAL_RULE,
        "title" => TITLE,
        "web_asset" => WEB_ASSET,
        "call_to_action" => CALL_TO_ACTION,
        "chat_bubble" => CHAT_BUBBLE,
        "label" => LABEL,
        "add_circle" => ADD_CIRCLE,
        "add_box" => ADD_BOX,
        "buttons_alt" => BUTTONS_ALT,
        "bottom_navigation" => BOTTOM_NAVIGATION,
        "side_navigation" => SIDE_NAVIGATION,
        "toolbar" => TOOLBAR,
        "tab" => TAB,
        "view_carousel" => VIEW_CAROUSEL,
        "view_week" => VIEW_WEEK,
        "view_sidebar" => VIEW_SIDEBAR,
        "crop_din" => CROP_DIN,
        "swipe_vertical" => SWIPE_VERTICAL,
        "progress_activity" => PROGRESS_ACTIVITY,
        "linear_scale" => LINEAR_SCALE,
        "motion_blur" => MOTION_BLUR,
        "format_size" => FORMAT_SIZE,
        "open_in_full" => OPEN_IN_FULL,
        "event" => EVENT,
        "keyboard" => KEYBOARD,
        "format_bold" => FORMAT_BOLD,
        "format_italic" => FORMAT_ITALIC,
        "format_underlined" => FORMAT_UNDERLINED,
        "attach_file" => ATTACH_FILE,
        "format_color_text" => FORMAT_COLOR_TEXT,
        "arrow_drop_down" => ARROW_DROP_DOWN,
        _ => return None,
    })
}

/// Whether the importer draws this icon itself (the report counts the ones it can't).
pub fn known(name: &str) -> bool {
    glyph(name).is_some()
}

/// The box a path's ink covers, read off its own commands. Arcs are sampled along their sweep, so a
/// circle reports the box it draws and not just its endpoints.
fn extents(path: &str) -> (f64, f64, f64, f64) {
    let mut segments: Vec<(char, Vec<f64>)> = Vec::new();
    let mut buf = String::new();
    fn flush(buf: &mut String, segments: &mut Vec<(char, Vec<f64>)>) {
        if !buf.is_empty() {
            if let Some(last) = segments.last_mut() {
                if let Ok(v) = buf.parse::<f64>() {
                    last.1.push(v);
                }
            }
            buf.clear();
        }
    }
    for ch in path.chars() {
        match ch {
            'a'..='z' | 'A'..='Z' => {
                flush(&mut buf, &mut segments);
                segments.push((ch, Vec::new()));
            }
            '0'..='9' | '.' => buf.push(ch),
            '-' | '+' => {
                flush(&mut buf, &mut segments);
                buf.push(ch);
            }
            _ => flush(&mut buf, &mut segments),
        }
    }
    flush(&mut buf, &mut segments);

    struct Box {
        minx: f64,
        maxx: f64,
        miny: f64,
        maxy: f64,
    }
    impl Box {
        fn new() -> Box {
            Box {
                minx: f64::MAX,
                maxx: f64::MIN,
                miny: f64::MAX,
                maxy: f64::MIN,
            }
        }
        fn add(&mut self, x: f64, y: f64) {
            self.minx = self.minx.min(x);
            self.maxx = self.maxx.max(x);
            self.miny = self.miny.min(y);
            self.maxy = self.maxy.max(y);
        }
    }
    let mut b = Box::new();
    let mut cur = (0.0f64, 0.0f64);
    let mut start = cur;
    for (cmd, nums) in &segments {
        let upper = cmd.to_ascii_uppercase();
        let arity = match upper {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'A' => 7,
            'C' => 6,
            'S' | 'Q' => 4,
            _ => 0,
        };
        if arity == 0 {
            if upper == 'Z' {
                cur = start;
                b.add(cur.0, cur.1);
            }
            continue;
        }
        let rel = cmd.is_ascii_lowercase();
        let mut at = 0usize;
        while at + arity <= nums.len() {
            let v = &nums[at..at + arity];
            let (dx, dy) = if rel { cur } else { (0.0, 0.0) };
            match upper {
                'M' => {
                    cur = (v[0] + dx, v[1] + dy);
                    start = cur;
                }
                'L' | 'T' => cur = (v[0] + dx, v[1] + dy),
                'H' => cur.0 = v[0] + dx,
                'V' => cur.1 = v[0] + dy,
                'A' => {
                    let end = (v[5] + dx, v[6] + dy);
                    let r = v[0].abs().max(v[1].abs());
                    let large = v[3] != 0.0;
                    let clockwise = v[4] != 0.0;
                    if r <= 0.0 {
                        cur = end;
                    } else {
                        // the circle through both ends with this radius: its centre is off the
                        // midpoint, on the side the two flags choose
                        let (ux, uy) = (end.0 - cur.0, end.1 - cur.1);
                        let chord = (ux * ux + uy * uy).sqrt();
                        let (nx, ny) = if chord > 0.0 { (-uy / chord, ux / chord) } else { (0.0, 1.0) };
                        let half = (r * r - (chord / 2.0).powi(2)).max(0.0).sqrt();
                        let side = if large == clockwise { -1.0 } else { 1.0 };
                        let cx = (cur.0 + end.0) / 2.0 + nx * half * side;
                        let cy = (cur.1 + end.1) / 2.0 + ny * half * side;
                        let a0 = (cur.1 - cy).atan2(cur.0 - cx);
                        let a1 = (end.1 - cy).atan2(end.0 - cx);
                        let mut sweep = a1 - a0;
                        if clockwise {
                            while sweep <= 0.0 {
                                sweep += std::f64::consts::TAU;
                            }
                        } else {
                            while sweep >= 0.0 {
                                sweep -= std::f64::consts::TAU;
                            }
                        }
                        for step in 0..=48 {
                            let a = a0 + sweep * (step as f64) / 48.0;
                            b.add(cx + r * a.cos(), cy + r * a.sin());
                        }
                        cur = end;
                    }
                }
                'C' => {
                    for p in [(v[0], v[1]), (v[2], v[3])] {
                        b.add(p.0 + dx, p.1 + dy);
                    }
                    cur = (v[4] + dx, v[5] + dy);
                }
                'S' | 'Q' => {
                    b.add(v[0] + dx, v[1] + dy);
                    cur = (v[2] + dx, v[3] + dy);
                }
                _ => {}
            }
            b.add(cur.0, cur.1);
            at += arity;
        }
    }
    if b.minx == f64::MAX {
        (0.0, 0.0, 0.0, 0.0)
    } else {
        (b.minx, b.maxx, b.miny, b.maxy)
    }
}
/// Split a path into its subpaths, each starting at its own `M`: FigCraft draws one outline per

/// Split a path into its subpaths, each starting at its own `M`: FigCraft draws one outline per
/// vector, so a glyph made of several strokes (a circle and a handle, say) is several vectors.
fn subpaths(path: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in path.chars() {
        if (ch == 'M' || ch == 'm') && !cur.trim().is_empty() {
            out.push(cur.trim().to_string());
            cur.clear();
        }
        cur.push(ch);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// The icon `name` at `size` in `color`, as a frame of vectors; an unknown name becomes a
/// placeholder: a rounded square with a dot, which reads as "a picture goes here".
///
/// Each subpath is a vector of its own: its own box is measured, scaled by `size / 24`, and placed
/// where the 24-unit grid puts it. FigCraft anchors a vector at `x` plus the path's own unscaled
/// left, which is why the placement subtracts that offset.
pub fn icon(name: &str, size: f64, color: &str) -> Node {
    let mut frame = Node::frame(&format!("icon {name}")).size(size, size);
    let unit = size / 24.0;
    let weight = (unit * 2.0 * 100.0).round() / 100.0;
    let dot = (unit * 3.2).max(1.6);
    match glyph(name) {
        Some(parts) => {
            for (i, (d, filled)) in parts.iter().enumerate() {
                if let Some(at) = d.strip_prefix('@') {
                    let mut nums = at.split_whitespace().filter_map(|n| n.parse::<f64>().ok());
                    let (x, y) = (nums.next().unwrap_or(12.0), nums.next().unwrap_or(12.0));
                    frame = frame.child(
                        Node::ellipse(&format!("{name} {i} dot"))
                            .at(x * unit - dot / 2.0, y * unit - dot / 2.0)
                            .size(dot, dot)
                            .fill(color),
                    );
                    continue;
                }
                for (k, part) in subpaths(d).into_iter().enumerate() {
                    let (minx, maxx, miny, maxy) = extents(&part);
                    let (w, h) = (maxx - minx, maxy - miny);
                    let label = format!("{name} {i}.{k}");
                    if w <= 0.01 && h <= 0.01 {
                        // a single point: draw it as the dot Material draws
                        frame = frame.child(
                            Node::ellipse(&format!("{label} dot"))
                                .at(minx * unit - dot / 2.0, miny * unit - dot / 2.0)
                                .size(dot, dot)
                                .fill(color),
                        );
                        continue;
                    }
                    if w <= 0.01 || h <= 0.01 {
                        // a level or upright rule: FigCraft can't size a path on an axis it has no
                        // ink on, so the rule is drawn as the bar it comes to
                        let thick = weight.max(1.0);
                        let (rx, ry, rw, rh) = if h <= 0.01 {
                            (minx * unit, miny * unit - thick / 2.0, w * unit, thick)
                        } else {
                            (minx * unit - thick / 2.0, miny * unit, thick, h * unit)
                        };
                        frame = frame.child(
                            Node::rect(&format!("{label} rule"))
                                .at(rx, ry)
                                .size(rw, rh)
                                .radius1(thick / 2.0)
                                .fill(color),
                        );
                        continue;
                    }
                    let mut v = Node::vector(&label, &part)
                        .at(minx * unit - minx, miny * unit - miny)
                        .size(w * unit, h * unit);
                    if *filled {
                        v.set("fill", json!(color));
                    } else {
                        // a stroked outline must not be filled: FigCraft fills a new vector grey
                        v.set("fill", json!("none"));
                        v.set("stroke", json!(color));
                        v.set("strokeWeight", json!(weight.max(1.0)));
                        v.set("strokeCap", json!("round"));
                        v.set("strokeJoin", json!("round"));
                    }
                    frame = frame.child(v);
                }
            }
        }
        None => {
            let inset = (size * 0.12).round();
            let mut square = Node::rect(&format!("{name} placeholder"))
                .at(inset, inset)
                .size(size - inset * 2.0, size - inset * 2.0)
                .radius1((size * 0.18).round());
            square.set("fill", json!("none"));
            square.set("stroke", json!(color));
            square.set("strokeWeight", json!(weight.max(1.0)));
            frame = frame.child(square).child(
                Node::ellipse(&format!("{name} dot"))
                    .at(size * 0.38, size * 0.38)
                    .size(size * 0.24, size * 0.24)
                    .fill(color),
            );
        }
    }
    frame
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_canvas_defaults_draw_themselves() {
        for name in [
            "menu", "more_vert", "add", "edit", "person", "search", "chevron_right", "image", "map",
            "photo_camera", "info", "check", "close", "home", "favorite", "send", "mic", "list",
            "calendar_month", "schedule", "arrow_drop_down", "toggle_on", "text_fields", "label",
        ] {
            assert!(known(name), "{name} should have a glyph");
        }
    }

    #[test]
    fn an_unknown_icon_is_a_placeholder_not_a_hole() {
        let node = icon("no_such_icon_at_all", 24.0, "#000000");
        assert!(!node.is_empty());
    }

    #[test]
    fn a_glyph_reports_the_ink_it_covers() {
        let (minx, maxx, miny, maxy) = extents("M12 5V19M5 12H19");
        assert_eq!((minx, maxx, miny, maxy), (5.0, 19.0, 5.0, 19.0));
        let (minx, maxx, miny, maxy) = extents("M4 12H20");
        assert_eq!((minx, maxx, miny, maxy), (4.0, 20.0, 12.0, 12.0));
    }

    #[test]
    fn a_filled_triangle_keeps_its_box() {
        let (minx, maxx, miny, maxy) = extents("M8 5L19 12L8 19Z");
        assert_eq!((minx, maxx, miny, maxy), (8.0, 19.0, 5.0, 19.0));
        // the triangle's own ink is 11×14 in the 24 grid, and it lands where the grid puts it
        let params = icon("play_arrow", 24.0, "#FFFFFF").into_params();
        let children = params["children"].as_array().expect("a glyph draws at least one layer");
        assert_eq!(children[0]["width"].as_f64(), Some(11.0));
        assert_eq!(children[0]["height"].as_f64(), Some(14.0));
        assert_eq!(children[0]["x"].as_f64(), Some(0.0));
        assert_eq!(children[0]["y"].as_f64(), Some(0.0));
    }

    #[test]
    fn a_dot_glyph_draws_a_dot() {
        assert_eq!(icon("more_vert", 24.0, "#000000").len(), 3, "three dots");
    }
}
