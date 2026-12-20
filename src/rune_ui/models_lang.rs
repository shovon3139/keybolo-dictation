//! Models & Languages: the design's own view of the speech models on this PC
//! and the languages dictation hears. Every control is a real setting: the
//! model cards switch through the same picker as General's row, and the
//! language pills edit the list Labs › Only my languages limits Auto to.

use super::*;
use crate::labs::Feature;
use crate::rune_ui::controls::pressable_row;
use crate::transcription::models::{
    self as transcription_models, AUTO_LANGUAGE, ModelRef, language_name, menu_order,
};

pub(super) fn header_actions(ui: &Ui, p: Paint) -> Vec<El> {
    vec![super::model_import::add_button(ui, p)]
}

pub(super) fn pane(ui: &Ui, p: Paint) -> El {
    let mut content = controls::page(p, "models-content");
    content = content.child(only_my_languages(ui, p));
    let mut cards: Vec<El> = Vec::new();
    for model in transcription_models::all_models() {
        if !model.available() {
            continue;
        }
        cards.push(model_card(ui, p, &model));
    }
    content = content.child(col().key("model-grid").gap(14.0).children({
        let mut rows = Vec::new();
        let mut cards = cards.into_iter();
        while let Some(first) = cards.next() {
            rows.push(
                row()
                    .gap(14.0)
                    .child(first.grow(1.0))
                    .children(cards.next().map(|card| card.grow(1.0))),
            );
        }
        rows
    }));
    super::settings_body(p, "models-scroll", content)
}

/// The design's `"Only My Languages" Mode` card: the lab's switch and the
/// languages Auto picks among, as pills.
fn only_my_languages(ui: &Ui, p: Paint) -> El {
    let c = &p.k.c;
    let on = Feature::OnlyMyLanguages.on(&ui.settings);
    let model = transcription_models::definition(ui.settings.transcription.model);
    let offered = menu_order(&model.auto_language_choices());
    let saved = &ui.settings.labs.auto_languages;
    let auto = ui.settings.transcription.language == AUTO_LANGUAGE;
    const SHOWN: usize = 10;
    let pills = offered.iter().take(SHOWN).map(|&code| {
        let chosen = saved.iter().any(|saved| saved == code);
        let usable = on && auto;
        let mut pill = row()
            .key(format!("language-{code}"))
            .role("checkbox")
            .checked(chosen)
            .label(language_name(code))
            .px(12.0)
            .py(5.0)
            .radius(p.k.radius.xl)
            .border(
                p.hair,
                if chosen {
                    c.border_strong
                } else {
                    c.border_muted
                },
            )
            .fill(if chosen {
                c.bg_accent.alpha(0.14)
            } else {
                c.surface_raised
            })
            .child(
                text(language_name(code))
                    .font(p.k.ty.small)
                    .color(if chosen { c.icon_accent } else { p.muted() }),
            );
        if usable {
            pill = pill
                .hover(c.hover)
                .press(c.pressed)
                .focusable(true)
                .focus_ring(2.0, -2.0, c.border_focus)
                .on_press(move |ui: &mut Ui| toggle_language(ui, code));
        }
        pressable_row(pill, chosen)
    });
    controls::card_surface(p, "only-my-languages")
        .px(18.0)
        .py(16.0)
        .gap(12.0)
        .child(
            row()
                .key("head")
                .justify_between()
                .gap(12.0)
                .center_y()
                .child(
                    col()
                        .key("copy")
                        .gap(3.0)
                        .shrink()
                        .child(
                            text(tr("\"Only My Languages\" Mode"))
                                .key("title")
                                .font(p.row_title())
                                .color(p.text()),
                        )
                        .child(
                            text(tr("Auto-detect strictly between the languages you speak."))
                                .key("desc")
                                .font(p.k.ty.small)
                                .color(p.muted()),
                        ),
                )
                .child(
                    pressable_row(
                        row()
                            .key("only-my-languages-switch")
                            .role("switch")
                            .checked(on)
                            .label(tr("\"Only My Languages\" Mode"))
                            .child(controls::row_switch(p, on)),
                        on,
                    )
                    .on_press(|ui: &mut Ui| {
                        ui.update(|settings| {
                            let on = !Feature::OnlyMyLanguages.on(settings);
                            Feature::OnlyMyLanguages.set(settings, on);
                        });
                    }),
                ),
        )
        .child(
            row()
                .key("languages")
                .gap(8.0)
                .flex_wrap()
                .children(pills)
                .children((offered.len() > SHOWN).then(|| {
                    text(format!("+{}", offered.len() - SHOWN))
                        .key("more")
                        .font(p.k.ty.small)
                        .color(p.faint())
                        .py(5.0)
                })),
        )
        .children((!auto).then(|| {
            text(tr("The pills apply while Language is Auto."))
                .key("auto-note")
                .font(p.k.ty.small)
                .color(p.faint())
        }))
}

