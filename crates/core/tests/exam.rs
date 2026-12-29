// SPDX-License-Identifier: Apache-2.0
//! Every exam asks for every can-do, by the table in `exam.rs`, and a second one asks for other things.

use falatide_core::{
    badges::Badge,
    content::{a1, blank, Skill},
    exam::{can_examine, clips, A1, ALOUD, EITHER, PARTS},
    level::Level,
    path::{stops, Game, Stop, STAGES},
    play::{Answer, End, Mark, Moment, Play, Said},
    progress::{Journey, Now, Save},
    rng::Rng,
    round::{Cue, Maker, Round, Task},
    Direction,
};
use std::collections::{BTreeMap, BTreeSet};

fn day(day: i64) -> Now {
    Now { secs: day * 86_400 + 3_600, day }
}

fn draw(stops: &[Stop], direction: Direction, journey: &Journey, seed: u64, now: Now) -> Round {
    Maker { course: a1(), stops, direction, journey, now, rng: Rng::new(seed) }.exam()
}

/// The courses with a level. What the two between the kinds of Portuguese ask for has tests of its own.
fn levels() -> impl Iterator<Item = Direction> {
    Direction::all().filter(|d| !d.is_contrast())
}

fn count(round: &Round, fits: impl Fn(&Task) -> bool) -> usize {
    round.tasks.iter().filter(|t| fits(t)).count()
}

/// Met nowhere but in the exam.
fn only_here(task: &Task) -> bool {
    match task {
        Task::Reply { .. } | Task::Sentence { .. } => true,
        Task::Notice { notice, .. } => a1().exam.notices.iter().any(|n| n.id == notice.id),
        Task::Fill { text, .. } => a1().exam.letters.iter().any(|l| l.lines.contains(text)),
        _ => false,
    }
}

#[test]
fn every_exam_asks_for_every_can_do() {
    let mut want: BTreeMap<&str, usize> = BTreeMap::new();
    A1.iter().for_each(|s| *want.entry(s.can).or_default() += s.count);
    EITHER.iter().chain([&ALOUD]).for_each(|can| *want.entry(can).or_default() += 1);
    assert_eq!(want.keys().copied().collect::<BTreeSet<_>>(), a1().can_do.iter().map(|c| c.id.as_str()).collect());
    let blank = Journey::default();
    for d in levels() {
        let stops = stops(a1(), d);
        for seed in 0..60 {
            let round = draw(&stops, d, &blank, seed, day(1));
            let at = format!("{} {seed}", d.key());
            let mut got: BTreeMap<&str, usize> = BTreeMap::new();
            round.can.iter().for_each(|can| *got.entry(can).or_default() += 1);
            assert_eq!(got, want, "{at}");
            for (task, can) in round.tasks.iter().zip(&round.can) {
                assert_eq!(Some(task.skill()), a1().skill(can), "{at} {can}: {task:?}");
            }
            for skill in PARTS {
                let all = if skill == Skill::Speaking { 5 } else { 12 };
                assert_eq!(count(&round, |t| t.skill() == skill), all, "{at} {skill:?}");
            }
            assert_eq!(count(&round, |t| matches!(t, Task::Reply { .. })), 6, "{at}");
            assert_eq!(count(&round, |t| matches!(t, Task::Sentence { .. })), 3, "{at}");
            assert_eq!(count(&round, only_here), 16, "{at}");
            let mut parts: Vec<Skill> = round.tasks.iter().map(Task::skill).collect();
            parts.dedup();
            assert_eq!(parts, PARTS, "{at}");
            let said: Vec<_> = round.tasks.iter().filter_map(|t| t.sentence(d.to())).collect();
            assert_eq!(said.iter().collect::<BTreeSet<_>>().len(), said.len(), "{at}: a sentence comes twice");
            let kept: Round = serde_json::from_str(&serde_json::to_string(&round).unwrap()).unwrap();
            assert_eq!(kept, round, "{at}");
        }
    }
}

