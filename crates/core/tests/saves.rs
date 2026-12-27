// SPDX-License-Identifier: Apache-2.0
//! Saves of versions that players have. `saves/0.1.55.json` was written by that version: two stages, some mistakes, and
//! a third stage that was cut off.

use falatide_core::{
    content::a1,
    path::stops,
    progress::{Now, Save},
    round::count_due,
    store::Store,
    Direction,
};
use std::fs;

const OLD: &[u8] = include_bytes!("saves/0.1.55.json");
/// The day on which it was played.
const DAY: i64 = 20_813;

fn old() -> Save {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("save.json"), OLD).unwrap();
    Store::at(dir.path()).load()
}

#[test]
fn a_save_of_0_1_55_loses_nothing() {
    let text = std::str::from_utf8(OLD).unwrap();
    let raw: serde_json::Value = serde_json::from_str(text.split_once('\n').unwrap().1).unwrap();
    let (save, was) = (old(), &raw["journeys"]["en-pt"]);
    let journey = save.journey().unwrap();
    assert_eq!(journey.cards.len(), was["cards"].as_object().unwrap().len());
    for (key, card) in &journey.cards {
        let was = &was["cards"][key];
        assert_eq!((Some(card.due), Some(card.last)), (was["due"].as_i64(), was["last"].as_i64()), "{key}");
        assert_eq!(u64::from(card.seen), was["seen"].as_u64().unwrap(), "{key}");
    }
    assert!(journey.finished("u01", 0) && journey.finished("u01", 1) && !journey.finished("u01", 2));
    assert!(save.started && save.told.contains("catch") && Some(save.xp) == raw["xp"].as_u64() && save.xp > 0);
    let round = save.round.as_ref().expect("the round that was cut off");
    assert_eq!((round.round().at, round.results().len()), (Some(("u01", 2)), 5));
    // Its words were learned long ago for all that is known, so they are asked for when they are due.
    let all = stops(a1(), Direction::DEFAULT);
    let later = Now { secs: (DAY + 400) * 86_400, day: DAY + 400 };
    let words = all[0].words.iter().filter(|w| journey.knows(&w.id)).count();
    assert_eq!(count_due(&all, journey, later), words);
}

/// 0.1.55 passes over what it does not know, as long as all that it asks for is still there.
#[test]
fn an_older_game_reads_what_this_one_writes() {
    let raw = |b: &[u8]| -> serde_json::Value { serde_json::from_slice(b).unwrap() };
    let was = raw(&OLD[OLD.iter().position(|b| *b == b'\n').unwrap() + 1..]);
    let now = raw(&serde_json::to_vec(&old()).unwrap());
    fn keeps(was: &serde_json::Value, now: &serde_json::Value, at: &str) {
        match (was, now) {
            (serde_json::Value::Object(w), serde_json::Value::Object(n)) => {
                w.iter().for_each(|(k, v)| keeps(v, n.get(k).unwrap_or_else(|| panic!("{at}/{k} is gone")), k));
            }
            _ => assert_eq!(was, now, "{at}"),
        }
    }
    keeps(&was, &now, "");
}
