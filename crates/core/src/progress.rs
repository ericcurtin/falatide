// SPDX-License-Identifier: Apache-2.0
//! What the player has done: memories, points, streak, quests and records.

pub use crate::level::Level;
use crate::{
    badges::Badges,
    fsrs::{Grade, Memory},
    open::Exams,
    play::Play,
    rng::Rng,
    Direction, Lang,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// A moment as the engine sees it. `day` counts local days, so a day ends at the player's midnight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    pub secs: i64,
    pub day: i64,
}

impl Now {
    /// `offset` is the local time zone, in seconds east of UTC.
    pub fn at(secs: i64, offset: i64) -> Now {
        Now { secs, day: (secs + offset).div_euclid(86_400) }
    }
}

const WANTED: f64 = 0.9;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub memory: Memory,
    pub last: i64,
    pub due: i64,
    /// The day on which it was asked for the first time. Older saves do not know it, and it was long ago.
    #[serde(default)]
    pub learned: i64,
    pub seen: u32,
    #[serde(default)]
    pub missed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Written", into = "Written")]
pub struct Settings {
    pub from: Lang,
    pub to: Lang,
    pub look: Look,
    pub effects: bool,
    pub voices: bool,
    /// Play every voice slowly first.
    pub slow: bool,
    /// Games wait for the player instead of the clock.
    pub calm: bool,
    /// Voices that are missing come by themselves, also where the connection costs money if `mobile` is on.
    pub fetch: bool,
    pub mobile: bool,
    /// The player has been told so, and asked about money. Each happens once.
    pub told: bool,
    pub asked: bool,
    pub minutes: u32,
    pub target: Level,
    /// What a newer version has written.
    #[doc(hidden)]
    pub rest: Map<String, Value>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            from: Lang::En,
            to: Lang::Pt,
            look: Look::System,
            effects: true,
            voices: true,
            slow: false,
            calm: false,
            fetch: true,
            mobile: false,
            told: false,
            asked: false,
            minutes: 20,
            target: Level::A2,
            rest: Map::new(),
        }
    }
}

/// The settings as they lie in the save. Versions up to 0.1.79 know four levels, and one that they do not know costs them
/// the whole save. So `target` stays within these, and `goal` says what is meant.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Written {
    from: Lang,
    to: Lang,
    look: Look,
    effects: bool,
    voices: bool,
    slow: bool,
    calm: bool,
    fetch: bool,
    mobile: bool,
    told: bool,
    asked: bool,
    minutes: u32,
    target: Level,
    #[serde(skip_serializing_if = "Option::is_none")]
    goal: Option<Level>,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// The highest level that the versions up to 0.1.79 know.
const KNOWN: Level = Level::B2;

impl Default for Written {
    fn default() -> Written {
        Settings::default().into()
    }
}

impl From<Settings> for Written {
    fn from(s: Settings) -> Written {
        let Settings { from, to, look, effects, voices, slow, calm, fetch, mobile, told, asked, minutes, target, rest } =
            s;
        let goal = (target > KNOWN).then_some(target);
        Written {
            from,
            to,
            look,
            effects,
            voices,
            slow,
            calm,
            fetch,
            mobile,
            told,
            asked,
            minutes,
            target: target.min(KNOWN),
            goal,
            rest,
        }
    }
}

impl From<Written> for Settings {
    fn from(w: Written) -> Settings {
        let Written {
            from,
            to,
            look,
            effects,
            voices,
            slow,
            calm,
            fetch,
            mobile,
            told,
            asked,
            minutes,
            target,
            goal,
            rest,
        } = w;
        // An older version may have changed the one that it knows.
        let target = goal.filter(|goal| target == KNOWN && *goal > KNOWN).unwrap_or(target);
        Settings { from, to, look, effects, voices, slow, calm, fetch, mobile, told, asked, minutes, target, rest }
    }
}

