//! Material 3 colour schemes, ported from `m3e-canvas-main/lib/color.ts`.
//!
//! The canvas keeps seven hand-authored presets and can generate any other scheme from one seed:
//! every role sits at a fixed CIE L* tone with the seed's hue and a role-specific chroma, and the
//! chroma is reduced until the colour fits sRGB. Dark mode and the two higher contrast levels are
//! generated from the same seed. This module reproduces that, so an imported sketch wears the
//! colours the canvas showed, including a custom palette and a dark or high-contrast theme.

use crate::model::{Palette, Theme};

pub type Rgb = (f64, f64, f64);

#[derive(Clone, Copy, Debug, Default)]
pub struct Lab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Lch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

const WHITE: [f64; 3] = [0.95047, 1.0, 1.08883];

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

pub fn hex_to_rgb(hex: &str) -> Option<Rgb> {
    let t = hex.trim().trim_start_matches('#');
    if t.len() != 6 || !t.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(t, 16).ok()?;
    Some((
        f64::from((n >> 16) & 255),
        f64::from((n >> 8) & 255),
        f64::from(n & 255),
    ))
}

pub fn rgb_to_hex(r: f64, g: f64, b: f64) -> String {
    let part = |v: f64| format!("{:02X}", (clamp01(v / 255.0) * 255.0).round() as i32);
    format!("#{}{}{}", part(r), part(g), part(b))
}

