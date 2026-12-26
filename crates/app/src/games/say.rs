// SPDX-License-Identifier: Apache-2.0
use super::{right, Speaker};
use crate::{
    art::people::{Mood, Portrait},
    state::{App, Verdict},
    text::tr,
};
use dioxus::prelude::*;
use falatide_core::content::{Line, Who};

/// Hear a line, say it out loud, and judge it yourself.
#[component]
pub fn Say(line: &'static Line) -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    drop(save);
    let answered = app.play.read().as_ref().is_some_and(|p| p.verdict.is_some());
    use_hook(|| app.say(&line.id, false));
    let text = line.text().get(to).to_string();
    // Room to say it at an easy pace.
    let time = 1.6 + text.chars().count() as f64 * 0.11;
    let mut turn = use_signal(|| 0u32);
    let note = text.clone();
    rsx! {
        div { class: "cue",
            Portrait { who: line.who.unwrap_or(Who::Teo), mood: Mood::Glad, class: "large" }
            p { class: "cue-text", lang: to.tag(), "{text}" }
            p { class: "quiet", lang: from.tag(), {line.text().get(from).to_string()} }
            Speaker { id: line.id.clone() }
        }
        div { class: "your-turn",
            p { {tr("say.now")} }
            for n in [turn()] {
                div { key: "{n}", class: "breath", style: "--time:{time}s", "aria-hidden": "true" }
            }
        }
        if !answered {
            p { class: "quiet center", {tr("say.how")} }
            div { class: "three",
                button {
                    class: "button", "data-key": "1",
                    onclick: move |_| { turn += 1; app.say(&line.id, true); },
                    {tr("say.again")}
                }
                button { class: "button", "data-key": "2", onclick: move |_| app.answer(Verdict { note: Some(note.clone()), ..right() }), {tr("say.close")} }
                button { class: "button main", "data-key": "3", "data-enter": "true", onclick: move |_| app.answer(right()), {tr("say.good")} }
            }
        }
    }
}
