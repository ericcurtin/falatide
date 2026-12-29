// SPDX-License-Identifier: Apache-2.0
//! An open exam waits in the save, whatever comes in between.

use falatide_core::{
    content::a1,
    path::{stops, Game, CHECKPOINT},
    play::{Answer, Moment, Play, Said},
    progress::{Journey, Now, Save},
    rng::Rng,
    round::{Maker, Round},
    store::Store,
    Direction, Lang,
};
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::Path};

const OLD: &[u8] = include_bytes!("saves/0.1.79.json");

fn day(day: i64) -> Now {
    Now { secs: day * 86_400 + 3_600, day }
}

fn round(d: Direction, make: fn(&mut Maker) -> Round) -> Play {
    let (stops, blank) = (stops(a1(), d), Journey::default());
    let mut m = Maker { course: a1(), stops: &stops, direction: d, journey: &blank, now: day(1), rng: Rng::new(4) };
    let mut save = Save::default();
    (save.settings.from, save.settings.to) = (d.from(), d.to());
    Play::new(make(&mut m), d, &save.settings)
}

fn learn(save: &mut Save, d: Direction) {
    (save.settings.from, save.settings.to) = (d.from(), d.to());
}

/// Gives so many answers, right or not, and keeps the round after each as the game does. Goes on to the end without a number.
fn answer(save: &mut Save, play: &mut Play, count: usize) {
    let mut given = 0;
    while given < count && play.now() != Moment::Done {
        if play.next(0.0) {
            continue;
        }
        let all = [Answer::Choose(0), Answer::Type("xyz".into()), Answer::Ready, Answer::Said(Said::Good)];
        let took = all.into_iter().any(|a| play.answer(save, a, 1.0, day(1)).is_some());
        if !took {
            // Nothing is laid or on the tray yet.
            assert!(play.lay(0) || play.put(0), "{:?}", play.now());
            continue;
        }
        given += 1;
        save.keep_open(play);
    }
}

/// An exam with some answers in this direction.
fn begin(save: &mut Save, d: Direction, count: usize) -> Play {
    learn(save, d);
    let mut play = round(d, |m| m.exam());
    answer(save, &mut play, count);
    play
}

/// Written and read as by the game.
fn again(dir: &Path, save: &mut Save) -> Save {
    let store = Store::at(dir);
    store.save(save).unwrap();
    store.load()
}

fn body(bytes: &[u8]) -> Value {
    serde_json::from_slice(&bytes[bytes.iter().position(|b| *b == b'\n').unwrap() + 1..]).unwrap()
}

fn lay(dir: &Path, value: &Value) {
    let body = serde_json::to_vec(value).unwrap();
    let sum = body.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    fs::write(dir.join("save.json"), [format!("falatide 1 {sum:016x}\n").as_bytes(), &body].concat()).unwrap();
}

#[test]
fn other_rounds_and_languages_leave_it_alone() {
    let dir = tempfile::tempdir().unwrap();
    let (one, two) = (Direction::DEFAULT, Direction::new(Lang::En, Lang::Es).unwrap());
    let mut save = Save::default();
    let first = begin(&mut save, one, 14);
    let mut second = begin(&mut save, two, 30);
    let mut save = again(dir.path(), &mut save);
    assert_eq!((save.open_exam(one), save.open_exam(two)), (Some(&first), Some(&second)));
    // A round is left open, another one is finished.
    learn(&mut save, one);
    for whole in [false, true] {
        let mut stage = round(one, |m| m.stage(0, 1));
        answer(&mut save, &mut stage, if whole { usize::MAX } else { 2 });
        assert!(save.round.is_some());
        assert_eq!(stage.finish(&mut save, day(1)).is_some(), whole);
        assert_eq!(save.round.is_none(), whole);
        save = again(dir.path(), &mut save);
        assert_eq!((save.open_exam(one), save.open_exam(two)), (Some(&first), Some(&second)));
    }
    // The end of one touches neither the other nor an open round.
    let mut stage = round(one, |m| m.stage(0, 1));
    answer(&mut save, &mut stage, 2);
    answer(&mut save, &mut second, usize::MAX);
    assert_eq!(second.results().len(), 53);
    second.finish(&mut save, day(40)).unwrap();
    let mut save = again(dir.path(), &mut save);
    assert_eq!((save.open_exam(one), save.open_exam(two)), (Some(&first), None));
    assert_eq!(save.round, Some(stage));
    // Begun again.
    save.drop_exam(one);
    let save = again(dir.path(), &mut save);
    assert_eq!(save.open_exam(one), None);
    assert!(!save.told.iter().any(|t| t.starts_with("exam ")));
}

