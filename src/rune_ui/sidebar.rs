//! The sidebar: every pane in navigation order, their items, Quit on Linux,
//! and the footer with the version and the update check.

use rune::spacer;

use super::*;

static SETTINGS_ICON: Icon = Icon {
    name: "hex-settings",
    view: 24.0,
    body: include_str!("../../assets/icons/settings.svg"),
};
static MODES_ICON: Icon = Icon {
    name: "hex-modes",
    view: 24.0,
    body: include_str!("../../assets/icons/modes.svg"),
};
static OUTPUT_ICON: Icon = Icon {
    name: "hex-output",
    view: 24.0,
    body: include_str!("../../assets/icons/output.svg"),
};
static HISTORY_ICON: Icon = Icon {
    name: "hex-history",
    view: 24.0,
    body: include_str!("../../assets/icons/history.svg"),
};
static ACTIVITY_ICON: Icon = Icon {
    name: "hex-activity",
    view: 24.0,
    body: include_str!("../../assets/icons/activity.svg"),
};
static HUD_LAB_ICON: Icon = Icon {
    name: "hex-hud-lab",
    view: 24.0,
    body: include_str!("../../assets/icons/hud-lab.svg"),
};
pub(super) static VOICE_FILTER_ICON: Icon = Icon {
    name: "hex-voice-filter",
    view: 24.0,
    body: include_str!("../../assets/icons/voice-filter.svg"),
};
static MEETINGS_ICON: Icon = Icon {
    name: "hex-meetings",
    view: 24.0,
    body: include_str!("../../assets/icons/meetings.svg"),
};
#[cfg(hex_capture)]
pub(super) static SCRAWL_ICON: Icon = Icon {
    name: "hex-scrawl",
    view: 24.0,
    body: include_str!("../../assets/icons/scrawl.svg"),
};

/// Every pane, in navigation order. Which ones show depends on the OS's
/// [`platform::Capabilities`] and opt-ins ([`Pane::shown`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Pane {
    /// Dictation, output, and application basics.
    #[default]
    General,
    /// What keybolo does to every dictation and in some apps, read-only: the
    /// person's agent edits it.
    Output,
    /// Every speech model on this PC and the languages dictation hears.
    Models,
    /// The dictation sandbox: the microphone's level, the last dictation
    /// heard, and start/stop.
    Practice,
    /// The old per-app editor, in the sidebar while Labs › Modes editor is on
    /// (the `--snap` scenes render it directly).
    Modes,
    /// Recorded calls and their settings, or the setup screen while off.
    Meetings,
    History,
    /// Annotate (Scrawl's captures inside keybolo): past annotations (or captures
    /// when Labs › Screenshots is on) and its settings, switched in the header.
    #[cfg(hex_capture)]
    Annotate,
    /// An internal destination for the Screenshots tab of Capture.
    #[cfg(all(target_os = "macos", hex_capture))]
    Screenshots,
    /// The keybolo Microphone's driver, tuning, and try-it demo (macOS, while
    /// its Labs toggle is on).
    VoiceFilter,
    /// The dictation indicator's tuning scene (dev scene only).
    HudLab,
    /// Legacy event-log inspector scene (scene only).
    Activity,
    WhatsNew,
}

impl Pane {
    #[cfg(all(test, target_os = "linux"))]
    pub(super) const ALL: &[Pane] = &[
        Pane::General,
        Pane::Output,
        Pane::Models,
        Pane::Practice,
        Pane::Modes,
        Pane::Meetings,
        Pane::History,
        #[cfg(hex_capture)]
        Pane::Annotate,
        Pane::VoiceFilter,
        Pane::HudLab,
        Pane::Activity,
    ];

    pub(super) fn shown(self, ui: &Ui) -> bool {
        let caps = ui.platform.caps;
        match self {
            Pane::HudLab | Pane::Activity => false,
            // Labs › Modes editor; scenes render the pane without the lab.
            Pane::Modes => ui.settings.labs.modes_editor,
            // An ordinary item on every OS even while off: the pane itself
            // offers to turn it on. Hidden only when an organization locks it.
            Pane::Meetings => {
                caps.meetings
                    && !crate::policy::Policy::current().locks(crate::policy::Lock::Meetings)
            }
            // On from Labs (dev builds), or while its driver is installed.
            Pane::VoiceFilter => caps.fun && fun::running(ui),
            #[cfg(hex_capture)]
            Pane::Annotate => ui.platform.scrawl.is_some(),
            // Only where dev's unified capture folds into Labs › Screenshots,
            // saved on. It reads the Lab's saved switch rather than
            // `capture.enabled`, and needs Scrawl like Annotate does.
            #[cfg(all(target_os = "macos", hex_capture))]
            Pane::Screenshots => {
                ui.platform.scrawl.is_some()
                    && crate::labs::Feature::UnifiedCapture.card_owner()
                        == crate::labs::Feature::Screenshots
                    && crate::labs::Feature::Screenshots.saved_on(&ui.settings)
            }
            _ => true,
        }
    }

