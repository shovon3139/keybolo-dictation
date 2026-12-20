//! General's appearance section: the dark/light mode segment and the theme
//! gallery, each tile showing its style's colours and switching the window
//! to it at once - under the two stadium cards that lead the design's page.

use rune::color::hex;

use super::*;
use crate::app_settings::{AppearanceStyle, AppearanceTheme};

/// The pair of stadium cards the design opens General with: dictation ready
/// anywhere with the keys that start it, and dropping a file to transcribe.
pub(super) fn heroes(ui: &Ui, p: Paint) -> El {
    let c = &p.k.c;
    let model = crate::transcription::models::definition(ui.settings.transcription.model);
    let keys =
        crate::rune_ui::settings::binding(&ui.settings, crate::rune_ui::ShortcutTarget::Dictation)
            .map(|binding| binding.keycaps())
            .unwrap_or_default();
    let bars = row().key("bars").h(24.0).gap(4.0).center_y().children(
        [12.0, 22.0, 16.0, 26.0].into_iter().enumerate().map(|(i, height)| {
            el().key(format!("bar{i}"))
                .w(4.0)
                .h(height)
                .radius(2.0)
                .fill(c.icon_accent)
        }),
    );
    let ready = stadium(p, "hero-ready")
        .child(
            row()
                .key("top")
                .justify_between()
                .center_y()
                .child(
                    text(model.name.as_ref().to_uppercase())
                        .key("model")
                        .font(p.k.ty.mono)
                        .color(p.muted()),
                )
                .child(bars),
        )
        .child(
            text(tr("Ready anywhere"))
                .key("title")
                .font(HERO_TITLE)
                .color(p.text()),
        )
        .child(
            row()
                .key("bottom")
                .justify_between()
                .gap(10.0)
                .center_y()
                .child(
                    row()
                        .key("hint")
                        .gap(6.0)
                        .center_y()
                        .flex_wrap()
                        .child(
                            text(tr("Hold or double-tap"))
                                .font(p.k.ty.small)
                                .color(p.muted()),
                        )
                        .children(keys.into_iter().map(|cap| {
                            controls::keycap(p, 0, &cap, controls::KeySize::Small, false)
                        }))
                        .child(
                            text(tr("Pastes at cursor"))
                                .font(p.k.ty.small)
                                .color(p.muted()),
                        ),
                )
                // The last dictation's own time, when there was one.
                .children(
                    ui.history
                        .entries
                        .first()
                        .filter(|entry| entry.total_ms > 0)
                        .map(|entry| {
                            crate::rune_ui::dot_matrix::readout(
                                p,
                                &entry.total_ms.to_string(),
                                "ms",
                            )
                        }),
                ),
        );
    let drop = stadium(p, "hero-drop")
        .role("button")
        .label(tr("Drop an audio file"))
        .hover(c.hover)
        .press(c.pressed)
        .focusable(true)
        .focus_ring(2.0, -2.0, c.border_focus)
        .on_press(|ui: &mut Ui| crate::rune_ui::drop_transcribe::choose(ui))
        .child(
            text(tr("DROP & TRANSCRIBE"))
                .key("label")
                .font(p.k.ty.mono)
                .color(p.muted()),
        )
        .child(
            text(tr("Drop an audio file"))
                .key("title")
                .font(HERO_SUBJECT)
                .color(p.text()),
        )
        .child(
            text(tr("Transcribe .wav, .mp3, or .m4a locally."))
                .key("hint")
                .font(p.k.ty.small)
                .color(p.muted()),
        );
    row()
        .key("stadium-grid")
        .gap(16.0)
        .children([ready.grow(1.25), drop.grow(1.0)])
}

/// One stadium card: the design's tall frost gradient, its corner the
/// window's roundest.
fn stadium(p: Paint, key: &str) -> El {
    let c = &p.k.c;
    col()
        .key(key)
        .min_h(172.0)
        .grow(1.0)
        .px(24.0)
        .py(22.0)
        .gap(10.0)
        .justify_between()
        .radius(32.0)
        .gradient(c.bg_accent.alpha(0.32), c.bg_base)
        .border(p.hair, c.border_base)
}

/// The stadium card's headline and the drop card's subject.
const HERO_TITLE: rune::TextStyle = rune::TextStyle::new(23.0, 700.0).tracking(-0.7);
const HERO_SUBJECT: rune::TextStyle = rune::TextStyle::new(17.0, 700.0);

/// The whole section: its heading, the mode row, and the eight themes.
pub(super) fn section(ui: &Ui, p: Paint) -> El {
    col()
        .key("appearance")
        .gap(8.0)
        .child(
            p.section_header(
                tr("Appearance & Themes"),
                text(tr("All themes include Dark & Light"))
                    .font(p.k.ty.small)
                    .color(p.faint()),
            ),
        )
        .child(
            controls::card_surface(p, "appearance-card")
                .child(mode_row(ui, p).px(18.0).py(13.0))
                .child(el().h(p.hair).fill(p.k.c.border_weak))
                .child(gallery(ui, p).px(16.0).pt(14.0).pb(16.0)),
        )
}

