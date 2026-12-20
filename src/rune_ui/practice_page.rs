//! Practice: the design's sandbox stage. It hears the dictations the listener
//! logs, shows the microphone's level, and starts or stops listening - all
//! real state, no simulation.

use std::f64::consts::TAU;

use super::practice::PracticeFeed;
use super::*;
use crate::desktop::events::DictationPhase;

/// What the Practice stage shows: the last dictation it heard, how long it
/// took, and how far the dot bubble has turned.
#[derive(Default)]
pub(super) struct Practice {
    feed: Option<PracticeFeed>,
    /// The words of the last dictation heard.
    text: String,
    /// When the running dictation began, on the poll clock.
    started_at: Option<f64>,
    /// Seconds the running (or last) dictation took.
    seconds: f64,
    /// Words a minute over the last finished dictation.
    wpm: u32,
    /// Words in the last dictation, to time them.
    words: u32,
    /// The bubble's oscillation, in radians of its own.
    turn: f64,
}

impl Practice {
    fn reset(&mut self) {
        self.started_at = None;
        self.seconds = 0.0;
        self.wpm = 0;
        self.turn = 0.0;
    }

    fn clear(&mut self) {
        self.reset();
        self.text.clear();
        self.words = 0;
    }

    fn listening(&self) -> bool {
        self.started_at.is_some()
    }
}

