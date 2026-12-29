// SPDX-License-Identifier: Apache-2.0
//! The order of the tasks in a round: its own game comes soon and is most of it, new words are spread evenly, and no
//! kind of task comes too often in a row.

use crate::{
    content::Word,
    path::Game,
    round::{Cue, Task},
};
use std::{
    cmp::Reverse,
    collections::{BTreeSet, VecDeque},
};

/// So many tasks of a kind may follow each other, as far as there are others.
pub const MOST: usize = 5;
/// Its own game comes at the latest as this task.
pub const SOON: usize = 3;

/// What the player does in a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Pick,
    Find,
    Odd,
    Build,
    Serve,
    Write,
    Fill,
    Say,
    Notice,
    Sentence,
    Reply,
}

pub fn kind(task: &Task) -> Kind {
    match task {
        Task::Pick { .. } => Kind::Pick,
        Task::Find { .. } => Kind::Find,
        Task::Odd { .. } => Kind::Odd,
        Task::Build { .. } => Kind::Build,
        Task::Serve { .. } => Kind::Serve,
        Task::Write { .. } => Kind::Write,
        Task::Fill { .. } => Kind::Fill,
        Task::Say { .. } => Kind::Say,
        Task::Notice { .. } => Kind::Notice,
        Task::Sentence { .. } => Kind::Sentence,
        Task::Reply { .. } => Kind::Reply,
    }
}

/// Whether a word that is heard is found by its spelling: written on boards and not on bottles.
pub fn is_spelling(task: &Task) -> bool {
    matches!(task, Task::Pick { cue: Cue::Hear(_), target: true, .. })
}

/// The word that the crab brought, if a task is one of its puzzles.
pub fn swapped(task: &Task) -> Option<&'static Word> {
    if let Task::Odd { options, right } = task {
        options.get(*right).copied()
    } else {
        None
    }
}

/// Whether both are puzzles of the crab with the same answer.
pub fn is_same_swap(a: &Task, b: &Task) -> bool {
    swapped(a).is_some_and(|w| swapped(b).is_some_and(|o| o.id == w.id))
}

/// Whether a task is what a stage of this name promises. Tests and old words are a bit of everything.
pub fn is_own(game: Game, task: &Task) -> bool {
    let kind = kind(task);
    match game {
        Game::Catch => kind == Kind::Pick,
        Game::Lookout => kind == Kind::Find,
        Game::Odd => kind == Kind::Odd,
        Game::Causeway => kind == Kind::Build,
        Game::Counter => kind == Kind::Serve,
        Game::Echo => kind == Kind::Say,
        Game::Letter => matches!(kind, Kind::Notice | Kind::Write | Kind::Fill),
        Game::Talk | Game::Checkpoint | Game::HighTide | Game::Exam => true,
    }
}

/// Whether a task needs one of these words, or shows it as a choice that has to be understood.
pub fn holds(task: &Task, words: &BTreeSet<&str>) -> bool {
    let shown = if let Task::Odd { options, .. } = task { options.as_slice() } else { &[] };
    task.keys().iter().any(|k| words.contains(k.trim_end_matches('!')))
        || shown.iter().any(|w| words.contains(w.id.as_str()))
}

/// How a task looks, which is more than its kind.
type Look = (Kind, bool);

fn look(task: &Task) -> Look {
    (kind(task), is_spelling(task))
}

/// Whether one more of this kind may come: not more in a row than there have to be, so that what is different lies
/// between them to the end.
fn fits<T: PartialEq>(of: impl Fn(&Task) -> T, task: &Task, out: &[Task], left: &[&Task]) -> bool {
    let own = of(task);
    let run = out.iter().rev().take_while(|t| of(t) == own).count();
    let same = left.iter().filter(|t| of(t) == own).count();
    let others = left.len() - same;
    let even = (run + same).div_ceil(others + 1).clamp(1, MOST);
    // Where there is much of one kind the others last longer if they come a little later: not all of them are ready
    // from the start.
    run < if even > 2 { even.max(MOST - 1) } else { even }
}

/// Puts the tasks of a round in their order. `first` has one for each word of `fresh`, which keep their order, and
/// whatever else holds a new word waits until that has had its turn.
pub fn arrange(game: Game, first: Vec<Task>, fresh: &[&Word], mut rest: Vec<Task>) -> Vec<Task> {
    let (n, all) = (first.len(), first.len() + rest.len());
    let mut first: VecDeque<(Task, &str)> = first.into_iter().zip(fresh.iter().map(|w| w.id.as_str())).collect();
    let mut unmet: BTreeSet<&str> = first.iter().map(|f| f.1).collect();
    let mut out: Vec<Task> = Vec::with_capacity(all);
    for i in 0..all {
        let ready: Vec<usize> = (0..rest.len()).filter(|k| !holds(&rest[*k], &unmet)).collect();
        // Word k of n goes to its even share of the round.
        let share = (i * n).div_ceil(all) < ((i + 1) * n).div_ceil(all) || (i == 0 && n > 0);
        let none = !out.iter().any(|t| is_own(game, t));
        let late = none && i + 1 >= SOON;
        // The first new words come at once if its own game waits for them.
        let waits = none && !late && !ready.iter().any(|k| is_own(game, &rest[*k]));
        let left: Vec<&Task> = first.iter().map(|f| &f.0).chain(&rest).collect();
        let fair = |t: &Task| fits(kind, t, &out, &left) && !out.last().is_some_and(|o| is_same_swap(o, t));
        let good = |t: &Task| fair(t) && fits(look, t, &out, &left);
        // What there is most of comes first, and among the same the order stays.
        let many = |k: &&usize| Reverse(rest.iter().filter(|t| look(t) == look(&rest[**k])).count());
        let best = |may: &dyn Fn(&Task) -> bool| ready.iter().filter(|k| may(&rest[**k])).min_by_key(many).copied();
        let run = |t: &Task| out.iter().rev().take_while(|o| kind(o) == kind(t)).count();
        let word = first.front().map(|f| &f.0);
        let own = ready.iter().copied().find(|k| is_own(game, &rest[*k])).filter(|_| late);
        // While more of the same kind may come, what is really different is kept for later.
        let last = out.last().map(kind);
        let more = |t: &Task| last == Some(kind(t)) && fair(t);
        let choice = match word {
            _ if own.is_some() => own,
            Some(_) if waits => None,
            // A card about the last new word comes after it, so that is not the end.
            Some(w) if rest.len() == 1 && run(w) < MOST => None,
            Some(w) if (share || ready.is_empty()) && good(w) => None,
            Some(w) if share && more(w) => best(&|t| more(t) && good(t)),
            word => match best(&|t| more(t) && good(t)).or_else(|| best(&good)).or_else(|| best(&fair)) {
                None if word.is_some_and(fair) || ready.is_empty() => word.is_none().then_some(0),
                None => ready.first().copied(),
                other => other,
            },
        };
        match choice {
            Some(k) => out.push(rest.remove(k)),
            None => out.extend(first.pop_front().map(|(task, word)| {
                unmet.remove(word);
                task
            })),
        }
    }
    out
}

/// The kind that comes too often in a row.
pub fn too_many(tasks: &[Task]) -> Option<Kind> {
    tasks.chunk_by(|a, b| kind(a) == kind(b)).find(|r| r.len() > MOST).map(|r| kind(&r[0]))
}
