//! The M3 parts the kit and the insert panel offer.
//!
//! One preset per kind in m3e's `tokens.ts`, with the words, the icon and the variants a designer
//! would start from. A preset becomes an [`Item`], and `render::part` turns that into FigCraft
//! layers — the same renderer the importer uses, so a part made here and a part imported from a
//! sketch are drawn alike.

use crate::model::{Group, Item, NavTab};

pub struct Preset {
    /// The kind id `tokens.ts` uses (`topAppBar`, `iconButton`…).
    pub kind: &'static str,
    /// What the menus call it.
    pub display: &'static str,
    /// The section it sits in on the kit page, and the folder it lands in in Assets.
    pub category: &'static str,
    pub label: &'static str,
    pub supporting: Option<&'static str>,
    pub icon: Option<&'static str>,
    pub icon2: Option<&'static str>,
    /// The variants this kind is drawn in, first the default one.
    pub variants: &'static [&'static str],
    pub size: Option<f64>,
    pub size2: Option<f64>,
    pub tabs: Option<&'static [(&'static str, &'static str)]>,
    pub checked: Option<bool>,
    pub value: Option<f64>,
}

const ONE: &[&str] = &["filled"];
const TWO: &[&str] = &["filled", "tonal"];
const TWO_FILL: &[&str] = &["filled", "outlined"];
const THREE: &[&str] = &["filled", "tonal", "outlined"];
const FIVE: &[&str] = &["filled", "tonal", "elevated", "outlined", "text"];

const NAV_TABS: &[(&str, &str)] = &[
    ("home", "Home"),
    ("search", "Search"),
    ("favorite", "Saved"),
];
const TOOLBAR_TABS: &[(&str, &str)] = &[
    ("format_bold", "Bold"),
    ("format_italic", "Italic"),
    ("format_underlined", "Underline"),
    ("format_color_text", "Colour"),
];
const MENU_ITEMS: &[(&str, &str)] = &[
    ("edit", "Edit"),
    ("share", "Share"),
    ("delete", "Delete"),
];

