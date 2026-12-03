//! The m3e Canvas document, read leniently.
//!
//! The shapes follow `m3e-canvas-main/lib/tokens.ts` (`Doc`, `Frame`, `Group`, `Item`) and
//! `lib/project.ts` (`isProject`). Every field is optional here: a sketch saved by an older
//! version of the canvas must still import, and an unknown field is simply carried past.

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Doc {
    pub groups: Vec<Group>,
    pub frames: Vec<Frame>,
    pub palette_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_palette: Option<Palette>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_color: Option<bool>,
    /// "blank" or "phone": the canvas mode the sketch was drawn in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
    /// "android" or "web": the implementation target the prompt names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    pub title: String,
    pub brief: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<Theme>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Theme {
    pub dark: bool,
    pub both_modes: bool,
    pub contrast: String,
    /// "square", "rounded" or "full".
    pub shape: String,
    /// "roboto", "robotoFlex", "robotoSerif" or "system".
    pub font: String,
    pub emphasized: bool,
    /// "standard" or "expressive".
    pub motion: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Palette {
    pub key: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<String>,
    pub primary: String,
    pub on_primary: String,
    pub primary_container: String,
    pub on_primary_container: String,
    pub inverse_primary: String,
    pub secondary: String,
    pub secondary_container: String,
    pub on_secondary_container: String,
    pub tertiary_container: String,
    pub on_tertiary_container: String,
    pub surface: String,
    pub surface_container_low: String,
    pub surface_container: String,
    pub surface_container_high: String,
    pub surface_container_highest: String,
    pub on_surface: String,
    pub on_surface_variant: String,
    pub outline: String,
    pub outline_variant: String,
    pub inverse_surface: String,
    pub inverse_on_surface: String,
    pub error: String,
    pub on_error: String,
    pub error_container: String,
    pub on_error_container: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Frame {
    pub id: String,
    pub name: String,
    pub x: f64,
    pub y: f64,
    /// A phone screen's size is left out; a desktop screen carries 1280×800.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<f64>,
    /// A colour role token for the screen's own background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// How far the screen runs when it scrolls under its bars.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
    /// Where Tidy puts the body: top, center, bottom or spread.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Group {
    pub id: String,
    pub x: f64,
    pub y: f64,
    /// The axis a connected run lays its parts along.
    pub axis: String,
    pub items: Vec<Item>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Radii {
    pub tl: f64,
    pub tr: f64,
    pub bl: f64,
    pub br: f64,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct NavTab {
    pub icon: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
}

/// What a part does when it is tapped: where it goes, how the screen changes, or the page it
/// opens. `to` is a screen id, or one of the canvas' own words: `back`, `menu`, `link`.
#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Action {
    pub to: String,
    /// `slide`, `slideLeft`, `slideUp`, `slideDown`, `fade`, `expand` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
    /// The page a `link` action opens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub id: String,
    /// One of the kinds in `tokens.ts`; an unknown kind is drawn as a plain box.
    pub kind: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon2: Option<String>,
    pub variant: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supporting: Option<String>,
    /// A width (or a text size, or an icon button's square) in dp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    /// A height in dp: boxes, cards, bars, buttons on the M3 size scale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius_top: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius_bottom: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corners: Option<Radii>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tabs: Option<Vec<NavTab>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<f64>,
    #[serde(rename = "switch")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch_at_trail: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_image: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_pos: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_align: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_align: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wavy: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rail_expanded: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rail_modal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_thickness: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contained: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collapse_on_scroll: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_on_scroll: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clock24: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizontal: Option<bool>,
    /// A colour role token used as the part's background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// A colour role token behind a list item's leading icon ("none" draws it bare).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_fill: Option<String>,
    /// A data URL of a picture the author picked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<f64>,
    /// What a tap on this part does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    /// Several actions, when a part answers more than one tap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<Action>>,
}

impl Item {
    pub fn kind(&self) -> &str {
        if self.kind.is_empty() {
            "box"
        } else {
            &self.kind
        }
    }

    pub fn variant(&self) -> &str {
        if self.variant.is_empty() {
            "filled"
        } else {
            &self.variant
        }
    }

    pub fn tabs(&self) -> &[NavTab] {
        self.tabs.as_deref().unwrap_or(&[])
    }

    /// The taps this part answers: its single action first, then the ones in `actions`.
    pub fn links(&self) -> Vec<&Action> {
        let mut out: Vec<&Action> = Vec::new();
        if let Some(one) = self.action.as_ref() {
            out.push(one);
        }
        if let Some(more) = self.actions.as_ref() {
            out.extend(more.iter());
        }
        out
    }

    pub fn checked(&self) -> bool {
        self.checked.unwrap_or(false)
    }
}