/// Between the kinds of Portuguese nothing is asked that somebody gets right who writes as at home.
#[test]
fn the_exam_between_the_kinds_of_portuguese_asks_for_the_differences() {
    for d in Direction::all().filter(|d| d.is_contrast()) {
        let stops = stops(a1(), d);
        for seed in 0..60 {
            let at = format!("{} {seed}", d.key());
            let round = draw(&stops, d, &Journey::default(), seed, day(1));
            assert!(round.can.iter().all(|c| c.is_empty()) && round.tasks.len() == 36, "{at}");
            let heard = count(&round, |t| matches!(t, Task::Pick { cue: Cue::Hear(_), target: false, .. }));
            let written = count(&round, |t| matches!(t, Task::Write { .. }));
            let gaps = count(&round, |t| matches!(t, Task::Fill { .. }));
            let whole = count(&round, |t| matches!(t, Task::Sentence { .. }));
            assert_eq!((heard, written, gaps, whole), (12, 12, 6, 6), "{at}");
            let words = round.tasks.iter().filter_map(|t| match t {
                Task::Pick { word, .. } | Task::Write { word } => Some(word.id.as_str()),
                _ => None,
            });
            assert_eq!(words.collect::<BTreeSet<_>>().len(), 24, "{at}: a word comes twice");
            // Somebody who answers everything as at home.
            let mut save = Save::default();
            (save.settings.from, save.settings.to) = (d.from(), d.to());
            let mut play = Play::new(round, d, &save.settings);
            let mut parts = Vec::new();
            while play.now() != Moment::Done {
                if let Moment::Pause(p) = play.now() {
                    parts.push((p.part, p.of, p.skill, p.tasks));
                    play.next(0.0);
                    continue;
                }
                let Moment::Task(ask) = play.now() else { unreachable!() };
                let answer = match ask.task {
                    Task::Pick { right, options, .. } => {
                        let own: BTreeSet<_> = options.iter().map(|w| w.text().get(d.from()).to_string()).collect();
                        assert_eq!(own.len(), 4, "{at}");
                        Answer::Choose(*right)
                    }
                    Task::Write { word } => Answer::Type(word.text().get(d.from()).into()),
                    Task::Fill { text, .. } => Answer::Type(blank(text, d.from()).unwrap().1[0].clone()),
                    Task::Sentence { line } => Answer::Type(line.text().get(d.from()).into()),
                    other => panic!("{at}: {other:?}"),
                };
                let (task, typed) = (ask.task.clone(), matches!(answer, Answer::Type(_)));
                let out = play.answer(&mut save, answer, 3.0, day(1)).unwrap();
                assert_eq!(out.mark == Mark::Wrong, typed, "{at}: {task:?}");
            }
            let want = [Skill::Listening, Skill::Writing, Skill::Interaction];
            assert_eq!(parts, want.into_iter().zip(1..).map(|(s, n)| (n, 3, s, 12)).collect::<Vec<_>>(), "{at}");
            let end = play.finish(&mut save, day(1)).unwrap();
            let exam = end.exam.unwrap();
            assert_eq!((exam.right, exam.of, end.passed, exam.can.len()), (12, 36, false, 0), "{at}");
        }
    }
}

#[test]
fn the_exam_between_the_kinds_of_portuguese_can_be_passed() {
    for d in Direction::all().filter(|d| d.is_contrast()) {
        let (play_, mut save) = exam(d, 4);
        // Three wrong in each part: 27 of 36.
        let (_, end) = play(play_, &mut save, day(9), |n, _| n % 12 >= 3);
        assert_eq!((end.exam.unwrap().right, end.badge), (27, Some(Badge::Between(d))));
        let (play_, mut save) = exam(d, 4);
        let (_, end) = play(play_, &mut save, day(9), |n, _| n % 12 >= 3 && n > 3);
        assert_eq!((end.exam.unwrap().right, end.badge), (26, None));
    }
}

/// What is known by heart from one exam is little help in the next.
#[test]
fn who_tries_again_is_asked_for_something_else() {
    let name =
        |t: &Task| serde_json::to_value(Round { tasks: vec![t.clone()], can: vec!["L1"], ..blank_round() }).unwrap();
    for d in levels() {
        let stops = stops(a1(), d);
        let mut save = Save::default();
        (save.settings.from, save.settings.to) = (d.from(), d.to());
        let mut last: Vec<String> = Vec::new();
        for (n, on) in [1, 1, 4].into_iter().enumerate() {
            let round = draw(&stops, d, save.journey_mut(), n as u64, day(on));
            let ids: Vec<String> = round.tasks.iter().map(|t| id(&name(t))).collect();
            let again = ids.iter().filter(|i| last.contains(i)).count();
            // Some can-dos have only three times as much as one exam takes, so the third may meet the first again.
            assert!(again <= 2 * n, "{} exam {n}: {again} come again", d.key());
            last.extend(ids);
            let (_, _) = play(Play::new(round, d, &save.settings.clone()), &mut save, day(on), |_, _| true);
        }
    }
}