    pub(super) fn header_title(self, ui: &Ui) -> std::borrow::Cow<'static, str> {
        #[cfg(all(target_os = "macos", hex_capture))]
        if matches!(self, Pane::Annotate | Pane::Screenshots) && Pane::Screenshots.shown(ui) {
            return tr("Capture").into();
        }
        let _ = ui;
        match self {
            // The sidebar keeps the short name; the page says what it holds.
            Pane::Models => "Languages & Local Models".into(),
            Pane::Output => "Output & Text Tools".into(),
            // The design names Annotate's engine beside it.
            #[cfg(hex_capture)]
            Pane::Annotate => format!("{} (Scrawl)", tr("Annotate")).into(),
            _ => self.title().into(),
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Pane::General => tr("General"),
            Pane::Output => "Output & Tools",
            Pane::Models => "Models & Lang",
            Pane::Practice => "Practice",
            Pane::Modes => tr("Modes"),
            Pane::History => tr("History"),
            Pane::Meetings => tr("Meetings"),
            #[cfg(hex_capture)]
            Pane::Annotate => tr("Annotate"),
            #[cfg(all(target_os = "macos", hex_capture))]
            Pane::Screenshots => tr("Screenshots"),
            Pane::VoiceFilter => tr("Voice Filter"),
            Pane::HudLab => "HUD Lab",
            Pane::Activity => tr("Activity"),
            Pane::WhatsNew => tr("What's new"),
        }
    }

    /// The title's English source, which settings search matches in every
    /// interface language.
    pub(super) fn english(self) -> &'static str {
        match self {
            Pane::General => "General",
            Pane::Output => "Output",
            Pane::Models => "Models & Lang",
            Pane::Practice => "Practice",
            Pane::Modes => "Modes",
            Pane::History => "History",
            Pane::Meetings => "Meetings",
            #[cfg(hex_capture)]
            Pane::Annotate => "Annotate",
            #[cfg(all(target_os = "macos", hex_capture))]
            Pane::Screenshots => "Screenshots",
            Pane::VoiceFilter => "Voice Filter",
            Pane::HudLab => "HUD Lab",
            Pane::Activity => "Activity",
            Pane::WhatsNew => "What's new",
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Pane::General => "nav-general",
            Pane::Output => "nav-output",
            Pane::Models => "nav-models",
            Pane::Practice => "nav-practice",
            Pane::Modes => "nav-modes",
            Pane::History => "nav-history",
            Pane::Meetings => "nav-meetings",
            #[cfg(hex_capture)]
            Pane::Annotate => "nav-annotate",
            #[cfg(all(target_os = "macos", hex_capture))]
            Pane::Screenshots => "nav-screenshots",
            Pane::VoiceFilter => "nav-voice-filter",
            Pane::HudLab => "nav-hud-lab",
            Pane::Activity => "nav-activity",
            Pane::WhatsNew => "nav-whats-new",
        }
    }

    pub(super) fn icon(self) -> &'static Icon {
        match self {
            Pane::General => &SETTINGS_ICON,
            Pane::Output => &OUTPUT_ICON,
            Pane::Models => &super::icons::WAVE,
            Pane::Practice => &super::icons::MIC,
            Pane::Modes => &MODES_ICON,
            Pane::History => &HISTORY_ICON,
            Pane::Meetings => &MEETINGS_ICON,
            #[cfg(hex_capture)]
            Pane::Annotate => &SCRAWL_ICON,
            #[cfg(all(target_os = "macos", hex_capture))]
            Pane::Screenshots => &icons::CAMERA,
            Pane::VoiceFilter => &VOICE_FILTER_ICON,
            Pane::HudLab => &HUD_LAB_ICON,
            Pane::Activity => &ACTIVITY_ICON,
            Pane::WhatsNew => &icons::PLAIN_BOOK,
        }
    }
}

/// macOS draws the traffic lights over the sidebar (Rune's window has a
/// transparent, full-size title bar), so the navigation starts below them.
const SIDEBAR_TOP: f32 = if cfg!(target_os = "macos") {
    40.0
} else {
    20.0
};

/// Where the close button's top-left sits, in points from the window's
/// top-left (macOS). AppKit's own (9, 9) crowds the window's corner.
pub(super) const TRAFFIC_LIGHTS: (f32, f32) = (14.0, 14.0);