/// The test of a unit waits like an exam, each in its own place, whatever is played in between. Any other round has one place.
#[test]
fn a_test_waits_too() {
    let dir = tempfile::tempdir().unwrap();
    let d = Direction::DEFAULT;
    let mut save = Save::default();
    let exam = begin(&mut save, d, 5);
    let mut first = round(d, |m| m.stage(0, CHECKPOINT));
    assert!(!first.has_begun());
    answer(&mut save, &mut first, 3);
    assert!(first.has_begun() && save.round.is_none());
    let mut second = round(d, |m| m.stage(1, CHECKPOINT));
    answer(&mut save, &mut second, 2);
    let mut stage = round(d, |m| m.stage(0, 1));
    answer(&mut save, &mut stage, 2);
    let ids = [0, 1].map(|n| stops(a1(), d)[n].id);
    let mut save = again(dir.path(), &mut save);
    assert_eq!((save.open_test(d, ids[0]), save.open_test(d, ids[1])), (Some(&first), Some(&second)));
    assert_eq!((save.open_exam(d), save.round.as_ref()), (Some(&exam), Some(&stage)));
    // Its end touches none of the others.
    answer(&mut save, &mut first, usize::MAX);
    first.finish(&mut save, day(2)).unwrap();
    let save = again(dir.path(), &mut save);
    assert_eq!((save.open_test(d, ids[0]), save.open_test(d, ids[1])), (None, Some(&second)));
    assert_eq!((save.open_exam(d), save.round.as_ref()), (Some(&exam), Some(&stage)));
}

/// 0.1.79 writes back only what it knows, and the list of what was told is among that.
#[test]
fn an_older_version_in_between_leaves_it() {
    let known: BTreeSet<String> = body(OLD).as_object().unwrap().keys().cloned().collect();
    assert!(known.contains("told") && !known.contains("exams"));
    for d in Direction::all() {
        let dir = tempfile::tempdir().unwrap();
        let mut save = Save::default();
        let play = begin(&mut save, d, 20);
        assert!(save.round.is_none());
        again(dir.path(), &mut save);
        let mut old = body(&fs::read(dir.path().join("save.json")).unwrap());
        old.as_object_mut().unwrap().retain(|k, _| known.contains(k));
        lay(dir.path(), &old);
        let mut back = Store::at(dir.path()).load();
        assert_eq!(back.open_exam(d), Some(&play), "{}", d.key());
        assert_eq!(again(dir.path(), &mut back).open_exam(d), Some(&play), "{}", d.key());
    }
}

/// One that a newer version began is not understood here. It stays in the save until there is another one.
#[test]
fn a_newer_exam_is_kept_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let (one, two) = (Direction::DEFAULT, Direction::new(Lang::En, Lang::Es).unwrap());
    let mut save = Save { xp: 77, ..Save::default() };
    let play = begin(&mut save, one, 3);
    let mut newer = serde_json::to_value(&save).unwrap();
    let strange = json!({"round": {"game": "Exam", "tasks": [{"Draw": 1}]}});
    newer["exams"][two.key()] = strange.clone();
    lay(dir.path(), &newer);
    let mut save = Store::at(dir.path()).load();
    let mut save = again(dir.path(), &mut save);
    assert_eq!((save.open_exam(one), save.open_exam(two), save.xp), (Some(&play), None, 77));
    assert_eq!(serde_json::to_value(&save).unwrap()["exams"][two.key()], strange);
    let new = begin(&mut save, two, 1);
    assert_eq!(again(dir.path(), &mut save).open_exam(two), Some(&new));
    // Nonsense in its place costs nothing else.
    newer["exams"] = json!(5);
    let dir = tempfile::tempdir().unwrap();
    lay(dir.path(), &newer);
    let save = Store::at(dir.path()).load();
    assert_eq!((save.open_exam(one), save.xp), (None, 77));
}

#[test]
fn only_an_exam_has_this_place() {
    let mut save = Save::default();
    let play = round(Direction::DEFAULT, |m| m.stage(0, 0));
    save.keep_open(&play);
    assert!(play.round().game != Game::Exam && save.round.is_some() && save.open_exam(Direction::DEFAULT).is_none());
}
