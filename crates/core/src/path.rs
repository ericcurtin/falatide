// SPDX-License-Identifier: Apache-2.0
//! The way through the course in one direction.

use crate::{
    content::{a1, asked, is_new, Course, Line, Unit, Word},
    progress::Journey,
    Direction,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// What a stop on the way is played as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    /// Catch the word you hear before the tide takes it.
    Catch,
    /// Find what is asked for in the scene.
    Lookout,
    /// Lay a sentence across the water before it rises.
    Causeway,
    /// Serve customers by what they say.
    Counter,
    /// Spot the one that does not belong.
    Odd,
    /// A conversation that goes where you take it.
    Talk,
    /// Say it aloud and compare.
    Echo,
    /// Read, then write.
    Letter,
    Checkpoint,
    /// Due words from everywhere.
    HighTide,
    Exam,
}

pub const STAGES: usize = 8;
pub const CHECKPOINT: usize = STAGES - 1;
/// Percent needed to pass a checkpoint and the exam.
pub const PASS: u8 = 75;

/// One stop: a unit, or for the contrast course the differences of a whole chapter.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub id: &'static str,
    pub units: Vec<&'static Unit>,
    pub words: Vec<&'static Word>,
    pub lines: Vec<&'static Line>,
    /// The stage that brings the card of each grammar point.
    explained: Vec<(&'static str, usize)>,
}

const CHAPTER: usize = 3;
/// How many stages bring something new.
const PARTS: usize = 4;

pub fn stops(course: &'static Course, direction: Direction) -> Vec<Stop> {
    let size = if direction.is_contrast() { CHAPTER } else { 1 };
    let stop = |units: &'static [Unit]| {
        let mut stop = Stop {
            id: &units[0].id,
            units: units.iter().collect(),
            words: units.iter().flat_map(|u| &u.words).filter(|w| is_new(&w.text(), direction)).collect(),
            lines: units.iter().flat_map(|u| &u.lines).filter(|l| is_new(&l.text(), direction)).collect(),
            explained: Vec::new(),
        };
        let of = |stage: usize| stop.cards(stage, direction).into_iter().map(move |(point, _)| (point, stage));
        stop.explained = (0..PARTS).flat_map(of).collect();
        stop
    };
    course.units.chunks(size).map(stop).filter(|s| !s.lines.is_empty()).collect()
}

/// The stops of the course, made once for each direction. Every page and every round asks for them.
#[track_caller]
pub fn all_stops(direction: Direction) -> &'static [Stop] {
    asked::note(std::panic::Location::caller());
    static ALL: OnceLock<Vec<(Direction, Vec<Stop>)>> = OnceLock::new();
    let all = ALL.get_or_init(|| Direction::all().map(|d| (d, stops(a1(), d))).collect());
    all.iter().find(|a| a.0 == direction).map_or(&[], |a| &a.1)
}

impl Stop {
    pub fn games(&self) -> [Game; STAGES] {
        let things = |words: &[&Word]| words.iter().filter(|w| w.drawn).count() >= 4;
        let orders = self.units.iter().any(|u| !u.orders.is_empty());
        // In the first places there are no things of other places to look for, only those that came already.
        let soon = &self.words[..self.words.len() * 2 / PARTS];
        let finds = things(if orders { &self.words } else { soon });
        [
            Game::Catch,
            if finds { Game::Lookout } else { Game::Odd },
            Game::Causeway,
            match (orders, finds) {
                (true, _) => Game::Counter,
                // Not the same game twice in one place.
                (false, true) => Game::Odd,
                (false, false) if things(&self.words) => Game::Lookout,
                (false, false) => Game::Catch,
            },
            Game::Talk,
            Game::Echo,
            Game::Letter,
            Game::Checkpoint,
        ]
    }

    /// How much of its piece of the place each stage has painted.
    pub fn pieces(&self, journey: &Journey) -> [f32; STAGES] {
        std::array::from_fn(|stage| journey.painted(self.id, stage))
    }

    /// The first four stages bring the new words, a quarter each.
    pub fn new_words(&self, stage: usize) -> &[&'static Word] {
        if stage >= PARTS {
            return &[];
        }
        let n = self.words.len();
        &self.words[n * stage / PARTS..n * (stage + 1) / PARTS]
    }

