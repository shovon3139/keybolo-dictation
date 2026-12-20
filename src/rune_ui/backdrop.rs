//! The design's atmospheric backdrop: two soft bloom spheres behind the
//! window's content and the frost grain over them. Both paint under the
//! titlebar and workspace, which sit on top with their own surfaces.

use std::sync::OnceLock;

use rune::{Color, El, Pixels, el};

use super::controls::Paint;
use super::theme;

/// The grain tile: 180 square points of deterministic noise, its alpha the
/// only channel that shows through a tint.
fn noise() -> &'static Pixels {
    static GRAIN: OnceLock<Pixels> = OnceLock::new();
    GRAIN.get_or_init(|| {
        let side = 180u32;
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut rgba = Vec::with_capacity((side * side * 4) as usize);
        for _ in 0..side * side {
            // xorshift64: the same grain every run and every platform.
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            rgba.extend_from_slice(&[255, 255, 255, (seed >> 32) as u8]);
        }
        Pixels::from_rgba(side, side, rgba)
    })
}

/// The grain over the window, at the current theme's opacity: white flecks on
/// a dark theme, black on a light one. Nothing for the themes without grain.
pub(super) fn grain(p: Paint) -> Option<El> {
    let opacity = theme::grain_opacity();
    if opacity <= 0.0 {
        return None;
    }
    let ink = if p.k.dark { Color::WHITE } else { Color::BLACK };
    Some(
        el().key("grain")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .pixels_tile(noise(), [180.0, 180.0])
            .pixels_tint(ink.alpha(opacity))
            .a11y_hidden(),
    )
}

/// The two bloom spheres the design layers under everything: a large glow at
/// the window's top right and a second at the bottom left, both heavily
/// blurred in the theme's accent.
pub(super) fn blooms(p: Paint) -> Vec<El> {
    use crate::app_settings::AppearanceStyle;
    let style = theme::style();
    if matches!(style, AppearanceStyle::Cartoon | AppearanceStyle::Nothing)
        || (!p.k.dark && matches!(style, AppearanceStyle::Retro80 | AppearanceStyle::Xp))
    {
        return Vec::new();
    }
    let accent = p.k.c.bg_accent;
    let warm = p.k.c.icon_accent;
    [
        (
            "bloom-1",
            500.0,
            400.0,
            (None, Some(-140.0), Some(-80.0), None),
            accent.alpha(if p.k.dark { 0.30 } else { 0.24 }),
        ),
        (
            "bloom-2",
            420.0,
            360.0,
            (Some(160.0), None, None, Some(-160.0)),
            warm.alpha(if p.k.dark { 0.18 } else { 0.16 }),
        ),
    ]
    .into_iter()
    .map(|(key, w, h, (left, top, right, bottom), fill)| {
        el().key(key)
            .pin(left, top, right, bottom)
            .size(w, h)
            .radius(w.min(h) / 2.0)
            .fill(fill)
            // CSS `filter: blur(105px)` is a 105 pt radius, about half as
            // much again as a Gaussian sigma.
            .blur(52.0)
            .a11y_hidden()
    })
    .collect()
}
