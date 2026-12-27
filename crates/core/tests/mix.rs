// SPDX-License-Identifier: Apache-2.0
//! What a round is made of: its own game soon and mostly, and never too much of the same in a row.

use falatide_core::{
    content::a1,
    fsrs::Grade,
    mix::{is_own, is_same_swap, is_spelling, kind, swapped, MOST, SOON},
    path::{stops, Game, STAGES},
    play::{Answer, Moment, Play},
    progress::{Journey, Now, Save},
    rng::Rng,
    round::{pieces, Maker, Round, Task},
    Direction,
};

use std::collections::BTreeSet;

const NOW: Now = Now { secs: 30 * 86_400, day: 30 };

/// Every stage of a direction, for somebody who comes to it for the first time: with all earlier words fresh in mind,
/// and with many of them waiting to come back.
fn all(direction: Direction, mut check: impl FnMut(&Round, &str)) {
    let all = stops(a1(), direction);
    let mut journeys = [NOW.day, 3].map(|day| (Journey::default(), Now { secs: day * 86_400, day }));
    for (at, stop) in all.iter().enumerate() {
        for stage in 0..STAGES {
            for (n, seed) in (0..6).map(|n| (n % 2, n as u64)) {
                let (journey, rng) = (&journeys[n].0, Rng::new(seed));
                let mut maker = Maker { course: a1(), stops: &all, direction, journey, now: NOW, rng };
                let round = maker.stage(at, stage);
                check(&round, &format!("{} {} {stage} {:?}, seed {seed}", direction.key(), stop.id, round.game));
            }
            for (journey, before) in &mut journeys {
                stop.new_words(stage).iter().for_each(|w| journey.learn(&w.id, Grade::Good, *before));
                journey.finish(stop.id, stage);
            }
        }
    }
}

fn longest(tasks: &[Task], same: impl Fn(&Task, &Task) -> bool) -> usize {
    tasks.chunk_by(same).map(<[Task]>::len).max().unwrap_or(0)
}

/// Whatever a stage is called, its own game comes as one of the first three tasks and is at least half of them, and
/// nobody does the same more than five times in a row.
#[test]
fn a_stage_is_what_its_name_says() {
    let check = |round: &Round, name: &str| {
        if round.game == Game::Talk {
            return;
        }
        let tasks = &round.tasks;
        let own: Vec<usize> = (0..tasks.len()).filter(|i| is_own(round.game, &tasks[*i])).collect();
        let kinds: Vec<_> = tasks.iter().map(kind).collect();
        assert!(own.first().is_some_and(|f| *f < SOON), "{name}: it comes late, {kinds:?}");
        assert!(own.len() * 2 >= tasks.len(), "{name}: only {} of {kinds:?}", own.len());
        // Beside the water words are written on bottles or on boards. Everywhere else both are done in the same way.
        let water = ["u01", "u02", "u03"].contains(&round.at.unwrap().0);
        let like = |a: &Task, b: &Task| kind(a) == kind(b) && (!water || is_spelling(a) == is_spelling(b));
        assert!(longest(tasks, like) <= MOST, "{name}: {kinds:?}");
    };
    std::thread::scope(|scope| {
        Direction::all().for_each(|d| _ = scope.spawn(move || all(d, check)));
    });
}

/// The first evening begins with little: ten tasks, another kind after four, and a whole sentence at the end.
#[test]
fn the_very_first_round_is_short_and_ends_with_a_sentence() {
    for direction in Direction::all() {
        let (all, blank) = (stops(a1(), direction), Journey::default());
        for seed in 0..5 {
            let rng = Rng::new(seed);
            let round = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng }.stage(0, 0);
            let (name, new) = (direction.key(), all[0].new_words(0));
            assert!(matches!(round.tasks.last(), Some(Task::Build { .. })), "{name}: {:?}", round.tasks.last());
            if direction.is_contrast() {
                continue;
            }
            let Some(Task::Build { line, pieces: all }) = round.tasks.last() else { panic!("{name}") };
            let words: Vec<String> = new.iter().flat_map(|w| pieces(w.text().get(direction.to()))).collect();
            assert!(all.iter().all(|p| words.contains(p)), "{name}: {all:?} are not all known");
            assert!(all.len() > pieces(line.text().get(direction.to())).len(), "{name}: nothing misleads");
            assert_eq!(round.tasks.len(), 10, "{name}");
            assert!(round.tasks[..4].iter().all(|t| !is_spelling(t)) && is_spelling(&round.tasks[4]), "{name}");
            let Task::Pick { options, .. } = &round.tasks[4] else { panic!("{name}") };
            assert!(
                options.iter().all(|w| new[..4].iter().any(|n| n.id == w.id)),
                "{name}: only what was just learned"
            );
            let mut met: Vec<String> = Vec::new();
            for task in &round.tasks {
                met.extend(task.keys().into_iter().map(|k| k.trim_end_matches('!').to_string()));
            }
            assert!(new.iter().all(|w| met.contains(&w.id)), "{name}");
        }
    }
}