fn blank_round() -> Round {
    Round { game: Game::Exam, at: None, meet: vec![], tasks: vec![], talk: None, can: vec![] }
}

/// What a task asks for, without the order of its options.
fn id(kept: &serde_json::Value) -> String {
    let (kind, task) = kept["tasks"][0].as_object().unwrap().iter().next().unwrap();
    let at = |k: &str| task.get(k).map(|v| v.to_string());
    let parts = ["notice", "order", "reply", "line", "unit", "place"].into_iter().filter_map(at);
    format!("{kind} {}", parts.collect::<Vec<_>>().join(" "))
}

/// The right answer to a task.
fn answer(play: &mut Play, right: bool) -> Answer {
    let Moment::Task(ask) = play.now() else { panic!("no task") };
    let (task, to) = (ask.task.clone(), play.direction().to());
    let other = |i: usize| Answer::Choose(usize::from(i == 0));
    match task {
        Task::Notice { right: i, .. } | Task::Reply { right: i, .. } if right => Answer::Choose(i),
        Task::Notice { right: i, .. } | Task::Reply { right: i, .. } => other(i),
        Task::Serve { order, shelf } => {
            for item in order.items.iter().filter(|_| right) {
                let place = shelf.iter().position(|w| w.id == item.word).unwrap();
                (0..item.count).for_each(|_| assert!(play.put(place)));
            }
            Answer::Ready
        }
        Task::Build { line, pieces } => {
            for piece in falatide_core::round::pieces(line.text().get(to)).iter().filter(|_| right) {
                let free = |i: &usize| pieces[*i] == *piece && !play.laid().contains(i);
                let next = (0..pieces.len()).find(free).expect("a piece");
                play.lay(next);
            }
            Answer::Ready
        }
        Task::Pick { right: i, .. } => {
            if right {
                Answer::Choose(i)
            } else {
                other(i)
            }
        }
        Task::Write { word } if right => Answer::Type(word.text().get(to).into()),
        Task::Fill { answers, .. } if right => Answer::Type(answers[0].clone()),
        Task::Sentence { line } if right => Answer::Type(line.text().get(to).into()),
        Task::Write { .. } | Task::Fill { .. } | Task::Sentence { .. } => Answer::Type("xyz".into()),
        Task::Say { .. } => Answer::Said(if right { Said::Good } else { Said::Close }),
        other => panic!("not in an exam: {other:?}"),
    }
}

fn play(mut play: Play, save: &mut Save, now: Now, right: impl Fn(usize, &Task) -> bool) -> (Play, End) {
    let mut n = 0;
    loop {
        match play.now() {
            Moment::Pause(_) => assert!(play.next(1.0)),
            Moment::Task(ask) => {
                let right = right(n, ask.task);
                let answer = answer(&mut play, right);
                let out = play.answer(save, answer, 5.0, now).expect("an answer that fits");
                assert!(!out.back && out.answer.is_some());
                n += 1;
            }
            Moment::Done => break,
            other => panic!("{other:?}"),
        }
    }
    let end = play.finish(save, now).unwrap();
    (play, end)
}

fn exam(d: Direction, seed: u64) -> (Play, Save) {
    let mut save = Save::default();
    (save.settings.from, save.settings.to) = (d.from(), d.to());
    let round = draw(&stops(a1(), d), d, &Journey::default(), seed, day(9));
    (Play::new(round, d, &save.settings), save)
}