/// From the sidebar edge to a row, and again from the row to its contents.
pub(super) const SIDEBAR_PAD: f32 = 8.0;

/// The slot extends into half of each gap on either side.
const NAV_ROW_GAP: f32 = 2.0;

/// On macOS the sidebar and the pane header stand in for the title bar the
/// window draws none of: pressing their background moves the window.
pub(super) fn title_bar(element: El) -> El {
    if cfg!(target_os = "macos") {
        element.window_drag()
    } else {
        element
    }
}

/// The title bar of the content panel: the title, a view switch that stays
/// beside it, and the pane's actions on the right, between the edges the
/// cards and fields under it share. The title is the pane's level 1 heading.
pub(super) fn pane_header_v2(
    p: Paint,
    title: &str,
    subtitle: Option<&str>,
    switch: Option<El>,
    actions: Vec<El>,
) -> El {
    let title_style = rune::TextStyle::new(27.0, 700.0).lh(30.0).tracking(-0.9);
    let mut left = col().key("page-head-left").gap(5.0).shrink().child(
        row()
            .gap(12.0)
            .center_y()
            .child(
                text(title)
                    .key("pane-title")
                    .role("heading")
                    .level(1)
                    .font(tune!(p, view_font, view_type, title_style))
                    .color(tune!(p, view_ink, heading_color, p.text()))
                    .shrink()
                    .truncate(),
            )
            .children(switch),
    );
    if let Some(sub) = subtitle {
        left = left.child(
            text(sub)
                .key("page-sub")
                .font(p.k.ty.small)
                .color(p.muted())
                .wrap(),
        );
    }
    title_bar(row())
        .key("pane-header")
        .pt(22.0)
        .pb(14.0)
        .px(controls::page_edge(p))
        .gap(16.0)
        .items_end()
        .justify_between()
        .child(left)
        .children((!actions.is_empty()).then(|| row().key("page-actions").gap(10.0).center_y().children(actions)))
}

pub(super) fn pane_header(p: Paint, title: &str, switch: Option<El>, actions: Vec<El>) -> El {
    // Labs › New settings window: the title and its controls stay where they
    // are, and the 8 pt under them goes, so the first group starts closer.
    let (h, top) = if p.rows_v2 {
        (METRICS.header_h - 8.0, 8.0)
    } else {
        (METRICS.header_h, 0.0)
    };
    title_bar(row())
        .key("pane-header")
        .h(tune!(p, header_h, h))
        .pt(tune!(p, header_top, top))
        .px(controls::page_edge(p))
        .gap(8.0)
        .center_y()
        .child(
            text(title)
                .key("pane-title")
                .role("heading")
                .level(1)
                .font(tune!(
                    p,
                    view_font,
                    view_type,
                    if p.rows_v2 {
                        controls::VIEW_TITLE
                    } else {
                        p.display().tracking(-0.3)
                    }
                ))
                .color(tune!(p, view_ink, heading_color, p.text()))
                .shrink()
                .truncate(),
        )
        .children(switch.map(|switch| switch.ml(tune!(p, header_gap, 16.0) - 8.0)))
        .child(el().key("header-spacer").grow(1.0))
        .children(actions)
}

/// The hairline under the pane header, full bleed across the panel, so
/// every pane's body starts under the same rule and a split's divider runs
/// up to meet it.
pub(super) fn pane_header_rule(p: Paint) -> El {
    rule(p, "header-rule")
}

fn rule(p: Paint, key: &str) -> El {
    el().key(key)
        .h(p.hair)
        .fill(p.k.c.border_weak)
        .a11y_hidden()
}

/// keybolo's own header at the top of the sidebar: the logo and the
/// wordmark, so the window opens as keybolo and not as another product
/// wearing a colour.
pub(super) fn brand(p: Paint) -> El {
    let xp_luna = crate::rune_ui::theme::style() == crate::app_settings::AppearanceStyle::Xp
        && !p.k.dark;
    row()
        .key("brand")
        .h(44.0)
        .px(SIDEBAR_PAD)
        .gap(10.0)
        .center_y()
        .child(
            el().key("brand-mark")
                .size(28.0, 28.0)
                .pixels(super::onboarding_kit::logo_pixels())
                .a11y_hidden(),
        )
        .child(
            text("keybolo")
                .key("brand-name")
                .font(rune::TextStyle::new(17.0, 650.0))
                .color(if xp_luna { rune::Color::WHITE } else { p.k.c.text_base }),
        )
        .child(
            text("100% LOCAL")
                .key("brand-tag")
                .font(p.k.ty.mono)
                .color(if xp_luna { rune::Color::WHITE } else { p.k.c.bg_accent })
                .px(8.0)
                .py(3.0)
                .radius(p.k.radius.xl)
                .fill(if xp_luna {
                    rune::Color::WHITE.alpha(0.20)
                } else {
                    p.k.c.bg_accent.alpha(0.14)
                }),
        )
}

