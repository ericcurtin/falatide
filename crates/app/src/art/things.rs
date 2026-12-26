// SPDX-License-Identifier: Apache-2.0
//! Things that can be found, ordered and collected. Flat shapes in a 64 by 64 box.

mod body;
mod clothes;
mod desk;
mod food;
mod home;
mod lost;
mod nature;
mod town;

use dioxus::prelude::*;

/// The drawing of a word, by the word's id, or of a lost thing, `lost-` and the unit's id.
pub fn thing(id: &str) -> Option<&'static str> {
    [food::art, home::art, clothes::art, body::art, desk::art, nature::art, town::art, lost::art]
        .iter()
        .find_map(|art| art(id))
}

#[component]
pub fn Thing(id: String, #[props(default)] class: &'static str) -> Element {
    match thing(&id) {
        Some(art) => rsx! {
            svg { class: "thing {class}", view_box: "0 0 64 64", "aria-hidden": "true", g { dangerous_inner_html: art } }
        },
        None => rsx! {},
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::{content, Lang};
    use std::collections::HashMap;

    fn lost() -> impl Iterator<Item = (String, String)> {
        content::a1().units.iter().map(|u| (format!("lost-{}", u.id), format!("lost.{}", u.id)))
    }

    #[test]
    fn every_drawn_word_has_its_own_drawing() {
        let words = content::a1().words().filter(|w| w.drawn).map(|w| w.id.clone());
        let mut seen: HashMap<&str, String> = HashMap::new();
        for id in words.chain(lost().map(|(id, _)| id)) {
            let art = thing(&id).unwrap_or_else(|| panic!("no drawing for {id}"));
            if let Some(other) = seen.insert(art, id.clone()) {
                panic!("{id} and {other} have the same drawing");
            }
        }
        assert!(seen.len() > 200);
    }

    #[test]
    fn every_lost_thing_has_a_name() {
        for (_, key) in lost() {
            for lang in [Lang::En, Lang::Pt, Lang::Br, Lang::Es] {
                assert!(content::interface(&key, lang).is_some_and(|name| !name.is_empty()), "no {key}");
            }
        }
    }

    /// The drawings are put into the page as they are, many at a time.
    #[test]
    fn drawings_are_plain_closed_shapes() {
        let words = content::a1().words().filter(|w| w.drawn).map(|w| w.id.clone());
        for id in words.chain(lost().map(|(id, _)| id)) {
            let art = thing(&id).unwrap();
            for banned in ["id=", "<text", "<image", "filter", "Gradient", "url("] {
                assert!(!art.contains(banned), "{id} contains {banned}");
            }
            assert_eq!(art.matches("<g").count(), art.matches("</g>").count(), "{id}");
            assert_eq!(art.matches('<').count(), art.matches('>').count(), "{id}");
            assert_eq!(art.matches('"').count() % 2, 0, "{id}");
        }
    }
}
