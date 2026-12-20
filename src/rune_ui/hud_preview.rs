//! The design's floating dictation HUD, previewed inside the window: what the
//! listener shows while it hears you, with the live microphone level and your
//! latest words.

use super::controls::Paint;
use super::*;

static HUD_ORB_ICON: Icon = Icon {
    name: "hex-hud-orb",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 2v3M12 19v3M4.93 4.93l2.12 2.12M16.95 16.95l2.12 2.12M2 12h3M19 12h3" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

static TRAY_ICON: Icon = Icon {
    name: "hex-tray-pop",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="16" rx="3" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M3 15h18" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};

/// The titlebar's right-side circular icon buttons: Preview HUD and Tray Quick Menu.
pub(super) fn titlebar_actions(ui: &Ui, p: Paint) -> El {
    let c = &p.k.c;
    let circle = |key: &'static str, label: &'static str, active: bool, glyph: &'static Icon| {
        row()
            .key(key)
            .role("button")
            .label(label)
            .size(32.0, 32.0)
            .center()
            .radius(16.0)
            .fill(if active { c.surface_raised_hover } else { c.surface_raised })
            .border(
                p.hair,
                if active { c.border_strong } else { c.border_muted },
            )
            .hover(c.hover)
            .press(c.pressed)
            .focusable(true)
            .focus_ring(2.0, -2.0, c.border_focus)
            .child(icon(glyph, 15.0).color(if active { c.text_base } else { p.muted() }))
    };
    row()
        .key("titlebar-actions")
        .gap(8.0)
        .center_y()
        .child(
            circle("titlebar-hud-btn", tr("Preview Floating HUD"), ui.hud_preview, &HUD_ORB_ICON)
                .on_press(|ui: &mut Ui| {
                    ui.hud_preview = !ui.hud_preview;
                    if ui.hud_preview {
                        ui.tray_preview = false;
                    }
                }),
        )
        .child(
            circle("titlebar-tray-btn", tr("Tray Quick Menu"), ui.tray_preview, &TRAY_ICON)
                .on_press(|ui: &mut Ui| {
                    ui.tray_preview = !ui.tray_preview;
                    if ui.tray_preview {
                        ui.hud_preview = false;
                    }
                }),
        )
}

/// The design's Tray Quick Menu popover, anchored to the bottom-right of the window.
pub(super) fn tray_popover(ui: &Ui, p: Paint) -> El {
    let c = &p.k.c;
    let running = ui.running();
    let model = crate::transcription::models::definition(ui.settings.transcription.model);
    let dictation_caps = super::settings::binding(&ui.settings, ShortcutTarget::Dictation)
        .map(|b| b.keycaps().join("+"))
        .unwrap_or_else(|| "Alt".into());
    let paste_caps = super::settings::binding(&ui.settings, ShortcutTarget::PasteLast)
        .map(|b| b.keycaps().join("+"))
        .unwrap_or_else(|| "Ctrl+Alt+V".into());
    #[cfg(hex_capture)]
    let capture_caps = ui.settings.capture.hotkey.keycaps().join("+");

    let tray_row = |key: &'static str, label: String, trailing: El| {
        row()
            .key(key)
            .role("button")
            .label(label.clone())
            .px(10.0)
            .py(8.0)
            .radius(10.0)
            .justify_between()
            .center_y()
            .hover(c.bg_accent.alpha(0.14))
            .press(c.pressed)
            .focusable(true)
            .focus_ring(2.0, -2.0, c.border_focus)
            .child(text(label).font(p.k.ty.small_medium).color(p.text()))
            .child(trailing)
    };

    let kbd = |text_str: String| {
        text(text_str)
            .font(p.k.ty.mono)
            .color(p.text())
            .px(8.0)
            .py(3.0)
            .radius(8.0)
            .fill(c.surface_base)
            .border(p.hair, c.border_muted)
    };

    col()
        .key("tray-popover")
        .w(270.0)
        .px(12.0)
        .py(12.0)
        .gap(2.0)
        .radius(20.0)
        .fill(c.surface_raised)
        .border(p.hair, c.border_base)
        .child(
            row()
                .key("tray-head")
                .px(8.0)
                .pt(4.0)
                .pb(10.0)
                .justify_between()
                .center_y()
                .child(text("keybolo tray").font(p.k.ty.small_medium).color(p.text()))
                .child(
                    el().size(7.0, 7.0)
                        .radius(3.5)
                        .fill(if running { c.icon_accent } else { c.text_faint }),
                ),
        )
        .child(el().key("tray-rule").h(p.hair).fill(c.border_weak).mb(4.0))
        .child(
            tray_row(
                "tray-dictate",
                if running { tr("Pause Dictation").into() } else { tr("Start Dictation").into() },
                kbd(dictation_caps),
            )
            .on_press(move |ui: &mut Ui| {
                use crate::desktop::host::DesktopAction;
                ui.send(Request::Desktop(if running {
                    DesktopAction::StopListening
                } else {
                    DesktopAction::StartListening
                }));
                ui.tray_preview = false;
            }),
        )
        .children({
            #[cfg(hex_capture)]
            {
                Some(
                    tray_row("tray-annotate", tr("Scrawl Capture").into(), kbd(capture_caps))
                        .on_press(|ui: &mut Ui, tx: &mut Tx| {
                            ui.select_pane(Pane::Annotate, tx);
                            ui.tray_preview = false;
                        }),
                )
            }
            #[cfg(not(hex_capture))]
            {
                None::<El>
            }
        })
        .child(
            tray_row("tray-paste-last", "Paste Picker".into(), kbd(paste_caps))
                .on_press(|ui: &mut Ui| {
                    ui.open_modal(Modal::PastePicker);
                    ui.tray_preview = false;
                }),
        )
        .child(
            tray_row(
                "tray-model",
                format!("Model: {}", model.name),
                text("›").font(p.k.ty.small).color(p.muted()),
            )
            .on_press(|ui: &mut Ui, tx: &mut Tx| {
                ui.select_pane(Pane::Models, tx);
                ui.tray_preview = false;
            }),
        )
        .child(
            row()
                .key("tray-quit")
                .role("button")
                .label(tr("Quit keybolo"))
                .px(10.0)
                .py(8.0)
                .radius(10.0)
                .hover(c.bg_accent.alpha(0.14))
                .press(c.pressed)
                .focusable(true)
                .focus_ring(2.0, -2.0, c.border_focus)
                .on_press(|ui: &mut Ui| ui.quit())
                .child(text(tr("Quit keybolo")).font(p.k.ty.small_medium).color(p.danger())),
        )
}

