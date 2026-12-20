//! Meetings' one setup screen, shown until Meetings is on: what it does,
//! the three things worth deciding first (System audio, what happens when
//! a call starts, Calendar), and Turn on Meetings as its one action. Each
//! row acts in place, so nothing waits for a second screen.

use rune::{El, TextStyle, Tx, col, el, row, text};

use super::super::Ui;
use super::super::controls::{Paint, PillKind, accent_surface, card, pill_button, setting_row};
use super::super::platform::MeetingRequest;
use super::View;
use crate::app_settings::{MeetingPolicy, MeetingRetention};
use crate::desktop::i18n::{tr, tr_fill};

/// The setup page: the design's head (title, line, Turn on Meetings), the
/// setup card, and the two cards under it - the latest meeting and what Labs
/// adds to them.
pub(in crate::rune_ui) fn setup(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> El {
    let head = row()
        .key("head")
        .gap(16.0)
        .center_y()
        .child(
            col()
                .key("titles")
                .grow(1.0)
                .shrink()
                .gap(4.0)
                .child(
                    text(tr("Meetings"))
                        .key("title")
                        .role("heading")
                        .level(1)
                        .font(PAGE_TITLE)
                        .color(p.text()),
                )
                .child(
                    text(tr(
                        "Records your mic and call audio locally. No bots join your calls.",
                    ))
                    .key("subtitle")
                    .font(p.k.ty.ui)
                    .color(p.muted())
                    .wrap(),
                ),
        )
        .child(pill_button(
            p,
            "meetings-turn-on",
            tr("Turn on Meetings"),
            PillKind::Accent,
            |ui: &mut Ui, _| {
                ui.update(|settings| settings.meetings.enabled = true);
            },
        ));
    col()
        .key("meetings-setup")
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .px(32.0)
        .pt(18.0)
        .gap(18.0)
        .child(head)
        .child(card(p, "setup", rows(ui, p, layer)))
        .child(lower_cards(ui, p))
}

/// The design's page title, larger than the theme's setup title.
const PAGE_TITLE: TextStyle = TextStyle::new(24.0, 650.0).lh(30.0);

/// The latest meeting, ready to open, beside what Labs adds to meetings.
fn lower_cards(ui: &Ui, p: Paint) -> El {
    row()
        .key("cards")
        .gap(16.0)
        .items_stretch()
        .child(latest_meeting_card(ui, p))
        .child(diarization_card(p))
}

/// `24s` for a short meeting, else `length`'s minutes.
fn short_length(milliseconds: u64) -> String {
    let seconds = (milliseconds / 1000).max(1);
    if seconds < 60 {
        format!("{seconds}s")
    } else {
        super::length(milliseconds)
    }
}

/// The design's capsule card: title, the length as a Local pill, the summary,
/// and Open Notes / Export .md. With no meeting yet it says so in the same
/// card, so the row keeps the design's two cards.
fn latest_meeting_card(ui: &Ui, p: Paint) -> El {
    let Some(meeting) = ui.meetings.meetings.first() else {
        return col()
            .key("latest-meeting")
            .grow(1.0)
            .w(0.0)
            .gap(10.0)
            .justify_center()
            .px(18.0)
            .py(16.0)
            .radius(p.k.radius.xl)
            .fill(accent_surface(p, 0.10))
            .border(p.hair, p.k.c.border_muted)
            .child(
                text(tr("No meetings yet"))
                    .key("title")
                    .font(p.k.ty.ui_medium)
                    .color(p.text()),
            )
            .child(
                text(tr("Record a call to get its transcript and notes here."))
                    .key("line")
                    .font(p.k.ty.text_xsmall)
                    .color(p.muted())
                    .wrap(),
            );
    };
    let length = short_length(meeting.duration_ms);
    let line = meeting
        .summary
        .clone()
        .map(|summary| summary.trim().to_owned())
        .filter(|line| !line.is_empty());
    let id = meeting.id.clone();
    let reveal = meeting.reveal.clone();
    col()
        .key("latest-meeting")
        .grow(1.0)
        .w(0.0)
        .gap(10.0)
        .px(18.0)
        .py(16.0)
        .radius(p.k.radius.xl)
        .fill(accent_surface(p, 0.10))
        .border(p.hair, p.k.c.border_muted)
        .child(
            row()
                .key("head")
                .justify_between()
                .gap(10.0)
                .center_y()
                .child(
                    text(&meeting.title)
                        .key("title")
                        .font(p.k.ty.ui_medium)
                        .color(p.text())
                        .shrink()
                        .truncate(),
                )
                .child(local_badge(p, &format!("{length} · Local"))),
        )
        .children(line.map(|line| {
            text(line)
                .key("line")
                .font(p.k.ty.text_xsmall)
                .color(p.muted())
                .wrap()
        }))
        // The design keeps the buttons along the card's foot.
        .child(el().key("space").grow(1.0))
        .child(
            row()
                .key("actions")
                .gap(8.0)
                .child(pill_button(
                    p,
                    "latest-meeting-open",
                    "Open Notes",
                    PillKind::Contrast,
                    move |ui: &mut Ui, _| {
                        ui.meetings.view = View::Recordings;
                        ui.meetings.select(id.clone());
                    },
                ))
                .child(pill_button(
                    p,
                    "latest-meeting-export",
                    "Export .md",
                    PillKind::Quiet,
                    move |ui: &mut Ui, _| {
                        super::ask(ui, MeetingRequest::Reveal(reveal.clone()));
                    },
                )),
        )
}

/// A length and where it was recorded, in the design's pill.
fn local_badge(p: Paint, label: &str) -> El {
    super::super::lists::pill_tag(p, "badge", label)
}

/// What Labs adds to meetings, with the way there.
fn diarization_card(p: Paint) -> El {
    col()
        .key("diarization-card")
        .grow(1.0)
        .w(0.0)
        .gap(8.0)
        .center()
        .px(18.0)
        .py(16.0)
        .radius(p.k.radius.xl)
        .fill(p.k.c.surface_base)
        .border(p.hair, p.k.c.border_muted)
        .child(
            text("Speaker Diarization & Tags")
                .key("title")
                .font(p.k.ty.ui_medium)
                .color(p.text()),
        )
        .child(
            text("Label speakers and tag recordings locally.")
                .key("line")
                .font(p.k.ty.text_xsmall)
                .color(p.muted()),
        )
        .child(pill_button(
            p,
            "open-labs-diarization",
            "Open Labs ›",
            PillKind::Quiet,
            |ui: &mut Ui, tx: &mut Tx| super::super::labs::open(ui, tx),
        ))
}

/// The design's one setup row: the default answer for every call. System
/// audio and Calendar stay in Meetings' Settings once it's on.
fn rows(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> Vec<El> {
    vec![call_start_row(ui, p, layer)]
}

/// The default answer for every call, the same one Settings › Calls edits.
fn call_start_row(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> El {
    let current = MeetingPolicy::ALL
        .iter()
        .position(|policy| *policy == ui.settings.meetings.default_policy)
        .unwrap_or(0);
    let control = super::super::general::pick_select(
        ui,
        p,
        "setup-call-start",
        tr("When a call starts"),
        MeetingPolicy::ALL
            .iter()
            .map(|policy| tr(policy.label()))
            .collect(),
        current,
        |ui, index| {
            ui.update(|settings| {
                settings
                    .meetings
                    .set_default_policy(MeetingPolicy::ALL[index])
            });
        },
        layer,
    );
    // The design draws the choice as a pill; the select's own ring stays
    // inside it for hover and focus.
    let control = row()
        .key("setup-call-start-pill")
        .h(28.0)
        .pl(12.0)
        .pr(10.0)
        .center_y()
        .radius(14.0)
        .fill(p.k.c.layer_01)
        .border(p.hair, p.k.c.border_muted)
        .child(control);
    let kept = kept_copy(ui);
    setting_row(
        p,
        "setup-call-start",
        tr("When a call starts"),
        Some(kept.as_str()),
        control,
    )
}

/// Where transcripts stay and for how long.
fn kept_copy(ui: &Ui) -> String {
    let mac = ui.platform.caps.os == super::super::platform::Os::Macos;
    let kept = ui
        .settings
        .meetings
        .retention
        .unwrap_or(MeetingRetention::DEFAULT);
    match (mac, kept) {
        (true, MeetingRetention::Forever) => tr("Meetings stay on this Mac.").to_owned(),
        (false, MeetingRetention::Forever) => tr("Meetings stay on this computer.").to_owned(),
        (true, kept) => tr_fill(
            "Transcripts stay on this Mac for {}, then move to the Trash.",
            tr(kept.label()),
        ),
        (false, kept) => tr_fill(
            "Transcripts stay on this computer for {}, then move to the Trash.",
            tr(kept.label()),
        ),
    }
}

/// Where transcripts stay and for how long, under the action.
pub(super) fn kept_note(ui: &Ui, p: Paint) -> El {
    row()
        .key("where-kept")
        .gap(6.0)
        .center_y()
        .child(
            rune::icon(&rune_theme_opencode::icons::LOCK, 12.0)
                .color(p.k.c.icon_faint)
                .a11y_hidden(),
        )
        .child(text(kept_copy(ui)).font(p.k.ty.small).color(p.faint()))
}