/// Who misses everything meets it all again at the end, and then too bottles and boards take turns.
#[test]
fn what_was_missed_comes_back_in_both_ways() {
    let mut puzzles = (0, 0);
    for direction in Direction::all().filter(|d| !d.is_contrast()) {
        let all = stops(a1(), direction);
        for (at, stage) in [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1), (5, 1), (9, 1)] {
            let mut save = Save::default();
            (save.settings.from, save.settings.to) = (direction.from(), direction.to());
            // What came before is known, and with it more words for the crab.
            let before = all[..at].iter().flat_map(|s| &s.words).chain((0..stage).flat_map(|s| all[at].new_words(s)));
            before.for_each(|w| save.journey_of(direction).learn(&w.id, Grade::Good, NOW));
            let (journey, rng) = (save.journey_of(direction), Rng::new(3));
            let round = Maker { course: a1(), stops: &all, direction, journey, now: NOW, rng }.stage(at, stage);
            let first = round.tasks.len();
            let mut play = Play::new(round, direction, &save.settings);
            while !matches!(play.now(), Moment::Done) {
                let answer = match play.now() {
                    Moment::Task(ask) => match ask.task {
                        Task::Pick { options, right, .. } | Task::Odd { options, right } => {
                            Answer::Choose((right + 1) % options.len())
                        }
                        Task::Find { word, among } => {
                            Answer::Choose(among.iter().position(|w| w.id != word.id).unwrap())
                        }
                        _ => Answer::Ready,
                    },
                    _ => {
                        play.next(1.0);
                        continue;
                    }
                };
                play.answer(&mut save, answer, 1.0, NOW).unwrap();
            }
            let back = &play.round().tasks[first..];
            assert!(back.len() >= 9, "{}: {}", direction.key(), back.len());
            let alike = longest(back, |a, b| kind(a) == kind(b) && is_spelling(a) == is_spelling(b));
            let most = if stage == 0 { 3 } else { MOST };
            assert!(alike <= most, "{} {at} {stage}: {alike} alike", direction.key());
            assert!(!play.round().tasks.windows(2).any(|t| is_same_swap(&t[0], &t[1])), "{} {at}", direction.key());
            let ids = |t: &Task| match t {
                Task::Odd { options, .. } => options.iter().map(|w| w.id.as_str()).collect::<BTreeSet<_>>(),
                _ => BTreeSet::new(),
            };
            for task in back.iter().filter(|t| swapped(t).is_some()) {
                let same = |o: &&Task| ids(o) == ids(task);
                puzzles.0 += 1;
                let old = play.round().tasks[..first].iter().any(|o| same(&o));
                puzzles.1 += usize::from(old);
            }
            for task in back {
                let Task::Pick { word, options, right, .. } = task else { continue };
                assert_eq!(options[*right].id, word.id);
            }
        }
    }
    // At the very beginning there are too few words for others.
    assert!(puzzles.0 > 60 && puzzles.1 * 20 <= puzzles.0, "{puzzles:?}");
}

/// The answer of a puzzle is not the answer of the one before it.
#[test]
fn the_crab_never_brings_the_same_word_twice_in_a_row() {
    let check = |round: &Round, name: &str| {
        let echo = round.tasks.windows(2).find(|t| is_same_swap(&t[0], &t[1]));
        let word = echo.and_then(|t| swapped(&t[0])).map(|w| &w.id);
        assert_eq!(word, None, "{name}");
    };
    std::thread::scope(|scope| {
        Direction::all().for_each(|d| _ = scope.spawn(move || all(d, check)));
    });
}
