//! keybolo's looks: the Rune kit under each of the eight themes General ›
//! Appearance offers, in dark and light.
//!
//! Every view keeps reading the same kit tokens it always did; this layer
//! repaints them, so the whole app changes face without touching its screens.
//! Type, motion, glyphs and component metrics stay the kit's.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use rune::{Color, Shadow, color::hex};
use rune_kit::{Kit, PaletteSeed};

use crate::app_settings::AppearanceStyle;

/// How many styles [`AppearanceStyle::ALL`] has, for the caches keyed by one.
pub(crate) const STYLE_COUNT: usize = AppearanceStyle::ALL.len();

/// The style every kit is built in; set from settings at startup and whenever
/// the gallery picks another.
static STYLE: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn set_style(style: AppearanceStyle) {
    STYLE.store(index(style), Ordering::Relaxed);
}

pub(crate) fn style() -> AppearanceStyle {
    AppearanceStyle::at(STYLE.load(Ordering::Relaxed))
}

/// The current style's place in [`AppearanceStyle::ALL`], for caches keyed by
/// style elsewhere.
pub(crate) fn style_index() -> usize {
    index(style())
}

fn index(style: AppearanceStyle) -> usize {
    AppearanceStyle::ALL
        .iter()
        .position(|candidate| *candidate == style)
        .unwrap_or(0)
}

/// The width of a hairline border, per style: the ink-drawn themes outline
/// thicker, as the design draws them.
pub(crate) fn border_width() -> f32 {
    match style() {
        AppearanceStyle::Cartoon => 2.0,
        AppearanceStyle::Retro80 => 1.5,
        _ => 1.0,
    }
}

/// The frost grain over the window, per style: the design's opacities. The
/// hardware and ink themes have none.
pub(crate) fn grain_opacity() -> f32 {
    match style() {
        AppearanceStyle::Signature => 0.055,
        AppearanceStyle::Glass => 0.04,
        AppearanceStyle::Apple => 0.01,
        AppearanceStyle::Retro80 => 0.08,
        AppearanceStyle::Xp | AppearanceStyle::Cartoon => 0.0,
        AppearanceStyle::Nothing => 0.02,
        AppearanceStyle::Alena => 0.045,
    }
}

/// keybolo's kit for `dark` in the current style, built once per pair.
pub(crate) fn keybolo(dark: bool) -> &'static Kit {
    static KITS: [[OnceLock<Kit>; 2]; STYLE_COUNT] =
        [const { [const { OnceLock::new() }; 2] }; STYLE_COUNT];
    KITS[index(style())][usize::from(dark)].get_or_init(|| build(style(), dark))
}

fn color(value: &str) -> Color {
    hex(value).expect("a keybolo brand colour")
}

/// Everything one style changes in one appearance. The rest of the palette
/// is derived from the three seed colours, so contrast floors still hold.
struct Look {
    /// The window's background, and the seed it derives surfaces from.
    bg: &'static str,
    /// The sidebar, one step off the window.
    deep: &'static str,
    /// A card's surface.
    surface: &'static str,
    /// A card under the pointer.
    hover: Color,
    /// Opaque surfaces: sheets, popovers, raised rows.
    solid: &'static str,
    /// The main text colour, and the seed's foreground.
    fg: &'static str,
    muted: Color,
    faint: Color,
    border: Color,
    border_strong: Color,
    /// Fills that carry the style's one light.
    accent: &'static str,
    /// Accent-coloured text and icons, legible on the background.
    accent_text: &'static str,
    accent_icon: &'static str,
    /// The one main action's fill and its ink.
    cta: &'static str,
    cta_ink: &'static str,
    /// The dark (or light) capsule the title bar and chips wear.
    capsule: &'static str,
    capsule_ink: &'static str,
}