fn toggle_language(ui: &mut Ui, code: &'static str) {
    ui.update(|settings| {
        let list = &mut settings.labs.auto_languages;
        match list.iter().position(|saved| saved == code) {
            Some(index) => {
                list.remove(index);
            }
            None => list.push(code.to_owned()),
        }
    });
}

/// One speech model: what it is, its size, and the action its state offers -
/// switch to it, download it, or read its preparation.
fn model_card(ui: &Ui, p: Paint, model: &ModelRef) -> El {
    let c = &p.k.c;
    let language = ui.settings.transcription.language.clone();
    let installed = ui.picker.installed(model, model.language_for(&language));
    let active = super::picker::transcription_selection_is_active(
        &ui.settings.transcription,
        model,
        installed,
    );
    let preparing = super::picker::preparation(ui, model);
    let badge = if active {
        tr("Active")
    } else if let Some((label, _)) = &preparing {
        label.as_str()
    } else if installed {
        tr("Ready")
    } else {
        tr("Download")
    };
    let size = model
        .download_bytes()
        .map_or_else(|| tr("Size unknown").to_owned(), bytes_label);
    let facts = if model.languages.is_empty() {
        tr("Language not named").to_owned()
    } else if model.languages.len() == 1 {
        match model.languages[0] {
            // A model that hears any language the engine hands it.
            "*" => tr("Any language").to_owned(),
            only => language_name(only).to_owned(),
        }
    } else {
        tr_fill("{} languages", &model.languages.len().to_string())
    };
    let runtime = if model.runtime.is_gguf() {
        tr("Runs here, offline")
    } else {
        tr("Uses this system's speech")
    };
    let action = if active {
        controls::button(
            p,
            &format!("model-{:?}-details", model.id),
            tr("Details"),
            controls::ButtonKind::Secondary,
            |ui: &mut Ui, _| super::picker::open(ui),
        )
    } else {
        let id = model.id;
        controls::button(
            p,
            &format!("model-{id:?}-use"),
            if installed {
                tr("Switch")
            } else {
                tr("Download")
            },
            controls::ButtonKind::Secondary,
            move |ui: &mut Ui, _| {
                let model = transcription_models::definition(id);
                super::picker::choose(ui, &model);
            },
        )
    };
    let about = match model.word_error_rate {
        Some(rate) => format!("{facts} · {runtime} · {rate:.1}% word error"),
        None => format!("{facts} · {runtime}"),
    };
    controls::card_surface(p, &format!("model-{:?}", model.id))
        .px(18.0)
        .py(16.0)
        .gap(8.0)
        .border(
            p.hair,
            if active {
                c.border_strong
            } else {
                c.border_muted
            },
        )
        .child(
            row()
                .key("head")
                .justify_between()
                .gap(10.0)
                .center_y()
                .child(
                    text(model.name.as_ref())
                        .key("name")
                        .font(p.row_title())
                        .color(p.text())
                        .shrink()
                        .truncate(),
                )
                .child(
                    text(badge.to_owned())
                        .key("badge")
                        .font(p.k.ty.mono)
                        .color(if active { c.icon_accent } else { p.faint() })
                        .px(8.0)
                        .py(2.0)
                        .radius(p.k.radius.xl)
                        .fill(if active {
                            c.bg_accent.alpha(0.14)
                        } else {
                            c.surface_raised
                        }),
                ),
        )
        .child(
            text(about)
                .key("about")
                .font(p.k.ty.small)
                .color(p.muted())
                .wrap(),
        )
        .child(
            row()
                .key("foot")
                .justify_between()
                .gap(10.0)
                .center_y()
                .child(text(size).key("size").font(p.k.ty.mono).color(p.faint()))
                .child(action),
        )
}

/// A model's size the way the picker writes one: `2.4 GB`, `640 MB`.
fn bytes_label(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
    } else {
        format!("{} MB", bytes / 1_000_000)
    }
}