/// The design's Paste Picker modal: choose how to paste or copy the latest dictation.
pub(super) fn paste_picker_modal(ui: &Ui, p: Paint) -> Option<El> {
    let c = &p.k.c;
    let latest = ui
        .history
        .entries
        .first()
        .map(|entry| entry.final_text.trim().to_owned())
        .filter(|text| !text.is_empty());
    let kbd = |key_label: &'static str| {
        text(key_label)
            .font(p.k.ty.mono)
            .color(p.text())
            .px(10.0)
            .py(4.0)
            .radius(8.0)
            .fill(c.surface_base)
            .border(p.hair, c.border_muted)
    };
    let option_row = |key: &'static str, title: &'static str, key_label: &'static str| {
        row()
            .key(key)
            .role("button")
            .label(tr(title))
            .px(18.0)
            .py(13.0)
            .justify_between()
            .center_y()
            .hover(c.hover)
            .press(c.pressed)
            .focusable(true)
            .focus_ring(2.0, -2.0, c.border_focus)
            .child(text(tr(title)).font(p.k.ty.ui_medium).color(p.text()))
            .child(kbd(key_label))
    };
    let latest_copy = latest.clone();
    let latest_notes = latest.clone();
    let latest_clip = latest.clone();
    let box_card = col()
        .key("paste-picker-box")
        .role("dialog")
        .label("Paste Picker")
        .w(520.0)
        .px(26.0)
        .py(26.0)
        .gap(14.0)
        .radius(p.k.radius.xl)
        .fill(c.surface_raised)
        .border(p.hair, c.border_base)
        .child(
            row()
                .key("paste-picker-head")
                .justify_between()
                .center_y()
                .child(
                    text("Paste Picker")
                        .font(p.k.ty.ui_medium)
                        .color(p.text()),
                )
                .child(
                    row()
                        .key("paste-picker-close")
                        .role("button")
                        .label(tr("Close"))
                        .size(32.0, 32.0)
                        .center()
                        .radius(16.0)
                        .fill(c.surface_base)
                        .border(p.hair, c.border_muted)
                        .hover(c.hover)
                        .press(c.pressed)
                        .focusable(true)
                        .focus_ring(2.0, -2.0, c.border_focus)
                        .on_press(|ui: &mut Ui| ui.close_modal())
                        .child(icon(&super::icons::CIRCLE_X, 14.0).color(p.muted())),
                ),
        )
        .children(latest.map(|snippet| {
            text(snippet)
                .key("paste-picker-preview")
                .font(p.k.ty.small)
                .color(p.muted())
                .wrap()
        }))
        .child(
            col()
                .key("paste-picker-list")
                .radius(p.k.radius.lg)
                .fill(c.surface_base)
                .border(p.hair, c.border_muted)
                .clip_soft(0.0)
                .child(
                    option_row("paste-cursor", "Paste at active cursor", "Enter").on_press(
                        move |ui: &mut Ui, tx: &mut Tx| {
                            if let Some(ref text) = latest_copy {
                                tx.copy(text);
                            }
                            ui.close_modal();
                        },
                    ),
                )
                .child(el().h(p.hair).fill(c.border_weak))
                .child(
                    option_row("paste-notes", "Paste as structured Notes", "2").on_press(
                        move |ui: &mut Ui, tx: &mut Tx| {
                            if let Some(ref text) = latest_notes {
                                tx.copy(&format!("- {text}"));
                            }
                            ui.close_modal();
                        },
                    ),
                )
                .child(el().h(p.hair).fill(c.border_weak))
                .child(
                    option_row("paste-clip", "Copy to clipboard only", "3").on_press(
                        move |ui: &mut Ui, tx: &mut Tx| {
                            if let Some(ref text) = latest_clip {
                                tx.copy(text);
                            }
                            ui.close_modal();
                        },
                    ),
                ),
        );
    Some(
        col()
            .key("paste-picker-backdrop")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .fill(rune::Color::BLACK.alpha(0.65))
            .on_press(|ui: &mut Ui| ui.close_modal())
            .child(box_card),
    )
}