/// What a place had won while its colour was still one circle, before it came back in pieces. All that was in the circle
/// keeps its colour, and the stages that were left then win the rest. Written once and never changed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Given {
    /// The middle of the circle, and how many metres it had come.
    pub circle: [f32; 4],
    /// How blue the sky was, 0 to 1.
    pub sky: f32,
    /// The stages of the place that were done then, as bits in the order of play.
    pub done: u32,
    /// The pieces that were in the circle, by their numbers from 1.
    pub whole: Vec<u8>,
    /// How much of each piece was in it.
    pub inside: Vec<f32>,
    /// The pieces that each of the other stages wins, in the order of play. The last one is told.
    pub wins: Vec<Vec<u8>>,
}

/// Progress in one direction.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Journey {
    /// By item: a word id for understanding it, `id!` for producing it, `#id` for a grammar point.
    pub cards: BTreeMap<String, Card>,
    /// Rounds finished in each unit, as bits by stage.
    pub stages: BTreeMap<String, u32>,
    /// How much of its piece of the place each stage of a unit has painted, 0 to 1. It only grows.
    pub parts: BTreeMap<String, Vec<f32>>,
    /// By place. Nothing at all in a save from before the pieces, until the game has looked at it.
    pub given: Option<BTreeMap<String, Given>>,
    /// Best checkpoint result in percent, for passed checkpoints.
    pub passed: BTreeMap<String, u8>,
    /// Endings seen, as `unit-step`.
    pub endings: BTreeSet<String>,
    /// Best result in percent of a passed exam.
    pub exam: Option<u8>,
    /// What the exams have asked, by its name there, and on which day the last time.
    pub examined: BTreeMap<String, i64>,
    /// Sentences that were read, laid, said or completed on the day `said_on`, and how often.
    pub said: BTreeMap<String, u32>,
    pub said_on: i64,
    pub repeats: Repeats,
    /// What a newer version has written.
    #[serde(flatten)]
    #[doc(hidden)]
    pub rest: Map<String, Value>,
}

/// What came of the words that were asked again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Repeats {
    /// The day of the last round of old words. 0 if there was none.
    pub on: i64,
    /// Stages since then.
    pub stages: u32,
    /// For each of the last days how many old words were known at once, and how many were asked.
    pub known: BTreeMap<i64, (u32, u32)>,
}

impl Repeats {
    /// How many days are looked at, to see whether somebody forgets a lot, and how many words that needs.
    const DAYS: i64 = 5;
    const ENOUGH: u32 = 20;
    /// Percent of old words that are known by those who get along with the usual pace.
    const USUAL: u32 = 80;

    pub(crate) fn asked(&mut self, right: bool, now: Now) {
        let day = self.known.entry(now.day).or_default();
        *day = (day.0 + u32::from(right), day.1 + 1);
        self.known.retain(|d, _| (now.day - Self::DAYS..=now.day).contains(d));
    }

    pub(crate) fn finished(&mut self, old_words: bool, now: Now) {
        (self.on, self.stages) = if old_words { (now.day, 0) } else { (self.on, self.stages + 1) };
    }

    /// Whether so much was forgotten in the last days that old words should come more often. Nobody is told.
    pub fn are_hard(&self, now: Now) -> bool {
        let last = self.known.range(now.day - Self::DAYS..=now.day);
        let (right, all) = last.fold((0, 0), |sum, (_, d)| (sum.0 + d.0, sum.1 + d.1));
        all >= Self::ENOUGH && right * 100 < all * Self::USUAL
    }

    /// Whether they were played today: then the lamps burn.
    pub fn are_done(&self, now: Now) -> bool {
        self.on == now.day
    }
}

impl Journey {
    /// One that begins today, in pieces. The default is what an old save holds.
    pub fn begun() -> Self {
        Journey { given: Some(BTreeMap::new()), ..Journey::default() }
    }