    /// The grammar cards of a stage with the words that they are about: each comes in the stage that brings the
    /// last of these. Where none of them is new, as between two languages that are close, it comes in the stage with
    /// the fewest, once a line that shows it can be laid.
    pub fn cards(&self, stage: usize, direction: Direction) -> Vec<(&'static str, Vec<&'static str>)> {
        let all: Vec<_> = self.units.iter().flat_map(|u| &u.about).collect();
        let all = all.into_iter().filter(|(point, _)| a1().note(point, direction).is_some());
        let mut stages: [Vec<(&'static str, Vec<&'static str>)>; PARTS] = Default::default();
        let mut left = Vec::new();
        for (point, words) in all {
            let of = |s: usize| {
                let new = self.new_words(s);
                words.iter().map(String::as_str).filter(|w| new.iter().any(|n| n.id == *w)).collect::<Vec<_>>()
            };
            match (0..PARTS).rev().find(|s| !of(*s).is_empty()) {
                Some(s) => stages[s].push((point, of(s))),
                None => left.push(point.as_str()),
            }
        }
        for point in left {
            let from = self.shown(point, direction).iter().map(|l| self.met(l)).min().unwrap_or(0);
            if let Some(few) = stages[from..].iter_mut().min_by_key(|s| s.len()) {
                few.push((point, vec![]));
            }
        }
        stages.get(stage).cloned().unwrap_or_default()
    }

    /// The lines that show what a grammar card explains: those that stand on it, or else all with its point.
    pub fn shown(&self, point: &str, direction: Direction) -> Vec<&'static Line> {
        let all: Vec<_> = self.lines.iter().copied().filter(|l| l.point.as_deref() == Some(point)).collect();
        let card = a1().note(point, direction).map_or(String::new(), |n| n.text());
        let on = |l: &&Line| card.contains(l.text().get(direction.to()).trim_end_matches(['.', '!', '?']));
        let quoted: Vec<_> = all.iter().copied().filter(on).collect();
        if quoted.is_empty() {
            all
        } else {
            quoted
        }
    }

    /// The stage by which all words of a line have been met.
    fn met(&self, line: &Line) -> usize {
        let new = |s: &usize| self.new_words(*s).iter().any(|w| line.uses.contains(&w.id));
        (0..PARTS).rev().find(new).unwrap_or(0)
    }

    /// The first stage that can ask for a line: all its words have been met, and the card that explains it comes in this
    /// stage or came before.
    pub fn ready(&self, line: &Line) -> usize {
        let card = self.explained.iter().find(|(point, _)| line.point.as_deref() == Some(*point));
        self.met(line).max(card.map_or(0, |c| c.1))
    }

    /// Grammar points in the order they appear.
    pub fn points(&self) -> Vec<&'static str> {
        let mut out: Vec<&str> = Vec::new();
        for point in self.lines.iter().filter_map(|l| l.point.as_deref()) {
            if !out.contains(&point) {
                out.push(point);
            }
        }
        out
    }

    pub fn is_passed(&self, journey: &Journey) -> bool {
        journey.passed.contains_key(self.id)
    }

    /// Whether a stage may be played. The checkpoint is always open, for players who know it already.
    pub fn is_open(&self, journey: &Journey, stage: usize) -> bool {
        stage == 0 || stage == CHECKPOINT || self.is_passed(journey) || journey.finished(self.id, stage - 1)
    }

    /// The next stage to play, or none when all are done.
    pub fn next_stage(&self, journey: &Journey) -> Option<usize> {
        (0..STAGES).find(|s| !journey.finished(self.id, *s))
    }
}

/// The number of the last unit that the player has come to, from 1.
pub fn reached(course: &Course, stops: &[Stop], journey: &Journey) -> usize {
    let last = stops.get(open_stops(stops, journey).saturating_sub(1)).and_then(|s| s.units.last());
    last.and_then(|u| course.units.iter().position(|c| c.id == u.id)).map_or(1, |at| at + 1)
}

/// How many stops are open: every passed one and the one after.
pub fn open_stops(stops: &[Stop], journey: &Journey) -> usize {
    let passed = stops.iter().take_while(|s| s.is_passed(journey)).count();
    (passed + 1).min(stops.len())
}