/// 36 of 48, and seven of twelve in each skill that counts.
#[test]
fn it_is_passed_with_enough_in_all_and_in_each() {
    let wrong = |all: [(Skill, usize); 4]| {
        let (play_, mut save) = exam(Direction::DEFAULT, 5);
        let left = std::cell::RefCell::new(BTreeMap::from(all.map(|(s, n)| (format!("{s:?}"), n))));
        let right = |_: usize, t: &Task| match left.borrow_mut().get_mut(&format!("{:?}", t.skill())) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            // Speaking does not count.
            _ => t.skill() != Skill::Speaking,
        };
        let (_, end) = play(play_, &mut save, day(9), right);
        let exam = end.exam.clone().unwrap();
        assert_eq!((exam.of, exam.can.len()), (48, 26));
        assert_eq!(end.badge.is_some(), end.passed);
        assert_eq!(save.badge(Badge::of(Direction::DEFAULT, Level::A1)).is_some(), end.passed);
        (exam.right, end.passed)
    };
    use Skill::*;
    assert_eq!(wrong([(Listening, 0), (Reading, 0), (Interaction, 0), (Writing, 0)]), (48, true));
    assert_eq!(wrong([(Listening, 3), (Reading, 3), (Interaction, 3), (Writing, 3)]), (36, true));
    assert_eq!(wrong([(Listening, 3), (Reading, 4), (Interaction, 3), (Writing, 3)]), (35, false));
    assert_eq!(wrong([(Listening, 5), (Reading, 5), (Interaction, 1), (Writing, 1)]), (36, true));
    assert_eq!(wrong([(Listening, 6), (Reading, 0), (Interaction, 0), (Writing, 0)]), (42, false));
    assert_eq!(wrong([(Listening, 0), (Reading, 0), (Interaction, 0), (Writing, 6)]), (42, false));
}

/// Closing the game costs nothing and gives nothing: what is answered stays answered, and the open task comes again.
#[test]
fn it_goes_on_where_somebody_left() {
    for d in levels() {
        let (mut play, mut save) = exam(d, 3);
        let (mut pauses, mut answered) = (Vec::new(), 0);
        loop {
            // After every single step the game is closed and opened again.
            save.keep_open(&play);
            let back: Save = serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap();
            let kept = back.open_exam(d).cloned().expect("an exam is kept");
            assert_eq!(kept, play);
            (play, save) = (kept, back);
            assert_eq!(play.results().len(), answered);
            match play.now() {
                Moment::Pause(p) => {
                    assert!(play.answer(&mut save, Answer::Choose(0), 1.0, day(9)).is_none());
                    pauses.push((p.part, p.of, p.skill, p.tasks));
                    play.next(0.0);
                }
                Moment::Task(ask) => {
                    assert!(!play.clone().next(0.0) && play.clone().help().is_none());
                    assert_eq!(ask.model.is_some(), matches!(ask.task, Task::Say { .. }));
                    assert!(ask.model.is_none() || ask.hear.is_none() && ask.read.is_some());
                    let right = answered % 3 != 0;
                    let answer = answer(&mut play, right);
                    play.answer(&mut save, answer, 5.0, day(9)).unwrap();
                    answered += 1;
                }
                _ => break,
            }
        }
        let want: Vec<_> = PARTS.iter().enumerate().map(|(i, s)| (i + 1, 5, *s, if i < 4 { 12 } else { 5 })).collect();
        assert_eq!((pauses, answered), (want, 53), "{}", d.key());
        assert_eq!(falatide_core::exam::counts(d), 48);
        let end = play.finish(&mut save, day(9)).unwrap();
        assert!(save.open_exam(d).is_none() && end.exam.is_some());
        save.keep_open(&play);
        assert!(save.open_exam(d).is_none(), "what is finished is not open");
        assert_eq!(save.journey().unwrap().examined.len(), 53);
    }
}

#[test]
fn an_exam_that_an_older_version_began_is_dropped() {
    let (play, mut save) = exam(Direction::DEFAULT, 1);
    save.round = Some(play);
    save.xp = 77;
    let mut old = serde_json::to_value(&save).unwrap();
    old["round"]["round"].as_object_mut().unwrap().remove("can");
    let back: Save = serde_json::from_value(old).unwrap();
    assert_eq!((back.round, back.xp), (None, 77));
}