pub(super) fn sidebar(ui: &Ui, p: Paint, cx: &Cx<Ui>) -> El {
    let labs_slot = nav_slot(
        p,
        "nav-labs",
        &labs::LABS_ICON,
        tr("Labs"),
        ui.labs_open,
        None,
        |ui, tx| {
            if !ui.labs_open {
                labs::open(ui, tx);
            }
        },
    );
    let whats_new = pane_slot(ui, p, Pane::WhatsNew);
    // The design's nav groups, with Labs and What's new closing System.
    let mut items: Vec<(usize, El)> = labs::main_panes(ui)
        .into_iter()
        .map(|pane| (nav_group(pane), pane_slot(ui, p, pane)))
        .collect();
    items.push((NAV_SYSTEM, labs_slot));
    items.push((NAV_SYSTEM, whats_new));
    let mut nav_children = Vec::new();
    let mut group = usize::MAX;
    for (item_group, item) in items {
        if p.rows_v2 && item_group != group {
            nav_children.push(nav_section(p, item_group));
            group = item_group;
        }
        nav_children.push(item);
    }
    let nav = lists::source_list(col().key("nav")).children(nav_children);
    let (width, edge) = if p.rows_v2 {
        (sidebar_v2::WIDTH, sidebar_v2::EDGE)
    } else {
        (METRICS.sidebar_w, SIDEBAR_PAD)
    };
    let edge = tune!(p, sidebar_pad, edge);
    let top = if p.rows_v2 && !cfg!(target_os = "macos") {
        14.0
    } else {
        SIDEBAR_TOP
    };
    let mut nav_box = title_bar(col())
        .key("sidebar")
        .role("navigation")
        .w(tune!(p, sidebar_w, width))
        .h_full()
        .pt(top)
        .pb(edge)
        .px(edge);
    if p.rows_v2 {
        if crate::rune_ui::theme::style() == crate::app_settings::AppearanceStyle::Xp && !p.k.dark
        {
            nav_box = nav_box.linear_gradient(
                std::f32::consts::PI,
                [
                    (0.0, rune::color::hex("#7BA2E7").expect("xp sidebar top")),
                    (1.0, rune::color::hex("#6375D6").expect("xp sidebar bottom")),
                ],
            );
        } else {
            nav_box = nav_box.fill(p.k.c.bg_deep.alpha(0.82));
        }
    }
    if !p.rows_v2 || find_popover::sidebar::active(ui) {
        nav_box = nav_box.child(
            find_popover::trigger(ui, p).mb(if find_popover::sidebar::active(ui) {
                find_popover::sidebar::RESULTS_GAP
            } else {
                tune!(p, search_gap, SIDEBAR_PAD)
            }),
        );
    }
    nav_box
        .child(if find_popover::sidebar::active(ui) {
            find_popover::sidebar::results(ui, p)
        } else {
            // The design's sidebar scrolls when the window is short; the
            // footer keeps its place.
            crate::rune_ui::list_detail::fit_scroll_body(p.k, "nav-scroll", nav).grow(1.0)
        })
        // Labs › New settings window: no rule over the footer.
        .children((!p.rows_v2).then(|| rule(p, "footer-rule").mx(-edge).my(SIDEBAR_PAD)))
        .child(footer(ui, p, cx))
}

const NAV_WORKSPACE: usize = 0;
const NAV_ARCHIVE: usize = 1;
const NAV_SYSTEM: usize = 2;

/// The design's nav group for a pane: what you dictate with, what you keep,
/// then the system around it.
fn nav_group(pane: Pane) -> usize {
    match pane {
        Pane::History | Pane::Meetings => NAV_ARCHIVE,
        #[cfg(hex_capture)]
        Pane::Annotate => NAV_ARCHIVE,
        Pane::VoiceFilter => NAV_SYSTEM,
        _ => NAV_WORKSPACE,
    }
}

/// One of the design's nav group labels, in its mono capitals.
fn nav_section(p: Paint, group: usize) -> El {
    let xp_luna = crate::rune_ui::theme::style() == crate::app_settings::AppearanceStyle::Xp
        && !p.k.dark;
    let label = match group {
        NAV_WORKSPACE => "WORKSPACE",
        NAV_ARCHIVE => "ARCHIVE & CAPTURE",
        _ => "SYSTEM",
    };
    text(label)
        .key(format!("nav-section-{group}"))
        .font(p.k.ty.mono)
        .color(if xp_luna {
            rune::Color::WHITE.alpha(0.80)
        } else {
            p.faint()
        })
        .px(SIDEBAR_PAD)
        .pt(10.0)
        .pb(4.0)
        .a11y_hidden()
}

