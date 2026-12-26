// SPDX-License-Identifier: Apache-2.0
use crate::{
    art::{
        icons::{Glyph, Icon},
        people::{name, Mood, Portrait},
    },
    sound::Effect,
    state::App,
    text::{fill, tr},
};
use dioxus::prelude::*;
use falatide_core::content::{Ending, Talk as Script, Who};

/// One thing said so far.
#[derive(Clone, PartialEq)]
struct Said {
    who: Who,
    id: String,
    text: String,
    meaning: String,
}

/// Three shells, as many of them lit as the ending is worth.
fn shells(ending: Ending) -> [&'static str; 3] {
    match ending {
        Ending::Great => ["on", "on", "on"],
        Ending::Fine => ["on", "on", ""],
        Ending::Odd => ["on", "", ""],
    }
}

#[component]
pub fn Talk(unit: &'static str, talk: &'static Script) -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    drop(save);
    let line = move |at: usize| {
        let step = &talk.steps[at];
        let text = step.text();
        Said {
            who: step.who,
            id: format!("{unit}-t-{}", step.id),
            text: text.get(to).into(),
            meaning: text.get(from).into(),
        }
    };
    let mut at = use_signal(|| 0usize);
    let mut said = use_signal(|| vec![line(0)]);
    let mut open = use_signal(|| None::<usize>);
    use_hook(|| app.say(&line(0).id, false));
    let step = &talk.steps[at()];
    let who = step.who;
    let mood = match step.ending {
        Some(Ending::Great) => Mood::Glad,
        Some(Ending::Odd) => Mood::Wow,
        _ if said.read().len() % 4 == 3 => Mood::Glad,
        _ => Mood::Calm,
    };
    let endings = talk.steps.iter().filter(|s| s.ending.is_some()).count();
    let seen = {
        let save = app.save.read();
        let prefix = format!("{unit}-");
        save.journey().map_or(0, |j| j.endings.iter().filter(|e| e.starts_with(&prefix)).count())
    };
    let choose = move |i: usize| {
        let choice = &talk.steps[at()].choices[i];
        let Some(next) = talk.steps.iter().position(|s| s.id == choice.go) else { return };
        let text = choice.text();
        let id = format!("{unit}-t-{}{i}", talk.steps[at()].id);
        said.write().push(Said { who: Who::You, id, text: text.get(to).into(), meaning: text.get(from).into() });
        said.write().push(line(next));
        open.set(None);
        at.set(next);
        app.said();
        app.effect(Effect::Tap);
        app.say(&line(next).id, false);
        if let Some(ending) = talk.steps[next].ending {
            app.end_talk(unit, &talk.steps[next].id, ending);
        }
        document::eval("requestAnimationFrame(() => { const e = document.querySelector('.chat'); e?.scrollTo({ top: e.scrollHeight, behavior: 'smooth' }); });");
    };
    rsx! {
        div { class: "talk-head",
            Portrait { who, mood, class: "large" }
            div { h2 { lang: from.tag(), {talk.title.get(from).to_string()} } p { class: "quiet", {name(who)} } }
        }
        ol { class: "chat", "aria-live": "polite",
            for (i, bubble) in said.read().iter().cloned().enumerate() {
                li { key: "{i}", class: if bubble.who == Who::You { "said mine" } else { "said" },
                    button {
                        class: "bubble", "aria-expanded": open() == Some(i),
                        onclick: move |_| {
                            app.say(&bubble.id, false);
                            open.set(if open() == Some(i) { None } else { Some(i) });
                        },
                        span { lang: to.tag(), "{bubble.text}" }
                        if open() == Some(i) { span { class: "quiet", lang: from.tag(), "{bubble.meaning}" } }
                    }
                }
            }
        }
        if let Some(ending) = step.ending {
            div { class: "ending",
                h2 { {tr(match ending { Ending::Great => "ending.great", Ending::Fine => "ending.fine", Ending::Odd => "ending.odd" })} }
                p { class: "shells", "aria-hidden": "true",
                    for (n, class) in shells(ending).into_iter().enumerate() {
                        Glyph { key: "{n}", icon: Icon::Shell, class }
                    }
                }
                p { class: "quiet", {fill(&fill(tr("ending.more"), "n", endings), "seen", seen)} }
                button { class: "button main wide", "data-enter": "true", onclick: move |_| app.next(), {tr("go-on")} }
            }
        } else {
            ul { class: "answers",
                for (i, choice) in step.choices.iter().enumerate() {
                    li { key: "{at}-{i}",
                        button {
                            class: "button wide reply", lang: to.tag(), "data-key": "{i + 1}",
                            onclick: { let mut choose = choose; move |_| choose(i) },
                            {choice.text().get(to).to_string()}
                        }
                    }
                }
            }
        }
    }
}
