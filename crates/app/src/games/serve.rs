// SPDX-License-Identifier: Apache-2.0
use super::{right, wrong, Speaker};
use crate::{
    art::{
        people::{Mood, Portrait},
        things::Thing,
    },
    sound::Effect,
    state::App,
    text::tr,
};
use dioxus::prelude::*;
use falatide_core::content::{Order, Word};
use std::collections::BTreeMap;

/// Someone orders out loud. Fill the tray and serve it.
#[component]
pub fn Serve(order: &'static Order, shelf: Vec<&'static Word>) -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    drop(save);
    let mut tray = use_signal(BTreeMap::<usize, u8>::new);
    let answered = app.play.read().as_ref().and_then(|p| p.verdict.clone());
    let hears = app.hears();
    use_hook(|| app.say(&order.id, false));
    let wanted: BTreeMap<usize, u8> = order
        .items
        .iter()
        .filter_map(|item| Some((shelf.iter().position(|w| w.id == item.word)?, item.count)))
        .collect();
    let mood = match &answered {
        Some(v) if v.right => Mood::Glad,
        Some(_) => Mood::Wow,
        None => Mood::Calm,
    };
    let filled = tray.read().clone();
    let solution = wanted.clone();
    let shown = if answered.is_some() { wanted.clone() } else { filled.clone() };
    rsx! {
        div { class: "cue customer",
            Portrait { who: order.who, mood }
            div { class: "bubble",
                Speaker { id: order.id.clone(), small: true }
                if !hears || answered.is_some() {
                    p { lang: to.tag(), {order.text().get(to).to_string()} }
                }
                if answered.is_some() { p { class: "quiet", lang: from.tag(), {order.text().get(from).to_string()} } }
            }
        }
        div { class: if answered.as_ref().is_some_and(|v| v.right) { "tray served" } else { "tray" }, "aria-label": tr("tray"), role: "group",
            if shown.is_empty() { p { class: "quiet", {tr("tray.empty")} } }
            for (i, count) in shown {
                button {
                    key: "{i}", class: "on-tray", disabled: answered.is_some(),
                    onclick: move |_| {
                        let mut tray = tray.write();
                        match tray.get(&i).copied() {
                            Some(n) if n > 1 => { tray.insert(i, n - 1); }
                            _ => { tray.remove(&i); }
                        }
                    },
                    Thing { id: shelf[i].id.clone() }
                    span { class: "count", "{count}" }
                    span { class: "for-reader", lang: from.tag(), {shelf[i].text().get(from).to_string()} }
                }
            }
        }
        ul { class: "shelf",
            for (i, word) in shelf.iter().enumerate() {
                li { key: "{word.id}",
                    button {
                        class: "ware", disabled: answered.is_some() || filled.get(&i).is_some_and(|n| *n >= 9),
                        "data-key": "{i + 1}", "aria-label": word.text().get(from).to_string(),
                        onclick: move |_| {
                            *tray.write().entry(i).or_default() += 1;
                            app.effect(Effect::Tap);
                        },
                        Thing { id: word.id.clone() }
                    }
                }
            }
        }
        if answered.is_none() {
            button {
                class: "button main wide", "data-enter": "true", disabled: filled.is_empty(),
                onclick: move |_| app.answer(if *tray.peek() == solution { right() } else { wrong() }),
                {tr("serve")}
            }
        }
    }
}
