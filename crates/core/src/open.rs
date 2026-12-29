// SPDX-License-Identifier: Apache-2.0
//! What was left open. A round has one place in the save, and the next one takes it. An exam is long and has pauses, and in the
//! test of a unit every answer counts. So each of them has a place of its own in each direction: it waits however long it
//! takes, whatever is played or learned in between, until it is finished or the player begins it again.
//!
//! Versions up to 0.1.79 leave out of a save what they do not know. So on the disk each open exam is also a mark among the
//! things that the player was told, as with [`crate::badges`].

use crate::{path::Game, play::Play, progress::Save, Direction};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Open exams by direction, and open tests by direction and unit. What cannot be read is kept, because a newer version may
/// have written it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Map<String, Value>", into = "Map<String, Value>")]
pub struct Exams {
    open: BTreeMap<String, Play>,
    rest: Map<String, Value>,
}

impl From<Map<String, Value>> for Exams {
    fn from(all: Map<String, Value>) -> Exams {
        let mut exams = Exams::default();
        for (key, value) in all {
            match Play::deserialize(&value) {
                Ok(play) if play.place().as_ref() == Some(&key) => _ = exams.open.insert(key, play),
                _ => _ = exams.rest.insert(key, value),
            }
        }
        exams
    }
}

impl From<Exams> for Map<String, Value> {
    fn from(exams: Exams) -> Map<String, Value> {
        let mut all = exams.rest;
        all.extend(exams.open.into_iter().filter_map(|(key, play)| Some((key, serde_json::to_value(play).ok()?))));
        all
    }
}

const MARK: &str = "exam ";

impl Save {
    /// The exam that waits in this direction.
    pub fn open_exam(&self, direction: Direction) -> Option<&Play> {
        self.exams.open.get(&direction.key())
    }

    /// The test of a unit that waits in this direction.
    pub fn open_test(&self, direction: Direction, unit: &str) -> Option<&Play> {
        self.exams.open.get(&place(direction, unit))
    }

    /// Keeps a round as it stands: an exam or a test in its own place, and any other as the open round.
    pub fn keep_open(&mut self, play: &Play) {
        if play.is_finished() {
            return;
        }
        if let Some(key) = play.place() {
            self.exams.rest.remove(&key);
            self.exams.open.insert(key, play.clone());
        } else {
            self.round = Some(play.clone());
        }
    }

    /// The player begins again, or the exam is finished.
    pub fn drop_exam(&mut self, direction: Direction) {
        self.exams.open.remove(&direction.key());
        self.exams.rest.remove(&direction.key());
    }

    /// A round is over, and its place is free.
    pub(crate) fn close(&mut self, play: &Play) {
        match play.place() {
            Some(key) => {
                self.exams.open.remove(&key);
                self.exams.rest.remove(&key);
            }
            None => self.round = None,
        }
    }

    /// Before a save is written.
    pub(crate) fn mark_exams(&mut self) {
        self.told.retain(|t| !t.starts_with(MARK));
        let marks = Map::from(self.exams.clone()).into_iter().map(|(key, exam)| format!("{MARK}{key} {exam}"));
        self.told.extend(marks);
    }

    /// After a save was read: brings back what only the marks still know.
    pub(crate) fn settle_exams(&mut self) {
        let mut all = Map::from(std::mem::take(&mut self.exams));
        for (key, exam) in self.told.iter().filter_map(|t| t.strip_prefix(MARK)?.split_once(' ')) {
            if let Some(exam) = serde_json::from_str(exam).ok().filter(|_| !all.contains_key(key)) {
                all.insert(key.into(), exam);
            }
        }
        self.told.retain(|t| !t.starts_with(MARK));
        self.exams = all.into();
    }
}

impl Play {
    pub fn is_exam(&self) -> bool {
        self.round().game == Game::Exam
    }

    /// Its own place in the save, if it has one.
    fn place(&self) -> Option<String> {
        match (self.round().game, self.round().at) {
            (Game::Exam, _) => Some(self.direction().key()),
            (Game::Checkpoint, Some((unit, _))) => Some(place(self.direction(), unit)),
            _ => None,
        }
    }
}

fn place(direction: Direction, unit: &str) -> String {
    format!("{}/{unit}", direction.key())
}