fn lin(c: f64) -> f64 {
    let v = c / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn gam(v: f64) -> f64 {
    if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn f(t: f64) -> f64 {
    if t > 0.008_856 {
        t.cbrt()
    } else {
        7.787 * t + 16.0 / 116.0
    }
}

fn f_inv(t: f64) -> f64 {
    if t > 0.2069 {
        t * t * t
    } else {
        (t - 16.0 / 116.0) / 7.787
    }
}

pub fn rgb_to_lab(r: f64, g: f64, b: f64) -> Lab {
    let rr = lin(r);
    let gg = lin(g);
    let bb = lin(b);
    let x = (rr * 0.4124 + gg * 0.3576 + bb * 0.1805) / WHITE[0];
    let y = (rr * 0.2126 + gg * 0.7152 + bb * 0.0722) / WHITE[1];
    let z = (rr * 0.0193 + gg * 0.1192 + bb * 0.9505) / WHITE[2];
    let fx = f(x);
    let fy = f(y);
    let fz = f(z);
    Lab {
        l: 116.0 * fy - 16.0,
        a: 500.0 * (fx - fy),
        b: 200.0 * (fy - fz),
    }
}

fn lab_to_rgb(lab: Lab) -> Option<Rgb> {
    let fy = (lab.l + 16.0) / 116.0;
    let fx = lab.a / 500.0 + fy;
    let fz = fy - lab.b / 200.0;
    let x = f_inv(fx) * WHITE[0];
    let y = f_inv(fy) * WHITE[1];
    let z = f_inv(fz) * WHITE[2];
    let r = x * 3.2406 + y * -1.5372 + z * -0.4986;
    let g = x * -0.9689 + y * 1.8758 + z * 0.0415;
    let b = x * 0.0557 + y * -0.2040 + z * 1.0570;
    let out = [gam(r), gam(g), gam(b)];
    if out.iter().any(|v| *v < -0.002 || *v > 1.002) {
        return None;
    }
    Some((clamp01(out[0]) * 255.0, clamp01(out[1]) * 255.0, clamp01(out[2]) * 255.0))
}

pub fn lab_to_lch(lab: Lab) -> Lch {
    let c = lab.a.hypot(lab.b);
    let mut h = lab.b.atan2(lab.a).to_degrees();
    if h < 0.0 {
        h += 360.0;
    }
    Lch { l: lab.l, c, h }
}

/// The colour at a tone / chroma / hue, with the chroma reduced until it fits sRGB.
pub fn tone(l: f64, c: f64, h: f64) -> String {
    let rad = h.to_radians();
    let mut chroma = c;
    for _ in 0..40 {
        if let Some(rgb) = lab_to_rgb(Lab {
            l,
            a: chroma * rad.cos(),
            b: chroma * rad.sin(),
        }) {
            return rgb_to_hex(rgb.0, rgb.1, rgb.2);
        }
        chroma *= 0.88;
    }
    let rgb = lab_to_rgb(Lab { l, a: 0.0, b: 0.0 }).unwrap_or((128.0, 128.0, 128.0));
    rgb_to_hex(rgb.0, rgb.1, rgb.2)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contrast {
    Standard,
    Medium,
    High,
}

impl Contrast {
    pub fn parse(s: &str) -> Self {
        match s {
            "medium" => Contrast::Medium,
            "high" => Contrast::High,
            _ => Contrast::Standard,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Tones {
    primary: f64,
    on_primary: f64,
    primary_container: f64,
    on_primary_container: f64,
    inverse_primary: f64,
    secondary: f64,
    secondary_container: f64,
    on_secondary_container: f64,
    tertiary_container: f64,
    on_tertiary_container: f64,
    surface: f64,
    surface_container_low: f64,
    surface_container: f64,
    surface_container_high: f64,
    surface_container_highest: f64,
    on_surface: f64,
    on_surface_variant: f64,
    outline: f64,
    outline_variant: f64,
    inverse_surface: f64,
    inverse_on_surface: f64,
}

fn tones_for(dark: bool, contrast: Contrast) -> Tones {
    let mut t = if dark {
        Tones {
            primary: 80.0,
            on_primary: 20.0,
            primary_container: 30.0,
            on_primary_container: 90.0,
            inverse_primary: 40.0,
            secondary: 80.0,
            secondary_container: 30.0,
            on_secondary_container: 90.0,
            tertiary_container: 30.0,
            on_tertiary_container: 90.0,
            surface: 6.0,
            surface_container_low: 10.0,
            surface_container: 12.0,
            surface_container_high: 17.0,
            surface_container_highest: 22.0,
            on_surface: 90.0,
            on_surface_variant: 80.0,
            outline: 60.0,
            outline_variant: 30.0,
            inverse_surface: 90.0,
            inverse_on_surface: 20.0,
        }
    } else {
        Tones {
            primary: 40.0,
            on_primary: 100.0,
            primary_container: 90.0,
            on_primary_container: 10.0,
            inverse_primary: 80.0,
            secondary: 40.0,
            secondary_container: 90.0,
            on_secondary_container: 10.0,
            tertiary_container: 90.0,
            on_tertiary_container: 10.0,
            surface: 98.0,
            surface_container_low: 96.0,
            surface_container: 94.0,
            surface_container_high: 92.0,
            surface_container_highest: 90.0,
            on_surface: 10.0,
            on_surface_variant: 30.0,
            outline: 50.0,
            outline_variant: 80.0,
            inverse_surface: 20.0,
            inverse_on_surface: 95.0,
        }
    };
    match contrast {
        Contrast::Standard => {}
        Contrast::Medium => {
            t.secondary = if dark { 85.0 } else { 30.0 };
            if dark {
                t.primary = 85.0;
                t.on_primary_container = 95.0;
                t.on_secondary_container = 95.0;
                t.on_tertiary_container = 95.0;
                t.on_surface_variant = 85.0;
                t.outline = 70.0;
                t.outline_variant = 50.0;
            } else {
                t.primary = 30.0;
                t.on_primary_container = 20.0;
                t.on_secondary_container = 20.0;
                t.on_tertiary_container = 20.0;
                t.on_surface_variant = 25.0;
                t.outline = 40.0;
                t.outline_variant = 65.0;
            }
        }
        Contrast::High => {
            t.secondary = if dark { 95.0 } else { 20.0 };
            if dark {
                t.primary = 95.0;
                t.on_primary = 0.0;
                t.primary_container = 80.0;
                t.on_primary_container = 0.0;
                t.secondary_container = 80.0;
                t.on_secondary_container = 0.0;
                t.tertiary_container = 80.0;
                t.on_tertiary_container = 0.0;
                t.on_surface = 100.0;
                t.on_surface_variant = 95.0;
                t.outline = 90.0;
                t.outline_variant = 90.0;
            } else {
                t.primary = 20.0;
                t.primary_container = 30.0;
                t.on_primary_container = 100.0;
                t.secondary_container = 30.0;
                t.on_secondary_container = 100.0;
                t.tertiary_container = 30.0;
                t.on_tertiary_container = 100.0;
                t.on_surface = 0.0;
                t.on_surface_variant = 10.0;
                t.outline = 20.0;
                t.outline_variant = 20.0;
            }
        }
    }
    t
}

const ERROR_LIGHT: [&str; 4] = ["#B3261E", "#FFFFFF", "#F9DEDC", "#410E0B"];
const ERROR_DARK: [&str; 4] = ["#F2B8B5", "#601410", "#8C1D18", "#F9DEDC"];

/// A Material 3 scheme from a seed colour: light by default, dark and higher contrast on request.
pub fn scheme_from_seed(seed_hex: &str, label: &str, dark: bool, contrast: Contrast, keep_chroma: bool) -> Palette {
    let rgb = hex_to_rgb(seed_hex).unwrap_or((103.0, 80.0, 164.0));
    let lch = lab_to_lch(rgb_to_lab(rgb.0, rgb.1, rgb.2));
    let h = lch.h;
    let primary_c = if keep_chroma {
        lch.c.min(60.0)
    } else {
        lch.c.clamp(36.0, 60.0)
    };
    let secondary_c = primary_c / 3.0;
    let tertiary_h = (h + 60.0) % 360.0;
    let tertiary_c = primary_c / 2.0;
    let p = |l: f64| tone(l, primary_c, h);
    let s = |l: f64| tone(l, secondary_c, h);
    let t = |l: f64| tone(l, tertiary_c, tertiary_h);
    let n = |l: f64| tone(l, 3.0, h);
    let nv = |l: f64| tone(l, 7.0, h);
    let k = tones_for(dark, contrast);
    let error = if dark { ERROR_DARK } else { ERROR_LIGHT };
    Palette {
        key: String::from("custom"),
        label: String::from(label),
        seed: Some(rgb_to_hex(rgb.0, rgb.1, rgb.2)),
        primary: p(k.primary),
        on_primary: p(k.on_primary),
        primary_container: p(k.primary_container),
        on_primary_container: p(k.on_primary_container),
        inverse_primary: p(k.inverse_primary),
        secondary: s(k.secondary),
        secondary_container: s(k.secondary_container),
        on_secondary_container: s(k.on_secondary_container),
        tertiary_container: t(k.tertiary_container),
        on_tertiary_container: t(k.on_tertiary_container),
        surface: n(k.surface),
        surface_container_low: n(k.surface_container_low),
        surface_container: n(k.surface_container),
        surface_container_high: n(k.surface_container_high),
        surface_container_highest: n(k.surface_container_highest),
        on_surface: n(k.on_surface),
        on_surface_variant: nv(k.on_surface_variant),
        outline: nv(k.outline),
        outline_variant: nv(k.outline_variant),
        inverse_surface: n(k.inverse_surface),
        inverse_on_surface: n(k.inverse_on_surface),
        error: String::from(error[0]),
        on_error: String::from(error[1]),
        error_container: String::from(error[2]),
        on_error_container: String::from(error[3]),
    }
}

/// A preset as authored in the canvas: 21 hand-picked roles; `secondary` is derived from the seed.
struct Preset {
    key: &'static str,
    label: &'static str,
    roles: [&'static str; 21],
}

/// primary, onPrimary, primaryContainer, onPrimaryContainer, inversePrimary, secondaryContainer,
/// onSecondaryContainer, tertiaryContainer, onTertiaryContainer, surface, surfaceContainerLow,
/// surfaceContainer, surfaceContainerHigh, surfaceContainerHighest, onSurface, onSurfaceVariant,
/// outline, outlineVariant, inverseSurface, inverseOnSurface.
const PRESETS: [Preset; 7] = [
    Preset {
        key: "purple",
        label: "Purple",
        roles: [
            "#6750A4", "#FFFFFF", "#EADDFF", "#21005D", "#D0BCFF", "#E8DEF8", "#1D192B", "#FFD8E4",
            "#31111D", "#FEF7FF", "#F7F2FA", "#F3EDF7", "#ECE6F0", "#E6E0E9", "#1D1B20", "#49454F",
            "#79747E", "#CAC4D0", "#322F35", "#F5EFF7", "#FFFFFF",
        ],
    },
    Preset {
        key: "blue",
        label: "Blue",
        roles: [
            "#0B57D0", "#FFFFFF", "#D3E3FD", "#041E49", "#A8C7FA", "#DCE2F9", "#131C2B", "#FFD8EE",
            "#2E1125", "#FAF9FD", "#F3F3FA", "#EEEDF3", "#E9E8EF", "#E3E2E6", "#1B1B1F", "#44474E",
            "#74777F", "#C4C6D0", "#303034", "#F2F0F4", "#FFFFFF",
        ],
    },
    Preset {
        key: "green",
        label: "Green",
        roles: [
            "#2E6A45", "#FFFFFF", "#B0F1C2", "#00210F", "#95D5A7", "#D3E8D8", "#102016", "#C2E8FF",
            "#001E2C", "#F6FBF4", "#F0F5EE", "#EAF0E8", "#E4EAE2", "#DEE4DC", "#181D18", "#414941",
            "#707972", "#BFC9C0", "#2D322D", "#EEF2EB", "#FFFFFF",
        ],
    },
    Preset {
        key: "coral",
        label: "Coral",
        roles: [
            "#984061", "#FFFFFF", "#FFD9E2", "#3E001D", "#FFB0C8", "#F6DDE4", "#31101D", "#FFDBCA",
            "#2C1600", "#FFF8F8", "#FCF0F2", "#F6EBED", "#F3E5E9", "#EEE0E3", "#201A1B", "#524346",
            "#847377", "#D5C2C6", "#352F30", "#FAEEEF", "#FFFFFF",
        ],
    },
    Preset {
        key: "amber",
        label: "Amber",
        roles: [
            "#8B5000", "#FFFFFF", "#FFDCC2", "#2C1600", "#FFB77C", "#F6DFC8", "#271905", "#D5EDC0",
            "#0E2004", "#FFF8F5", "#FCF1EA", "#F7ECE4", "#F3E6DE", "#EDE0D8", "#211A14", "#51443B",
            "#83746A", "#D6C3B6", "#362F28", "#FBEEE5", "#FFFFFF",
        ],
    },
    Preset {
        key: "teal",
        label: "Teal",
        roles: [
            "#00696E", "#FFFFFF", "#9CF1F6", "#002022", "#80D5DA", "#CCE8E9", "#051F20", "#D2E4FF",
            "#001C3B", "#F4FBFB", "#EEF5F5", "#E8EFEF", "#E2EAEA", "#DDE4E4", "#161D1D", "#3F4948",
            "#6F7979", "#BEC8C8", "#2B3232", "#ECF2F2", "#FFFFFF",
        ],
    },
    Preset {
        key: "mono",
        label: "Mono",
        roles: [
            "#4A4459", "#FFFFFF", "#E6E0F0", "#1A1626", "#CFC3E0", "#E6E1E6", "#1B1B1F", "#E9E0EA",
            "#1E1A22", "#FCF8FD", "#F5F1F6", "#EFEBF0", "#E9E5EA", "#E4E0E5", "#1C1B1F", "#48454E",
            "#79747E", "#CAC4D0", "#313033", "#F4EFF4", "#FFFFFF",
        ],
    },
];

pub fn preset_keys() -> Vec<&'static str> {
    PRESETS.iter().map(|p| p.key).collect()
}

fn preset(key: &str) -> Palette {
    let p = PRESETS.iter().find(|p| p.key == key).unwrap_or(&PRESETS[0]);
    let r = p.roles;
    let mut out = Palette {
        key: String::from(p.key),
        label: String::from(p.label),
        seed: Some(String::from(r[0])),
        primary: String::from(r[0]),
        on_primary: String::from(r[1]),
        primary_container: String::from(r[2]),
        on_primary_container: String::from(r[3]),
        inverse_primary: String::from(r[4]),
        secondary: String::new(),
        secondary_container: String::from(r[5]),
        on_secondary_container: String::from(r[6]),
        tertiary_container: String::from(r[7]),
        on_tertiary_container: String::from(r[8]),
        surface: String::from(r[9]),
        surface_container_low: String::from(r[10]),
        surface_container: String::from(r[11]),
        surface_container_high: String::from(r[12]),
        surface_container_highest: String::from(r[13]),
        on_surface: String::from(r[14]),
        on_surface_variant: String::from(r[15]),
        outline: String::from(r[16]),
        outline_variant: String::from(r[17]),
        inverse_surface: String::from(r[18]),
        inverse_on_surface: String::from(r[19]),
        error: String::from(ERROR_LIGHT[0]),
        on_error: String::from(ERROR_LIGHT[1]),
        error_container: String::from(ERROR_LIGHT[2]),
        on_error_container: String::from(ERROR_LIGHT[3]),
    };
    // A preset's `secondary` is generated from its own seed, keeping the muted chroma it has.
    out.secondary = scheme_from_seed(&out.primary.clone(), &out.label.clone(), false, Contrast::Standard, true).secondary;
    out
}

/// The scheme a document renders with, exactly as `paletteOf` in `tokens.ts` decides it.
pub fn palette_of(doc_palette_key: &str, custom: Option<&Palette>, theme: Option<&Theme>) -> Palette {
    let key = if doc_palette_key.is_empty() { "purple" } else { doc_palette_key };
    let base = match (key, custom) {
        ("custom", Some(c)) if !c.primary.is_empty() => c.clone(),
        _ => preset(key),
    };
    let base = if base.secondary.is_empty() {
        let mut b = base;
        let seed = b.seed.clone().unwrap_or_else(|| b.primary.clone());
        b.secondary = scheme_from_seed(&seed, &b.label.clone(), false, Contrast::Standard, true).secondary;
        b
    } else {
        base
    };
    match theme {
        None => base,
        Some(t) if !t.dark && t.contrast != "medium" && t.contrast != "high" => base,
        Some(t) => {
            let seed = base.seed.clone().unwrap_or_else(|| base.primary.clone());
            let keep = base.key != "custom";
            let mut out = scheme_from_seed(&seed, &base.label.clone(), t.dark, Contrast::parse(&t.contrast), keep);
            out.key = base.key.clone();
            out
        }
    }
}

impl Palette {
    /// A colour role by token name, as the canvas spells them (`surfaceContainerHigh`, `onPrimary`…).
    pub fn role(&self, token: &str) -> Option<&str> {
        let v = match token {
            "primary" => &self.primary,
            "onPrimary" => &self.on_primary,
            "primaryContainer" => &self.primary_container,
            "onPrimaryContainer" => &self.on_primary_container,
            "inversePrimary" => &self.inverse_primary,
            "secondary" => &self.secondary,
            "secondaryContainer" => &self.secondary_container,
            "onSecondaryContainer" => &self.on_secondary_container,
            "tertiaryContainer" => &self.tertiary_container,
            "onTertiaryContainer" => &self.on_tertiary_container,
            "surface" => &self.surface,
            "surfaceContainerLow" => &self.surface_container_low,
            "surfaceContainer" => &self.surface_container,
            "surfaceContainerHigh" => &self.surface_container_high,
            "surfaceContainerHighest" => &self.surface_container_highest,
            "onSurface" => &self.on_surface,
            "onSurfaceVariant" => &self.on_surface_variant,
            "outline" => &self.outline,
            "outlineVariant" => &self.outline_variant,
            "inverseSurface" => &self.inverse_surface,
            "inverseOnSurface" => &self.inverse_on_surface,
            "error" => &self.error,
            "onError" => &self.on_error,
            "errorContainer" => &self.error_container,
            "onErrorContainer" => &self.on_error_container,
            _ => return None,
        };
        Some(v.as_str())
    }

    /// The colour that reads on `token`: `onToken` in `tokens.ts`.
    pub fn on_role(&self, token: &str) -> &str {
        match token {
            "primary" => &self.on_primary,
            "primaryContainer" => &self.on_primary_container,
            "secondaryContainer" => &self.on_secondary_container,
            "tertiaryContainer" => &self.on_tertiary_container,
            "inverseSurface" => &self.inverse_on_surface,
            "error" => &self.on_error,
            "errorContainer" => &self.on_error_container,
            _ => &self.on_surface,
        }
    }
}

/// WCAG relative luminance of an opaque sRGB colour.
pub fn luminance(hex: &str) -> f64 {
    let (r, g, b) = hex_to_rgb(hex).unwrap_or((0.0, 0.0, 0.0));
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

pub fn contrast_ratio(a: &str, b: &str) -> f64 {
    let x = luminance(a);
    let y = luminance(b);
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Readable text colour for an arbitrary background: the same hue at tone 10 or 100.
pub fn on_color_for(hex: &str) -> String {
    let Some((r, g, b)) = hex_to_rgb(hex) else {
        return String::from("#000000");
    };
    let lch = lab_to_lch(rgb_to_lab(r, g, b));
    if lch.l > 60.0 {
        tone(10.0, lch.c.min(30.0), lch.h)
    } else {
        tone(100.0, 0.0, lch.h)
    }
}

/// A hex colour as FigCraft wants it (`#RRGGBB`), or `None` when the text is not one.
pub fn normalise_hex(hex: &str) -> Option<String> {
    let t = hex.trim();
    let rgb = hex_to_rgb(t)?;
    Some(rgb_to_hex(rgb.0, rgb.1, rgb.2))
}

/// Blend `over` onto `under` at `alpha` (0..1), both `#RRGGBB`.
pub fn blend(over: &str, under: &str, alpha: f64) -> String {
    let (Some(a), Some(b)) = (hex_to_rgb(over), hex_to_rgb(under)) else {
        return String::from(over);
    };
    let t = alpha.clamp(0.0, 1.0);
    rgb_to_hex(
        a.0 * t + b.0 * (1.0 - t),
        a.1 * t + b.1 * (1.0 - t),
        a.2 * t + b.2 * (1.0 - t),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_match_the_canvas() {
        let p = preset("purple");
        assert_eq!(p.primary, "#6750A4");
        assert_eq!(p.surface, "#FEF7FF");
        // `secondary` is generated from the preset's seed.
        assert!(p.secondary.starts_with('#'));
        assert_eq!(p.secondary.len(), 7);
    }

    #[test]
    fn a_generated_scheme_is_stable() {
        let light = scheme_from_seed("#6750A4", "Custom", false, Contrast::Standard, false);
        assert_eq!(light.primary, "#6750A4");
        let dark = scheme_from_seed("#6750A4", "Custom", true, Contrast::Standard, false);
        assert_ne!(light.surface, dark.surface);
        assert!(luminance(&dark.surface) < luminance(&light.surface));
    }

    #[test]
    fn contrast_reads_text_on_a_surface() {
        assert!(contrast_ratio("#000000", "#FFFFFF") > 20.0);
        assert!(contrast_ratio("#6750A4", "#FFFFFF") > 4.5);
    }
}