    pub fn learn(&mut self, key: &str, grade: Grade, now: Now) {
        let next = |m: &Memory| {
            let days = m.interval(WANTED);
            now.secs + if days < 1.0 { 600 } else { (days * 86_400.0) as i64 }
        };
        match self.cards.get_mut(key) {
            Some(card) => {
                let days = (now.secs - card.last).max(0) as f64 / 86_400.0;
                card.memory = card.memory.review(grade, days);
                card.last = now.secs;
                card.due = next(&card.memory);
                card.seen += 1;
                card.missed += u32::from(grade == Grade::Again);
            }
            None => {
                let memory = Memory::first(grade);
                let missed = u32::from(grade == Grade::Again);
                self.cards.insert(
                    key.into(),
                    Card { due: next(&memory), memory, last: now.secs, learned: now.day, seen: 1, missed },
                );
            }
        }
    }

    pub fn knows(&self, key: &str) -> bool {
        self.cards.contains_key(key)
    }

    pub fn is_due(&self, key: &str, now: Now) -> bool {
        self.cards.get(key).is_some_and(|c| c.due <= now.secs)
    }

    /// Whether a word is about to be forgotten. On the day it was learned it may come again in a round, but nobody
    /// is told that it fades.
    pub fn is_fading(&self, word: &str, now: Now) -> bool {
        self.cards.get(word).is_some_and(|c| c.learned < now.day)
            && (self.is_due(word, now) || self.is_due(&format!("{word}!"), now))
    }

    /// The chance that an item would be remembered now.
    pub fn recall(&self, key: &str, now: Now) -> f64 {
        self.cards.get(key).map_or(0.0, |c| c.memory.recall((now.secs - c.last).max(0) as f64 / 86_400.0))
    }

    /// Remembers a sentence for the rest of the day.
    pub fn say(&mut self, sentence: String, now: Now) {
        if self.said_on != now.day {
            self.said.clear();
            self.said_on = now.day;
        }
        *self.said.entry(sentence).or_default() += 1;
    }

    /// How often a sentence came today.
    pub fn times(&self, sentence: &str, now: Now) -> u32 {
        if self.said_on == now.day {
            self.said.get(sentence).copied().unwrap_or(0)
        } else {
            0
        }
    }

    /// Words met, whether or not they can be produced yet.
    pub fn words(&self) -> usize {
        self.cards.keys().filter(|k| !k.starts_with('#') && !k.ends_with('!')).count()
    }

    pub fn finish(&mut self, unit: &str, stage: usize) -> bool {
        let bits = self.stages.entry(unit.into()).or_default();
        let first = *bits & 1 << stage == 0;
        *bits |= 1 << stage;
        first
    }

    /// Nothing was finished yet: somebody plays for the first time.
    pub fn is_fresh(&self) -> bool {
        self.passed.is_empty() && self.stages.values().all(|bits| *bits == 0)
    }

    pub fn finished(&self, unit: &str, stage: usize) -> bool {
        self.stages.get(unit).is_some_and(|bits| bits & 1 << stage != 0)
    }

    /// How much of its piece of the place a stage has painted: all of it once it is finished or its unit is passed,
    /// whatever an older save knows of parts.
    pub fn painted(&self, unit: &str, stage: usize) -> f32 {
        if self.finished(unit, stage) || self.passed.contains_key(unit) {
            return 1.0;
        }
        self.parts.get(unit).and_then(|all| all.get(stage)).map_or(0.0, |p| p.clamp(0.0, 1.0))
    }

    /// Paints a stage up to a share of its piece. What was painted stays.
    pub fn paint(&mut self, unit: &str, stage: usize, share: f32) {
        let old = self.painted(unit, stage);
        let share = share.clamp(0.0, 1.0);
        if share <= old {
            return;
        }
        let all = self.parts.entry(unit.into()).or_default();
        if all.len() <= stage {
            all.resize(stage + 1, 0.0);
        }
        all[stage] = share;
    }
}

/// What one day held.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    pub seconds: u32,
    pub xp: u32,
    pub rounds: u32,
    pub right: u32,
    pub heard: u32,
    pub typed: u32,
    pub met: u32,
    pub reviewed: u32,
    pub combo: u32,
    /// Quests already paid out.
    pub paid: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Record {
    Combo,
    RoundXp,
    DayXp,
    DayRight,
}

