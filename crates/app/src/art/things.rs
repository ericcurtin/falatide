// SPDX-License-Identifier: Apache-2.0
//! Things that can be found, ordered and collected. Flat shapes in a 64 by 64 box.

use dioxus::prelude::*;

/// The drawing of a word, by the word's id.
pub fn thing(id: &str) -> Option<&'static str> {
    Some(match id {
        "boat" => {
            r##"<path d="M31 8v34" stroke="#8A5A3B" stroke-width="3.500" stroke-linecap="round"/><path d="M34 10c12 6 17 16 18 28H34z" fill="#FBF4E6"/><path d="M34 10c12 6 17 16 18 28h-7c-1-10-4-19-11-28z" fill="#E6DAC0"/><path d="M28 14c-9 6-14 14-15 24h15z" fill="#FF6B4A"/><path d="M6 42h52c-2 10-8 15-15 15H20c-7 0-12-5-14-15z" fill="#2F4A9E"/><path d="M6 42h52l-1 5H7z" fill="#4C6BC8"/>"##
        }
        "crab" => {
            r##"<path d="M12 40l-7 4M13 45l-5 7M52 40l7 4M51 45l5 7" stroke="#C7412A" stroke-width="3" stroke-linecap="round"/><path d="M15 26C6 25 3 18 5 11c3 3 5 3 7 2 0-3 1-5 3-6 4 6 4 12 0 19zM49 26c9-1 12-8 10-15-3 3-5 3-7 2 0-3-1-5-3-6-4 6-4 12 0 19z" fill="#FF6B4A"/><ellipse cx="32" cy="38" rx="20" ry="14" fill="#FF6B4A"/><path d="M13 42c4 12 34 12 38 0-6 4-32 4-38 0z" fill="#E2553A"/><path d="M26 26v-6M38 26v-6" stroke="#E2553A" stroke-width="3"/><circle cx="26" cy="18" r="4.500" fill="#FFF"/><circle cx="38" cy="18" r="4.500" fill="#FFF"/><circle cx="27" cy="18.500" r="2" fill="#1B1A2E"/><circle cx="37" cy="18.500" r="2" fill="#1B1A2E"/>"##
        }
        "shell" => {
            r##"<path d="M32 56C16 50 7 38 7 25 11 14 20 8 32 8s21 6 25 17c0 13-9 25-25 31z" fill="#FFB9A3"/><path d="M32 56V9M32 56L18 13M32 56L46 13M32 56L8 28M32 56l24-28" stroke="#E98468" stroke-width="2.500"/><path d="M24 51h16l4 7H20z" fill="#E98468"/>"##
        }
        _ => return None,
    })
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
