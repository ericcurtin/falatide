// SPDX-License-Identifier: Apache-2.0
use super::town::game_name;
use crate::{
    art::{
        icons::{Glyph, Icon},
        people::{Mood, Portrait},
        things::Thing,
    },
    games::{
        build::Build,
        find::Find,
        pick::{Odd, Pick},
        say::Say,
        serve::Serve,
        talk::Talk,
        write::{Fill, Notice, Write},
        HintTag, Speaker,
    },
    state::{App, Phase},
    text::{fill, tr},
};
use dioxus::prelude::*;
use falatide_core::{
    content::{a1, Line, Who, Word},
    path::Game,
    round::{Meet, Task},
};
use std::time::Duration;

fn how(game: Game) -> &'static str {
    tr(match game {
        Game::Catch => "how.catch",
        Game::Lookout => "how.lookout",
        Game::Causeway => "how.causeway",
        Game::Counter => "how.counter",
        Game::Odd => "how.odd",
        Game::Talk => "how.talk",
        Game::Echo => "how.echo",
        Game::Letter => "how.letter",
        Game::Checkpoint => "how.checkpoint",
        Game::HighTide => "how.tide",
        Game::Exam => "how.exam",
    })
}

fn host(game: Game) -> Who {
    match game {
        Game::Catch | Game::HighTide => Who::Lia,
        Game::Lookout | Game::Checkpoint => Who::Marta,
        Game::Causeway => Who::Nuno,
        Game::Counter => Who::Bruno,
        Game::Odd | Game::Exam => Who::Rosa,
        Game::Talk | Game::Echo => Who::Teo,
        Game::Letter => Who::Nuno,
    }
}

#[component]
pub fn Playing() -> Element {
    let mut app = use_context::<App>();
    let Some(play) = app.play.read().clone() else { return rsx! {} };
    let steps = (play.round.meet.len() + play.round.tasks.len()).max(1);
    let done = match play.phase {
        Phase::Intro => 0,
        Phase::Meet(i) => i,
        Phase::Task(i) => play.round.meet.len() + i,
        Phase::Talk => 0,
    };
    let part = done as f64 / steps as f64;
    rsx! {
        div { class: "round game-{play.round.game:?}",
            header { class: "round-head",
                button { class: "icon-button", "aria-label": tr("close"), onclick: move |_| { app.back(); }, Glyph { icon: Icon::Close } }
                div { class: "bar", role: "progressbar", "aria-valuenow": "{(part * 100.0) as u32}", "aria-valuemin": "0", "aria-valuemax": "100",
                    div { style: "transform:scaleX({part})" }
                }
                for combo in [play.combo] {
                    div { key: "{combo}", class: if combo >= 3 { "combo hot" } else { "combo" }, "aria-label": fill(tr("combo"), "n", combo),
                        Glyph { icon: Icon::Flame } "{combo}"
                    }
                }
            }
            // A key starts afresh only in a list, so a list of one keeps one task's state out of the next.
            for phase in [play.phase] {
            div { key: "{play.phase:?}", class: "stage-area",
                match phase {
                    Phase::Intro => rsx! {
                        div { class: "intro",
                            Portrait { who: host(play.round.game), mood: Mood::Glad, class: "large" }
                            h1 { {game_name(play.round.game)} }
                            p { {how(play.round.game)} }
                            button { class: "button main wide", "data-enter": "true", onclick: move |_| app.next(), {tr("start")} }
                        }
                    },
                    Phase::Meet(i) => match &play.round.meet[i] {
                        Meet::Word { word, line } => rsx! { NewWord { word: *word, line: *line } },
                        Meet::Tip(point) => rsx! { Tip { point: *point } },
                    },
                    Phase::Talk => match play.round.talk {
                        Some((unit, talk)) => rsx! { Talk { unit, talk } },
                        None => rsx! {},
                    },
                    Phase::Task(i) => match play.round.tasks.get(i).cloned() {
                        Some(Task::Pick { word, cue, options, right, target }) => rsx! { Pick { word, cue, options, right, target } },
                        Some(Task::Odd { options, right }) => rsx! { Odd { options, right } },
                        Some(Task::Find { word, among }) => rsx! { Find { word, among } },
                        Some(Task::Build { line, pieces }) => rsx! { Build { line, pieces } },
                        Some(Task::Serve { order, shelf }) => rsx! { Serve { order, shelf } },
                        Some(Task::Say { line }) => rsx! { Say { line } },
                        Some(Task::Write { word }) => rsx! { Write { word } },
                        Some(Task::Fill { text, before, answers, after }) => rsx! { Fill { text, before, answers, after } },
                        Some(Task::Notice { notice, options, right }) => rsx! { Notice { notice, options, right } },
                        None => rsx! {},
                    },
                }
            }
            }
            if play.verdict.is_some() { Foot {} }
            if *app.leaving.read() {
                div { class: "veil",
                    div { class: "dialog", role: "alertdialog", "aria-label": tr("leave"),
                        p { {tr("leave")} }
                        div { class: "two",
                            button { class: "button", onclick: move |_| app.leave(), {tr("leave.yes")} }
                            button { class: "button main", autofocus: true, onclick: move |_| app.leaving.set(false), {tr("leave.no")} }
                        }
                    }
                }
            }
        }
    }
}

