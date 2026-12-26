// SPDX-License-Identifier: Apache-2.0
use crate::{
    art::{
        people::{Mood, Nipper, Portrait},
        places::Place,
    },
    state::{App, Screen},
    text::say,
};
use dioxus::prelude::*;
use falatide_core::{content::Who, Lang};

/// Two questions, then straight into the first round.
#[component]
pub fn First() -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    drop(save);
    let mut set = move |speak: bool, lang: Lang| {
        app.save.with_mut(|save| {
            let s = &mut save.settings;
            let (one, other) = if speak { (&mut s.from, &mut s.to) } else { (&mut s.to, &mut s.from) };
            if *other == lang {
                *other = *one;
            }
            *one = lang;
        });
    };
    rsx! {
        div { class: "first",
            div { class: "shore", "aria-hidden": "true",
                Place { id: "beach", life: 0.15 }
                div { class: "surf" }
                Nipper {}
                Portrait { who: Who::Lia, mood: Mood::Wow }
            }
            div { class: "first-body", lang: from.tag(),
                p { class: "brand", "Falatide" }
                h1 { {say("first.title", from)} }
                p { {say("first.text", from)} }
                for (speak, key, chosen) in [(true, "speak", from), (false, "learn", to)] {
                    fieldset { key: "{key}",
                        legend { {say(key, from)} }
                        div { class: "langs",
                            for lang in Lang::ALL {
                                button {
                                    key: "{lang.key()}", class: "button", lang: lang.tag(), "aria-pressed": lang == chosen,
                                    onclick: move |_| set(speak, lang), {lang.name()}
                                }
                            }
                        }
                    }
                }
                button {
                    class: "button main wide", "data-enter": "true",
                    onclick: move |_| {
                        app.change(|save| save.started = true);
                        app.go(Screen::Town);
                        app.play_stage(0, 0);
                    },
                    {say("first.go", from)}
                }
            }
        }
    }
}