fn look(style: AppearanceStyle, dark: bool) -> Look {
    match (style, dark) {
        (AppearanceStyle::Signature, true) => Look {
            bg: "#07090F",
            deep: "#0A0D16",
            surface: "#101522",
            hover: color("#161D30").alpha(0.9),
            solid: "#0D111C",
            fg: "#F4F7FF",
            muted: color("#DCE6FF").alpha(0.64),
            faint: color("#C3D2F5").alpha(0.42),
            border: Color::WHITE.alpha(0.09),
            border_strong: color("#38B6FF").alpha(0.40),
            accent: "#008CFF",
            accent_text: "#38B6FF",
            accent_icon: "#38B6FF",
            cta: "#008CFF",
            cta_ink: "#FFFFFF",
            capsule: "#0B0F1A",
            capsule_ink: "#F3F7FF",
        },
        (AppearanceStyle::Signature, false) => Look {
            bg: "#F7F6F3",
            deep: "#F2F0EB",
            surface: "#FFFFFF",
            hover: Color::WHITE,
            solid: "#FFFFFF",
            fg: "#0E0E12",
            muted: color("#0E0E12").alpha(0.62),
            faint: color("#0E0E12").alpha(0.42),
            border: color("#0F0F14").alpha(0.10),
            border_strong: color("#FF5C1A").alpha(0.45),
            accent: "#FF5C1A",
            accent_text: "#C2410C",
            accent_icon: "#E04A0D",
            cta: "#0E0E11",
            cta_ink: "#FFFFFF",
            capsule: "#0E0E11",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Glass, true) => Look {
            bg: "#0A0F1C",
            deep: "#10172A",
            surface: "#141A28",
            hover: color("#FFFFFF").alpha(0.11),
            solid: "#141B2E",
            fg: "#F8FBFF",
            muted: color("#EBF4FF").alpha(0.74),
            faint: color("#D7E6FF").alpha(0.48),
            border: Color::WHITE.alpha(0.18),
            border_strong: Color::WHITE.alpha(0.42),
            accent: "#7DD3FC",
            accent_text: "#BAE6FD",
            accent_icon: "#BAE6FD",
            cta: "#ECF7FF",
            cta_ink: "#0B101D",
            capsule: "#2A3448",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Glass, false) => Look {
            bg: "#EEECE8",
            deep: "#F2F1EE",
            surface: "#F6F5F3",
            hover: color("#FFFFFF").alpha(0.95),
            solid: "#FFFFFF",
            fg: "#101720",
            muted: color("#101720").alpha(0.68),
            faint: color("#101720").alpha(0.46),
            border: color("#8A8578").alpha(0.22),
            border_strong: color("#FFFFFF").alpha(0.98),
            accent: "#0F766E",
            accent_text: "#0F766E",
            accent_icon: "#14B8A6",
            cta: "#101720",
            cta_ink: "#FFFFFF",
            capsule: "#121822",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Apple, true) => Look {
            bg: "#1C1C1E",
            deep: "#242426",
            surface: "#2C2C2E",
            hover: color("#3A3A3C").alpha(0.9),
            solid: "#2C2C2E",
            fg: "#FFFFFF",
            muted: color("#EBEBF5").alpha(0.65),
            faint: color("#EBEBF5").alpha(0.40),
            border: Color::WHITE.alpha(0.11),
            border_strong: color("#0A84FF").alpha(0.55),
            accent: "#0A84FF",
            accent_text: "#409CFF",
            accent_icon: "#409CFF",
            cta: "#0A84FF",
            cta_ink: "#FFFFFF",
            capsule: "#0A84FF",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Apple, false) => Look {
            bg: "#F6F6F8",
            deep: "#EEEEF2",
            surface: "#FFFFFF",
            hover: Color::WHITE,
            solid: "#FFFFFF",
            fg: "#1C1C1E",
            muted: color("#3C3C43").alpha(0.65),
            faint: color("#3C3C43").alpha(0.42),
            border: Color::BLACK.alpha(0.08),
            border_strong: color("#007AFF").alpha(0.45),
            accent: "#007AFF",
            accent_text: "#007AFF",
            accent_icon: "#0A84FF",
            cta: "#007AFF",
            cta_ink: "#FFFFFF",
            capsule: "#007AFF",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Retro80, true) => Look {
            bg: "#0B1110",
            deep: "#080D0C",
            surface: "#0F1715",
            hover: color("#14221F").alpha(0.95),
            solid: "#0F1715",
            fg: "#D8FFF8",
            muted: color("#B4F5EB").alpha(0.72),
            faint: color("#8CDCCD").alpha(0.48),
            border: color("#00F5D4").alpha(0.28),
            border_strong: color("#00F5D4"),
            accent: "#00F5D4",
            accent_text: "#72EFDD",
            accent_icon: "#72EFDD",
            cta: "#FF9F1C",
            cta_ink: "#0B0E0D",
            capsule: "#00F5D4",
            capsule_ink: "#06100E",
        },
        (AppearanceStyle::Retro80, false) => Look {
            bg: "#EDE6D6",
            deep: "#E3DBC8",
            surface: "#F5EFE2",
            hover: color("#FBF7EE").alpha(0.95),
            solid: "#F7F2E7",
            fg: "#1A1F24",
            muted: color("#1A1F24").alpha(0.72),
            faint: color("#1A1F24").alpha(0.48),
            border: color("#1E242B").alpha(0.26),
            border_strong: color("#D94E1F"),
            accent: "#D94E1F",
            accent_text: "#B03A12",
            accent_icon: "#D94E1F",
            cta: "#D94E1F",
            cta_ink: "#FFFFFF",
            capsule: "#1E242B",
            capsule_ink: "#F5EFE2",
        },
        (AppearanceStyle::Xp, true) => Look {
            bg: "#1E2026",
            deep: "#17191F",
            surface: "#272A33",
            hover: color("#303440").alpha(0.95),
            solid: "#272A33",
            fg: "#F3F4F6",
            muted: color("#B4B9C5").alpha(0.95),
            faint: color("#7D8392").alpha(0.95),
            border: color("#383C48"),
            border_strong: color("#E56E24"),
            accent: "#E56E24",
            accent_text: "#FF8E47",
            accent_icon: "#FF8E47",
            cta: "#E56E24",
            cta_ink: "#FFFFFF",
            capsule: "#E56E24",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Xp, false) => Look {
            bg: "#ECE9D8",
            // The design's sidebar is a saturated Luna-blue gradient with
            // white text; the app's sidebar shares the main text colour, so
            // it wears a pale Luna blue instead and stays readable.
            deep: "#DCE4F6",
            surface: "#FFFFFF",
            hover: color("#F5F7FC").alpha(0.95),
            solid: "#FFFFFF",
            fg: "#0B162C",
            muted: color("#3A4A66").alpha(0.95),
            faint: color("#64748B").alpha(0.95),
            border: color("#9EB3D6"),
            border_strong: color("#0B5BD3"),
            accent: "#0B5BD3",
            accent_text: "#0B5BD3",
            accent_icon: "#3C8DF7",
            cta: "#3B9C33",
            cta_ink: "#FFFFFF",
            capsule: "#3B9C33",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Cartoon, true) => Look {
            bg: "#1F1D2E",
            deep: "#191724",
            surface: "#26233A",
            hover: color("#2F2C47").alpha(0.95),
            solid: "#26233A",
            fg: "#FAF4ED",
            muted: color("#E0DEF4").alpha(0.85),
            faint: color("#908CAA").alpha(0.95),
            border: color("#F6C177"),
            border_strong: color("#EB6F92"),
            accent: "#EB6F92",
            accent_text: "#F6C177",
            accent_icon: "#F6C177",
            cta: "#EB6F92",
            cta_ink: "#191724",
            capsule: "#F6C177",
            capsule_ink: "#191724",
        },
        (AppearanceStyle::Cartoon, false) => Look {
            bg: "#FFFDF5",
            deep: "#FFF6DA",
            surface: "#FFFFFF",
            hover: color("#FFF9E6").alpha(0.95),
            solid: "#FFFFFF",
            fg: "#111111",
            muted: color("#3D3D3D").alpha(0.95),
            faint: color("#666666").alpha(0.95),
            border: color("#111111"),
            border_strong: color("#111111"),
            accent: "#FF5E57",
            accent_text: "#E23B34",
            accent_icon: "#FF5E57",
            cta: "#FF5E57",
            cta_ink: "#FFFFFF",
            capsule: "#111111",
            capsule_ink: "#FFEAA7",
        },
        (AppearanceStyle::Nothing, true) => Look {
            bg: "#050505",
            deep: "#080808",
            surface: "#0D0D0D",
            hover: color("#141414").alpha(0.95),
            solid: "#111111",
            fg: "#FFFFFF",
            muted: Color::WHITE.alpha(0.64),
            faint: Color::WHITE.alpha(0.40),
            border: Color::WHITE.alpha(0.15),
            border_strong: color("#D71921"),
            accent: "#D71921",
            accent_text: "#FF2E38",
            accent_icon: "#FF2E38",
            cta: "#FFFFFF",
            cta_ink: "#000000",
            capsule: "#D71921",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Nothing, false) => Look {
            bg: "#F2F2EF",
            deep: "#EAEAE6",
            surface: "#FFFFFF",
            hover: color("#FAFAF8").alpha(0.95),
            solid: "#FFFFFF",
            fg: "#0A0A0A",
            muted: color("#0A0A0A").alpha(0.62),
            faint: color("#0A0A0A").alpha(0.42),
            border: Color::BLACK.alpha(0.12),
            border_strong: color("#D71921"),
            accent: "#D71921",
            accent_text: "#D71921",
            accent_icon: "#D71921",
            cta: "#0A0A0A",
            cta_ink: "#FFFFFF",
            capsule: "#D71921",
            capsule_ink: "#FFFFFF",
        },
        (AppearanceStyle::Alena, true) => Look {
            bg: "#1A111D",
            deep: "#150E18",
            surface: "#241828",
            hover: color("#2E2033").alpha(0.95),
            solid: "#241828",
            fg: "#FDF4F0",
            muted: color("#FDF4F0").alpha(0.65),
            faint: color("#FDF4F0").alpha(0.42),
            border: color("#FFD7C8").alpha(0.11),
            border_strong: color("#F59E72").alpha(0.42),
            accent: "#F59E72",
            accent_text: "#FDB997",
            accent_icon: "#FDB997",
            cta: "#F59E72",
            cta_ink: "#1C1018",
            capsule: "#F59E72",
            capsule_ink: "#1C1018",
        },
        (AppearanceStyle::Alena, false) => Look {
            bg: "#FAF4EE",
            deep: "#F6EFE8",
            surface: "#FDFAF7",
            hover: color("#FFFFFF").alpha(0.95),
            solid: "#FFFFFF",
            fg: "#2B1D19",
            muted: color("#2B1D19").alpha(0.66),
            faint: color("#2B1D19").alpha(0.44),
            border: color("#784838").alpha(0.16),
            border_strong: color("#C24127").alpha(0.38),
            accent: "#C24127",
            accent_text: "#C24127",
            accent_icon: "#EA6B4F",
            cta: "#C24127",
            cta_ink: "#FFFFFF",
            capsule: "#C24127",
            capsule_ink: "#FFFFFF",
        },
    }
}

