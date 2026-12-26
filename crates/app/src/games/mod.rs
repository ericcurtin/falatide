// SPDX-License-Identifier: Apache-2.0
//! The mini-games. Each gets one task, shows it, and books one answer.

pub mod build;
pub mod find;
pub mod pick;
pub mod say;
pub mod serve;
pub mod talk;
pub mod write;

use crate::{
    art::icons::{Glyph, Icon},
    state::{App, Verdict},
    text::tr,
};
use dioxus::prelude::*;
use falatide_core::content::Hint;

pub fn right() -> Verdict {
    Verdict { right: true, note: None, near: false, late: false }
}

pub fn wrong() -> Verdict {
    Verdict { right: false, note: None, near: false, late: false }
}

/// Plays a clip, with a slow button beside it.
#[component]
pub fn Speaker(id: String, #[props(default)] small: bool) -> Element {
    let app = use_context::<App>();
    let slow = id.clone();
    rsx! {
        div { class: if small { "speaker small" } else { "speaker" },
            button { class: "speak", "aria-label": tr("listen"), onclick: move |_| app.say(&id, false),
                Glyph { icon: Icon::Sound }
            }
            button { class: "speak slow", "aria-label": tr("slowly"), onclick: move |_| app.say(&slow, true),
                Glyph { icon: Icon::Slow }
            }
        }
    }
}

#[component]
pub fn HintTag(hint: Option<Hint>) -> Element {
    let key = match hint {
        None => return rsx! {},
        Some(Hint::Friend) => "hint.friend",
        Some(Hint::Polite) => "hint.polite",
        Some(Hint::Group) => "hint.group",
        Some(Hint::Woman) => "hint.woman",
        Some(Hint::Man) => "hint.man",
    };
    rsx! { span { class: "hint", {tr(key)} } }
}