fn pane_slot(ui: &Ui, p: Paint, pane: Pane) -> El {
    #[cfg(all(target_os = "macos", hex_capture))]
    if pane == Pane::Annotate && Pane::Screenshots.shown(ui) {
        let selected = matches!(ui.pane, Pane::Annotate | Pane::Screenshots) && !ui.labs_open;
        return nav_slot(
            p,
            "nav-capture",
            &icons::CAMERA,
            tr("Capture"),
            selected,
            None,
            move |ui, tx| {
                if !selected {
                    ui.select_pane(Pane::Annotate, tx);
                }
            },
        );
    }
    // The design's pills beside a name: Modes marks Output's mode tools, Test
    // marks Practice, and History counts what it holds.
    let pill = p
        .rows_v2
        .then(|| match pane {
            Pane::Output => Some(tr("Modes").to_owned()),
            Pane::Practice => Some(tr("Test").to_owned()),
            Pane::History if !ui.history.entries.is_empty() => {
                Some(ui.history.entries.len().to_string())
            }
            #[cfg(hex_capture)]
            Pane::Annotate => Some(ui.settings.capture.hotkey.keycaps().join("+")),
            _ => None,
        })
        .flatten();
    nav_slot(
        p,
        pane.key(),
        pane.icon(),
        pane.title(),
        ui.pane == pane && !ui.labs_open,
        pill,
        move |ui, tx| ui.select_pane(pane, tx),
    )
}

