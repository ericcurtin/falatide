// SPDX-License-Identifier: Apache-2.0
use super::{wrong, HintTag, Speaker};
use crate::{
    art::things::Thing,
    state::{App, Verdict},
    text::tr,
};
use dioxus::prelude::*;
use falatide_core::{content::Word, round::Cue};
use std::time::{Duration, Instant};

const DRIFT: f64 = 10.0;
/// The part of the drift after which a catch counts as a near miss.
const LATE: f64 = 0.72;

/// Bottles drift out to sea. Tap the right one in time.
#[component]
pub fn Pick(word: &'static Word, cue: Cue, options: Vec<&'static Word>, right: usize, target: bool) -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to, calm) = (save.settings.from, save.settings.to, save.settings.calm);
    drop(save);
    let began = use_hook(Instant::now);
    let mut chosen = use_signal(|| None::<usize>);
    let hears = app.hears();
    let id = word.id.clone();
    use_hook(|| {
        if matches!(cue, Cue::Hear(_)) {
            app.say(&id, false);
        }
    });
    let answered = app.play.read().as_ref().and_then(|p| p.verdict.clone());
    let lang = if target { to } else { from };
    let mut choose = move |i: usize| {
        if chosen.peek().is_some() {
            return;
        }
        chosen.set(Some(i));
        let near = !calm && began.elapsed() > Duration::from_secs_f64(DRIFT * LATE);
        app.answer(if i == right { Verdict { near, ..super::right() } } else { wrong() });
        if i == right && target {
            app.say(&word.id, false);
        }
    };
    rsx! {
        div { class: "cue",
            match &cue {
                Cue::Hear(id) => rsx! {
                    Speaker { id: id.clone() }
                    if !hears || answered.is_some() {
                        p { class: "cue-text", lang: to.tag(), {word.text().get(to).to_string()} }
                    }
                },
                Cue::Read(text) => rsx! {
                    p { class: "cue-text", lang: from.tag(), "{text}" }
                    HintTag { hint: word.hint }
                },
            }
        }
        ul { class: if calm { "bottles calm" } else { "bottles" }, style: "--drift:{DRIFT}s",
            for (i, option) in options.iter().enumerate() {
                li {
                    key: "{option.id}", class: "row", style: "--i:{i}",
                    onanimationend: move |e| {
                        if e.animation_name() == "drift" && i == right && chosen.peek().is_none() {
                            chosen.set(Some(usize::MAX));
                            app.answer(Verdict { late: true, ..wrong() });
                        }
                    },
                    button {
                        class: match (answered.is_some(), i == right, chosen() == Some(i)) {
                            (true, true, _) => "bottle is-right",
                            (true, _, true) => "bottle is-wrong",
                            (true, ..) => "bottle is-out",
                            _ => "bottle",
                        },
                        lang: lang.tag(), disabled: answered.is_some(),
                        "data-key": "{i + 1}",
                        onclick: move |_| choose(i),
                        if option.drawn && !target { Thing { id: option.id.clone() } }
                        span { {option.text().get(lang).to_string()} }
                    }
                }
            }
        }
    }
}

/// Three crates belong together. Nipper swapped the fourth.
#[component]
pub fn Odd(options: Vec<&'static Word>, right: usize) -> Element {
    let mut app = use_context::<App>();
    let to = app.save.read().settings.to;
    let mut chosen = use_signal(|| None::<usize>);
    let answered = app.play.read().as_ref().is_some_and(|p| p.verdict.is_some());
    rsx! {
        div { class: "cue", p { class: "cue-text small", {tr("how.odd")} } }
        ul { class: "crates",
            for (i, option) in options.iter().copied().enumerate() {
                li { key: "{option.id}", style: "--i:{i}",
                    button {
                        class: match (answered, i == right, chosen() == Some(i)) {
                            (true, true, _) => "crate is-right",
                            (true, _, true) => "crate is-wrong",
                            (true, ..) => "crate is-out",
                            _ => "crate",
                        },
                        lang: to.tag(), disabled: answered, "data-key": "{i + 1}",
                        onclick: move |_| {
                            chosen.set(Some(i));
                            app.answer(if i == right { super::right() } else { wrong() });
                            app.say(&option.id, false);
                        },
                        if option.drawn { Thing { id: option.id.clone() } }
                        span { {option.text().get(to).to_string()} }
                        if answered && i == right { crate::art::people::Nipper { class: "thief" } }
                    }
                }
            }
        }
    }
}