/// Corner radii from tightest to roundest, per style: the design's row,
/// card, panel and window corners mapped onto the kit's scale.
fn radii(style: AppearanceStyle) -> [f32; 5] {
    match style {
        AppearanceStyle::Signature | AppearanceStyle::Glass | AppearanceStyle::Alena => {
            [5.0, 9.0, 13.0, 20.0, 28.0]
        }
        AppearanceStyle::Apple => [4.0, 7.0, 10.0, 15.0, 20.0],
        AppearanceStyle::Retro80 => [2.0, 4.0, 6.0, 8.0, 10.0],
        AppearanceStyle::Xp => [3.0, 5.0, 8.0, 10.0, 13.0],
        AppearanceStyle::Cartoon => [5.0, 8.0, 12.0, 16.0, 22.0],
        AppearanceStyle::Nothing => [4.0, 8.0, 12.0, 18.0, 24.0],
    }
}

fn build(style: AppearanceStyle, dark: bool) -> Kit {
    let mut kit = rune_theme_opencode::kit(dark).clone();
    let l = look(style, dark);
    let seed = PaletteSeed {
        bg: color(l.bg),
        fg: color(l.fg),
        accent: color(l.accent),
    };
    // Derive every semantic token from three brand colours: the derivation
    // holds text to contrast floors on each surface it makes.
    kit.c = Kit::from_palette(seed).c;
    let c = &mut kit.c;
    c.page = color(l.bg);
    c.bg_base = color(l.bg);
    c.bg_deep = color(l.deep);
    c.layer_01 = color(l.surface);
    c.surface_base = color(l.surface);
    c.surface_weak = color(l.deep);
    c.surface_raised = color(l.solid);
    c.surface_raised_base = color(l.solid);
    c.surface_raised_hover = color(l.solid);
    c.surface_hover = l.hover;
    c.text_base = color(l.fg);
    c.text_muted = l.muted;
    c.text_faint = l.faint;
    c.icon_base = color(l.fg);
    c.icon_muted = l.muted;
    c.icon_faint = l.faint;
    c.border_muted = l.border.alpha(l.border.a.min(0.07));
    c.border_base = l.border;
    c.border_strong = l.border_strong;
    c.border_focus = color(l.accent_icon);
    c.text_accent = color(l.accent_text);
    c.icon_accent = color(l.accent_icon);
    c.bg_accent = color(l.accent);
    c.bg_icon_button_contrast = color(l.cta);
    c.submit_fg = color(l.cta_ink);
    c.submit_icon = color(l.cta_ink);
    c.bg_contrast = color(l.capsule);
    c.text_contrast = color(l.capsule_ink);
    c.icon_contrast = color(l.capsule_ink);
    c.contrast_hover = color(l.bg).alpha(0.10);
    c.contrast_pressed = color(l.bg).alpha(0.20);
    // The hover and press washes take the accent, as the design's do.
    c.hover = color(l.accent).alpha(if dark { 0.10 } else { 0.07 });
    c.pressed = color(l.accent).alpha(if dark { 0.17 } else { 0.12 });
    // Softer and rounder than the OpenCode kit: keybolo is glass, not a
    // terminal, and each style sets its own corners.
    let [xs, sm, md, lg, xl] = radii(style);
    kit.radius.xs = xs;
    kit.radius.sm = sm;
    kit.radius.md = md;
    kit.radius.lg = lg;
    kit.radius.xl = xl;
    typography(&mut kit, style);
    elevation(&mut kit, style, dark);
    kit
}