/// The outcome of offering a value as a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The first mark. There was nothing to beat.
    First,
    Beaten {
        old: u32,
    },
    No,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Streak {
    pub days: u32,
    pub best: u32,
    pub last: Option<i64>,
    /// Calm days in hand. One covers a missed day by itself.
    pub calm: u32,
}

impl Default for Streak {
    fn default() -> Streak {
        Streak { days: 0, best: 0, last: None, calm: 1 }
    }
}

const MOST_CALM: u32 = 3;
const DAYS_FOR_CALM: u32 = 5;

impl Streak {
    /// The streak as it stands today, before playing.
    pub fn standing(&self, day: i64) -> u32 {
        match self.last {
            Some(last) if day - last - 1 <= i64::from(self.calm) => self.days,
            _ => 0,
        }
    }

    /// Counts a day with a finished round. Returns whether it was new.
    fn play(&mut self, day: i64) -> bool {
        let Some(last) = self.last else {
            (self.days, self.best, self.last) = (1, self.best.max(1), Some(day));
            return true;
        };
        // A clock set back must not cost anything.
        if day <= last {
            return false;
        }
        let missed = (day - last - 1).min(i64::from(u32::MAX)) as u32;
        if missed <= self.calm {
            self.calm -= missed;
            self.days += 1;
        } else {
            self.days = 1;
        }
        if self.days.is_multiple_of(DAYS_FOR_CALM) {
            self.calm = (self.calm + 1).min(MOST_CALM);
        }
        self.best = self.best.max(self.days);
        self.last = Some(day);
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuestKind {
    Rounds,
    Right,
    Heard,
    Typed,
    Met,
    Reviewed,
    Combo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quest {
    pub kind: QuestKind,
    pub goal: u32,
}

impl Quest {
    pub fn done(&self, day: &Day) -> u32 {
        let value = match self.kind {
            QuestKind::Rounds => day.rounds,
            QuestKind::Right => day.right,
            QuestKind::Heard => day.heard,
            QuestKind::Typed => day.typed,
            QuestKind::Met => day.met,
            QuestKind::Reviewed => day.reviewed,
            QuestKind::Combo => day.combo,
        };
        value.min(self.goal)
    }
}

/// Three quests for a day. The first is always within reach of one short sitting.
pub fn quests(day: i64) -> [Quest; 3] {
    let mut rng = Rng::new(day as u64 ^ 0x7ade);
    let mut rest = [
        Quest { kind: QuestKind::Right, goal: 30 },
        Quest { kind: QuestKind::Heard, goal: 20 },
        Quest { kind: QuestKind::Typed, goal: 6 },
        Quest { kind: QuestKind::Met, goal: 7 },
        Quest { kind: QuestKind::Reviewed, goal: 15 },
        Quest { kind: QuestKind::Combo, goal: 10 },
    ];
    rng.shuffle(&mut rest);
    [Quest { kind: QuestKind::Rounds, goal: 2 }, rest[0], rest[1]]
}

pub const QUEST_XP: u32 = 40;

/// How a round went, as counted by the game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    pub right: u32,
    /// Right with help, at the second try or when it came back.
    pub half: u32,
    pub wrong: u32,
    pub combo: u32,
    pub heard: u32,
    pub typed: u32,
    pub met: u32,
    pub reviewed: u32,
    pub seconds: u32,
}

pub const RIGHT: u32 = 10;
pub const HALF: u32 = 5;

/// Points for a round, part by part, as shown to the player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Points {
    pub right: u32,
    pub combo: u32,
    pub clean: u32,
    pub first: u32,
}

impl Points {
    /// 10 for a right answer, 5 for one with help or at a second try, 2 for each step of the best
    /// combo, 20 for a round without either help or a mistake and 30 for finishing a new stage.
    pub fn of(tally: &Tally, first: bool) -> Points {
        Points {
            right: tally.right * RIGHT + tally.half * HALF,
            combo: tally.combo * 2,
            clean: if tally.wrong + tally.half == 0 && tally.right >= 5 { 20 } else { 0 },
            first: if first { 30 } else { 0 },
        }
    }