/// Only an actual update needs space above the version and credit.
/// Keep the version and refresh button anchored while a manual check
/// runs, then show its result in the same place. Hourly checks stay quiet.
fn footer(ui: &Ui, p: Paint, cx: &Cx<Ui>) -> El {
    let c = &p.k.c;
    let v2 = p.rows_v2;
    let line = |key: &str, words: &str, color| {
        sidebar_update::styled_line(p, key, words, p.k.ty.small, color)
    };
    // Labs › New settings window: every update status reads fainter than
    // the version, in medium weight.
    let status_line = |words: &str, color| {
        if v2 {
            sidebar_update::styled_line(
                p,
                "update-status",
                words,
                p.k.ty.small_medium,
                c.text_faint,
            )
        } else {
            line("update-status", words, color)
        }
    };
    let build = ui.build_preview.unwrap_or_else(build_kind);
    let status = ui.view.as_ref().map(|view| &view.update_status);
    // The refresh button stands in for "Check for updates" while nothing
    // else is happening; a check already running can't be asked for again.
    let check = match status {
        Some(DesktopUpdateStatus::Current | DesktopUpdateStatus::Failed) => {
            Some(check_button(p, true))
        }
        Some(DesktopUpdateStatus::Checking) => Some(check_button(p, false)),
        _ => None,
    };
    let status = match status {
        None
        | Some(
            DesktopUpdateStatus::Unavailable
            | DesktopUpdateStatus::Available
            | DesktopUpdateStatus::ReadyToRestart
            | DesktopUpdateStatus::SwitchAvailable { .. },
        ) => None,
        // Only a check the person asked for says how it went (#1120); the
        // hourly check alone shows nothing.
        Some(DesktopUpdateStatus::Current) if ui.update_asked => {
            Some(status_line(tr("keybolo is up to date"), c.text_muted))
        }
        Some(DesktopUpdateStatus::Failed) if ui.update_asked => {
            Some(status_line(tr("Couldn't check for updates"), c.text_muted))
        }
        Some(DesktopUpdateStatus::Checking) if ui.update_asked => {
            Some(status_line(tr("Checking for updates…"), p.muted()))
        }
        Some(
            DesktopUpdateStatus::Current
            | DesktopUpdateStatus::Failed
            | DesktopUpdateStatus::Checking,
        ) => None,
        Some(DesktopUpdateStatus::Managed) => {
            Some(status_line(tr("Managed by your organization"), p.muted()))
        }
        Some(DesktopUpdateStatus::Downloading) => {
            Some(status_line(tr("Downloading update"), p.muted()))
        }
        Some(DesktopUpdateStatus::SourceBuild) if matches!(build, BuildKind::Local { .. }) => None,
        Some(DesktopUpdateStatus::SourceBuild) => Some(status_line(
            tr("Updated from your source checkout"),
            p.muted(),
        )),
        Some(DesktopUpdateStatus::PackageManager) => Some(status_line(
            tr("Updated by your package manager"),
            p.muted(),
        )),
        Some(DesktopUpdateStatus::PackageUpdate { command }) => Some(
            text(command.clone())
                .key("update-command")
                .font(p.k.ty.small)
                .color(p.muted())
                .wrap()
                .px(sidebar_v2::footer_pad(p))
                .py(2.0),
        ),
    };
    let version = match build {
        BuildKind::Local { version, commit } => {
            let words = tr_fill("{} · Local build", &version_badge(version));
            let detail = tr("Local build · updates off");
            let version = line("version", &words, c.text_muted)
                .role("group")
                .label(words)
                .help(detail)
                .help_above();
            match commit {
                Some(sha) => version.help_row(sha),
                None => version,
            }
        }
        _ => version_line(ui, p, line("version", &version_label(), p.muted())),
    };
    // The refresh button pins to the right edge of the item column, so the
    // version reads flush-left and the check flush-right, both on the same
    // line as the words beside them. Labs › New settings window sets it right
    // after the version instead, 8 pt from its last letter.
    let version = match check {
        Some(check) if v2 => row()
            .key("version-and-check")
            .h(FOOTER_LINE)
            .center_y()
            .self_start()
            .child(version)
            .child(check.ml(CHECK_PAD - sidebar_v2::footer_pad(p))),
        Some(check) => {
            let pair = row()
                .key("version-and-check")
                .h(FOOTER_LINE)
                .center_y()
                .child(version)
                .child(spacer())
                .child(check);
            // Quit shares this line where the window draws it, so there the
            // pair takes the room Quit leaves rather than the whole column.
            if host::QUIT_IN_WINDOW {
                pair.grow(1.0)
            } else {
                pair.w_full()
            }
        }
        None => version,
    };
    let version = if host::QUIT_IN_WINDOW {
        // Long build labels and translations get a second line rather than
        // crowding the badge or overlaying Quit's hit target.
        row()
            .key("version-and-quit")
            .flex_wrap()
            .justify_between()
            .center_y()
            .child(version)
            .child(
                line("quit", tr("Quit keybolo"), c.text_muted)
                    .role("button")
                    .label(tr("Quit keybolo"))
                    .hover(c.hover)
                    .press(c.pressed)
                    .focusable(true)
                    .focus_ring(2.0, -2.0, c.border_focus)
                    .on_press(|ui: &mut Ui| ui.quit()),
            )
    } else {
        version
    };
    // Labs › New settings window: the design's local-vault chip over the
    // version line.
    let xp_luna = crate::rune_ui::theme::style() == crate::app_settings::AppearanceStyle::Xp
        && !p.k.dark;
    let vault = p.rows_v2.then(|| {
        col()
            .key("vault-chip")
            .px(10.0)
            .py(8.0)
            .gap(2.0)
            .radius(p.k.radius.lg)
            .fill(if xp_luna {
                rune::Color::WHITE.alpha(0.20)
            } else {
                p.k.c.surface_base
            })
            .border(
                p.hair,
                if xp_luna {
                    rune::Color::WHITE.alpha(0.35)
                } else {
                    p.k.c.border_muted
                },
            )
            .child(
                text("100% Local Vault")
                    .key("title")
                    .font(p.k.ty.small_medium)
                    .color(if xp_luna { rune::Color::WHITE } else { p.text() }),
            )
            .child(
                text("No cloud, no account. Your words stay on this PC.")
                    .key("about")
                    .font(p.k.ty.small)
                    .color(if xp_luna {
                        rune::Color::WHITE.alpha(0.88)
                    } else {
                        p.muted()
                    })
                    .wrap(),
            )
    });
    col()
        .key("footer")
        .children(vault)
        .children(status)
        .children(sidebar_update::control(ui, p))
        .children(sidebar_update::notes(ui, p, cx))
        .children(sidebar_update::blocked(ui, p))
        .child(version)
}

/// The titlebar's dictation capsule: a dot, where dictation works, and the
/// keys that start it. Pressing it turns dictation on or off, like the
/// design's.
pub(super) fn dictation_capsule(ui: &Ui, p: Paint) -> El {
    let c = &p.k.c;
    let Some(caps) = super::settings::binding(&ui.settings, ShortcutTarget::Dictation)
        .map(|binding| binding.keycaps().join(" + "))
    else {
        // No shortcut, nothing to advertise; the shortcut row says so.
        return el().key("dictation-capsule").a11y_hidden();
    };
    let running = ui.running();
    let words = if running {
        tr_fill("Ready anywhere · Hold {} to dictate", &caps)
    } else {
        "Dictation paused".to_owned()
    };
    row()
        .key("dictation-capsule")
        .role("button")
        .label(words.clone())
        .h(METRICS.nav_h - 8.0)
        .px(14.0)
        .gap(8.0)
        .center_y()
        .shrink()
        .radius(p.k.radius.xl)
        .fill(c.bg_contrast)
        .hover(c.contrast_hover)
        .press(c.contrast_pressed)
        .focusable(true)
        .focus_ring(2.0, -2.0, c.border_focus)
        .on_press(move |ui: &mut Ui| {
            ui.send(Request::Desktop(if running {
                DesktopAction::StopListening
            } else {
                DesktopAction::StartListening
            }));
        })
        .child(el().key("dot").size(7.0, 7.0).radius(3.5).fill(if running {
            c.bg_accent
        } else {
            c.text_faint
        }))
        .child(
            text(words)
                .key("label")
                .font(p.k.ty.small)
                .color(if p.k.dark { c.text_base } else { c.white })
                .shrink()
                .truncate(),
        )
}

