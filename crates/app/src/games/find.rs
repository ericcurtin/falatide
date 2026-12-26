// SPDX-License-Identifier: Apache-2.0
use super::{right, wrong, Speaker};
use crate::{art::things::Thing, state::App};
use dioxus::prelude::*;
use falatide_core::content::Word;

/// Where things lie, in percent of the scene, with a tilt and a size.
const SPOTS: [(u32, u32, i32, u32); 8] = [
    (4, 6, -8, 100),
    (38, 2, 6, 88),
    (71, 8, -4, 104),
    (18, 36, 9, 92),
    (55, 34, -10, 108),
    (2, 66, 5, 104),
    (37, 68, -6, 96),
    (70, 64, 8, 100),
];

/// Things lie about after the tide. Find the one you hear.
#[component]
pub fn Find(word: &'static Word, among: Vec<&'static Word>) -> Element {
    let mut app = use_context::<App>();
    let (from, to) = {
        let save = app.save.read();
        (save.settings.from, save.settings.to)
    };
    let mut chosen = use_signal(|| None::<usize>);
    let hears = app.hears();
    let answered = app.play.read().as_ref().is_some_and(|p| p.verdict.is_some());
    use_hook(|| app.say(&word.id, false));
    rsx! {
        div { class: "cue",
            Speaker { id: word.id.clone() }
            if !hears || answered {
                p { class: "cue-text", lang: to.tag(), {word.text().get(to).to_string()} }
            }
        }
        div { class: "scene",
            for (i, option) in among.iter().copied().enumerate() {
                button {
                    key: "{option.id}",
                    class: match (answered, option.id == word.id, chosen() == Some(i)) {
                        (true, true, _) => "spot is-right",
                        (true, _, true) => "spot is-wrong",
                        (true, ..) => "spot is-out",
                        _ => "spot",
                    },
                    style: {
                        let (x, y, tilt, size) = SPOTS[i % SPOTS.len()];
                        format!("--x:{x}%;--y:{y}%;--tilt:{tilt}deg;--size:{size}%;--i:{i}")
                    },
                    disabled: answered, "data-key": "{i + 1}", "aria-label": option.text().get(from).to_string(),
                    onclick: move |_| {
                        chosen.set(Some(i));
                        app.answer(if option.id == word.id { right() } else { wrong() });
                    },
                    Thing { id: option.id.clone() }
                }
            }
        }
    }
}
