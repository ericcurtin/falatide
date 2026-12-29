// SPDX-License-Identifier: Apache-2.0
//! Plays a round: says what is asked, takes the answer and tells what comes of it. A scene only has to
//! show that. The time and the player's save are passed in, so the same answers always end the same.
//!
//! ```text
//! let mut play = Play::new(round, direction, &save.settings);
//! loop {
//!     match play.now() {
//!         Moment::Meet(new) => play.next(seconds),
//!         Moment::Task(ask) => play.answer(&mut save, Answer::Choose(2), seconds, now),
//!         Moment::Talk(ask) => play.answer(&mut save, Answer::Choose(0), seconds, now), // next() at an ending
//!         Moment::Pause(part) => play.next(seconds),
//!         Moment::Done => break play.finish(&mut save, now),
//!     }
//! }
//! ```

use crate::{
    answer::{self, Verdict},
    badges::Badge,
    content::{a1, blank, is_new, Choice, Ending, Hint, Kind, Line, Order, Skill, Step, Talk, Text, Word},
    exam::{self, ALOUD, NEED_EACH},
    fsrs::Grade,
    kept::letter_of,
    level::Level,
    mix::{is_same_swap, is_spelling, swapped},
    path::{stops, Game, CHECKPOINT, PASS},
    progress::{Journey, Now, Report, Save, Settings, Tally, HALF, RIGHT},
    rng::Rng,
    round::{grade, hint, Cue, Maker, Meet, Round, Task},
    Direction, Lang,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Seconds to answer. What is read, typed or said has no limit.
pub struct Limits {
    pub catch: u32,
    pub pick: u32,
    pub find: u32,
    pub odd: u32,
    /// For the sentence, and more for each of its pieces.
    pub build: (u32, u32),
    /// For the order, and more for each kind of thing in it.
    pub serve: (u32, u32),
    /// More where a voice is played slowly first.
    pub slow: u32,
}

pub const LIMITS: Limits = Limits { catch: 11, pick: 14, find: 16, odd: 20, build: (12, 5), serve: (16, 9), slow: 4 };

/// A task ran out of time and nobody had touched it: nobody seems to be there, and the clock stops. Versions up to 0.1.80
/// count to two.
const AWAY: u8 = 2;
/// The share of the time after which an answer came just in time.
const LAST_MOMENT: f32 = 0.85;
/// Seconds within which a word was known at once: chosen, or typed.
const QUICK: (f32, f32) = (3.0, 6.0);
/// More than this for one answer is not counted as time spent learning.
const LONGEST: f32 = 90.0;
/// Percent below which a skill is too weak to pass the exam, however good the others are: seven of twelve.
pub const HOPELESS: u8 = (NEED_EACH.0 * 100 / NEED_EACH.1) as u8;
/// The most of one thing on the tray.
const MOST: u8 = 20;

/// What the player does.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// An option, a thing found or a line of a talk, by its place.
    Choose(usize),
    /// The sentence or the tray is ready: see [`Play::lay`] and [`Play::put`].
    Ready,
    Type(String),
    Said(Said),
    TimeOut,
}

/// How the player judges their own voice against the one heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Said {
    Good,
    Close,
    /// Speaking is not possible now. It costs nothing.
    Skipped,
}