    pub fn total(&self) -> u32 {
        self.right + self.combo + self.clean + self.first
    }
}

/// Everything worth telling after a round.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub points: Points,
    pub quests: Vec<Quest>,
    pub records: Vec<(Record, u32, u32)>,
    pub new_day: bool,
    pub streak: u32,
    pub level_up: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    /// Grows with every write, which tells the newest copy.
    pub writes: u64,
    /// The languages have been chosen.
    pub started: bool,
    pub settings: Settings,
    pub journeys: BTreeMap<String, Journey>,
    pub xp: u64,
    pub streak: Streak,
    pub days: BTreeMap<i64, Day>,
    pub records: BTreeMap<Record, u32>,
    /// Exercises whose line the player has read and followed.
    pub told: BTreeSet<String>,
    /// A round that was left open when the game was sent away.
    #[serde(deserialize_with = "whole_or_none")]
    pub round: Option<Play>,
    /// See [`crate::open`].
    pub exams: Exams,
    /// What versions until 0.1.80 noted about the download of voices. They have to find it.
    pub later: BTreeMap<Lang, usize>,
    /// See [`crate::badges`].
    pub badges: Badges,
    /// What a newer version has written.
    #[serde(flatten)]
    #[doc(hidden)]
    pub rest: Map<String, Value>,
}

