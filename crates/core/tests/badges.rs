// SPDX-License-Identifier: Apache-2.0
//! A badge is won by an exam and by nothing else, and then nothing takes it away. `saves/0.1.79.json` was written by that
//! version, which knew no badges, after a passed exam.

use falatide_core::{
    badges::{Badge, Won},
    content::a1,
    level::Level,
    path::{stops, STAGES},
    progress::{Now, Save, Settings, Tally},
    store::Store,
    Direction, Lang,
};
use serde_json::{json, Value};
use std::fs;

const OLD: &[u8] = include_bytes!("saves/0.1.79.json");
const A1: Badge = Badge::Level(Lang::Pt, Level::A1);

fn day(day: i64) -> Now {
    Now { secs: day * 86_400, day }
}

fn raw(bytes: &[u8]) -> Value {
    serde_json::from_slice(&bytes[bytes.iter().position(|b| *b == b'\n').unwrap() + 1..]).unwrap()
}

/// Lets a save lie on the disk like this, and reads it.
fn load(value: &Value) -> Save {
    let body = serde_json::to_vec(value).unwrap();
    let sum = body.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("save.json"), [format!("falatide 1 {sum:016x}\n").as_bytes(), &body].concat()).unwrap();
    Store::at(dir.path()).load()
}

fn written(save: &Save) -> Value {
    serde_json::to_value(save).unwrap()
}

/// What 0.1.79 leaves of a save when it writes it again.
fn through_0_1_79(save: &Save) -> Value {
    let (mut all, known) = (written(save), raw(OLD));
    let keep = |v: &mut Value, known: &Value| v.as_object_mut().unwrap().retain(|k, _| known.get(k).is_some());
    keep(&mut all, &known);
    keep(&mut all["settings"], &known["settings"]);
    all
}

/// Everything but the badges and the marks.
fn rest(save: &Save) -> Value {
    let mut all = written(save);
    all.as_object_mut().unwrap().retain(|k, _| k != "badges" && k != "told");
    all
}

#[test]
fn there_are_six_levels_and_one_course() {
    assert_eq!(Level::ALL.len(), 6);
    assert!(Level::ALL.is_sorted());
    assert_eq!(Level::ALL.into_iter().filter(|l| l.has_course()).collect::<Vec<_>>(), [Level::A1]);
    let all: Vec<_> = Badge::all().collect();
    assert_eq!((all.len(), all.iter().filter(|b| b.is_there()).count()), (4 * 6 + 2, 4 + 2));
    for badge in &all {
        assert_eq!(Badge::from_key(&badge.key()), Some(*badge));
    }
    assert_eq!((A1.key(), all[25].key()), ("pt-A1".into(), "br-pt".into()));
    assert_eq!(Badge::from_key("pt-D1"), None);
}

#[test]
fn every_direction_gives_the_badge_of_its_language() {
    for d in Direction::all() {
        let badge = Badge::of(d, Level::A1);
        assert_eq!(badge.to(), d.to());
        assert_eq!(matches!(badge, Badge::Between(_)), d.is_contrast(), "{}", d.key());
    }
    let of = |from, to| Badge::of(Direction::new(from, to).unwrap(), Level::A1);
    assert_eq!(of(Lang::En, Lang::Pt), of(Lang::Es, Lang::Pt));
    assert_ne!(of(Lang::Pt, Lang::Br), of(Lang::Br, Lang::Pt));
    assert_ne!(of(Lang::En, Lang::Br), of(Lang::Pt, Lang::Br));
}

#[test]
fn an_exam_from_before_the_badges_gives_one_once() {
    let mut save = load(&raw(OLD));
    let before = rest(&save);
    assert!(save.xp > 0 && save.badges_won().is_empty());
    assert!(save.settle_badges(day(20_900)));
    let won = Won { day: 20_900, from: Lang::En, percent: 88, shown: false };
    assert_eq!(save.badges_won(), [(A1, won)]);
    assert_eq!(save.badge_to_show(), Some((A1, won)));
    // The game is closed before the player has seen it.
    let mut save = load(&written(&save));
    assert!(!save.settle_badges(day(20_901)));
    assert_eq!(save.badge_to_show(), Some((A1, won)));
    save.badge_shown(A1);
    let mut save = load(&written(&save));
    assert!(!save.settle_badges(day(20_950)));
    assert_eq!((save.badge_to_show(), save.badge(A1)), (None, Some(Won { shown: true, ..won })));
    assert_eq!(rest(&save), before);
}

#[test]
fn one_language_has_one_badge_wherever_it_was_learned_from() {
    let mut save = Save::default();
    for (from, to, percent) in [
        (Lang::En, Lang::Pt, 78),
        (Lang::Es, Lang::Pt, 95),
        (Lang::Br, Lang::Pt, 80),
        (Lang::Pt, Lang::Br, 81),
        (Lang::Br, Lang::En, 75),
    ] {
        save.journey_of(Direction::new(from, to).unwrap()).exam = Some(percent);
    }
    assert!(save.settle_badges(day(7)));
    let won: Vec<_> = save.badges_won().into_iter().map(|(b, w)| (b.key(), w.from, w.percent)).collect();
    let want = [("en-A1", Lang::Br, 75), ("pt-A1", Lang::Es, 95), ("pt-br", Lang::Pt, 81), ("br-pt", Lang::Br, 80)];
    assert_eq!(won, want.map(|(b, l, p)| (b.to_string(), l, p)));
    // One after the other is told.
    let shown = (0..5).map_while(|_| save.badge_to_show().map(|(b, _)| save.badge_shown(b))).count();
    assert_eq!(shown, 4);
}