/// One letter in a whole sentence is forgiven, another word is not.
#[test]
fn a_sentence_may_have_a_slip() {
    let (mut slips, mut wrong) = (0, 0);
    for d in levels() {
        for seed in 0..12 {
            let (mut play, mut save) = exam(d, seed);
            while play.now() != Moment::Done {
                if play.next(0.0) {
                    continue;
                }
                let Moment::Task(ask) = play.now() else { unreachable!() };
                let Task::Sentence { line } = ask.task else {
                    let answer = answer(&mut play, true);
                    play.answer(&mut save, answer, 1.0, day(9)).unwrap();
                    continue;
                };
                let text = line.text().get(d.to()).to_string();
                // The longest word loses a letter in the middle.
                let word = text.split(' ').max_by_key(|w| w.chars().count()).unwrap().to_string();
                let short: String = word.chars().enumerate().filter(|(i, _)| *i != 2).map(|(_, c)| c).collect();
                let typed =
                    if seed % 2 == 0 { text.replacen(&word, &short, 1) } else { text.replacen(&word, "boat", 1) };
                let out = play.answer(&mut save, Answer::Type(typed.clone()), 1.0, day(9)).unwrap();
                let right = !matches!(out.mark, Mark::Wrong);
                if seed % 2 == 0 {
                    slips += usize::from(right);
                } else {
                    assert!(!right, "{typed}");
                }
                wrong += 1;
            }
        }
    }
    assert!(slips * 10 >= wrong / 2 * 8, "{slips} of {}", wrong / 2);
}

#[test]
fn what_belongs_to_the_exam_comes_nowhere_else() {
    for d in Direction::all() {
        let (stops, blank) = (stops(a1(), d), Journey::default());
        for at in 0..stops.len() {
            for stage in 0..STAGES {
                let rng = Rng::new((at * STAGES + stage) as u64);
                let mut maker = Maker { course: a1(), stops: &stops, direction: d, journey: &blank, now: day(2), rng };
                let round = maker.stage(at, stage);
                assert!(round.can.is_empty() && !round.tasks.iter().any(only_here), "{} {at} {stage}", d.key());
            }
        }
    }
}

/// Every recording that it may ask for is known by name, and without some of them it asks for others.
#[test]
fn it_asks_for_no_recording_that_is_not_there() {
    for d in Direction::all() {
        let all = clips(a1(), d);
        assert!(can_examine(a1(), d, |_| true) && !can_examine(a1(), d, |_| false));
        // A few that are missing close nothing, and nobody is asked for them.
        let mut dice = Rng::new(7);
        let gone: BTreeSet<&str> = all.iter().copied().filter(|_| dice.below(20) == 0).collect();
        assert!(!gone.is_empty() && can_examine(a1(), d, |c| !gone.contains(c)), "{}", d.key());
        let (stops, blank) = (stops(a1(), d), Journey::default());
        for seed in 0..20 {
            let mut m =
                Maker { course: a1(), stops: &stops, direction: d, journey: &blank, now: day(1), rng: Rng::new(seed) };
            let whole = m.exam();
            let round = m.voiced(whole.clone(), |c| !gone.contains(c));
            assert_eq!(round.tasks.len(), whole.tasks.len(), "{} {seed}", d.key());
            assert_eq!(round.can.iter().collect::<BTreeSet<_>>(), whole.can.iter().collect(), "{} {seed}", d.key());
            let mut play = Play::new(round, d, &Save::default().settings);
            let mut save = Save::default();
            (save.settings.from, save.settings.to) = (d.from(), d.to());
            while play.now() != Moment::Done {
                if play.next(0.0) {
                    continue;
                }
                let Moment::Task(ask) = play.now() else { unreachable!() };
                assert!(!ask.hear.iter().chain(&ask.model).any(|c| gone.contains(c.as_str())), "{} {seed}", d.key());
                let answer = answer(&mut play, true);
                play.answer(&mut save, answer, 1.0, day(1)).unwrap();
            }
        }
        for seed in 0..40 {
            let (mut play, mut save) = exam(d, seed);
            while play.now() != Moment::Done {
                if play.next(0.0) {
                    continue;
                }
                let Moment::Task(ask) = play.now() else { unreachable!() };
                for clip in ask.hear.iter().chain(&ask.model) {
                    assert!(all.contains(clip.as_str()), "{} {clip}", d.key());
                }
                let answer = answer(&mut play, true);
                play.answer(&mut save, answer, 1.0, day(9)).unwrap();
            }
        }
    }
}