/// The preview card: a capsule-bg pill with the state, level bars, the last
/// dictation's words, and a close.
pub(super) fn card(ui: &Ui, p: Paint) -> El {
    let c = &p.k.c;
    let running = ui.running();
    let level = ui.mic_level.level().clamp(0.0, 1.0);
    let words = ui
        .history
        .entries
        .first()
        .map(|entry| entry.final_text.trim())
        .filter(|text| !text.is_empty());
    let bars = row().key("bars").h(20.0).gap(4.0).center_y().children(
        [0.45_f32, 0.8, 0.6]
            .into_iter()
            .enumerate()
            .map(|(index, share)| {
                let height = (8.0 + level * 18.0 * share).max(8.0);
                el().key(format!("bar{index}"))
                    .w(4.0)
                    .h(height)
                    .radius(2.0)
                    .fill(c.icon_accent)
            }),
    );
    row().key("hud-preview").w_full().justify_center().child(
        col()
            .key("card")
            .w(390.0)
            .px(18.0)
            .py(14.0)
            .gap(10.0)
            .radius(26.0)
            .fill(c.bg_contrast)
            .border(p.hair, c.border_strong)
            .child(
                row()
                    .key("head")
                    .justify_between()
                    .gap(8.0)
                    .center_y()
                    .child(
                        text(if running {
                            "keybolo · Listening locally"
                        } else {
                            "keybolo · Not listening"
                        })
                        .key("title")
                        .font(p.k.ty.small_medium)
                        .color(c.text_contrast),
                    )
                    .child(
                        row().gap(8.0).center_y().child(bars).child(
                            row()
                                .key("hud-close")
                                .role("button")
                                .label(tr("Close"))
                                .size(22.0, 22.0)
                                .center()
                                .radius(11.0)
                                .hover(c.contrast_hover)
                                .press(c.contrast_pressed)
                                .focusable(true)
                                .focus_ring(2.0, -2.0, c.border_focus)
                                .on_press(|ui: &mut Ui| ui.hud_preview = false)
                                .child(icon(&super::icons::CIRCLE_X, 14.0).color(c.text_contrast)),
                        ),
                    ),
            )
            .child(
                text(words.unwrap_or(if running {
                    "Listening…"
                } else {
                    "Hold the shortcut anywhere to dictate."
                }))
                .key("words")
                .font(p.k.ty.ui)
                .color(c.text_contrast)
                .wrap(),
            ),
    )
}
