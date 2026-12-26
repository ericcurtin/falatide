// SPDX-License-Identifier: Apache-2.0
//! Rounds for packs with all clips, with none and with some of them.

use falatide_core::{
    content::a1,
    path::{stops, Game, STAGES},
    play::{Answer, Moment, Note, Play},
    progress::{Journey, Now, Save},
    rng::Rng,
    round::{Cue, Maker, Round, Task},
    Direction,
};

const NOW: Now = Now { secs: 1_000_000, day: 11 };

/// Every stage of every place in all directions, high tide and the exam, as fitted to the clips that `has` knows.
fn all(has: impl Fn(&str) -> bool, mut check: impl FnMut(Round, Direction, Vec<Task>)) {
    let blank = Journey::default();
    for direction in Direction::all() {
        let all = stops(a1(), direction);
        let maker =
            |seed| Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(seed) };
        for (at, stage) in (0..all.len()).flat_map(|at| (0..STAGES).map(move |s| (at, s))) {
            let mut m = maker((at * STAGES + stage) as u64);
            let round = m.stage(at, stage);
            let before = round.tasks.clone();
            check(m.voiced(round, &has), direction, before);
        }
        let mut m = maker(5);
        let round = m.exam();
        let before = round.tasks.clone();
        check(m.voiced(round, &has), direction, before);
    }
}

/// The clip that a task cannot do without.
fn needs(task: &Task, exam: bool) -> Option<&str> {
    match task {
        Task::Pick { cue: Cue::Hear(id), .. } => Some(id),
        Task::Say { line } => Some(&line.id),
        Task::Notice { notice, .. } if notice.heard && exam => Some(&notice.id),
        _ => None,
    }
}

#[test]
fn with_all_clips_nothing_changes() {
    all(|_| true, |round, direction, before| assert_eq!(round.tasks, before, "{} {:?}", direction.key(), round.game));
}

#[test]
fn without_clips_there_is_still_a_round() {
    all(
        |_| false,
        |round, direction, before| {
            let exam = round.game == Game::Exam;
            let at = format!("{} {:?} {:?}", direction.key(), round.game, round.at);
            assert!(round.tasks.iter().all(|t| needs(t, exam).is_none()), "{at}");
            assert!(round.talk.is_some() || round.tasks.len() >= 4, "{at}: {}", round.tasks.len());
            assert!(exam || round.tasks.len() == before.len(), "{at}");
            for task in &round.tasks {
                let Task::Pick { word, cue: Cue::Read(text), target, .. } = task else { continue };
                // What is read never stands among the answers.
                let lang = if *target { direction.from() } else { direction.to() };
                assert_eq!(text, word.text().get(lang), "{at}");
            }
            if round.game == Game::Echo {
                let kinds = |f: fn(&Task) -> bool| round.tasks.iter().filter(|t| f(t)).count();
                assert!(kinds(|t| matches!(t, Task::Build { .. })) > 0, "{at}");
            }
        },
    );
}

#[test]
fn with_some_clips_only_those_are_heard() {
    // About one in four.
    let has = |id: &str| id.bytes().map(u32::from).sum::<u32>().is_multiple_of(4);
    let mut said = 0;
    all(has, |round, direction, _| {
        let exam = round.game == Game::Exam;
        let at = format!("{} {:?} {:?}", direction.key(), round.game, round.at);
        assert!(round.tasks.iter().filter_map(|t| needs(t, exam)).all(has), "{at}");
        assert!(round.talk.is_some() || round.tasks.len() >= 4, "{at}");
        let lines: Vec<&str> = round
            .tasks
            .iter()
            .filter_map(|t| if let Task::Say { line } = t { Some(line.id.as_str()) } else { None })
            .collect();
        for (i, id) in lines.iter().enumerate() {
            assert!(!lines[..i].contains(id), "{at}: {id} twice");
        }
        if round.game == Game::Echo {
            let all = stops(a1(), direction);
            let stop = all.iter().find(|s| Some(s.id) == round.at.map(|a| a.0)).unwrap();
            let there = stop.lines.iter().filter(|l| has(&l.id)).count();
            assert!(lines.len() >= there.min(8), "{at}: {} of {there}", lines.len());
            said += lines.len();
        }
    });
    assert!(said > 0);
}

#[test]
fn what_cannot_be_heard_is_read_at_once() {
    let direction = Direction::DEFAULT;
    let all = stops(a1(), direction);
    let blank = Journey::default();
    let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(2) };
    let at = all.iter().position(|s| s.id == "u05").unwrap();
    let stage = all[at].games().iter().position(|g| *g == Game::Counter).unwrap();
    let mut round = maker.stage(at, stage);
    round.meet.clear();
    round.tasks.retain(|t| matches!(t, Task::Serve { .. }));
    let mut save = Save::default();
    let mut play = Play::new(round, direction, &save.settings);
    assert!(matches!(play.now(), Moment::Task(ask) if ask.hear.is_some() && ask.read.is_none()));
    play.silent = true;
    let Moment::Task(ask) = play.now() else { panic!() };
    let Task::Serve { order, shelf } = ask.task.clone() else { panic!() };
    assert_eq!((ask.hear, ask.read.as_deref()), (None, Some(order.text().get(direction.to()))));
    assert_eq!(play.help(), None, "there is nothing more to read");
    for item in &order.items {
        let thing = shelf.iter().position(|w| w.id == item.word).unwrap();
        (0..item.count).for_each(|_| assert!(play.put(thing)));
    }
    let out = play.answer(&mut save, Answer::Ready, 5.0, NOW).unwrap();
    assert_eq!((out.points, play.tally().heard), (10, 0), "nothing was understood by ear");
    play.silent = false;
    assert_eq!(play.help(), Some(Note::Order));
}