/// Follows the listener's dictation events while Practice shows, waking at a
/// tenth of a second while one runs so the timer and bubble move. True when
/// what the stage shows changed.
pub(super) fn poll(ui: &mut Ui, clock: f64, tx: &mut Tx) -> bool {
    if ui.pane != Pane::Practice || ui.labs_open || ui.tour.is_some() {
        return false;
    }
    let practice = &mut ui.practice;
    if practice.feed.is_none() {
        practice.feed = crate::app_paths::logs_dir()
            .ok()
            .map(|logs| PracticeFeed::new(&logs.join("live.ndjson")));
    }
    let mut changed = false;
    if let Some(feed) = practice.feed.as_mut() {
        for heard in feed.heard() {
            changed = true;
            if !heard.text.is_empty() {
                practice.text = heard.text;
                practice.words = practice.text.split_whitespace().count() as u32;
            }
            match heard.phase {
                DictationPhase::Started => {
                    practice.started_at = Some(clock);
                    practice.seconds = 0.0;
                }
                DictationPhase::Pasted
                | DictationPhase::Copied
                | DictationPhase::Edited
                | DictationPhase::Failed(_)
                | DictationPhase::Cancelled
                | DictationPhase::Discarded => {
                    if let Some(start) = practice.started_at.take() {
                        practice.seconds = clock - start;
                        practice.wpm = rate(practice.words, practice.seconds);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(start) = practice.started_at {
        practice.seconds = clock - start;
        practice.turn += 0.1;
        tx.wake_after(std::time::Duration::from_millis(100));
        changed = true;
    }
    changed
}

/// Words a minute, rounded, over a dictation of `seconds`: none before it is
/// long enough to mean anything.
fn rate(words: u32, seconds: f64) -> u32 {
    if seconds < 0.5 {
        return 0;
    }
    (f64::from(words) * 60.0 / seconds).round() as u32
}

pub(super) fn pane(ui: &Ui, p: Paint) -> El {
    let c = &p.k.c;
    let practice = &ui.practice;
    let running = ui.running();
    let model = crate::transcription::models::definition(ui.settings.transcription.model);
    let active = practice.listening() || running;
    let stage = col()
        .key("practice-stage")
        .w_full()
        .radius(p.k.radius.xl)
        .border(p.hair, c.border_base)
        .fill(c.surface_base)
        .clip_soft(0.0)
        .child(
            col()
                .key("practice-top")
                .px(24.0)
                .pt(22.0)
                .pb(16.0)
                .gap(10.0)
                .items_center()
                .child(
                    row()
                        .key("sandbox-head")
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            text(tr("PRACTICE SANDBOX"))
                                .key("label")
                                .font(p.k.ty.mono)
                                .color(p.faint()),
                        )
                        .child(dot_matrix::readout(p, &practice.wpm.to_string(), "wpm")),
                )
                .child(bubble(p, active, practice.turn))
                .child(dot_matrix::readout_sized(
                    p,
                    &format!("{:.1}", practice.seconds),
                    "sec",
                    4.0,
                    2.6,
                    7.0,
                ))
                .child(
                    text(if practice.text.is_empty() {
                        tr("Tap Start Listening below to test live local transcription.").to_owned()
                    } else {
                        format!("\u{201c}{}\u{201d}", practice.text)
                    })
                    .key("practice-transcript")
                    .font(p.k.ty.ui)
                    .color(p.muted())
                    .wrap(),
                ),
        )
        .child(dock(ui, p, running, &model.name));
    controls::page(p, "practice-content").child(stage)
}

/// The frosted dock: the real microphone's gain, the pipeline's readouts, the
/// dotted level track, and the three controls.
fn dock(ui: &Ui, p: Paint, running: bool, model: &str) -> El {
    let c = &p.k.c;
    let level = ui.mic_level.level().clamp(0.0, 1.0);
    let gain = if level > 0.0 {
        20.0 * level.log10()
    } else {
        -60.0
    };
    let latency = ui
        .history
        .entries
        .first()
        .filter(|entry| entry.total_ms > 0)
        .map(|entry| format!("{} ms", entry.total_ms));
    let telemetry = row()
        .key("telemetry")
        .justify_between()
        .center_y()
        .child(
            col()
                .gap(2.0)
                .child(
                    text(format!("{gain:.0} dB"))
                        .key("gain")
                        .font(p.k.ty.small_medium)
                        .color(p.text()),
                )
                .child(text("GAIN").font(p.k.ty.mono).color(p.faint())),
        )
        .child(
            col()
                .gap(2.0)
                .items_center()
                .child(
                    text(tr("Speak naturally"))
                        .key("speak")
                        .font(p.k.ty.small_medium)
                        .color(p.text()),
                )
                .child(
                    text(model.to_uppercase())
                        .key("model")
                        .font(p.k.ty.mono)
                        .color(p.faint()),
                ),
        )
        .children(latency.map(|latency| {
            col()
                .gap(2.0)
                .items_end()
                .child(
                    text(latency)
                        .key("latency")
                        .font(p.k.ty.small_medium)
                        .color(p.text()),
                )
                .child(text("LATENCY").font(p.k.ty.mono).color(p.faint()))
        }));
    let track = row()
        .key("dot-slider")
        .w_full()
        .h(26.0)
        .center_y()
        .gap(4.0)
        .children((0..48).map(|index| {
            let filled = index as f32 / 48.0 <= level;
            let here = (level * 48.0).round() as usize == index;
            if here {
                return row()
                    .key("thumb")
                    .size(18.0, 18.0)
                    .center()
                    .radius(9.0)
                    .border(1.5, p.text())
                    .fill(c.bg_contrast)
                    .child(el().size(6.0, 6.0).radius(3.0).fill(c.icon_accent));
            }
            el().size(3.0, 3.0)
                .radius(1.5)
                .fill(if filled { c.icon_accent } else { p.faint() })
        }));
    col()
        .key("practice-dock")
        .w_full()
        .px(24.0)
        .pt(16.0)
        .pb(20.0)
        .gap(12.0)
        .radius(26.0)
        .gradient(c.bg_accent.alpha(0.30), c.bg_base)
        .border(p.hair, c.border_base)
        .child(telemetry)
        .child(track)
        .child(
            row()
                .key("dock-actions")
                .justify_center()
                .gap(12.0)
                .child(
                    round_button(p, "practice-reset", &super::icons::REFRESH, tr("Reset"))
                        .on_press(|ui: &mut Ui| {
                            ui.practice.reset();
                        }),
                )
                .child(
                    row()
                        .key("practice-start")
                        .role("button")
                        .label(if running {
                            tr("Stop Listening")
                        } else {
                            tr("Start Listening")
                        })
                        .h(36.0)
                        .px(26.0)
                        .center_y()
                        .radius(p.k.radius.xl)
                        .fill(c.bg_contrast)
                        .hover(c.hover)
                        .press(c.pressed)
                        .focusable(true)
                        .focus_ring(2.0, -2.0, c.border_focus)
                        .on_press(move |ui: &mut Ui| {
                            ui.send(Request::Desktop(if running {
                                DesktopAction::StopListening
                            } else {
                                DesktopAction::StartListening
                            }));
                        })
                        .child(
                            text(if running {
                                tr("Stop Listening")
                            } else {
                                tr("Start Listening")
                            })
                            .font(p.k.ty.small_medium)
                            .color(c.text_contrast),
                        ),
                )
                .child(
                    round_button(p, "practice-clear", &super::icons::CIRCLE_X, tr("Clear"))
                        .on_press(|ui: &mut Ui| ui.practice.clear()),
                ),
        )
}

fn round_button(p: Paint, key: &str, glyph: &'static rune::Icon, label: &str) -> El {
    let c = &p.k.c;
    row()
        .key(key)
        .role("button")
        .label(label)
        .size(36.0, 36.0)
        .center()
        .radius(18.0)
        .border(p.hair, c.border_base)
        .fill(c.surface_raised)
        .hover(c.hover)
        .press(c.pressed)
        .focusable(true)
        .focus_ring(2.0, -2.0, c.border_focus)
        .child(icon(glyph, 16.0).color(p.muted()))
}

/// The concentric dot bubble: seven rings, `ring * 8` dots each, lit from the
/// inside. While dictation runs the rings swell and turn, alternating
/// directions, as the design's does.
fn bubble(p: Paint, active: bool, turn: f64) -> El {
    let c = &p.k.c;
    let mut bubble = col().key("dot-bubble").size(260.0, 200.0);
    for ring in 1..=7 {
        let radius = ring as f32 * 12.5
            + if active {
                ((turn * 0.08 - f64::from(ring) * 0.7).sin() * 5.0) as f32
            } else {
                0.0
            };
        let count = ring * 8;
        for index in 0..count {
            let angle = index as f64 / f64::from(count) * TAU
                + if active {
                    turn * 0.006 * if ring % 2 == 0 { 1.0 } else { -1.0 }
                } else {
                    0.0
                };
            let x = 130.0 + angle.cos() as f32 * radius;
            let y = 100.0 + angle.sin() as f32 * radius;
            let lit = (active && ring <= 5) || (!active && ring <= 3);
            bubble = bubble.child(
                el().pin(Some(x - 1.5), Some(y - 1.5), None, None)
                    .size(3.0, 3.0)
                    .radius(1.5)
                    .fill(if lit {
                        c.icon_accent
                    } else {
                        c.icon_accent.alpha(0.16)
                    }),
            );
        }
    }
    bubble.a11y_hidden()
}
