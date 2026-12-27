// SPDX-License-Identifier: Apache-2.0
//! Rounds for packs with all clips, with none and with some of them.

use falatide_core::{
    content::{a1, Skill},
    fsrs::Grade,
    path::{stops, Game, STAGES},
    play::{Answer, Moment, Note, Play, Said},
    progress::{Journey, Now, Save},
    rng::Rng,
    round::{can_examine, Cue, Maker, Round, Task},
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
        let mut known = Journey::default();
        all.iter().flat_map(|s| &s.words).take(60).for_each(|w| known.learn(&w.id, Grade::Good, NOW));
        let later = Now { secs: NOW.secs + 40 * 86_400, day: NOW.day + 40 };
        let rng = Rng::new(6);
        let mut m = Maker { course: a1(), stops: &all, direction, journey: &known, now: later, rng };
        let round = m.high_tide();
        assert!(round.tasks.iter().any(|t| needs(t, false).is_some()), "{}", direction.key());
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

/// A round of the echo that was cut off after some tasks.
fn echo(done: usize, save: &mut Save) -> Play {
    let direction = Direction::DEFAULT;
    let all = stops(a1(), direction);
    let blank = Journey::default();
    let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(9) };
    let stage = all[1].games().iter().position(|g| *g == Game::Echo).unwrap();
    let mut round = maker.stage(1, stage);
    round.meet.clear();
    // It begins with something to say, and so does the rest of it.
    round.tasks.sort_by_key(|t| !matches!(t, Task::Say { .. }));
    let mut play = Play::new(round, direction, &save.settings);
    (0..done).for_each(|_| assert!(play.answer(save, Answer::Said(Said::Good), 3.0, NOW).is_some()));
    play
}

fn refit(play: Play, has: impl Fn(&str) -> bool) -> Option<Play> {
    let direction = play.direction();
    let all = stops(a1(), direction);
    let blank = Journey::default();
    play.refit(&mut Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(4) }, has)
}

#[test]
fn a_kept_round_is_fitted_to_the_clips_of_today() {
    let mut save = Save::default();
    let play = echo(3, &mut save);
    // As it comes out of a file.
    let play: Play = serde_json::from_str(&serde_json::to_string(&play).unwrap()).unwrap();
    assert_eq!(refit(play.clone(), |_| true), Some(play.clone()), "nothing is missing");

    let few = |id: &str| id.bytes().map(u32::from).sum::<u32>().is_multiple_of(4);
    for has in [&(|_: &str| false) as &dyn Fn(&str) -> bool, &few] {
        let mut play = refit(play.clone(), has).unwrap();
        assert_eq!(play.progress(), (3, 12));
        assert_eq!(play.results().len(), 3, "what was done stays done");
        let mut asked = 0;
        while let Moment::Task(ask) = play.now() {
            assert!(needs(ask.task, false).is_none_or(has), "{:?}", ask.task);
            let all = [Answer::Said(Said::Close), Answer::Choose(0), Answer::Ready, Answer::Type("x".into())];
            assert!(all.into_iter().any(|a| play.answer(&mut save, a, 3.0, NOW).is_some()), "stuck");
            asked += 1;
            assert!(asked < 60);
        }
        assert!(asked >= 9 && play.finish(&mut save, NOW).is_some());
    }
}

#[test]
fn a_kept_exam_that_lost_its_voices_begins_anew() {
    let direction = Direction::DEFAULT;
    let all = stops(a1(), direction);
    let blank = Journey::default();
    let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(9) };
    let play = Play::new(maker.exam(), direction, &Save::default().settings);
    assert_eq!(refit(play.clone(), |_| false), None);
    assert!(refit(play, |_| true).is_some());
}

#[test]
fn an_exam_needs_enough_to_listen_to() {
    let heard: Vec<&str> =
        a1().units.iter().flat_map(|u| &u.notices).filter(|n| n.heard).map(|n| n.id.as_str()).collect();
    assert!(can_examine(a1(), |_| true) && !can_examine(a1(), |_| false));
    assert!(can_examine(a1(), |id| heard[..6].contains(&id)) && !can_examine(a1(), |id| heard[..5].contains(&id)));
    // As many as it takes are really asked.
    let direction = Direction::DEFAULT;
    let all = stops(a1(), direction);
    let blank = Journey::default();
    let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(1) };
    let round = maker.exam();
    let round = maker.voiced(round, |id| heard[..6].contains(&id));
    assert_eq!(round.tasks.iter().filter(|t| t.skill() == Skill::Listening).count(), 6);
}

/// Few announcements have a voice in Brazil. A second try on the same day begins with those that did not come in the
/// first, and brings other sentences.
#[test]
fn a_second_exam_asks_for_something_else() {
    let direction = Direction::all().find(|d| d.key() == "en-br").unwrap();
    let all = stops(a1(), direction);
    let heard: Vec<&str> =
        a1().units.iter().flat_map(|u| &u.notices).filter(|n| n.heard).map(|n| n.id.as_str()).take(8).collect();
    let has = |id: &str| heard.contains(&id) || !id.contains("-n");
    let exam = |journey: &Journey, seed| {
        let mut m = Maker { course: a1(), stops: &all, direction, journey, now: NOW, rng: Rng::new(seed) };
        let round = m.exam();
        m.voiced(round, has)
    };
    for seed in 0..12 {
        let mut journey = Journey::default();
        let first = exam(&journey, seed);
        let asked: Vec<String> = first.tasks.iter().filter_map(|t| t.sentence(direction.to())).collect();
        asked.iter().for_each(|s| journey.say(s.clone(), NOW));
        let again: Vec<Task> = exam(&journey, seed + 100)
            .tasks
            .into_iter()
            .filter(|t| t.sentence(direction.to()).is_some_and(|s| asked.contains(&s)))
            .collect();
        assert!(again.len() <= 4, "{seed}: {}", again.len());
        assert!(again.iter().all(|t| matches!(t, Task::Notice { notice, .. } if notice.heard)), "{seed}: {again:?}");
    }
}
