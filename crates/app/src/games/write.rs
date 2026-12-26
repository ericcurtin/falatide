// SPDX-License-Identifier: Apache-2.0
use super::{right, wrong, HintTag, Speaker};
use crate::{
    art::things::Thing,
    state::{App, Verdict},
    text::{fill, tr},
};
use dioxus::prelude::*;
use falatide_core::{
    answer::{check, Verdict as Checked},
    content::{Kind, Notice as Sign, Text, Word},
    Lang,
};

/// Letters that a plain keyboard hides.
fn letters(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::En => &[],
        Lang::Pt | Lang::Br => &["ã", "á", "à", "â", "é", "ê", "í", "ó", "ô", "õ", "ú", "ç"],
        Lang::Es => &["á", "é", "í", "ó", "ú", "ü", "ñ"],
    }
}

/// A text field with the special letters below it.
#[component]
fn Field(accepted: Vec<String>, noun: bool, voice: Option<String>) -> Element {
    let mut app = use_context::<App>();
    let to = app.save.read().settings.to;
    let mut typed = use_signal(String::new);
    let answered = app.play.read().as_ref().is_some_and(|p| p.verdict.is_some());
    let submit = move || {
        let text = typed.peek().clone();
        if text.trim().is_empty() {
            return;
        }
        app.answer(match check(&text, accepted.iter().map(String::as_str), to, noun) {
            Checked::Right => right(),
            Checked::Accents(note) => Verdict { note: Some(note), ..right() },
            Checked::Wrong => wrong(),
        });
        if let Some(id) = &voice {
            app.say(id, false);
        }
    };
    let mut on_form = submit.clone();
    let mut on_button = submit;
    rsx! {
        form {
            class: "writing",
            onsubmit: move |e| { e.prevent_default(); on_form(); },
            input {
                class: "field", r#type: "text", lang: to.tag(), value: "{typed}", readonly: answered,
                autocomplete: "off", autocapitalize: "off", spellcheck: "false", "autocorrect": "off", enterkeyhint: "done",
                "aria-label": tr("type.here"), placeholder: tr("type.here"),
                oninput: move |e| typed.set(e.value()),
                onmounted: move |e| async move { let _ = e.set_focus(true).await; },
            }
            if !answered {
                div { class: "letters", "aria-hidden": "true",
                    for letter in letters(to) {
                        button {
                            key: "{letter}", r#type: "button", tabindex: "-1",
                            // Keeps the keyboard open and the cursor in place.
                            onpointerdown: move |e| e.prevent_default(),
                            onclick: move |_| typed.write().push_str(letter),
                            "{letter}"
                        }
                    }
                }
                button {
                    class: "button main wide", r#type: "button", disabled: typed.read().trim().is_empty(),
                    onclick: move |_| on_button(), {tr("check")}
                }
            }
        }
    }
}

#[component]
pub fn Write(word: &'static Word) -> Element {
    let app = use_context::<App>();
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    drop(save);
    let accepted: Vec<String> = word.text().all(to).map(str::to_string).collect();
    rsx! {
        div { class: "cue",
            if word.drawn { Thing { id: word.id.clone(), class: "large" } }
            p { class: "quiet", {fill(tr("word.type"), "lang", to.name())} }
            p { class: "cue-text", lang: from.tag(), {word.text().get(from).to_string()} }
            HintTag { hint: word.hint }
        }
        Field { accepted, noun: word.kind == Kind::Noun, voice: word.id.clone() }
    }
}

/// One line of a letter with a gap.
#[component]
pub fn Fill(text: &'static Text, before: String, answers: Vec<String>, after: String) -> Element {
    let app = use_context::<App>();
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    drop(save);
    let answered = app.play.read().as_ref().is_some_and(|p| p.verdict.is_some());
    let gap = if answered { answers[0].clone() } else { "\u{2003}\u{2003}\u{2003}".into() };
    // The meaning, without the brackets.
    let meaning =
        falatide_core::content::blank(text, from).map(|(a, b, c)| format!("{a}{}{c}", b[0])).unwrap_or_default();
    rsx! {
        div { class: "cue",
            div { class: "paper",
                p { class: "cue-text small", lang: to.tag(), "{before}" span { class: "blank", "{gap}" } "{after}" }
                p { class: "quiet", lang: from.tag(), "{meaning}" }
            }
        }
        Field { accepted: answers, noun: false }
    }
}

/// A sign to read or an announcement to hear, and one question about it.
#[component]
pub fn Notice(notice: &'static Sign, options: Vec<&'static Text>, right: usize) -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    drop(save);
    let hears = app.hears();
    let mut chosen = use_signal(|| None::<usize>);
    let answered = app.play.read().as_ref().is_some_and(|p| p.verdict.is_some());
    use_hook(|| {
        if notice.heard {
            app.say(&notice.id, false);
        }
    });
    rsx! {
        div { class: "cue",
            if notice.heard { Speaker { id: notice.id.clone() } }
            if !notice.heard || !hears || answered {
                div { class: if notice.heard { "paper" } else { "paper sign" },
                    p { class: "cue-text small", lang: to.tag(), {notice.text.get(to).to_string()} }
                    if answered { p { class: "quiet", lang: from.tag(), {notice.text.get(from).to_string()} } }
                }
            }
            p { class: "question", lang: from.tag(), {notice.ask.get(from).to_string()} }
        }
        ul { class: "answers",
            for (i, option) in options.iter().enumerate() {
                li { key: "{i}",
                    button {
                        class: match (answered, i == right, chosen() == Some(i)) {
                            (true, true, _) => "button wide is-right",
                            (true, _, true) => "button wide is-wrong",
                            (true, ..) => "button wide is-out",
                            _ => "button wide",
                        },
                        lang: from.tag(), disabled: answered, "data-key": "{i + 1}",
                        onclick: move |_| {
                            chosen.set(Some(i));
                            app.answer(if i == right { super::right() } else { wrong() });
                        },
                        {option.get(from).to_string()}
                    }
                }
            }
        }
    }
}