/// Dark, Light, or System, the same choice Labs › Appearance saves. Drawn as
/// keybolo's own pills: the kit's segmented control competes with the
/// settings search's focus hand-off, so it stays out of this page.
fn mode_row(ui: &Ui, p: Paint) -> El {
    let saved = if !ui.settings.labs.appearance {
        2
    } else {
        match ui.settings.labs.appearance_theme {
            AppearanceTheme::Dark => 0,
            AppearanceTheme::Light => 1,
            AppearanceTheme::System => 2,
        }
    };
    let choices = [
        (
            "appearance-mode-dark",
            tr("Dark"),
            Some(AppearanceTheme::Dark),
        ),
        (
            "appearance-mode-light",
            tr("Light"),
            Some(AppearanceTheme::Light),
        ),
        ("appearance-mode-system", tr("System"), None),
    ];
    row()
        .key("appearance-mode")
        .gap(12.0)
        .center_y()
        .justify_between()
        .child(
            col()
                .key("copy")
                .gap(2.0)
                .shrink()
                .child(
                    text(tr("Appearance mode"))
                        .key("label")
                        .font(p.row_title())
                        .color(p.text()),
                )
                .child(
                    text(tr("Switch between Dark, Light, or System"))
                        .key("desc")
                        .font(p.k.ty.small)
                        .color(p.muted()),
                ),
        )
        .child(
            row()
                .key("appearance-mode-pick")
                .px(3.0)
                .py(3.0)
                .gap(2.0)
                .center_y()
                .radius(999.0)
                .fill(p.k.c.surface_base)
                .border(p.hair, p.k.c.border_muted)
                .children(
                    choices
                        .into_iter()
                        .enumerate()
                        .map(|(index, (key, label, theme))| {
                            let selected = index == saved;
                            row()
                                .key(key)
                                .role("radio")
                                .checked(selected)
                                .label(label)
                                .h(26.0)
                                .px(12.0)
                                .center_y()
                                .radius(999.0)
                                .fill(if selected {
                                    p.k.c.bg_contrast
                                } else {
                                    rune::Color::TRANSPARENT
                                })
                                .hover(p.k.c.hover)
                                .press(p.k.c.pressed)
                                .focusable(true)
                                .focus_ring(2.0, -2.0, p.k.c.border_focus)
                                .on_press(move |ui: &mut Ui| match theme {
                                    Some(theme) => {
                                        ui.update(|settings| {
                                            settings.labs.appearance = true;
                                            settings.labs.appearance_theme = theme;
                                        });
                                    }
                                    None => {
                                        ui.update(|settings| settings.labs.appearance = false);
                                    }
                                })
                                .child(text(label).font(p.k.ty.small_medium).color(if selected {
                                    p.k.c.text_contrast
                                } else {
                                    p.muted()
                                }))
                        }),
                ),
        )
}

/// The eight themes in the design's four columns: two rows of four, each
/// tile sharing its row equally.
fn gallery(ui: &Ui, p: Paint) -> El {
    col()
        .key("theme-gallery")
        .gap(10.0)
        .children(AppearanceStyle::ALL.chunks(4).map(|chunk| {
            row()
                .gap(10.0)
                .children(chunk.iter().map(|style| tile(ui, p, *style).grow(1.0)))
        }))
}

fn tile(ui: &Ui, p: Paint, style: AppearanceStyle) -> El {
    let selected = ui.settings.appearance_style == style;
    let name = style.name();
    col()
        .key(format!("theme-{}", slug(style)))
        .role("button")
        .label(name)
        .grow(1.0)
        .min_w(150.0)
        .px(10.0)
        .py(10.0)
        .gap(6.0)
        .radius(p.k.radius.md)
        .fill(if selected {
            p.k.c.surface_raised_hover
        } else {
            p.k.c.surface_raised
        })
        .border(
            p.hair,
            if selected {
                p.k.c.border_strong
            } else {
                p.k.c.border_muted
            },
        )
        .hover(p.k.c.hover)
        .press(p.k.c.pressed)
        .focusable(true)
        .focus_ring(2.0, -2.0, p.k.c.border_focus)
        .on_press(move |ui: &mut Ui| {
            if ui.update(|settings| settings.appearance_style = style) {
                crate::rune_ui::theme::set_style(style);
            }
        })
        .child(swatch(p, style))
        .child(
            text(name)
                .key("name")
                .font(p.k.ty.small_medium)
                .color(p.text())
                .truncate(),
        )
        .child(
            text(style.hint())
                .key("hint")
                .font(p.k.ty.small)
                .color(p.faint())
                .wrap(),
        )
}

/// The tile's four-colour strip: background tints, the accent, and a surface.
fn swatch(p: Paint, style: AppearanceStyle) -> El {
    row()
        .key("swatch")
        .h(18.0)
        .radius(p.k.radius.sm)
        .clip_soft(0.0)
        .border(p.hair, p.k.c.border_muted)
        .children(style.swatch().map(|value| {
            el().h_full()
                .grow(1.0)
                .fill(hex(value).expect("a swatch colour"))
        }))
}

/// The style's name as a key: lowercase letters and digits, dashes between.
fn slug(style: AppearanceStyle) -> String {
    style
        .name()
        .chars()
        .filter_map(|c| {
            if c.is_ascii_alphanumeric() {
                Some(c.to_ascii_lowercase())
            } else if c == ' ' || c == '&' {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}