/// The manual update check: a faint refresh glyph as tall as the footer's
/// lines, named and explained for whoever can't see it. While a check runs
/// it stays put but can't be pressed. Labs › New settings window draws it
/// narrower and at icon-faint contrast.
fn check_button(p: Paint, ready: bool) -> El {
    let c = &p.k.c;
    let (pad, ink) = if p.rows_v2 {
        (CHECK_PAD, c.icon_faint)
    } else {
        (SIDEBAR_PAD, p.muted())
    };
    let button = row()
        .key("update-check")
        .size(CHECK_ICON + 2.0 * pad, FOOTER_LINE)
        .center()
        .radius(p.k.radius.sm)
        .role("button")
        .label(tr("Check for updates"))
        .help(tr("Check for updates"))
        .help_above()
        .child(
            icon(&super::icons::REFRESH, CHECK_ICON)
                .key("icon")
                .color(ink)
                .a11y_hidden(),
        );
    if !ready {
        return button.disabled(true);
    }
    button
        .hover(c.hover)
        .press(c.pressed)
        .focusable(true)
        .focus_ring(2.0, -2.0, c.border_focus)
        .on_press(|ui: &mut Ui| {
            ui.update_asked = true;
            ui.send(Request::Desktop(DesktopAction::CheckForUpdates));
        })
}

/// The refresh glyph: small enough to sit with the version's small text.
const CHECK_ICON: f32 = 12.0;

/// Labs › New settings window: room on either side of the refresh glyph.
const CHECK_PAD: f32 = 4.0;

/// OpenCode's site: where the credit at the foot of the sidebar goes.
/// The version itself links to what changed since this build.
fn release_notes_url(ui: &Ui) -> Option<String> {
    // A source or test build has no published notes for its code.
    if ui.build_preview.unwrap_or_else(build_kind) != BuildKind::Release {
        return None;
    }
    // Goldens pin the version, as the version label does.
    let version = if cfg!(test) {
        "0.0.0-dev-12"
    } else {
        crate::VERSION
    };
    crate::updater::notes::release_notes_url(version)
}

/// Published releases can link to their notes; test builds keep their badge.
fn version_line(ui: &Ui, p: Paint, version: El) -> El {
    if let Some(url) = release_notes_url(ui) {
        return version
            .key("release-notes")
            .role("link")
            .label(tr("Release notes"))
            .focusable(true)
            .focus_ring(2.0, -2.0, p.k.c.border_focus)
            .hover(p.k.c.hover)
            .press(p.k.c.pressed)
            .on_press(move |ui: &mut Ui| {
                if ui.live()
                    && let Err(error) = crate::desktop::opencode_catalog::open_url(&url)
                {
                    ui.error = Some(format!("{error:#}"));
                }
            });
    }
    if ui.build_preview.unwrap_or_else(build_kind) != BuildKind::Test {
        return version;
    }
    let c = &p.k.c;
    row()
        .key("version-row")
        .gap(2.0)
        .center_y()
        .child(version.key("version"))
        .child(
            row()
                .key("build-badge")
                .h(16.0)
                .px(8.0)
                .gap(4.0)
                .center_y()
                .radius(p.k.radius.lg)
                .border(p.hair.max(0.5), c.border_muted)
                .child(
                    controls::status_dot(c.text_faint)
                        .size(5.0, 5.0)
                        .radius(2.5),
                )
                .child(
                    text(tr("Test"))
                        .key("label")
                        .font(p.k.ty.small)
                        .color(c.text_muted),
                ),
        )
}

/// What kind of build this is, for the footer's badge. The scenes preview
/// the others on a release build.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum BuildKind {
    Release,
    Local {
        version: &'static str,
        commit: Option<&'static str>,
    },
    Test,
}

fn build_kind() -> BuildKind {
    if crate::app_paths::is_local_build() {
        BuildKind::Local {
            version: crate::VERSION,
            commit: option_env!("HEX_COMMIT"),
        }
    } else if option_env!("HEX_TEST_BUILD") == Some("1") {
        BuildKind::Test
    } else {
        BuildKind::Release
    }
}