#[test]
fn nothing_but_an_exam_gives_one() {
    for d in Direction::all() {
        let mut save = Save::default();
        (save.settings.from, save.settings.to) = (d.from(), d.to());
        for stop in stops(a1(), d) {
            (0..STAGES).for_each(|s| _ = save.journey_mut().finish(stop.id, s));
            save.journey_mut().passed.insert(stop.id.into(), 100);
        }
        for n in 0..400 {
            save.finish_round(&Tally { right: 60, combo: 60, seconds: 9_000, ..Tally::default() }, true, day(n));
        }
        assert!(!save.settle_badges(day(500)) && save.badges_won().is_empty(), "{}", d.key());
    }
}

/// 0.1.79 leaves out the badges when it writes, and every one is back afterwards, with all that belongs to it.
#[test]
fn a_badge_outlives_an_older_version() {
    let mut save = load(&raw(OLD));
    save.journey_of(Direction::new(Lang::Pt, Lang::Br).unwrap()).exam = Some(91);
    save.settle_badges(day(20_900));
    save.badge_shown(A1);
    let left = through_0_1_79(&save);
    assert!(left.get("badges").is_none());
    let mut back = load(&left);
    back.settle_badges(day(20_999));
    assert_eq!(back.badges_won(), save.badges_won());
    assert_eq!(rest(&back), rest(&save));
}

#[test]
fn a_damaged_part_takes_nothing_else_with_it() {
    let mut save = load(&raw(OLD));
    save.settle_badges(day(20_900));
    let (whole, want) = (written(&save), save.badges_won());
    let bad = [json!(null), json!(7), json!("x"), json!([1]), json!({"pt-A1": 3}), json!({"pt-A1": {"day": "x"}})];
    for part in whole.as_object().unwrap().keys() {
        for bad in &bad {
            let mut all = whole.clone();
            all[part] = bad.clone();
            let mut back = load(&all);
            back.settle_badges(day(20_950));
            let keys: Vec<_> = back.badges_won().into_iter().map(|b| b.0).collect();
            assert_eq!(keys, [A1], "{part}: {bad}");
            if part != "badges" && part != "told" && part != "journeys" {
                assert_eq!(back.badges_won(), want, "{part}: {bad}");
            }
            if part != "journeys" {
                assert_eq!(back.journeys, save.journeys, "{part}: {bad}");
            }
            if part != "xp" {
                assert_eq!(back.xp, save.xp, "{part}: {bad}");
            }
        }
    }
    // One word of many.
    let mut all = whole.clone();
    let cards = all["journeys"]["en-pt"]["cards"].as_object_mut().unwrap();
    let (count, first) = (cards.len(), cards.keys().next().unwrap().clone());
    cards[&first]["memory"] = json!("gone");
    let back = load(&all);
    assert_eq!((back.journey().unwrap().cards.len(), back.xp), (count - 1, save.xp));
}

/// 0.1.79 loses the whole save over a level that it does not know.
#[test]
fn an_older_version_can_read_every_goal() {
    let known = ["A1", "A2", "B1", "B2"];
    for level in Level::ALL {
        let mut save = load(&raw(OLD));
        save.settings.target = level;
        let value = written(&save);
        assert!(known.contains(&value["settings"]["target"].as_str().unwrap()), "{level:?}");
        assert_eq!(load(&value), save);
        // It drops what is meant. Then the highest one that it knows is left, and what the player chooses there counts.
        let mut left = through_0_1_79(&save);
        assert_eq!(load(&left).settings.target, level.min(Level::B2));
        left["settings"]["target"] = json!("A2");
        assert_eq!(load(&left).settings.target, Level::A2);
    }
    let odd: Settings = serde_json::from_value(json!({"target": "A2", "goal": "C2"})).unwrap();
    assert_eq!(odd.target, Level::A2, "somebody has changed it since");
}

/// A later version may know more languages, levels and records. This one keeps what it does not understand where it can, and
/// never gives up the rest.
#[test]
fn a_newer_save_is_no_danger() {
    let mut save = load(&raw(OLD));
    save.settle_badges(day(20_900));
    let mut newer = written(&save);
    newer["records"]["marathon"] = json!(3);
    newer["later"]["fr"] = json!(2);
    newer["settings"]["look"] = json!("sepia");
    newer["settings"]["goal"] = json!("D1");
    newer["settings"]["accent"] = json!("north");
    newer["badges"]["fr-A1"] = json!({"day": 1, "from": "en", "percent": 90});
    newer["badges"]["pt-A2"] = json!({"day": 9, "from": "en", "percent": 90, "place": "bay"});
    newer["journeys"]["en-pt"]["parts of the exam"] = json!([1, 2]);
    newer["journeys"]["en-fr"] = json!({"exam": 88});
    newer["town"] = json!({"lamps": 3});
    let back = load(&newer);
    let mut want = save.clone();
    assert_eq!(
        (back.xp, &back.told, &back.days, back.records.len()),
        (want.xp, &want.told, &want.days, want.records.len())
    );
    assert_eq!(back.journey().unwrap().cards, want.journey_mut().cards);
    assert_eq!((back.settings.from, back.settings.minutes), (want.settings.from, want.settings.minutes));
    let again = written(&back);
    for at in ["/badges/fr-A1", "/badges/pt-A2", "/journeys/en-pt/parts of the exam", "/town", "/settings/accent"] {
        assert_eq!(again.pointer(at), newer.pointer(at), "{at}");
    }
    assert!(back.badge(Badge::Level(Lang::Pt, Level::A2)).is_some());
}
