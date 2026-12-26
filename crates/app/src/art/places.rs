// SPDX-License-Identifier: Apache-2.0
//! The places of the town, as they stand on the map. Drawn in a 160 by 120 box, the ground at 104.

use dioxus::prelude::*;

/// The drawing of a place, by its id in the course.
fn place(id: &str) -> &'static str {
    match id {
        "beach" => {
            r##"<ellipse cx="80" cy="106" rx="70" ry="9" fill="#EBCB8F"/><path d="M28 104V64l17-16 17 16v40z" fill="#FF6B4A"/><path d="M45 48l17 16v40H45z" fill="#E2553A"/><path d="M36 104V74h18v30z" fill="#FBF4E6"/><path d="M66 104V68l15-14 15 14v36z" fill="#1FA6A0"/><path d="M81 54l15 14v36H81z" fill="#178580"/><path d="M73 104V78h16v26z" fill="#FBF4E6"/><path d="M118 104V52" stroke="#8A5A3B" stroke-width="4"/><path d="M92 58c4-20 48-20 52 0-9-5-17-5-26 0-9-5-17-5-26 0z" fill="#FFC247"/><path d="M107 45c3-3 19-3 22 0l-11 13z" fill="#FBF4E6"/>"##
        }
        _ => {
            r##"<ellipse cx="80" cy="106" rx="66" ry="8" fill="#DCC08A"/><path d="M36 104V56l44-26 44 26v48z" fill="#FBF4E6"/><path d="M28 60l52-32 52 32-6 6-46-28-46 28z" fill="#FF6B4A"/><path d="M70 104V78h20v26z" fill="#1FA6A0"/><path d="M46 70h16v16H46zM98 70h16v16H98z" fill="#FFC247"/>"##
        }
    }
}

/// `life` runs from 0, bare and grey, to 1, fully restored.
#[component]
pub fn Place(id: String, life: f64) -> Element {
    let grey = 1.0 - life.clamp(0.0, 1.0);
    rsx! {
        svg {
            class: "place", view_box: "0 0 160 120", "aria-hidden": "true",
            style: "--grey:{grey}",
            g { dangerous_inner_html: place(&id) }
        }
    }
}