/// A round that no longer fits the course is dropped, and the rest of the save is kept.
fn whole_or_none<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<Play>, D::Error> {
    let value = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// Whatever of a value can be read, and as much of the rest as possible: a word that is unknown costs that one thing and not
/// all that the player has done.
fn mend(value: Value, fits: &dyn Fn(Value) -> bool) -> Option<Value> {
    if fits(value.clone()) {
        return Some(value);
    }
    let Value::Object(all) = value else { return None };
    let mut good = Map::new();
    for (key, value) in all {
        let alone = |v: Value| fits(Value::Object(Map::from_iter([(key.clone(), v)])));
        if let Some(value) = mend(value, &alone) {
            good.insert(key, value);
        }
    }
    let good = Value::Object(good);
    fits(good.clone()).then_some(good)
}

/// Reads a save, also one of a newer version or with something in it that nobody understands.
pub(crate) fn read(body: &[u8]) -> Option<Save> {
    let mended = || {
        let value: Value = serde_json::from_slice(body).ok().filter(Value::is_object)?;
        serde_json::from_value(mend(value, &|v| serde_json::from_value::<Save>(v).is_ok())?).ok()
    };
    let mut save: Save = serde_json::from_slice(body).ok().or_else(mended)?;
    save.settle_exams();
    Some(save)
}

/// Levels start at 100, 300, 600, 1000 XP and so on.
pub fn level(xp: u64) -> (u32, u64, u64) {
    let mut n = 1;
    while 50 * n * (n + 1) <= xp {
        n += 1;
    }
    let start = 50 * n * (n - 1);
    (n as u32, xp - start, n * 100)
}

impl Save {
    pub fn direction(&self) -> Direction {
        Direction::new(self.settings.from, self.settings.to).unwrap_or(Direction::DEFAULT)
    }

    pub fn journey(&self) -> Option<&Journey> {
        self.journeys.get(&self.direction().key())
    }

    pub fn journey_mut(&mut self) -> &mut Journey {
        self.journey_of(self.direction())
    }

    pub fn journey_of(&mut self, direction: Direction) -> &mut Journey {
        self.journeys.entry(direction.key()).or_insert_with(Journey::begun)
    }

    pub fn today(&self, now: Now) -> Day {
        self.days.get(&now.day).cloned().unwrap_or_default()
    }

    pub fn offer(&mut self, record: Record, value: u32) -> Offer {
        match self.records.get(&record).copied() {
            _ if value == 0 => Offer::No,
            None => {
                self.records.insert(record, value);
                Offer::First
            }
            Some(old) if value > old => {
                self.records.insert(record, value);
                Offer::Beaten { old }
            }
            _ => Offer::No,
        }
    }

    /// Books a finished round. `first` says that it finished a new stage.
    pub fn finish_round(&mut self, tally: &Tally, first: bool, now: Now) -> Report {
        let points = Points::of(tally, first);
        let before = level(self.xp).0;
        let best = |save: &Save, value: fn(&Day) -> u32| save.days.range(..now.day).map(|(_, d)| value(d)).max();
        let (old_xp, old_right) = (best(self, |d| d.xp), best(self, |d| d.right));
        let day = self.days.entry(now.day).or_default();
        let was = (day.xp, day.right);
        day.seconds += tally.seconds;
        day.rounds += 1;
        day.right += tally.right + tally.half;
        day.heard += tally.heard;
        day.typed += tally.typed;
        day.met += tally.met;
        day.reviewed += tally.reviewed;
        day.combo = day.combo.max(tally.combo);
        day.xp += points.total();
        let mut done = Vec::new();
        for (i, quest) in quests(now.day).into_iter().enumerate() {
            if day.paid & 1 << i == 0 && quest.done(day) == quest.goal {
                day.paid |= 1 << i;
                day.xp += QUEST_XP;
                done.push(quest);
            }
        }
        let gained = day.xp - was.0;
        let today = (day.xp, day.right);
        self.xp += u64::from(gained);

        let mut records = Vec::new();
        for (record, value) in [(Record::Combo, tally.combo), (Record::RoundXp, points.total())] {
            if let Offer::Beaten { old } = self.offer(record, value) {
                records.push((record, old, value));
            }
        }
        // A day record is told once, at the round that passes the best earlier day.
        for (record, old, was, value) in
            [(Record::DayXp, old_xp, was.0, today.0), (Record::DayRight, old_right, was.1, today.1)]
        {
            self.offer(record, value);
            if let Some(old) = old.filter(|old| *old > 0 && was <= *old && value > *old) {
                records.push((record, old, value));
            }
        }
        let new_day = self.streak.play(now.day);
        let after = level(self.xp).0;
        let level_up = (after > before).then_some(after);
        Report { points, quests: done, records, new_day, streak: self.streak.days, level_up }
    }
}

/// Made-up progress for screenshots, demos and tests: the first `count` stops are done.
pub fn sample(direction: Direction, stops: &[crate::path::Stop], count: usize, now: Now) -> Save {
    let mut save = Save { started: true, ..Save::default() };
    (save.settings.from, save.settings.to) = (direction.from(), direction.to());
    let days = 12;
    for ago in (1..=days).rev() {
        let at = Now { secs: now.secs - ago * 86_400, day: now.day - ago };
        let n = ago as u32;
        let tally = Tally {
            right: 40 + n * 7 % 23,
            wrong: 4,
            combo: 9 + n % 5,
            heard: 14,
            typed: 5,
            met: 14,
            reviewed: 10,
            seconds: 900 + n * 61 % 400,
            ..Tally::default()
        };
        save.finish_round(&tally, true, at);
    }
    let journey = save.journey_mut();
    for (i, stop) in stops.iter().enumerate().take(count + 1) {
        let stages = if i < count { crate::path::STAGES } else { 3 };
        for stage in 0..stages {
            journey.finish(stop.id, stage);
        }
        if i == count {
            break;
        }
        journey.passed.insert(stop.id.into(), 88);
        for (k, word) in stop.words.iter().enumerate() {
            let at = |ago: i64| Now { secs: now.secs - ago * 86_400, day: now.day - ago };
            journey.learn(&word.id, Grade::Good, at(9));
            journey.learn(&word.id, if k % 9 == 0 { Grade::Again } else { Grade::Good }, at(5));
        }
        for unit in &stop.units {
            if let Some(step) = unit.talk.steps.iter().find(|s| s.ending.is_some()) {
                journey.endings.insert(format!("{}-{}", unit.id, step.id));
            }
        }
    }
    save
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(day: i64) -> Now {
        Now { secs: day * 86_400 + 43_200, day }
    }

    fn tally(right: u32, combo: u32) -> Tally {
        Tally { right, combo, wrong: 1, ..Tally::default() }
    }

    #[test]
    fn days_follow_local_midnight() {
        assert_eq!(Now::at(86_399, 0).day, 0);
        assert_eq!(Now::at(86_399, 3_600).day, 1);
        assert_eq!(Now::at(0, -3_600).day, -1);
    }

    #[test]
    fn a_calm_day_covers_a_missed_one() {
        let mut s = Streak::default();
        assert!(s.play(1) && s.play(2) && !s.play(2));
        assert!(s.play(4));
        assert_eq!((s.days, s.calm), (3, 0));
        assert_eq!((s.standing(5), s.standing(6)), (3, 0));
        s.play(6);
        assert_eq!((s.days, s.best), (1, 3));
        for d in 7..=40 {
            s.play(d);
        }
        assert_eq!((s.days, s.calm), (35, MOST_CALM));
        s.play(10);
        assert_eq!(s.days, 35);
    }

    #[test]
    fn a_first_mark_is_not_a_record() {
        let mut save = Save::default();
        assert!(save.finish_round(&tally(8, 5), true, day(1)).records.is_empty());
        assert!(save.finish_round(&tally(4, 5), false, day(1)).records.is_empty());
        let report = save.finish_round(&tally(9, 7), true, day(1));
        assert_eq!(report.records, [(Record::Combo, 5, 7), (Record::RoundXp, 120, 134)]);
        // Nothing to beat on the first day; the second day passes it once.
        let told: Vec<_> = (0..6).flat_map(|_| save.finish_round(&tally(9, 7), false, day(2)).records).collect();
        assert_eq!(told.iter().filter(|r| r.0 == Record::DayRight).count(), 1);
        assert_eq!(told.iter().filter(|r| r.0 == Record::DayXp).count(), 1);
    }

    #[test]
    fn points_add_up_and_quests_pay_once() {
        let mut save = Save::default();
        let clean = Tally { right: 10, combo: 10, ..Tally::default() };
        assert_eq!(Points::of(&clean, true).total(), 100 + 20 + 20 + 30);
        let half = Tally { right: 9, half: 1, combo: 9, ..Tally::default() };
        assert_eq!(Points::of(&half, false).total(), 90 + 5 + 18);
        let mut paid = 0;
        for _ in 0..8 {
            paid += save.finish_round(&clean, false, day(3)).quests.len();
        }
        assert!((1..=3).contains(&paid));
        assert_eq!(save.xp, u64::from(save.today(day(3)).xp));
        assert_eq!(save.xp, 8 * 140 + paid as u64 * u64::from(QUEST_XP));
    }

    #[test]
    fn levels_get_longer() {
        assert_eq!((level(0), level(99), level(100)), ((1, 0, 100), (1, 99, 100), (2, 0, 200)));
        assert_eq!((level(299).0, level(300).0, level(600).0), (2, 3, 4));
    }

    #[test]
    fn cards_come_back_when_due() {
        let mut j = Journey::default();
        j.learn("boat", Grade::Good, day(1));
        assert!(j.knows("boat") && !j.is_due("boat", day(1)) && j.is_due("boat", day(5)));
        j.learn("crab", Grade::Again, day(1));
        assert!(j.is_due("crab", Now { secs: day(1).secs + 601, day: 1 }));
        assert!(j.recall("boat", day(1)) > j.recall("boat", day(3)));
        j.learn("boat!", Grade::Good, day(1));
        j.learn("#be-name", Grade::Good, day(1));
        assert_eq!(j.words(), 2);
    }

    #[test]
    fn stages_finish_once() {
        let mut j = Journey::default();
        assert!(j.finish("u01", 2) && !j.finish("u01", 2));
        assert!(j.finished("u01", 2) && !j.finished("u01", 1) && !j.finished("u02", 2));
    }

    #[test]
    fn old_saves_still_open() {
        let save: Save = serde_json::from_str(r#"{"xp": 12, "settings": {"to": "es"}}"#).unwrap();
        assert_eq!((save.xp, save.settings.to, save.settings.minutes), (12, Lang::Es, 20));
    }
}