/// What a scene shows now.
#[derive(Clone, Debug, PartialEq)]
pub enum Moment<'a> {
    /// Something new. [`Play::next`] goes on.
    Meet(&'a Meet),
    Task(Ask<'a>),
    Talk(TalkAsk),
    /// Before each part of the exam. Nothing is asked, whoever leaves here comes back here, and [`Play::next`] goes on.
    Pause(Pause),
    Done,
}

/// The part of the exam that comes now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pause {
    /// From 1.
    pub part: usize,
    pub of: usize,
    pub skill: Skill,
    pub tasks: usize,
    /// About how long it takes.
    pub minutes: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ask<'a> {
    pub task: &'a Task,
    /// A clip to play. Without sound its text is shown.
    pub hear: Option<String>,
    /// A text to show, in the language spoken by the player except for a notice.
    pub read: Option<String>,
    pub hint: Option<Hint>,
    /// None without a limit.
    pub seconds: Option<u32>,
    /// What was wrong with the first try, or the help asked for.
    pub note: Option<&'a Note>,
    pub second_try: bool,
    /// Missed before in this round.
    pub again: bool,
    /// What is read is to be said as it stands there, and not its meaning in the other language.
    pub aloud: bool,
    /// In the exam the player speaks first: a clip to play after that and before the judgement.
    pub model: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TalkAsk {
    pub step: &'static Step,
    pub clip: String,
    /// None at an ending.
    pub choices: Vec<TalkChoice>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TalkChoice {
    pub choice: &'static Choice,
    pub clip: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mark {
    Right,
    /// Right, with a note.
    Noted,
    /// Close. The task stays open for a second try.
    Near,
    Wrong,
    Skipped,
}

/// What is worth saying about an answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Note {
    /// Accents, hyphens or capitals differ. The answer shown has them right.
    Spelling,
    /// What was chosen or typed is another word, by id.
    Another(String),
    /// The group of the three that belong together.
    Group(String),
    /// The first wrong piece of a sentence. Those before it stay laid.
    Piece {
        place: usize,
        piece: String,
    },
    /// All that is laid is right, but more is missing.
    Short,
    /// The piece that comes next, by its place in the task.
    Next(usize),
    Tray(Vec<Slip>),
    /// How the answer begins.
    Start(String),
    /// An option that is wrong.
    Not(usize),
    /// The text of the order may be read.
    Order,
}

/// One thing wrong on the tray.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slip {
    /// Nobody asked for this.
    Wrong {
        word: String,
    },
    Number {
        word: String,
        want: u8,
        got: u8,
    },
    Missing {
        word: String,
        want: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Feel {
    Glad,
    Calm,
    Wow,
    Sorry,
}

/// The answer to show.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// In the language learned. An accepted answer stays the one the player gave.
    pub text: String,
    /// In the language spoken by the player.
    pub meaning: String,
    /// What the voice says, where that is another right answer than `text`.
    pub voice: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub mark: Mark,
    pub note: Option<Note>,
    /// None while a second try is open.
    pub answer: Option<Shown>,
    /// The clip to play.
    pub say: Option<String>,
    pub feel: Feel,
    pub points: u32,
    pub combo: u32,
    pub just_in_time: bool,
    /// The task comes back at the end of the round.
    pub back: bool,
    /// What was booked in the journey.
    pub learned: Vec<(String, Grade)>,
    /// The ending of a talk that this leads to.
    pub ending: Option<Ending>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Part {
    Meet(usize),
    Task(usize),
    Again(usize),
    /// Before a part of the exam, by its place among them.
    Pause(usize),
}

impl Part {
    fn task(&self) -> Option<usize> {
        match self {
            Part::Task(i) | Part::Again(i) => Some(*i),
            Part::Meet(_) | Part::Pause(_) => None,
        }
    }
}

/// The first result of a task: 2 for right, 1 for half, 0 for wrong, none if it was skipped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstTry {
    pub task: usize,
    pub credit: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Play {
    round: Round,
    direction: Direction,
    /// As in the settings. A scene may change both at any time.
    pub calm: bool,
    pub slow: bool,
    /// The clip of the open task is missing, so its text is read. The scene knows, and sets it for each task.
    #[serde(default)]
    pub silent: bool,
    /// Something was asked by ear.
    #[serde(default)]
    listened: bool,
    parts: Vec<Part>,
    at: usize,
    /// The step of the talk, until its ending has been read.
    step: Option<String>,
    laid: Vec<usize>,
    tray: BTreeMap<usize, u8>,
    note: Option<Note>,
    second_try: bool,
    helped: bool,
    combo: u32,
    tally: Tally,
    seconds: f32,
    /// Keys booked in this round, with the lowest grade.
    booked: BTreeMap<String, Grade>,
    results: Vec<FirstTry>,
    /// Words that were not known, by id.
    missed: Vec<String>,
    /// Whether nobody seems to be there. Whoever opens a save is there again.
    #[serde(default, deserialize_with = "there")]
    away: u8,
    /// Somebody touched something since the open task was asked.
    #[serde(default)]
    touched: bool,
    finished: bool,
}

/// Reads whatever stands there as nobody being away.
fn there<'de, D: serde::Deserializer<'de>>(from: D) -> Result<u8, D::Error> {
    serde::de::IgnoredAny::deserialize(from).map(|_| 0)
}

/// How a round ended.
#[derive(Clone, Debug, PartialEq)]
pub struct End {
    pub report: Report,
    pub tally: Tally,
    /// The result of a checkpoint or exam.
    pub percent: Option<u8>,
    /// False only for a checkpoint or exam that has to be played again.
    pub passed: bool,
    /// False if nothing was asked by ear.
    pub listened: bool,
    /// Words that were not known, by id.
    pub missed: Vec<String>,
    pub exam: Option<Exam>,
    /// Won with this exam, for the first time.
    pub badge: Option<Badge>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exam {
    pub percent: u8,
    /// None where everything was skipped. Speaking is judged by the player and does not count.
    pub skills: Vec<(Skill, Option<u8>)>,
    /// Where most is left to learn, of the skills that count. Nothing where all of them are as good as each other.
    pub weakest: Vec<Skill>,
    /// The units with the most mistakes, at most three.
    pub repeat: Vec<&'static str>,
    /// Tasks that were right, of those that count.
    pub right: u32,
    pub of: u32,
    /// In the order of the can-do table. Nothing between the two kinds of Portuguese.
    pub can: Vec<CanDone>,
}

/// How the tasks of a can-do went. They are too few to say that somebody cannot do it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanDone {
    pub id: &'static str,
    /// Speaking was judged by the player.
    pub skill: Skill,
    pub right: u32,
    pub of: u32,
    /// The first unit that teaches it.
    pub unit: &'static str,
}

impl CanDone {
    /// Whether all of it went well. If not, it is worth looking at again.
    pub fn went_well(&self) -> bool {
        self.right == self.of
    }
}

/// What an answer is worth before the rules of the round are applied.
struct Judged {
    mark: Mark,
    note: Option<Note>,
    /// The accepted answer that was given, in full.
    given: Option<String>,
    /// Right, but not as sure as it could be.
    unsure: bool,
}

impl Judged {
    fn of(mark: Mark, note: Option<Note>) -> Judged {
        Judged { mark, note, given: None, unsure: false }
    }

    fn new(right: bool, note: Option<Note>) -> Judged {
        Judged::of(if right { Mark::Right } else { Mark::Wrong }, note)
    }

    fn given(given: String, note: Option<Note>) -> Judged {
        let mark = if note.is_some() { Mark::Noted } else { Mark::Right };
        Judged { given: Some(given), ..Judged::of(mark, note) }
    }
}

impl Play {
    pub fn new(round: Round, direction: Direction, settings: &Settings) -> Play {
        let parts = order(&round);
        let step = round.talk.and_then(|(_, talk)| Some(talk.steps.first()?.id.clone()));
        Play {
            round,
            direction,
            calm: settings.calm,
            slow: settings.slow,
            silent: false,
            listened: false,
            parts,
            at: 0,
            step,
            laid: Vec::new(),
            tray: BTreeMap::new(),
            note: None,
            second_try: false,
            helped: false,
            combo: 0,
            tally: Tally::default(),
            seconds: 0.0,
            booked: BTreeMap::new(),
            results: Vec::new(),
            missed: Vec::new(),
            away: 0,
            touched: false,
            finished: false,
        }
    }

    /// A round that goes on after a while, fitted to the clips that are there now. None if it cannot go on.
    pub fn refit(mut self, maker: &mut Maker, has: impl Fn(&str) -> bool) -> Option<Play> {
        // An exam stays the same one. Nobody opens it while its recordings are gone.
        if self.round.game == Game::Exam {
            return Some(self);
        }
        let new = maker.voiced(self.round.clone(), has);
        // Something had to be left out, and then nothing is where it was.
        if new.tasks.len() != self.round.tasks.len() {
            return None;
        }
        let open = self.open().map(|o| o.0);
        let ahead: Vec<usize> = self.parts.iter().skip(self.at).filter_map(Part::task).collect();
        for (i, task) in new.tasks.into_iter().enumerate().filter(|(i, _)| ahead.contains(i)) {
            if open == Some(i) && self.round.tasks[i] != task {
                self.laid.clear();
                self.tray.clear();
                (self.note, self.helped, self.second_try) = (None, false, false);
            }
            self.round.tasks[i] = task;
        }
        Some(self)
    }

    pub fn round(&self) -> &Round {
        &self.round
    }

    /// Booked in the save, see [`Play::finish`].
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    pub fn combo(&self) -> u32 {
        self.combo
    }

    pub fn tally(&self) -> &Tally {
        &self.tally
    }

    /// The first result of each task so far.
    pub fn results(&self) -> &[FirstTry] {
        &self.results
    }

    /// Tasks done and tasks in all, with those that come back.
    pub fn progress(&self) -> (usize, usize) {
        let count = |parts: &[Part]| parts.iter().filter(|p| p.task().is_some()).count();
        (count(&self.parts[..self.at.min(self.parts.len())]), count(&self.parts))
    }

    /// A checkpoint or exam: missed tasks do not come back within the round.
    fn is_test(&self) -> bool {
        matches!(self.round.game, Game::Checkpoint | Game::Exam)
    }

    /// The task that is open, and whether it was missed before.
    fn open(&self) -> Option<(usize, bool)> {
        match self.parts.get(self.at)? {
            Part::Task(i) => Some((*i, false)),
            Part::Again(i) => Some((*i, true)),
            Part::Meet(_) | Part::Pause(_) => None,
        }
    }

    fn task(&self) -> Option<&Task> {
        self.round.tasks.get(self.open()?.0)
    }

    pub fn now(&self) -> Moment<'_> {
        if let Some(Part::Meet(i)) = self.parts.get(self.at) {
            return self.round.meet.get(*i).map_or(Moment::Done, Moment::Meet);
        }
        if let Some(Part::Pause(i)) = self.parts.get(self.at) {
            return self.pause(*i).map_or(Moment::Done, Moment::Pause);
        }
        if let Some((i, again)) = self.open() {
            let Some(task) = self.task() else { return Moment::Done };
            let (mut hear, mut read) = self.prompt(task);
            let (mut aloud, mut model) = (false, None);
            if let (Task::Say { line }, Some(can)) = (task, self.round.can.get(i)) {
                aloud = *can == ALOUD;
                let lang = if aloud { self.direction.to() } else { self.direction.from() };
                (hear, read, model) = (None, Some(line.text().get(lang).into()), Some(line.id.clone()));
            }
            return Moment::Task(Ask {
                task,
                hear,
                read,
                hint: hint(task, self.direction),
                seconds: self.limit(task),
                note: self.note.as_ref(),
                second_try: self.second_try,
                again,
                aloud,
                model,
            });
        }
        self.talk_step().map_or(Moment::Done, |(unit, _, step)| {
            let clip = format!("{unit}-t-{}", step.id);
            let choice = |(i, choice): (usize, &'static Choice)| TalkChoice { choice, clip: format!("{clip}{i}") };
            Moment::Talk(TalkAsk { step, choices: step.choices.iter().enumerate().map(choice).collect(), clip })
        })
    }

    /// The part of an exam: parts are the tasks of one skill after the other.
    fn pause(&self, part: usize) -> Option<Pause> {
        /// Seconds for a task, with its answer.
        const EACH: usize = 40;
        let skills: Vec<Skill> = (0..self.round.tasks.len()).filter_map(|i| self.round.skill(i)).collect();
        let all: Vec<&[Skill]> = skills.chunk_by(|a, b| a == b).collect();
        let (skill, tasks) = all.get(part).map(|c| (c[0], c.len()))?;
        let minutes = (tasks * EACH).div_ceil(60) as u32;
        Some(Pause { part: part + 1, of: all.len(), skill, tasks, minutes })
    }

    fn talk_step(&self) -> Option<(&'static str, &'static Talk, &'static Step)> {
        let (unit, talk) = self.round.talk?;
        Some((unit, talk, talk.step(self.step.as_ref()?)?))
    }

    /// Whether a choice in the talk can lead to an ending the player has not seen.
    pub fn is_unseen(&self, choice: usize, journey: &Journey) -> bool {
        self.talk_step().is_some_and(|(unit, talk, step)| {
            let ends = step.choices.get(choice).map(|c| talk.endings(&c.go)).unwrap_or_default();
            ends.iter().any(|(id, _)| !journey.endings.contains(&ending_key(unit, id)))
        })
    }

    /// What is heard and what is read at the start of a task.
    fn prompt(&self, task: &Task) -> (Option<String>, Option<String>) {
        let from = self.direction.from();
        let read = |text: Text| Some(text.get(from).to_string());
        if self.silent {
            let text = match task {
                Task::Pick { cue: Cue::Hear(_), word, .. } | Task::Find { word, .. } => Some(word.text()),
                Task::Serve { order, .. } => Some(order.text()),
                Task::Notice { notice, .. } if notice.heard => Some(notice.text.clone()),
                Task::Reply { reply, .. } => a1().line(&reply.hear).map(Line::text),
                _ => None,
            };
            if let Some(text) = text {
                return (None, Some(text.get(self.direction.to()).into()));
            }
        }
        match task {
            Task::Pick { cue: Cue::Hear(id), .. } => (Some(id.clone()), None),
            Task::Pick { cue: Cue::Read(text), .. } => (None, Some(text.clone())),
            Task::Find { word, .. } => (Some(word.id.clone()), None),
            Task::Odd { .. } => (None, None),
            Task::Build { line, .. } => (None, read(line.text())),
            Task::Serve { order, .. } => (Some(order.id.clone()), None),
            Task::Write { word } => (None, read(word.text())),
            Task::Fill { text, .. } => (None, Some(filled(text, from))),
            Task::Say { line } => (Some(line.id.clone()), read(line.text())),
            Task::Notice { notice, .. } if notice.heard => (Some(notice.id.clone()), None),
            Task::Reply { reply, .. } => (Some(reply.hear.clone()), None),
            Task::Sentence { line } => (None, read(line.text())),
            Task::Notice { notice, .. } => (None, Some(notice.text.get(self.direction.to()).into())),
        }
    }

    /// Whether the clock has stopped because nobody seems to be there.
    pub fn is_left_alone(&self) -> bool {
        self.away >= AWAY
    }

    /// Somebody is there: they came back to the round, or touched something. The clock goes again.
    pub fn somebody_is_there(&mut self) {
        self.away = 0;
    }

    /// The open task was touched, whether or not that did anything. From now on its time counts.
    pub fn touch(&mut self) {
        self.somebody_is_there();
        self.touched = true;
    }

    /// Whether anything of it was done, so that it is worth keeping.
    pub fn has_begun(&self) -> bool {
        let first = self.round.talk.and_then(|(_, talk)| Some(talk.steps.first()?.id.as_str()));
        self.at > 0 || self.step.as_deref() != first
    }

    fn limit(&self, task: &Task) -> Option<u32> {
        if self.calm || self.is_left_alone() {
            return None;
        }
        let l = LIMITS;
        let time = match task {
            Task::Pick { .. } if self.round.game == Game::Catch => l.catch,
            Task::Pick { .. } => l.pick,
            Task::Find { .. } => l.find,
            Task::Odd { .. } | Task::Reply { .. } => l.odd,
            Task::Build { line, .. } => {
                let count = crate::round::pieces(line.text().get(self.direction.to())).len();
                l.build.0 + l.build.1 * count as u32
            }
            Task::Serve { order, .. } => l.serve.0 + l.serve.1 * order.items.len() as u32,
            Task::Write { .. } | Task::Fill { .. } | Task::Sentence { .. } | Task::Say { .. } | Task::Notice { .. } => {
                return None
            }
        };
        let voice = if self.slow && self.prompt(task).0.is_some() { l.slow } else { 0 };
        // A test is about knowing, not about speed.
        Some((time + voice) * if self.is_test() { 2 } else { 1 })
    }

    /// Goes on after something new, a pause or the ending of a talk. Returns false where an answer is due.
    pub fn next(&mut self, seconds: f32) -> bool {
        // A pause is no time of learning.
        if let Some(Part::Pause(_)) = self.parts.get(self.at) {
            self.at += 1;
            return true;
        }
        if let Some(Part::Meet(i)) = self.parts.get(self.at) {
            self.tally.met += u32::from(matches!(self.round.meet.get(*i), Some(Meet::Word { .. })));
            self.at += 1;
        } else if self.at >= self.parts.len() && self.talk_step().is_some_and(|(_, _, s)| s.choices.is_empty()) {
            self.step = None;
        } else {
            return false;
        }
        self.spend(seconds);
        true
    }

    /// Counts time that is not part of an answer, such as looking at the right one.
    pub fn spend(&mut self, seconds: f32) {
        self.seconds += if seconds.is_finite() { seconds.clamp(0.0, LONGEST) } else { 0.0 };
    }

    /// The pieces laid so far, by their place in the task.
    pub fn laid(&self) -> &[usize] {
        &self.laid
    }

    /// Lays a piece at the end of the sentence. False if it is laid already.
    pub fn lay(&mut self, piece: usize) -> bool {
        let there = matches!(self.task(), Some(Task::Build { pieces, .. }) if piece < pieces.len());
        let free = there && !self.laid.contains(&piece);
        if free {
            self.laid.push(piece);
            self.touched = true;
        }
        free
    }

    /// Takes back a piece that was laid.
    pub fn lift(&mut self, piece: usize) -> bool {
        let before = self.laid.len();
        self.laid.retain(|p| *p != piece);
        self.touched |= self.laid.len() < before;
        self.laid.len() < before
    }

    /// What is on the tray: places on the shelf, with a count.
    pub fn tray(&self) -> &BTreeMap<usize, u8> {
        &self.tray
    }

    /// Puts one thing from the shelf on the tray.
    pub fn put(&mut self, thing: usize) -> bool {
        let there = matches!(self.task(), Some(Task::Serve { shelf, .. }) if thing < shelf.len());
        if !there || self.tray.get(&thing).is_some_and(|n| *n >= MOST) {
            return false;
        }
        *self.tray.entry(thing).or_default() += 1;
        self.touched = true;
        true
    }

    /// Takes one thing back from the tray.
    pub fn take(&mut self, thing: usize) -> bool {
        let Some(count) = self.tray.get_mut(&thing) else { return false };
        *count -= 1;
        self.touched = true;
        if *count == 0 {
            self.tray.remove(&thing);
        }
        true
    }

    /// Help with the open task. The answer then counts half. There is none in the exam.
    pub fn help(&mut self) -> Option<Note> {
        if self.round.game == Game::Exam {
            return None;
        }
        let to = self.direction.to();
        let not = |right: usize, count: usize| (count > 2).then(|| Note::Not((right + 1) % count));
        let note = match self.task()? {
            Task::Pick { options, right, .. } | Task::Odd { options, right } => not(*right, options.len()),
            Task::Notice { options, right, .. } => not(*right, options.len()),
            Task::Find { word, among } => not(among.iter().position(|w| w.id == word.id)?, among.len()),
            Task::Build { line, pieces } => match laid_so_far(line, pieces, &self.laid, to) {
                (kept, _) if kept < self.laid.len() => wrong_piece(pieces, &self.laid, kept),
                (_, next) => next.map(Note::Next),
            },
            // Its text is there already.
            Task::Serve { .. } if self.silent => None,
            Task::Serve { .. } => Some(Note::Order),
            Task::Write { word } => Some(Note::Start(beginning(word.text().get(to), to))),
            Task::Fill { answers, .. } => Some(Note::Start(beginning(answers.first()?, to))),
            // Only in the exam, where there is no help.
            Task::Say { .. } | Task::Sentence { .. } | Task::Reply { .. } => None,
        }?;
        self.helped = true;
        self.touched = true;
        self.note = Some(note.clone());
        Some(note)
    }

    /// Takes an answer, `seconds` after the question. None if it does not fit what is asked now, or if the time of a test ran
    /// out and nobody had touched the task: then the clock stands still, nothing is said about the answer, and the same task
    /// waits with all of its time for whoever comes back. Once it was touched its time counts, so this is no second try.
    pub fn answer(&mut self, save: &mut Save, answer: Answer, seconds: f32, now: Now) -> Option<Outcome> {
        let journey = save.journey_of(self.direction);
        let Some((i, again)) = self.open() else { return self.talk(journey, answer, seconds) };
        let task = self.round.tasks.get(i)?.clone();
        let limit = self.limit(&task);
        let timeout = answer == Answer::TimeOut;
        if timeout && limit.is_none() {
            return None;
        }
        let left = timeout && !self.touched;
        if left && self.is_test() {
            self.away = AWAY;
            return None;
        }
        let judged = self.judge(&task, &answer)?;
        self.listened |= task.skill() == Skill::Listening && !self.silent;
        self.spend(seconds);
        self.away = if left { AWAY } else { 0 };

        if judged.mark == Mark::Near && !timeout && !self.second_try && self.round.game != Game::Exam {
            if let Some(Note::Piece { place, .. }) = &judged.note {
                self.laid.truncate(*place);
            }
            self.second_try = true;
            self.note = judged.note.clone();
            let say = if let Task::Serve { order, .. } = &task { Some(order.id.clone()) } else { None };
            return Some(Outcome {
                mark: Mark::Near,
                note: judged.note,
                answer: None,
                say,
                feel: Feel::Wow,
                points: 0,
                combo: self.combo,
                just_in_time: false,
                back: false,
                learned: Vec::new(),
                ending: None,
            });
        }

        let mark = if judged.mark == Mark::Near { Mark::Wrong } else { judged.mark };
        let right = matches!(mark, Mark::Right | Mark::Noted);
        let half = right && (again || self.helped || self.second_try);
        let learned = self.learn(journey, &task, mark, half || judged.unsure, seconds, now);
        if let Some(sentence) = task.sentence(self.direction.to()) {
            journey.say(sentence, now);
        }
        self.count(&task, mark, half);
        let just_in_time = right && limit.is_some_and(|l| timeout || seconds >= l as f32 * LAST_MOMENT);
        let back = mark == Mark::Wrong && !again && !self.is_test();
        if let Some(name) = exam::name(&task).filter(|_| self.round.game == Game::Exam) {
            journey.examined.insert(name, now.day);
        }
        if !again {
            let credit = match mark {
                Mark::Skipped => None,
                _ if judged.unsure && task.skill() == Skill::Speaking => Some(1),
                _ => Some(if half { 1 } else { u8::from(right) * 2 }),
            };
            self.results.push(FirstTry { task: i, credit });
        }
        if back {
            self.parts.push(Part::Again(self.round.tasks.len()));
            let task = match swapped(&task).and_then(|word| self.among_others(word, journey, now)) {
                Some(task) => task,
                None => self.other_way(turned(&task)),
            };
            self.round.tasks.push(task);
        }
        self.at += 1;
        self.touched = false;
        self.no_echo(&task);
        if right {
            self.paint(journey);
        }
        self.laid.clear();
        self.tray.clear();
        (self.note, self.helped, self.second_try) = (None, false, false);
        let (shown, say) = self.shown(&task, judged.given);
        Some(Outcome {
            mark,
            note: judged.note,
            answer: Some(shown),
            say,
            feel: match mark {
                Mark::Wrong => Feel::Sorry,
                Mark::Skipped => Feel::Calm,
                _ if just_in_time => Feel::Wow,
                _ => Feel::Glad,
            },
            points: points(right, half),
            combo: self.combo,
            just_in_time,
            back,
            learned,
            ending: None,
        })
    }

    /// The crab's word comes back among other words, so that it is not enough to know the picture again.
    fn among_others(&self, word: &'static Word, journey: &Journey, now: Now) -> Option<Task> {
        let all = &self.round.tasks;
        let seen: Vec<&Task> =
            self.parts[..=self.at].iter().filter_map(Part::task).filter_map(|i| all.get(i)).collect();
        let stops = stops(a1(), self.direction);
        let rng = Rng::new(now.secs as u64 ^ all.len() as u64);
        Maker { course: a1(), stops: &stops, direction: self.direction, journey, now, rng }.odd_again(word, &seen, all)
    }

    /// The crab never brings the same word twice in a row. If it would, the second time the word is heard and found on
    /// one of the boards.
    fn no_echo(&mut self, last: &Task) {
        let Some(Part::Again(i)) = self.parts.get(self.at) else { return };
        let Some(next) = self.round.tasks.get_mut(*i).filter(|t| is_same_swap(last, t)) else { return };
        if let Task::Odd { options, right } = next {
            let word = options[*right];
            let (cue, options) = (Cue::Hear(word.id.clone()), std::mem::take(options));
            *next = Task::Pick { word, cue, options, right: *right, target: true };
        }
    }

    /// What was missed comes back at the end, one after the other. After two that look alike a heard word is asked for
    /// in the other way: by its meaning, or by its spelling.
    fn other_way(&self, mut task: Task) -> Task {
        const ALIKE: usize = 2;
        let way = is_spelling(&task);
        let before = self.parts.iter().rev().filter_map(|p| match p {
            // The last one is this one, and it is not there yet.
            Part::Task(i) | Part::Again(i) => self.round.tasks.get(*i),
            Part::Meet(_) | Part::Pause(_) => None,
        });
        let alike = before.take_while(|t| matches!(t, Task::Pick { .. }) && is_spelling(t) == way).count();
        if let (true, Task::Pick { cue: Cue::Hear(_), target, .. }) = (alike >= ALIKE, &mut task) {
            *target = !*target;
        }
        task
    }

    /// A right answer paints its share of what is still grey in the piece of this stage, so that all steps are equal
    /// and the last one completes it. In a test each answer counts the same, and the rest comes when it is passed.
    fn paint(&self, journey: &mut Journey) {
        const TEST: f32 = 0.9;
        let Some((stop, stage)) = self.round.at else { return };
        let old = journey.painted(stop, stage);
        let new = if self.is_test() {
            (old + TEST / self.round.tasks.len().max(1) as f32).min(TEST)
        } else {
            old + (1.0 - old) / (self.left() + 1) as f32
        };
        journey.paint(stop, stage, new);
    }

    /// How many answers are still to come, on the shortest way through a talk.
    fn left(&self) -> usize {
        let tasks = self.parts.get(self.at..).unwrap_or_default().iter().filter(|p| p.task().is_some());
        let mut lines = 0;
        if let Some((_, talk, step)) = self.talk_step() {
            let mut now = vec![step];
            while !now.is_empty() && lines < talk.steps.len() && now.iter().all(|s| s.ending.is_none()) {
                now = now.iter().flat_map(|s| &s.choices).filter_map(|c| talk.step(&c.go)).collect();
                now.sort_by(|a, b| a.id.cmp(&b.id));
                now.dedup_by(|a, b| a.id == b.id);
                lines += 1;
            }
        }
        tasks.count() + lines
    }

    /// Every line of a talk is right. What differs is where it leads.
    fn talk(&mut self, journey: &mut Journey, answer: Answer, seconds: f32) -> Option<Outcome> {
        let (unit, talk, step) = self.talk_step().filter(|_| self.at >= self.parts.len())?;
        let Answer::Choose(place) = answer else { return None };
        let choice = step.choices.get(place)?;
        let next = talk.step(&choice.go)?;
        self.spend(seconds);
        self.step = Some(next.id.clone());
        self.tally.right += 1;
        if next.ending.is_some() {
            journey.endings.insert(ending_key(unit, &next.id));
        }
        self.paint(journey);
        let text = choice.text();
        Some(Outcome {
            mark: Mark::Right,
            note: None,
            answer: Some(Shown {
                text: text.get(self.direction.to()).into(),
                meaning: text.get(self.direction.from()).into(),
                voice: None,
            }),
            say: Some(format!("{unit}-t-{}{place}", step.id)),
            feel: match next.ending {
                Some(Ending::Great) => Feel::Glad,
                Some(Ending::Odd) => Feel::Wow,
                Some(Ending::Fine) | None => Feel::Calm,
            },
            points: RIGHT,
            combo: self.combo,
            just_in_time: false,
            back: false,
            learned: Vec::new(),
            ending: next.ending,
        })
    }

    fn judge(&self, task: &Task, answer: &Answer) -> Option<Judged> {
        let to = self.direction.to();
        let another = |w: &Word| Some(Note::Another(w.id.clone()));
        Some(match (task, answer) {
            (Task::Pick { options, right, .. }, Answer::Choose(i)) => {
                let chosen = options.get(*i)?;
                Judged::new(i == right, if i == right { None } else { another(chosen) })
            }
            (Task::Find { word, among }, Answer::Choose(i)) => {
                let right = among.get(*i)?.id == word.id;
                Judged::new(right, if right { None } else { another(among[*i]) })
            }
            (Task::Odd { options, right }, Answer::Choose(i)) => {
                options.get(*i)?;
                Judged::new(i == right, group(options, *right))
            }
            (Task::Odd { options, right }, Answer::TimeOut) => Judged::new(false, group(options, *right)),
            (Task::Notice { options, right, .. }, Answer::Choose(i)) => {
                options.get(*i)?;
                Judged::new(i == right, None)
            }
            (Task::Build { line, pieces }, Answer::Ready | Answer::TimeOut) => {
                self.judge_line(line, pieces, *answer == Answer::TimeOut)
            }
            (Task::Serve { order, shelf }, Answer::Ready | Answer::TimeOut) => {
                let slips = slips(order, shelf, &self.tray);
                if slips.is_empty() {
                    Judged::new(true, None)
                } else {
                    Judged::of(Mark::Near, Some(Note::Tray(slips)))
                }
            }
            (Task::Write { word }, Answer::Type(typed)) => {
                let text = word.text();
                let mut accepted: Vec<&str> = text.all(to).collect();
                if to == Lang::En && word.kind == Kind::Verb {
                    let bare: Vec<&str> = accepted.iter().filter_map(|t| t.strip_prefix("to ")).collect();
                    accepted.extend(bare);
                }
                self.judge_typed(typed, &accepted, word.kind == Kind::Noun)
            }
            (Task::Fill { before, answers, after, .. }, Answer::Type(typed)) => {
                let accepted: Vec<&str> = answers.iter().map(String::as_str).collect();
                let mut judged = self.judge_typed(typed, &accepted, false);
                judged.given = judged.given.map(|t| format!("{before}{t}{after}"));
                judged
            }
            (Task::Reply { options, right, .. }, Answer::Choose(i)) => {
                options.get(*i)?;
                Judged::new(i == right, None)
            }
            (Task::Sentence { line }, Answer::Type(typed)) => {
                let text = line.text();
                let accepted: Vec<&str> = text.all(to).collect();
                let judged = self.judge_typed(typed, &accepted, false);
                // One letter of a whole sentence does not show that somebody cannot write it. In a single word it can.
                if judged.mark == Mark::Near {
                    let given = accepted.iter().find(|a| answer::check(typed, [**a], to, false).is_near());
                    Judged {
                        unsure: true,
                        ..Judged::given(given.unwrap_or(&accepted[0]).to_string(), Some(Note::Spelling))
                    }
                } else {
                    judged
                }
            }
            (Task::Say { .. }, Answer::Said(said)) => {
                let mark = if *said == Said::Skipped { Mark::Skipped } else { Mark::Right };
                Judged { unsure: *said == Said::Close, ..Judged::of(mark, None) }
            }
            (_, Answer::TimeOut) => Judged::new(false, None),
            _ => return None,
        })
    }

    fn judge_line(&self, line: &Line, pieces: &[String], timeout: bool) -> Judged {
        let to = self.direction.to();
        let laid = answer::words(&laid_text(pieces, &self.laid));
        let text = line.text();
        if let Some(given) = text.all(to).find(|t| answer::words(t) == laid) {
            return Judged::given(given.into(), None);
        }
        let (kept, _) = laid_so_far(line, pieces, &self.laid, to);
        let note = wrong_piece(pieces, &self.laid, kept).unwrap_or(Note::Short);
        // Nothing laid when the time ran out needs no remark.
        Judged::of(Mark::Near, (!timeout || !self.laid.is_empty()).then_some(note))
    }

    fn judge_typed(&self, typed: &str, accepted: &[&str], noun: bool) -> Judged {
        let to = self.direction.to();
        let other = || {
            let is = |w: &&Word| w.text().all(to).any(|t| answer::same(typed, t, to, w.kind == Kind::Noun));
            a1().words().find(is).map(|w| Note::Another(w.id.clone()))
        };
        match answer::check(typed, accepted.iter().copied(), to, noun) {
            Verdict::Right(given) => Judged::given(given, None),
            // Too small a thing to doubt that the word is known.
            Verdict::Capitals(given) => Judged::given(given, Some(Note::Spelling)),
            // Without its accents it can be another word: "pais" is not "país".
            Verdict::Accents(given) => match other() {
                Some(note) => Judged::new(false, Some(note)),
                None => Judged { unsure: true, ..Judged::given(given, Some(Note::Spelling)) },
            },
            Verdict::Typo(start) => Judged::of(Mark::Near, Some(Note::Start(start))),
            Verdict::Wrong => Judged::new(false, other()),
        }
    }

    fn count(&mut self, task: &Task, mark: Mark, half: bool) {
        match mark {
            Mark::Right | Mark::Noted if half => self.tally.half += 1,
            Mark::Right | Mark::Noted => {
                self.tally.right += 1;
                self.combo += 1;
                self.tally.combo = self.tally.combo.max(self.combo);
            }
            Mark::Skipped => return,
            Mark::Wrong | Mark::Near => {
                self.tally.wrong += 1;
                self.combo = 0;
                return;
            }
        }
        self.tally.heard += u32::from(task.skill() == Skill::Listening && !self.silent);
        self.tally.typed += u32::from(task.skill() == Skill::Writing);
    }

    /// Books an answer in the journey. The first answer of a round settles how a card moves; later
    /// ones can only show that it was not known after all.
    fn learn(
        &mut self,
        journey: &mut Journey,
        task: &Task,
        mark: Mark,
        hard: bool,
        seconds: f32,
        now: Now,
    ) -> Vec<(String, Grade)> {
        if mark == Mark::Skipped {
            return Vec::new();
        }
        let right = mark != Mark::Wrong;
        let quick = match task {
            Task::Pick { .. } | Task::Find { .. } => seconds < QUICK.0,
            Task::Write { .. } => seconds < QUICK.1,
            _ => false,
        };
        let mut grades: Vec<(String, Grade)> = Vec::new();
        if let Task::Serve { order, shelf } = task {
            let earlier = if let Some(Note::Tray(slips)) = &self.note { slips.as_slice() } else { &[] };
            let last = slips(order, shelf, &self.tray);
            for item in &order.items {
                let slip = |all: &[Slip]| all.iter().find(|s| s.word() == item.word).cloned();
                let grade = match slip(&last) {
                    Some(Slip::Missing { .. }) => Grade::Again,
                    Some(_) => Grade::Hard,
                    None if self.helped || self.open().is_some_and(|o| o.1) => Grade::Hard,
                    None if slip(earlier).is_some() => Grade::Hard,
                    None => Grade::Good,
                };
                grades.push((item.word.clone(), grade));
            }
        } else {
            for key in keys(task, self.direction, journey) {
                let seen = journey.cards.get(&key).map_or(0, |c| c.seen);
                let grade = grade(right, hard, quick, seen);
                grades.push((key, grade));
            }
        }
        let known = |key: &str| journey.knows(key.trim_end_matches('!'));
        let is_first = |key: &str| {
            let word = key.trim_end_matches('!');
            !self.booked.contains_key(word) && !self.booked.contains_key(&format!("{word}!"))
        };
        let old = |key: &str| {
            let meets = |m: &Meet| matches!(m, Meet::Word { word, .. } if word.id == key.trim_end_matches('!'));
            !key.starts_with('#') && known(key) && is_first(key) && !self.round.meet.iter().any(meets)
        };
        self.tally.reviewed += u32::from(right && grades.iter().any(|(k, _)| old(k)));
        // What was learned on an earlier day shows how well somebody keeps words.
        let earlier = |key: &str| journey.cards.get(key.trim_end_matches('!')).is_some_and(|c| c.learned < now.day);
        let repeats = grades.iter().any(|(k, _)| old(k) && earlier(k));
        for (key, _) in grades.iter().filter(|(k, g)| *g == Grade::Again && !k.starts_with('#')) {
            let word = key.trim_end_matches('!');
            if self.missed.iter().all(|m| m != word) {
                self.missed.push(word.into());
            }
        }
        let test = self.is_test();
        grades.retain(|(key, grade)| match self.booked.get(key) {
            Some(before) => *grade == Grade::Again && *before != Grade::Again,
            // A test may ask for words that were never taught. Missing one leaves it new.
            None => !(test && *grade == Grade::Again && !known(key)),
        });
        if repeats {
            journey.repeats.asked(right, now);
        }
        for (key, grade) in &grades {
            journey.learn(key, *grade, now);
            self.booked.insert(key.clone(), *grade);
            // Whoever uses a word right understands it too.
            let word = key.strip_suffix('!').filter(|w| *grade != Grade::Again && journey.is_due(w, now));
            if let Some(word) = word.filter(|w| !self.booked.contains_key(*w)) {
                journey.learn(word, *grade, now);
                self.booked.insert(word.into(), *grade);
            }
        }
        grades
    }

    fn shown(&self, task: &Task, given: Option<String>) -> (Shown, Option<String>) {
        let (from, to) = (self.direction.from(), self.direction.to());
        let (text, clip) = match task {
            Task::Pick { word, .. } | Task::Find { word, .. } | Task::Write { word } => (word.text(), &word.id),
            Task::Odd { options, right } => (options[*right].text(), &options[*right].id),
            Task::Build { line, .. } | Task::Say { line } | Task::Sentence { line } => (line.text(), &line.id),
            Task::Reply { options, right, .. } => (options[*right].text(), &options[*right].id),
            Task::Serve { order, .. } => (order.text(), &order.id),
            Task::Notice { notice, .. } => {
                let (text, meaning) = (notice.text.get(to).to_string(), notice.right.get(from).to_string());
                return (Shown { text, meaning, voice: None }, Some(notice.id.clone()));
            }
            Task::Fill { text, .. } => {
                let shown = given.unwrap_or_else(|| filled(text, to));
                return (Shown { text: shown, meaning: filled(text, from), voice: None }, None);
            }
        };
        let model = text.get(to).to_string();
        let shown = given.unwrap_or_else(|| model.clone());
        let voice = (answer::words(&shown) != answer::words(&model)).then_some(model);
        (Shown { text: shown, meaning: text.get(from).into(), voice }, Some(clip.clone()))
    }

    /// Books the round in the save, once, when everything is done.
    pub fn finish(&mut self, save: &mut Save, now: Now) -> Option<End> {
        if self.finished || self.now() != Moment::Done {
            return None;
        }
        self.finished = true;
        self.tally.seconds = self.seconds as u32;
        let exam = (self.round.game == Game::Exam).then(|| self.exam());
        let percent = match &exam {
            Some(exam) => Some(exam.percent),
            None => self.is_test().then(|| self.percent(|s| s != Skill::Speaking).unwrap_or(0)),
        };
        let hopeless =
            |e: &Exam| e.skills.iter().any(|(s, p)| *s != Skill::Speaking && p.is_some_and(|p| p < HOPELESS));
        let passed = percent.is_none_or(|p| p >= PASS) && !exam.as_ref().is_some_and(hopeless);
        let missed = self.missed.clone();
        let journey = save.journey_of(self.direction);
        let mut first = false;
        if let Some((stop, stage)) = self.round.at.filter(|_| passed) {
            first = journey.finish(stop, stage);
            if let Some(percent) = percent.filter(|_| stage == CHECKPOINT) {
                let best = journey.passed.entry(stop.into()).or_default();
                *best = percent.max(*best);
                // Who went straight to the test says they know its words. They come by at high tide.
                let all = stops(a1(), self.direction);
                for word in all.iter().filter(|s| s.id == stop).flat_map(|s| &s.words) {
                    if !journey.knows(&word.id) && !missed.contains(&word.id) {
                        journey.learn(&word.id, Grade::Good, now);
                    }
                }
            }
        }
        journey.repeats.finished(self.round.game == Game::HighTide, now);
        if let Some(exam) = exam.as_ref().filter(|_| passed) {
            journey.exam = journey.exam.max(Some(exam.percent));
        }
        let badge = exam.as_ref().filter(|_| passed).and_then(|exam| {
            let badge = Badge::of(self.direction, Level::A1);
            save.win(badge, self.direction.from(), exam.percent, now).then_some(badge)
        });
        save.started = true;
        save.close(self);
        let report = save.finish_round(&self.tally, first, now);
        Some(End { report, tally: self.tally.clone(), percent, passed, listened: self.listened, missed, exam, badge })
    }

    /// The result of the first tries in percent, over some skills.
    fn percent(&self, of: impl Fn(Skill) -> bool) -> Option<u8> {
        let counts = |r: &&FirstTry| self.round.skill(r.task).is_some_and(&of);
        let credits: Vec<u32> = self.results.iter().filter(counts).filter_map(|r| r.credit.map(u32::from)).collect();
        (!credits.is_empty()).then(|| (credits.iter().sum::<u32>() * 50 / credits.len() as u32) as u8)
    }

    fn missed_tasks(&self) -> impl Iterator<Item = &Task> {
        self.results.iter().filter(|r| r.credit == Some(0)).filter_map(|r| self.round.tasks.get(r.task))
    }

    fn exam(&self) -> Exam {
        // A skipped task of speaking says nothing.
        let done = |fits: &dyn Fn(usize) -> bool| {
            let all = self.results.iter().filter(|r| fits(r.task));
            all.filter_map(|r| r.credit).fold((0, 0), |(right, of), c| (right + u32::from(c == 2), of + 1))
        };
        let (right, of) = done(&|i| self.round.skill(i) != Some(Skill::Speaking));
        let can = a1().can_do.iter().filter_map(|c| {
            let (right, of) = done(&|i| self.round.can.get(i).is_some_and(|id| *id == c.id));
            let unit = a1().units.iter().find(|u| u.can_do.contains(&c.id))?.id.as_str();
            (of > 0).then_some(CanDone { id: &c.id, skill: c.skill, right, of, unit })
        });
        let can = can.collect();
        let skills: Vec<_> = exam::PARTS.into_iter().map(|skill| (skill, self.percent(|s| s == skill))).collect();
        let counted: Vec<(Skill, u8)> =
            skills.iter().filter(|s| s.0 != Skill::Speaking).filter_map(|(s, p)| Some((*s, (*p)?))).collect();
        let least = counted.iter().map(|s| s.1).min();
        let mut weakest: Vec<Skill> = counted.iter().filter(|s| Some(s.1) == least).map(|s| s.0).collect();
        if weakest.len() == counted.len() {
            weakest.clear();
        }
        let mut units: Vec<(usize, &'static str)> = Vec::new();
        let all = stops(a1(), self.direction);
        for id in self.missed_tasks().filter_map(unit_of) {
            // In the contrast course a stop stands for several units.
            let id = all.iter().find(|s| s.units.iter().any(|u| u.id == id)).map_or(id, |s| s.id);
            match units.iter_mut().find(|u| u.1 == id) {
                Some(unit) => unit.0 += 1,
                None => units.push((1, id)),
            }
        }
        units.sort_by_key(|(count, id)| (std::cmp::Reverse(*count), *id));
        let percent = self.percent(|s| s != Skill::Speaking).unwrap_or(0);
        let repeat = units.into_iter().take(3).map(|u| u.1).collect();
        Exam { percent, skills, weakest, repeat, right, of, can }
    }
}

impl Slip {
    pub fn word(&self) -> &str {
        match self {
            Slip::Wrong { word } | Slip::Number { word, .. } | Slip::Missing { word, .. } => word,
        }
    }
}

/// The endings of a talk with whether each has been seen.
pub fn endings(unit: &str, talk: &'static Talk, journey: &Journey) -> Vec<(&'static str, Ending, bool)> {
    let seen = |s: &'static Step| Some((s.id.as_str(), s.ending?, journey.endings.contains(&ending_key(unit, &s.id))));
    talk.steps.iter().filter_map(seen).collect()
}

fn ending_key(unit: &str, step: &str) -> String {
    format!("{unit}-{step}")
}

fn points(right: bool, half: bool) -> u32 {
    match (right, half) {
        (false, _) => 0,
        (true, true) => HALF,
        (true, false) => RIGHT,
    }
}

/// Each new word right before the first task that needs it, and each grammar card as soon as every word it is about
/// has been shown and tried once, but never after the first sentence that needs what it explains. A card about nothing
/// new comes right before that sentence. Two cards never come one after the other if one of them can wait for a task.
fn order(round: &Round) -> Vec<Part> {
    let first = |word: &str| round.tasks.iter().position(|t| t.keys().iter().any(|k| k.trim_end_matches('!') == word));
    let new = |word: &str| round.meet.iter().any(|m| matches!(m, Meet::Word { word: w, .. } if w.id == word));
    let about = |point: &str| a1().units.iter().find_map(|u| u.about.get(point));
    // The first sentence that needs what a card explains.
    let sentence =
        |point: &str| round.tasks.iter().position(|t| t.keys().iter().any(|k| k.strip_prefix('#') == Some(point)));
    let place = |meet: &Meet| match meet {
        Meet::Word { word, .. } => first(&word.id).unwrap_or(0),
        Meet::Tip(point) => {
            let words = about(point).into_iter().flatten().filter(|w| new(w));
            let last = words.filter_map(|w| first(w)).max();
            let tried = last.map(|i| (i + 1).min(round.tasks.len().saturating_sub(1)));
            tried.into_iter().chain(sentence(point)).min().unwrap_or(round.tasks.len() / 2)
        }
    };
    let mut place: Vec<usize> = round.meet.iter().map(place).collect();
    for task in 0..round.tasks.len().saturating_sub(1) {
        let mut cards: Vec<(usize, usize)> = (0..place.len())
            .filter(|i| place[*i] == task)
            .filter_map(|i| {
                if let Meet::Tip(p) = &round.meet[i] {
                    Some((sentence(p).unwrap_or(usize::MAX), i))
                } else {
                    None
                }
            })
            .collect();
        cards.sort_unstable();
        // The one that is needed first stays.
        cards.into_iter().skip(1).filter(|(needed, _)| *needed > task).for_each(|(_, i)| place[i] += 1);
    }
    let mut out: Vec<Part> = Vec::new();
    for task in 0..round.tasks.len().max(1) {
        // A card is about what came before, so nothing stands between a new word and its first task.
        let mut here: Vec<usize> = (0..place.len()).filter(|i| place[*i] == task).collect();
        here.sort_by_key(|i| matches!(round.meet[*i], Meet::Word { .. }));
        out.extend(here.into_iter().map(Part::Meet));
        if round.game == Game::Exam && (task == 0 || round.skill(task) != round.skill(task - 1)) {
            out.push(Part::Pause(out.iter().filter(|p| matches!(p, Part::Pause(_))).count()));
        }
        if task < round.tasks.len() {
            out.push(Part::Task(task));
        }
    }
    out
}

/// The same task with its options in other places.
fn turned(task: &Task) -> Task {
    let mut task = task.clone();
    let turn = |right: &mut usize, count: usize| *right = (*right + count - 1) % count.max(1);
    match &mut task {
        Task::Pick { options, right, .. } | Task::Odd { options, right } => {
            options.rotate_left(1);
            turn(right, options.len());
        }
        Task::Notice { options, right, .. } => {
            options.rotate_left(1);
            turn(right, options.len());
        }
        Task::Find { among, .. } => among.rotate_left(1),
        _ => {}
    }
    task
}

/// A letter line with its gap filled by the model answer.
fn filled(text: &Text, lang: Lang) -> String {
    blank(text, lang).map_or(String::new(), |(before, answers, after)| format!("{before}{}{after}", answers[0]))
}

/// The first letter that tells something: "o b" for "o barco".
fn beginning(answer: &str, lang: Lang) -> String {
    let skip = match answer.split_once(' ') {
        Some((first, _)) if lang.articles().contains(&first) || first == "to" => first.chars().count() + 1,
        _ => 0,
    };
    let letter = answer.chars().skip(skip).position(char::is_alphanumeric).unwrap_or(0);
    answer.chars().take(skip + letter + 1).collect()
}

fn group(options: &[&'static Word], odd: usize) -> Option<Note> {
    let (_, same) = options.iter().enumerate().find(|(i, _)| *i != odd)?;
    same.group.clone().map(Note::Group)
}

fn laid_text(pieces: &[String], laid: &[usize]) -> String {
    laid.iter().filter_map(|i| pieces.get(*i)).map(String::as_str).collect::<Vec<_>>().join(" ")
}

/// How many of the laid pieces begin an accepted sentence, and the piece that could come next.
fn laid_so_far(line: &Line, pieces: &[String], laid: &[usize], to: Lang) -> (usize, Option<usize>) {
    let text = line.text();
    let accepted: Vec<Vec<String>> = text.all(to).map(answer::words).collect();
    let begins = |laid: &[usize]| {
        let words = answer::words(&laid_text(pieces, laid));
        accepted.iter().any(|a| a.starts_with(&words))
    };
    let kept = (0..=laid.len()).rev().find(|n| begins(&laid[..*n])).unwrap_or(0);
    // Only along a sentence that these pieces can finish.
    let finishes = |rest: &[String]| {
        let mut free: Vec<usize> = (0..pieces.len()).filter(|i| !laid[..kept].contains(i)).collect();
        let mut next = None;
        let mut rest = rest;
        while !rest.is_empty() {
            let fits = |i: &usize| {
                let words = answer::words(&pieces[*i]);
                !words.is_empty() && rest.starts_with(&words)
            };
            let place = free.iter().position(fits)?;
            let piece = free.remove(place);
            rest = &rest[answer::words(&pieces[piece]).len()..];
            next = next.or(Some(piece));
        }
        next
    };
    let words = answer::words(&laid_text(pieces, &laid[..kept]));
    let next = accepted.iter().filter(|a| a.starts_with(&words)).find_map(|a| finishes(&a[words.len()..]));
    (kept, next)
}

fn wrong_piece(pieces: &[String], laid: &[usize], kept: usize) -> Option<Note> {
    let piece = pieces.get(*laid.get(kept)?)?;
    Some(Note::Piece { place: kept, piece: piece.clone() })
}

/// Everything that differs between the tray and the order, what is wrong first.
fn slips(order: &Order, shelf: &[&'static Word], tray: &BTreeMap<usize, u8>) -> Vec<Slip> {
    let got = |id: &str| tray.iter().filter(|(i, _)| shelf.get(**i).is_some_and(|w| w.id == id)).map(|(_, n)| *n).sum();
    let extra = tray.keys().filter_map(|i| shelf.get(*i)).filter(|w| order.items.iter().all(|item| item.word != w.id));
    let mut out: Vec<Slip> = extra.map(|w| Slip::Wrong { word: w.id.clone() }).collect();
    for item in &order.items {
        let (word, want, got) = (item.word.clone(), item.count, got(&item.word));
        if got == 0 {
            out.push(Slip::Missing { word, want });
        } else if got != want {
            out.push(Slip::Number { word, want, got });
        }
    }
    out
}

/// The items a task trains. A gap in a letter trains the known word that fills it.
fn keys(task: &Task, direction: Direction, journey: &Journey) -> Vec<String> {
    let Task::Fill { answers, .. } = task else { return task.keys() };
    let to = direction.to();
    let fits = |w: &&Word| {
        let text = w.text();
        let same = |t: &str| answers.iter().any(|a| answer::same(a, t, to, w.kind == Kind::Noun));
        journey.knows(&w.id) && is_new(&text, direction) && text.all(to).any(same)
    };
    a1().words().find(fits).map(|w| format!("{}!", w.id)).into_iter().collect()
}

/// The unit a task was taken from.
fn unit_of(task: &Task) -> Option<&'static str> {
    let of_word = |word: &Word| a1().units.iter().find(|u| u.words.iter().any(|w| w.id == word.id));
    let of_id = |id: &str| a1().unit(id.split('-').next()?);
    let unit = match task {
        Task::Pick { word, .. } | Task::Find { word, .. } | Task::Write { word } => of_word(word),
        Task::Odd { options, right } => of_word(options.get(*right)?),
        Task::Build { line, .. } | Task::Say { line } | Task::Sentence { line } => of_id(&line.id),
        Task::Serve { order, .. } => of_id(&order.id),
        Task::Notice { notice, .. } => of_id(&notice.id),
        Task::Reply { reply, .. } => of_id(&reply.right),
        // The letters of the exam belong to no unit.
        Task::Fill { text, .. } => a1().unit(letter_of(text)?.0),
    };
    unit.map(|u| u.id.as_str())
}