/// Each style's voice. The 1980s theme is hardware: every face is monospace.
/// Apple tightens its tracking the way Cupertino does; nothing else changes.
fn typography(kit: &mut Kit, style: AppearanceStyle) {
    match style {
        AppearanceStyle::Retro80 => {
            let ty = &mut kit.ty;
            ty.ui = ty.ui.mono();
            ty.ui_medium = ty.ui_medium.mono();
            ty.ui_compact = ty.ui_compact.mono();
            ty.small = ty.small.mono();
            ty.small_medium = ty.small_medium.mono();
            ty.body = ty.body.mono();
            ty.body_medium = ty.body_medium.mono();
            ty.text_small = ty.text_small.mono();
            ty.text_small_medium = ty.text_small_medium.mono();
            ty.text_xsmall = ty.text_xsmall.mono();
            ty.text_xsmall_medium = ty.text_xsmall_medium.mono();
        }
        AppearanceStyle::Apple => {
            let ty = &mut kit.ty;
            ty.ui = ty.ui.tracking(-0.15);
            ty.ui_medium = ty.ui_medium.tracking(-0.15);
            ty.body = ty.body.tracking(-0.1);
            ty.body_medium = ty.body_medium.tracking(-0.1);
        }
        _ => {}
    }
}

/// Each style's depth: hard offset shadows for the ink-drawn themes, glow or
/// bezel rings for the hardware ones, soft glass for the rest, and none at
/// all for Nothing.
fn elevation(kit: &mut Kit, style: AppearanceStyle, dark: bool) {
    let hard = |offset: f32, ink: Color| {
        vec![Shadow {
            x: offset,
            y: offset,
            blur: 0.0,
            spread: 0.0,
            color: ink,
            inset: false,
        }]
    };
    let soft = |y: f32, blur: f32, ink: Color| {
        vec![Shadow {
            x: 0.0,
            y,
            blur,
            spread: 0.0,
            color: ink,
            inset: false,
        }]
    };
    let e = &mut kit.elevation;
    match style {
        AppearanceStyle::Cartoon => {
            let ink = if dark {
                color("#0B0A10")
            } else {
                color("#111111")
            };
            e.raised = hard(4.0, ink);
            e.floating = hard(8.0, ink);
            e.overlay = hard(8.0, ink);
            e.elements = hard(4.0, ink);
            e.md = hard(4.0, ink);
            e.button_neutral = hard(3.0, ink);
        }
        AppearanceStyle::Nothing => {
            e.raised.clear();
            e.floating.clear();
            e.overlay.clear();
            e.elements.clear();
            e.md.clear();
            e.button_neutral.clear();
            e.button_contrast.clear();
            e.switch_off.clear();
            e.switch_on.clear();
        }
        AppearanceStyle::Retro80 if !dark => {
            let ink = color("#1A1F24").alpha(0.28);
            e.raised = hard(3.0, ink);
            e.elements = hard(3.0, ink);
            e.md = hard(3.0, ink);
        }
        AppearanceStyle::Retro80 => {
            let glow = color("#00F5D4").alpha(0.28);
            e.raised = soft(0.0, 18.0, glow);
            e.elements = soft(0.0, 14.0, glow);
        }
        AppearanceStyle::Glass => {
            let drop = Color::BLACK.alpha(if dark { 0.45 } else { 0.16 });
            let specular = Color::WHITE.alpha(if dark { 0.22 } else { 0.85 });
            let glass = vec![
                Shadow {
                    x: 0.0,
                    y: 10.0,
                    blur: 28.0,
                    spread: 0.0,
                    color: drop,
                    inset: false,
                },
                Shadow {
                    x: 0.0,
                    y: 1.0,
                    blur: 0.0,
                    spread: 0.0,
                    color: specular,
                    inset: true,
                },
            ];
            e.raised = glass.clone();
            e.elements = glass;
        }
        AppearanceStyle::Xp if !dark => {
            // The Luna window's blue bezel.
            e.floating = vec![Shadow {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: 3.0,
                color: color("#0054E3"),
                inset: false,
            }];
        }
        AppearanceStyle::Apple => {
            e.raised = soft(2.0, 8.0, Color::BLACK.alpha(if dark { 0.3 } else { 0.06 }));
        }
        AppearanceStyle::Alena => {
            e.raised = soft(
                8.0,
                24.0,
                color("#5F3728").alpha(if dark { 0.3 } else { 0.08 }),
            );
        }
        AppearanceStyle::Signature => {
            e.raised = soft(
                10.0,
                26.0,
                Color::BLACK.alpha(if dark { 0.45 } else { 0.07 }),
            );
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each of the eight styles builds its own kit in dark and light: no two
    /// share a window background, and every one carries an accent apart from
    /// it.
    #[test]
    fn every_style_builds_its_own_look_in_both_modes() {
        for dark in [false, true] {
            let mut seen = Vec::new();
            for style in AppearanceStyle::ALL {
                let kit = build(style, dark);
                assert!(
                    !seen.contains(&kit.c.bg_base),
                    "{style:?} repeats another style's background"
                );
                assert_ne!(kit.c.bg_accent, kit.c.bg_base, "{style:?} has no accent");
                seen.push(kit.c.bg_base);
            }
            assert_eq!(seen.len(), AppearanceStyle::ALL.len());
        }
    }

    /// A theme is more than its colours: each one also sets its corners, its
    /// depth, and (for the hardware theme) its typeface.
    #[test]
    fn styles_change_more_than_colour() {
        let cartoon = build(AppearanceStyle::Cartoon, false);
        let glass = build(AppearanceStyle::Glass, false);
        let nothing = build(AppearanceStyle::Nothing, false);
        let retro = build(AppearanceStyle::Retro80, false);
        // Ink outlines cast hard offsets; glass casts soft ones; Nothing none.
        assert_eq!(cartoon.elevation.raised[0].blur, 0.0);
        assert!(cartoon.elevation.raised[0].x > 0.0);
        assert!(glass.elevation.raised[0].blur > 0.0);
        assert!(nothing.elevation.raised.is_empty());
        // The 1980s theme is monospace throughout.
        assert_eq!(retro.ty.ui.family, rune::Family::Mono);
        assert_ne!(retro.ty.ui.family, glass.ty.ui.family);
        // Corners differ too.
        assert_ne!(retro.radius.xl, glass.radius.xl);
    }
}
