// SPDX-License-Identifier: Apache-2.0
use crate::{
    art::icons::{Glyph, Icon},
    state::{now, App},
    text::{fill, tr},
};
use dioxus::prelude::*;
use falatide_core::{
    progress::{quests, QuestKind, QUEST_XP},
    round::count_due,
};

#[component]
pub fn Practise() -> Element {
    let mut app = use_context::<App>();
    let stops = app.stops.read();
    let save = app.save.read();
    let now = now();
    let blank = Default::default();
    let journey = save.journey().unwrap_or(&blank);
    let due = count_due(&stops, journey, now);
    let all = stops.iter().all(|s| s.is_passed(journey));
    let day = save.today(now);
    rsx! {
        div { class: "column",
            h1 { {tr("tab.practise")} }
            section { class: "panel tide-panel",
                h2 { {tr("game.tide")} }
                p { {match due { 0 => tr("due.none").to_string(), 1 => tr("due.one").to_string(), n => fill(tr("due"), "n", n) }} }
                button { class: "button main wide", "data-enter": "true", disabled: journey.words() < 4, onclick: move |_| app.play_tide(), {tr("play")} }
            }
            section { class: "panel",
                h2 { {tr("quests")} }
                ul { class: "quests",
                    for quest in quests(now.day) {
                        li { key: "{quest.kind:?}",
                            span { {fill(tr(match quest.kind {
                                QuestKind::Rounds => "quest.rounds",
                                QuestKind::Right => "quest.right",
                                QuestKind::Heard => "quest.heard",
                                QuestKind::Typed => "quest.typed",
                                QuestKind::Met => "quest.met",
                                QuestKind::Reviewed => "quest.reviewed",
                                QuestKind::Combo => "quest.combo",
                            }), "n", quest.goal)} }
                            b { if quest.done(&day) == quest.goal { Glyph { icon: Icon::Check } "+{QUEST_XP} XP" } else { "{quest.done(&day)}/{quest.goal}" } }
                            div { class: "bar", "aria-hidden": "true", div { style: "transform:scaleX({quest.done(&day) as f64 / quest.goal as f64})" } }
                        }
                    }
                }
            }
            section { class: "panel",
                h2 { {tr("game.exam")} }
                p { if all { {tr("how.exam")} } else { {tr("exam.locked")} } }
                if let Some(best) = journey.exam { p { b { "{best}%" } } }
                p { class: "quiet", {tr("exam.note")} }
                button { class: "button wide", disabled: !all, onclick: move |_| app.play_exam(), {tr("play")} }
            }
        }
    }
}
