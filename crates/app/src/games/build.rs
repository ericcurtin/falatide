// SPDX-License-Identifier: Apache-2.0
use super::{right, wrong, HintTag};
use crate::{
    art::people::{Mood, Portrait},
    sound::Effect,
    state::{App, Verdict},
    text::tr,
};
use dioxus::prelude::*;
use falatide_core::{
    content::{Line, Who},
    round::check_build,
};

/// Lay stepping stones in the right order before the water covers them.
#[component]
pub fn Build(line: &'static Line, pieces: Vec<String>) -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to, calm) = (save.settings.from, save.settings.to, save.settings.calm);
    drop(save);
    let mut laid = use_signal(Vec::<usize>::new);
    let answered = app.play.read().as_ref().and_then(|p| p.verdict.clone());
    let time = 14 + 4 * pieces.len();
    let mut cross = {
        let pieces = pieces.clone();
        move |late: bool| {
            let words: Vec<String> = laid.peek().iter().map(|i| pieces[*i].clone()).collect();
            let good = check_build(line, &words, to);
            app.answer(if good { right() } else { Verdict { late, ..wrong() } });
            app.say(&line.id, false);
        }
    };
    let mut sunk = cross.clone();
    let stones = laid.read().clone();
    let state = match &answered {
        Some(v) if v.right => "water crossed",
        Some(_) => "water soaked",
        None => "water",
    };
    rsx! {
        div { class: "cue",
            div { class: "ask",
                Portrait { who: line.who.unwrap_or(Who::Lia), mood: if answered.as_ref().is_some_and(|v| v.right) { Mood::Glad } else { Mood::Calm } }
                div {
                    p { class: "cue-text small", lang: from.tag(), {line.text().get(from).to_string()} }
                    HintTag { hint: line.hint }
                }
            }
        }
        div { class: state, lang: to.tag(),
            div {
                class: if calm { "tide still" } else { "tide" }, style: "--time:{time}s", "aria-hidden": "true",
                onanimationend: move |e| {
                    if e.animation_name() == "rise" && app.play.peek().as_ref().is_some_and(|p| p.verdict.is_none()) {
                        sunk(true);
                    }
                },
            }
            ol { class: "stones",
                for (place, i) in stones.iter().copied().enumerate() {
                    li { key: "{i}",
                        button {
                            class: "stone", disabled: answered.is_some(),
                            onclick: move |_| {
                                laid.write().remove(place);
                                app.effect(Effect::Tap);
                            },
                            "{pieces[i]}"
                        }
                    }
                }
                if stones.is_empty() { li { class: "gap", "aria-hidden": "true" } }
            }
        }
        ul { class: "pieces", lang: to.tag(),
            for (i, piece) in pieces.iter().enumerate() {
                li { key: "{i}",
                    button {
                        class: if stones.contains(&i) { "stone used" } else { "stone" },
                        disabled: stones.contains(&i) || answered.is_some(), "data-key": "{i + 1}",
                        onclick: move |_| {
                            laid.write().push(i);
                            app.effect(Effect::Tap);
                        },
                        "{piece}"
                    }
                }
            }
        }
        if answered.is_none() {
            button { class: "button main wide", "data-enter": "true", disabled: stones.is_empty(), onclick: move |_| cross(false), {tr("cross")} }
        }
    }
}
