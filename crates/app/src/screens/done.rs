// SPDX-License-Identifier: Apache-2.0
use super::town::game_name;
use crate::{
    art::{
        icons::{Glyph, Icon},
        people::{Mood, Portrait},
        places::Place,
    },
    state::{App, Screen},
    text::{fill, tr},
};
use dioxus::prelude::*;
use falatide_core::{
    content::Who,
    path::{CHECKPOINT, PASS},
    progress::{Record, QUEST_XP},
};

pub fn record_name(record: Record) -> &'static str {
    tr(match record {
        Record::Combo => "record.combo",
        Record::RoundXp => "record.round",
        Record::DayXp => "record.day",
        Record::DayRight => "record.right",
    })
}

#[component]
pub fn Finished() -> Element {
    let mut app = use_context::<App>();
    let Some(done) = app.done.read().clone() else { return rsx! {} };
    let mut copied = use_signal(|| false);
    let from = app.save.read().settings.from;
    let words = app.save.read().journey().map_or(0, |j| j.words());
    let points = done.report.points;
    let quests = done.report.quests.len() as u32 * QUEST_XP;
    let failed = done.percent.filter(|p| *p < PASS);
    let stops = app.stops.read();
    let opened = done.at.filter(|(_, stage)| *stage == CHECKPOINT && failed.is_none());
    let opened = opened.and_then(|(id, _)| stops.iter().find(|s| s.id == id));
    let rows = [
        ("points.right", points.right),
        ("points.combo", points.combo),
        ("points.clean", points.clean),
        ("points.first", points.first),
        ("points.quest", quests),
    ];
    let share = {
        let text = fill(tr("share.text"), "right", done.tally.right);
        let text = fill(&text, "all", done.tally.right + done.tally.wrong);
        fill(&fill(&text, "combo", done.tally.combo), "words", words)
    };
    rsx! {
        div { class: "finished",
            if let Some(stop) = opened {
                div { class: "restored", Place { id: stop.units[0].place.clone(), life: 1.0 } }
                h1 { {stop.units[0].title.get(from).to_string()} }
                p { {stop.units[0].story.get(from).to_string()} }
            } else {
                Portrait { who: Who::Rosa, mood: if failed.is_some() { Mood::Calm } else { Mood::Glad }, class: "large" }
                h1 { if failed.is_some() { {game_name(done.game)} } else { {tr("done")} } }
                if let Some(percent) = failed { p { {fill(tr("done.fail"), "n", percent)} } }
            }
            if done.game == falatide_core::path::Game::Exam && failed.is_none() {
                h2 { {tr("exam.done")} }
                p { class: "quiet", {tr("exam.note")} }
            }
            ul { class: "points",
                for (key, value) in rows.into_iter().filter(|r| r.1 > 0) {
                    li { key: "{key}", span { {tr(key)} } b { "+{value}" } }
                }
                li { class: "total", span { {tr("points.total")} } b { "{points.total() + quests} XP" } }
            }
            for (record, old, new) in done.report.records.iter().copied() {
                p { key: "{record:?}", class: "news gold", Glyph { icon: Icon::Star }
                    span { b { {tr("record")} ": {new}" } {record_name(record)} ", " {fill(tr("record.was"), "n", old)} }
                }
            }
            if done.report.new_day {
                p { class: "news", Glyph { icon: Icon::Flame } span { b { "{done.report.streak}" } {tr("streak")} } }
            }
            if let Some(level) = done.report.level_up {
                p { class: "news", Glyph { icon: Icon::Shell } span { b { {fill(tr("level.up"), "n", level)} } } }
            }
            div { class: "two",
                button {
                    class: "button",
                    onclick: move |_| {
                        document::eval(&format!(
                            "const t = {share:?}; const old = () => {{ const a = document.createElement('textarea'); a.value = t; document.body.append(a); a.select(); document.execCommand('copy'); a.remove(); }};
                             navigator.clipboard?.writeText ? navigator.clipboard.writeText(t).catch(old) : old();"
                        ));
                        copied.set(true);
                    },
                    if copied() { {tr("share.done")} } else { {tr("share")} }
                }
                button { class: "button main", "data-enter": "true", onclick: move |_| app.go(Screen::Town), {tr("go-on")} }
            }
        }
    }
}
