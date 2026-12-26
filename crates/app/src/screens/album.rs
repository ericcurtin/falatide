// SPDX-License-Identifier: Apache-2.0
use super::done::record_name;
use crate::{state::App, text::tr};
use dioxus::prelude::*;
use falatide_core::progress::Record;

#[component]
pub fn Album() -> Element {
    let app = use_context::<App>();
    let stops = app.stops.read();
    let save = app.save.read();
    let blank = Default::default();
    let journey = save.journey().unwrap_or(&blank);
    let passed = stops.iter().filter(|s| s.is_passed(journey)).count();
    let words: usize = stops.iter().map(|s| s.words.len()).sum();
    let endings: usize =
        stops.iter().flat_map(|s| &s.units).flat_map(|u| &u.talk.steps).filter(|s| s.ending.is_some()).count();
    let records = [Record::Combo, Record::RoundXp, Record::DayXp, Record::DayRight];
    rsx! {
        div { class: "column",
            h1 { {tr("tab.album")} }
            ul { class: "figures",
                for (key, have, all) in [("words", journey.words(), words), ("places", passed, stops.len()), ("endings", journey.endings.len(), endings)] {
                    li { key: "{key}", b { "{have}" span { "/{all}" } } {tr(key)} }
                }
            }
            section { class: "panel",
                h2 { {tr("records")} }
                if save.records.is_empty() { p { class: "quiet", {tr("record.none")} } }
                ul { class: "points",
                    for record in records {
                        if let Some(value) = save.records.get(&record) {
                            li { key: "{record:?}", span { {record_name(record)} } b { "{value}" } }
                        }
                    }
                }
            }
        }
    }
}