/// Equal hit areas for the version, status links and credit.
pub(super) const FOOTER_LINE: f32 = 24.0;

/// A test build names its commit too: dev moves past a release without
/// changing the version.
fn version_label() -> String {
    // Goldens render a fixed version.
    let version = if cfg!(test) { "0.0.0" } else { crate::VERSION };
    match option_env!("HEX_COMMIT") {
        Some(commit) => version_badge(&format!("{version} (test {commit})")),
        None => version_badge(version),
    }
}

/// The version as the footer shows it: a crisp `v` badge rather than the
/// word "Version", translated so each language keeps its own convention.
fn version_badge(version: &str) -> String {
    tr_fill("v{}", version)
}

/// A sidebar item inside its slot. Slots tile the item column, each
/// reaching halfway into the gaps around its item, so wherever the pointer
/// is in the column, the nearest item shows its hover, and a press there
/// selects it.
fn nav_slot(
    p: Paint,
    key: &'static str,
    glyph: &'static Icon,
    title: &'static str,
    on: bool,
    pill: Option<String>,
    press: impl Fn(&mut Ui, &mut Tx) + Copy + 'static,
) -> El {
    let c = &p.k.c;
    let v2 = p.rows_v2;
    // Labs › New settings window: taller items on the larger corner, each
    // leading with its glyph on a tile, every name alike, and the selected
    // item shaded as if pressed.
    let (h, pad, gap, radius) = if v2 {
        (
            sidebar_v2::ITEM_H,
            sidebar_v2::INSET,
            sidebar_v2::LABEL_GAP,
            sidebar_v2::RADIUS,
        )
    } else {
        (METRICS.nav_h, SIDEBAR_PAD, 8.0, p.k.radius.md)
    };
    let radius = tune!(p, nav_radius, corner, radius);
    // The design's nav is plain text: no glyph, just the name in its row.
    // The classic list keeps its icons.
    let lead = (!v2).then(|| {
        icon(glyph, METRICS.icon)
            .key("icon")
            .color(if on { c.icon_accent } else { c.icon_muted })
            .a11y_hidden()
    });
    let xp_luna = crate::rune_ui::theme::style() == crate::app_settings::AppearanceStyle::Xp
        && !p.k.dark;
    let (font, ink) = match (v2, on, xp_luna) {
        (true, true, true) => (p.row_title(), rune::color::hex("#0B5BD3").expect("xp blue")),
        (true, false, true) => (p.row_title(), rune::Color::WHITE.alpha(0.92)),
        (true, _, false) => (p.row_title(), p.text()),
        (false, true, _) => (p.item_title(true), p.text()),
        (false, false, _) => (p.item_title(false), p.muted()),
    };
    let mut item = row()
        .key(key)
        .role("listitem")
        .label(title)
        // The selected pane stays the first tab stop, then Search.
        .tab_index(1)
        .h(tune!(p, nav_h, h))
        .px(tune!(p, nav_pad, pad))
        .gap(tune!(p, nav_gap, gap))
        .center_y()
        .radius(radius)
        .press(c.pressed)
        .press_on_down()
        .on_press(press)
        .child(
            el().key("hover")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(radius)
                .fill(c.hover)
                .group_opacity(0.0, 1.0)
                .a11y_hidden(),
        )
        .children(lead)
        .child(
            text(title)
                .key("label")
                .font(font)
                .color(ink)
                .shrink()
                .truncate()
                .a11y_hidden(),
        );
    // The design's pill on the row's far end.
    if let Some(pill) = pill {
        item = item.child(spacer()).child(
            text(pill)
                .key("pill")
                .font(p.k.ty.mono)
                .color(c.icon_accent)
                .px(7.0)
                .py(2.0)
                .radius(p.k.radius.xl)
                .fill(c.bg_accent.alpha(0.14))
                .a11y_hidden(),
        );
    }
    if on {
        let xp_luna = crate::rune_ui::theme::style()
            == crate::app_settings::AppearanceStyle::Xp
            && !p.k.dark;
        item = item.fill(if v2 {
            if xp_luna {
                rune::Color::WHITE
            } else {
                c.surface_raised_hover
            }
        } else {
            p.selection()
        });
        // The design marks the open item with the strong border, not a wash.
        if v2 {
            item = item.border(p.hair, c.border_strong);
        }
    }
    col()
        .key(format!("{key}-slot"))
        .role("none")
        .py(if v2 { 0.0 } else { NAV_ROW_GAP / 2.0 })
        .hover_group()
        .press_on_down()
        .on_press(press)
        .child(lists::source_item(item, on))
}