/// How it went. A right answer moves on by itself, a wrong one waits.
#[component]
fn Foot() -> Element {
    let mut app = use_context::<App>();
    let play = app.play.read();
    let Some((play, verdict)) = play.as_ref().and_then(|p| Some((p, p.verdict.clone()?))) else { return rsx! {} };
    let Phase::Task(i) = play.phase else { return rsx! {} };
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    let (model, meaning) = match &play.round.tasks[i] {
        Task::Pick { word, .. } | Task::Find { word, .. } | Task::Write { word } => {
            (word.text().get(to).to_string(), word.text().get(from).to_string())
        }
        Task::Odd { options, right } => {
            (options[*right].text().get(to).to_string(), options[*right].text().get(from).to_string())
        }
        Task::Build { line, .. } | Task::Say { line } => {
            (line.text().get(to).to_string(), line.text().get(from).to_string())
        }
        Task::Fill { answers, .. } => (answers[0].clone(), String::new()),
        Task::Serve { .. } | Task::Notice { .. } => Default::default(),
    };
    let phase = play.phase;
    let combo = play.combo;
    let right = verdict.right;
    let noted = verdict.note.is_some();
    use_future(move || async move {
        if right {
            tokio::time::sleep(Duration::from_millis(if noted { 2600 } else { 1250 })).await;
            let same = app.play.peek().as_ref().is_some_and(|p| p.phase == phase && p.verdict.is_some());
            if same && !*app.leaving.peek() {
                app.next();
            }
        }
    });
    let title = match (&verdict.note, right, verdict.near, verdict.late) {
        (Some(_), ..) => tr("accents"),
        (_, true, true, _) => tr("near-miss"),
        (_, true, ..) => [tr("right.1"), tr("right.2"), tr("right.3")][combo as usize % 3],
        (_, false, _, true) => tr("taken"),
        _ => tr("wrong"),
    };
    rsx! {
        footer { class: if right { "foot good" } else { "foot bad" }, role: "status",
            div { class: "foot-text",
                b { "{title}" }
                if let Some(note) = &verdict.note { p { lang: to.tag(), "{note}" } }
                else if !model.is_empty() {
                    p { span { lang: to.tag(), "{model}" } if !meaning.is_empty() { span { class: "quiet", lang: from.tag(), "{meaning}" } } }
                }
            }
            button { class: "button main", "data-enter": "true", onclick: move |_| app.next(), {tr("go-on")} }
        }
    }
}

#[component]
fn NewWord(word: &'static Word, line: Option<&'static Line>) -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to) = (save.settings.from, save.settings.to);
    drop(save);
    use_hook(|| app.say(&word.id, false));
    rsx! {
        div { class: "meet",
            p { class: "eyebrow", {tr("new-word")} }
            div { class: "card",
                if word.drawn { Thing { id: word.id.clone(), class: "large" } }
                h1 { lang: to.tag(), {word.text().get(to).to_string()} }
                p { class: "meaning", lang: from.tag(), {word.text().get(from).to_string()} }
                HintTag { hint: word.hint }
                Speaker { id: word.id.clone() }
            }
            if let Some(line) = line {
                div { class: "example",
                    Portrait { who: line.who.unwrap_or(Who::Lia) }
                    button { class: "bubble", onclick: move |_| app.say(&line.id, false),
                        span { lang: to.tag(), {line.text().get(to).to_string()} }
                        span { class: "quiet", lang: from.tag(), {line.text().get(from).to_string()} }
                    }
                }
            }
            button { class: "button main wide", "data-enter": "true", onclick: move |_| app.next(), {tr("next")} }
        }
    }
}

#[component]
fn Tip(point: &'static str) -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let (from, to, direction) = (save.settings.from, save.settings.to, save.direction());
    drop(save);
    let note = a1().note(point, direction);
    let lines: Vec<&'static Line> = a1().lines().filter(|l| l.point.as_deref() == Some(point)).take(3).collect();
    // A point without a note for this pair has nothing to say.
    let empty = note.is_none();
    use_effect(move || {
        if empty {
            app.next();
        }
    });
    let Some(note) = note else { return rsx! {} };
    rsx! {
        div { class: "meet",
            p { class: "eyebrow", {tr("tip")} }
            div { class: "card tip", lang: from.tag(),
                h1 { "{note.title}" }
                p { "{note.text}" }
            }
            ul { class: "tip-lines",
                for line in lines {
                    li { key: "{line.id}",
                        button { class: "bubble", onclick: move |_| app.say(&line.id, false),
                            span { lang: to.tag(), {line.text().get(to).to_string()} }
                            span { class: "quiet", lang: from.tag(), {line.text().get(from).to_string()} }
                        }
                    }
                }
            }
            button { class: "button main wide", "data-enter": "true", onclick: move |_| app.next(), {tr("next")} }
        }
    }
}
