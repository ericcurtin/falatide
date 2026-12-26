// SPDX-License-Identifier: Apache-2.0
//! Plays by itself, by pressing the real buttons, for demos and measurements.

use crate::state::{App, Phase, Screen};
use dioxus::prelude::*;
use falatide_core::{
    content::blank,
    round::{pieces, Task},
    Lang,
};
use std::time::Duration;

/// The clicks that solve a task, as selectors, with an optional text to type first.
fn solve(task: &Task, to: Lang) -> (Vec<String>, Option<String>) {
    let key = |i: usize| format!("[data-key=\"{}\"]", i + 1);
    let enter = || "[data-enter]:not(:disabled)".to_string();
    match task {
        Task::Pick { right, .. } | Task::Odd { right, .. } | Task::Notice { right, .. } => (vec![key(*right)], None),
        Task::Find { word, among } => (among.iter().position(|w| w.id == word.id).map(key).into_iter().collect(), None),
        Task::Build { line, pieces: all } => {
            let mut used = vec![false; all.len()];
            let mut clicks = Vec::new();
            for piece in pieces(line.text().get(to)) {
                if let Some(i) = (0..all.len()).find(|i| !used[*i] && all[*i] == piece) {
                    used[i] = true;
                    clicks.push(format!(".pieces {}", key(i)));
                }
            }
            clicks.push(enter());
            (clicks, None)
        }
        Task::Serve { order, shelf } => {
            let place = |id: &str| shelf.iter().position(|w| w.id == id);
            let wares = order.items.iter().filter_map(|i| Some((place(&i.word)?, i.count)));
            let mut clicks: Vec<String> = wares.flat_map(|(i, n)| std::iter::repeat_n(key(i), n.into())).collect();
            clicks.push(enter());
            (clicks, None)
        }
        Task::Say { .. } => (vec![key(2)], None),
        Task::Write { word } => (vec![".writing .main".into()], Some(word.text().get(to).to_string())),
        Task::Fill { text, .. } => (vec![".writing .main".into()], blank(text, to).map(|(_, a, _)| a[0].clone())),
    }
}

async fn wait(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

fn click(selector: &str) {
    document::eval(&format!("document.querySelector({selector:?})?.click();"));
}

pub async fn play(app: App) {
    wait(1500).await;
    loop {
        wait(700).await;
        let screen = *app.screen.peek();
        if screen != Screen::Play {
            if matches!(screen, Screen::Town | Screen::Done | Screen::First) {
                wait(2500).await;
                click("[data-enter]:not(:disabled)");
            }
            continue;
        }
        let Some(play) = app.play.peek().clone() else { continue };
        if play.verdict.is_some() {
            continue;
        }
        let to = app.save.peek().settings.to;
        match play.phase {
            Phase::Task(i) => {
                let Some(task) = play.round.tasks.get(i) else { continue };
                wait(if matches!(task, Task::Say { .. }) { 3500 } else { 1100 }).await;
                let (clicks, text) = solve(task, to);
                if let Some(text) = text {
                    document::eval(&format!(
                        "const f = document.querySelector('.field'); if (f) {{ f.value = {text:?}; f.dispatchEvent(new Event('input', {{ bubbles: true }})); }}"
                    ));
                    wait(500).await;
                }
                for selector in clicks {
                    click(&selector);
                    wait(380).await;
                }
            }
            Phase::Talk => {
                wait(1500).await;
                click(".reply, .ending [data-enter]");
            }
            _ => {
                wait(1400).await;
                click("[data-enter]:not(:disabled)");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::{content::a1, round::check_build};

    #[test]
    fn it_lays_every_sentence_right() {
        for line in a1().lines() {
            for lang in Lang::ALL {
                let all = pieces(line.text().get(lang));
                assert!(check_build(line, &all, lang), "{}", line.id);
                let task = Task::Build { line, pieces: all.clone() };
                assert_eq!(solve(&task, lang).0.len(), all.len() + 1, "{}", line.id);
            }
        }
    }
}