pub const PRESETS: &[Preset] = &[
    // ------------------------------------------------------------- navigation
    Preset {
        kind: "topAppBar",
        display: "顶部应用栏",
        category: "导航",
        label: "Title",
        supporting: None,
        icon: Some("menu"),
        icon2: Some("more_vert"),
        variants: TWO,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "bottomNav",
        display: "底部导航栏",
        category: "导航",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: Some(NAV_TABS),
        checked: None,
        value: None,
    },
    Preset {
        kind: "navRail",
        display: "侧边导航栏",
        category: "导航",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: Some(NAV_TABS),
        checked: None,
        value: None,
    },
    Preset {
        kind: "tabs",
        display: "标签页",
        category: "导航",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: Some(NAV_TABS),
        checked: None,
        value: None,
    },
    Preset {
        kind: "toolbar",
        display: "工具栏",
        category: "导航",
        label: "",
        supporting: None,
        icon: Some("format_bold"),
        icon2: Some("more_vert"),
        variants: TWO,
        size: None,
        size2: None,
        tabs: Some(TOOLBAR_TABS),
        checked: None,
        value: None,
    },
    // ----------------------------------------------------------------- actions
    Preset {
        kind: "button",
        display: "按钮",
        category: "操作",
        label: "Button",
        supporting: None,
        icon: Some("add"),
        icon2: None,
        variants: FIVE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "iconButton",
        display: "图标按钮",
        category: "操作",
        label: "",
        supporting: None,
        icon: Some("favorite"),
        icon2: None,
        variants: THREE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "fab",
        display: "悬浮按钮",
        category: "操作",
        label: "",
        supporting: None,
        icon: Some("add"),
        icon2: None,
        variants: THREE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "extendedFab",
        display: "扩展悬浮按钮",
        category: "操作",
        label: "Create",
        supporting: None,
        icon: Some("add"),
        icon2: None,
        variants: THREE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "splitButton",
        display: "分段按钮",
        category: "操作",
        label: "Save",
        supporting: None,
        icon: Some("check"),
        icon2: None,
        variants: THREE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "fabMenu",
        display: "悬浮菜单",
        category: "操作",
        label: "",
        supporting: None,
        icon: Some("add"),
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: Some(MENU_ITEMS),
        checked: None,
        value: None,
    },
    Preset {
        kind: "chip",
        display: "纸片",
        category: "操作",
        label: "Filter",
        supporting: None,
        icon: Some("check"),
        icon2: None,
        variants: THREE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "searchBar",
        display: "搜索栏",
        category: "操作",
        label: "Search",
        supporting: None,
        icon: Some("search"),
        icon2: None,
        variants: TWO,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    // ------------------------------------------------------------------- input
    Preset {
        kind: "textField",
        display: "输入框",
        category: "输入",
        label: "Label",
        supporting: Some("Supporting text"),
        icon: None,
        icon2: None,
        variants: TWO_FILL,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "select",
        display: "选择器",
        category: "输入",
        label: "Select",
        supporting: None,
        icon: None,
        icon2: Some("arrow_drop_down"),
        variants: TWO_FILL,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "switch",
        display: "开关",
        category: "输入",
        label: "Switch",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: Some(true),
        value: None,
    },
    Preset {
        kind: "checkbox",
        display: "复选框",
        category: "输入",
        label: "Checkbox",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: Some(true),
        value: None,
    },
    Preset {
        kind: "radio",
        display: "单选框",
        category: "输入",
        label: "Radio",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: Some(true),
        value: None,
    },
    Preset {
        kind: "slider",
        display: "滑块",
        category: "输入",
        label: "Slider",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: Some(0.4),
    },
    Preset {
        kind: "datePicker",
        display: "日期选择器",
        category: "输入",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "timePicker",
        display: "时间选择器",
        category: "输入",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    // ------------------------------------------------------------- containment
    Preset {
        kind: "card",
        display: "卡片",
        category: "容器",
        label: "Card title",
        supporting: Some("Supporting text"),
        icon: None,
        icon2: None,
        variants: THREE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "listItem",
        display: "列表项",
        category: "容器",
        label: "List item",
        supporting: Some("Supporting text"),
        icon: Some("folder"),
        icon2: None,
        variants: TWO,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "box",
        display: "容器",
        category: "容器",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "bottomSheet",
        display: "底部面板",
        category: "容器",
        label: "Sheet title",
        supporting: Some("Supporting text"),
        icon: None,
        icon2: None,
        variants: TWO,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "dialog",
        display: "对话框",
        category: "容器",
        label: "Dialog title",
        supporting: Some("Dialog body text"),
        icon: None,
        icon2: None,
        variants: TWO,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "snackbar",
        display: "提示条",
        category: "容器",
        label: "Message",
        supporting: None,
        icon: None,
        icon2: None,
        variants: TWO,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "carousel",
        display: "轮播",
        category: "容器",
        label: "Carousel",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "divider",
        display: "分隔线",
        category: "容器",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    // ------------------------------------------------------------------- media
    Preset {
        kind: "image",
        display: "图片",
        category: "媒体",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: Some(200.0),
        size2: Some(140.0),
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "camera",
        display: "相机",
        category: "媒体",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: Some(200.0),
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "map",
        display: "地图",
        category: "媒体",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: Some(200.0),
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    // -------------------------------------------------------------------- text
    Preset {
        kind: "text",
        display: "文字",
        category: "文字",
        label: "Headline",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: Some(28.0),
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    // ---------------------------------------------------------------- progress
    Preset {
        kind: "loadingIndicator",
        display: "加载指示器",
        category: "进度",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: None,
    },
    Preset {
        kind: "linearProgress",
        display: "线性进度",
        category: "进度",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: Some(0.4),
    },
    Preset {
        kind: "circularProgress",
        display: "环形进度",
        category: "进度",
        label: "",
        supporting: None,
        icon: None,
        icon2: None,
        variants: ONE,
        size: None,
        size2: None,
        tabs: None,
        checked: None,
        value: Some(0.4),
    },
];

/// Every preset, in kit order.
pub fn presets() -> &'static [Preset] {
    PRESETS
}

/// A preset by kind id or by the name the menus show (`topAppBar` or `Top app bar`).
pub fn find(name: &str) -> Option<&'static Preset> {
    let q = name.trim();
    if q.is_empty() {
        return None;
    }
    PRESETS
        .iter()
        .find(|p| p.kind.eq_ignore_ascii_case(q) || p.display.eq_ignore_ascii_case(q))
}

/// The parts as one line, for an error that has to say what it accepts.
pub fn names() -> String {
    PRESETS.iter().map(|p| p.display).collect::<Vec<_>>().join(", ")
}

/// The `Item` a preset stands for, with the run's overrides applied.
pub fn item(preset: &Preset, variant: Option<&str>, label: Option<&str>, icon: Option<&str>) -> Item {
    let variant = variant
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or(preset.variants[0]);
    let label = label
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .unwrap_or_else(|| String::from(preset.label));
    let icon = icon
        .map(str::trim)
        .filter(|i| !i.is_empty())
        .map(String::from)
        .or_else(|| preset.icon.map(String::from));
    Item {
        id: format!("m3-{}-{variant}", preset.kind),
        kind: String::from(preset.kind),
        label,
        supporting: preset.supporting.map(String::from),
        icon,
        icon2: preset.icon2.map(String::from),
        variant: String::from(variant),
        size: preset.size,
        size2: preset.size2,
        checked: preset.checked,
        value: preset.value,
        tabs: preset.tabs.map(|tabs| {
            tabs.iter()
                .map(|(icon, label)| NavTab {
                    icon: String::from(*icon),
                    label: String::from(*label),
                    src: None,
                })
                .collect()
        }),
        ..Default::default()
    }
}

/// A one-part run, which is how the renderer expects to be handed a part.
pub fn group(item: Item) -> Group {
    Group {
        id: String::from("preset"),
        x: 0.0,
        y: 0.0,
        axis: String::from("y"),
        items: vec![item],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_one_preset() {
        let mut kinds: Vec<&str> = PRESETS.iter().map(|p| p.kind).collect();
        kinds.sort_unstable();
        let before = kinds.len();
        kinds.dedup();
        assert_eq!(before, kinds.len(), "a kind is listed twice");
        assert_eq!(before, 36, "m3e has 36 kinds");
    }

    #[test]
    fn a_preset_is_found_by_id_or_by_name() {
        assert_eq!(find("topAppBar").map(|p| p.kind), Some("topAppBar"));
        assert_eq!(find("顶部应用栏").map(|p| p.kind), Some("topAppBar"));
        assert!(find("nope").is_none());
    }

    #[test]
    fn an_item_takes_the_overrides_it_is_given() {
        let preset = find("button").expect("button");
        let it = item(preset, Some("tonal"), Some("Save"), Some("check"));
        assert_eq!(it.kind(), "button");
        assert_eq!(it.variant(), "tonal");
        assert_eq!(it.label, "Save");
        assert_eq!(it.icon.as_deref(), Some("check"));
        // An empty override keeps the preset's own words and icon.
        let it = item(preset, None, Some("  "), Some(""));
        assert_eq!(it.label, "Button");
        assert_eq!(it.icon.as_deref(), Some("add"));
        assert_eq!(it.variant(), "filled");
    }
}
