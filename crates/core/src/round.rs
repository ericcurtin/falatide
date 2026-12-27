// SPDX-License-Identifier: Apache-2.0
//! Turns the course and the player's memory into the tasks of one round.

use crate::{
    answer,
    content::{a1, blank, is_new, Course, Hint, Kind, Line, Notice, Order, Skill, Talk, Text, Word},
    forms::{shows, shows_as_it_is},
    fsrs::Grade,
    kept::Kept,
    path::{Game, Stop, CHECKPOINT},
    progress::{Journey, Now},
    rng::Rng,
    Direction, Lang,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap},
    sync::OnceLock,
};

/// What the player is given.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Cue {
    /// A clip, by id. Its text appears after the answer, or at once without sound.
    Hear(String),
    /// A text: the meaning of the word that is wanted, or the word itself where its clip is missing.
    Read(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    /// Choose one of a few. `target` says whether the options are in the language learned.
    Pick { word: &'static Word, cue: Cue, options: Vec<&'static Word>, right: usize, target: bool },
    /// Find a thing among others.
    Find { word: &'static Word, among: Vec<&'static Word> },
    /// Three belong together, one does not.
    Odd { options: Vec<&'static Word>, right: usize },
    /// Put the pieces in order.
    Build { line: &'static Line, pieces: Vec<String> },
    /// Put what is asked for on the tray.
    Serve { order: &'static Order, shelf: Vec<&'static Word> },
    /// Type a word.
    Write { word: &'static Word },
    /// Fill the gap in a letter.
    Fill { text: &'static Text, before: String, answers: Vec<String>, after: String },
    /// Say a line aloud, then compare it with the voice.
    Say { line: &'static Line },
    /// Read or hear a notice and answer a question.
    Notice { notice: &'static Notice, options: Vec<&'static Text>, right: usize },
}

impl Task {
    pub fn skill(&self) -> Skill {
        match self {
            Task::Pick { cue: Cue::Hear(_), .. } | Task::Serve { .. } => Skill::Listening,
            Task::Find { .. } => Skill::Listening,
            Task::Notice { notice, .. } if notice.heard => Skill::Listening,
            Task::Pick { .. } | Task::Odd { .. } | Task::Notice { .. } => Skill::Reading,
            Task::Build { .. } => Skill::Interaction,
            Task::Write { .. } | Task::Fill { .. } => Skill::Writing,
            Task::Say { .. } => Skill::Speaking,
        }
    }

    /// The sentence that it is about, whichever way it is asked for.
    pub fn sentence(&self, to: Lang) -> Option<String> {
        let text = match self {
            Task::Build { line, .. } | Task::Say { line } => line.text().get(to).to_string(),
            Task::Notice { notice, .. } => notice.text.get(to).to_string(),
            Task::Fill { before, answers, after, .. } => format!("{before}{}{after}", answers.first()?),
            _ => return None,
        };
        Some(answer::words(&text).join(" "))
    }

    /// The items this task trains, as keys of a journey.
    pub fn keys(&self) -> Vec<String> {
        match self {
            Task::Pick { word, target: true, cue: Cue::Read(_), .. } => vec![format!("{}!", word.id)],
            Task::Pick { word, .. } | Task::Find { word, .. } => vec![word.id.clone()],
            Task::Odd { options, right } => vec![options[*right].id.clone()],
            Task::Write { word } => vec![format!("{}!", word.id)],
            Task::Build { line, .. } | Task::Say { line } => {
                let words = line.uses.iter().map(|w| format!("{w}!"));
                words.chain(line.point.iter().map(|p| format!("#{p}"))).collect()
            }
            Task::Serve { order, .. } => order.items.iter().map(|i| i.word.clone()).collect(),
            Task::Fill { .. } | Task::Notice { .. } => Vec::new(),
        }
    }
}

/// Something shown before play starts.
#[derive(Clone, Debug, PartialEq)]
pub enum Meet {
    Word {
        word: &'static Word,
        line: Option<&'static Line>,
    },
    /// A grammar point, by id.
    Tip(&'static str),
}

/// Kept in a save by the ids of its parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(into = "Kept", try_from = "Kept")]
pub struct Round {
    pub game: Game,
    /// The stop and stage it belongs to. Reviews and the exam have none.
    pub at: Option<(&'static str, usize)>,
    pub meet: Vec<Meet>,
    pub tasks: Vec<Task>,
    pub talk: Option<(&'static str, &'static Talk)>,
}

/// Tasks for each skill in the exam.
const EXAM_EACH: usize = 6;
/// How many questions the exam has.
pub const EXAM_LONG: usize = EXAM_EACH * 5;

/// Whether there are enough recordings to test listening. A pass without that would promise too much.
pub fn can_examine(course: &Course, has: impl Fn(&str) -> bool) -> bool {
    course.units.iter().flat_map(|u| &u.notices).filter(|n| n.heard && has(&n.id)).count() >= EXAM_EACH
}

/// Where the parts of a round come from.
pub struct Maker<'a> {
    pub course: &'static Course,
    pub stops: &'a [Stop],
    pub direction: Direction,
    pub journey: &'a Journey,
    pub now: Now,
    pub rng: Rng,
}

const REVIEW: usize = 14;
/// Most old words in a stage that brings new ones, and in one that says or writes what is known.
const OLD: (usize, usize) = (6, 4);

impl Maker<'_> {
    fn to(&self) -> Lang {
        self.direction.to()
    }

    fn from(&self) -> Lang {
        self.direction.from()
    }

    pub fn next(&mut self, next: Next) -> Round {
        match next {
            Next::Stage(at, stage) => self.stage(at, stage),
            Next::HighTide => self.high_tide(),
            Next::Exam => self.exam(),
        }
    }

    pub fn stage(&mut self, at: usize, stage: usize) -> Round {
        let stop = &self.stops[at];
        let game = stop.games()[stage];
        let fresh: Vec<&'static Word> = stop.new_words(stage).to_vec();
        let mut meet = Vec::new();
        for word in fresh.iter().filter(|w| !self.journey.knows(&w.id)) {
            meet.push(Meet::Word { word, line: self.example(stop, word) });
        }
        let cards = stop.cards(stage, self.direction);
        meet.extend(cards.iter().map(|(point, _)| Meet::Tip(point)));
        let mut talk = None;
        let mut tasks = match game {
            Game::Catch => self.catch(&fresh, at),
            Game::Lookout => self.lookout(&fresh, at),
            Game::Odd => self.odd(&fresh, at, stage),
            Game::Causeway => self.causeway(stop, stage, &fresh, 9),
            Game::Counter => self.counter(stop, &fresh, at),
            Game::Echo => self.echo(stop),
            Game::Letter => self.letter(stop),
            Game::Checkpoint => self.checkpoint(stop, at),
            Game::Talk => {
                let unit = self.rng.pick(&stop.units).copied().unwrap_or(stop.units[0]);
                talk = Some((unit.id.as_str(), &unit.talk));
                Vec::new()
            }
            Game::HighTide | Game::Exam => Vec::new(),
        };
        // The contrast course can be short of new words, but not of sentences that differ. A card about none of the
        // words brings a sentence that shows what it explains.
        for (point, _) in cards.iter().filter(|(_, words)| words.is_empty()) {
            let mut lines = stop.shown(point, self.direction);
            lines.retain(|l| stop.ready(l) <= stage);
            let there = |t: &Task| matches!(t, Task::Build { line, .. } if lines.contains(line));
            if let (false, Some(line)) = (tasks.iter().any(there), self.rng.pick(&lines).copied()) {
                let task = self.build(line);
                tasks.push(task);
            }
        }
        if stage < 4 && tasks.len() < 10 {
            let mut more = self.causeway(stop, stage, &[], 10 - tasks.len());
            // Nothing asks for a word that nobody has shown.
            more.retain(|t| !matches!(t, Task::Build { line, .. } if stop.ready(line) > stage));
            more.retain(|t| tasks.iter().all(|o| o.keys() != t.keys()));
            tasks.extend(more);
        }
        // Old words between the new ones, and a few where lines are said and letters are written.
        let old = match game {
            _ if stage < 4 => OLD.0,
            Game::Echo | Game::Letter => OLD.1,
            _ => 0,
        };
        if old > 0 {
            let due = self.due(at, old);
            for word in due {
                let task = self.pick(word, at, self.hears(word));
                let place = self.rng.below(tasks.len() + 1);
                tasks.insert(place, task);
            }
        }
        Round { game, at: Some((stop.id, stage)), meet, tasks, talk }
    }

    /// Bottles only: the next few new words of the course, each heard twice, between words whose time
    /// has come. When every word is known the weakest ones come back.
    pub fn adrift(&mut self) -> Round {
        const TASKS: usize = 10;
        let new = |s: &Stop| s.words.iter().copied().filter(|w| !self.journey.knows(&w.id)).collect::<Vec<_>>();
        let last = self.stops.len() - 1;
        let at = self.stops.iter().position(|s| !new(s).is_empty()).unwrap_or(last);
        let mut fresh = new(&self.stops[at]);
        let mut old = self.due(at, if fresh.is_empty() { TASKS } else { 4 });
        fresh.truncate((TASKS - old.len()) / 2);
        // Few new words are left in this place: others are met again.
        let want = TASKS - fresh.len() * 2;
        let mut known = self.known(at);
        known.retain(|w| !old.contains(w));
        known.sort_by(|a, b| self.fade(a).total_cmp(&self.fade(b)));
        old.extend(known.into_iter().take(want.saturating_sub(old.len())));
        let meet = fresh.iter().map(|w| Meet::Word { word: w, line: self.example(&self.stops[at], w) }).collect();
        let mut tasks = self.catch(&fresh, at);
        for (i, word) in old.into_iter().enumerate() {
            let hears = self.hears(word);
            let mut task = self.pick(word, at, hears);
            if let (true, Task::Pick { target, .. }) = (hears, &mut task) {
                *target = i % 2 == 1;
            }
            let place = self.rng.below(tasks.len() + 1);
            tasks.insert(place, task);
        }
        Round { game: Game::Catch, at: None, meet, tasks, talk: None }
    }

    /// Items whose time has come, the most faded first, topped up with the weakest known ones.
    pub fn high_tide(&mut self) -> Round {
        // As far as the player has come: what is not taught yet is no choice either.
        let met = |s: &Stop| s.words.iter().any(|w| self.journey.knows(&w.id));
        let at = self.stops.iter().rposition(met).unwrap_or(0);
        let mut words = self.due(at, usize::MAX);
        words.retain(|w| self.journey.is_fading(&w.id, self.now));
        words.truncate(REVIEW);
        if words.len() < REVIEW {
            let mut known = self.known(at);
            known.retain(|w| !words.contains(w));
            known.sort_by(|a, b| self.fade(a).total_cmp(&self.fade(b)));
            words.extend(known.into_iter().take(REVIEW - words.len()));
        }
        let mut tasks = Vec::new();
        let (mut heard, mut made) = (0, 0);
        for word in words {
            // What was only understood so far is used now and then too, or all of it would be listening.
            let hears = self.hears(word);
            heard += usize::from(hears);
            if hears && (heard % 2 == 1 || self.journey.knows(&format!("{}!", word.id))) {
                tasks.push(if heard % 4 == 3 && word.drawn { self.find(word, at) } else { self.pick(word, at, true) });
                continue;
            }
            made += 1;
            tasks.push(match (made % 3, self.line_with(word)) {
                (1, Some(line)) => self.build(line),
                (2, _) if self.can_type(word) => Task::Write { word },
                _ => self.pick(word, at, false),
            });
        }
        Round { game: Game::HighTide, at: None, meet: Vec::new(), tasks, talk: None }
    }

    /// Fits a round to the clips that are there, so that nobody has to hear or repeat what has no recording. A word
    /// is read instead, or found by its meaning where its own text would give it away. Lines to repeat are taken
    /// from those with a voice, and where these run out the line is built or one of its words written. The exam
    /// leaves out what it cannot test: reading is no measure of listening.
    pub fn voiced(&mut self, mut round: Round, has: impl Fn(&str) -> bool) -> Round {
        let exam = round.game == Game::Exam;
        let stop = round.at.and_then(|(id, _)| self.stops.iter().position(|s| s.id == id));
        let place = stop.unwrap_or(self.stops.len() - 1);
        let near = if stop.is_some() { place..place + 1 } else { 0..place + 1 };
        let near: Vec<&Stop> = self.stops[near].iter().collect();
        let used = |id: &str| {
            let is = |t: &Task| match t {
                Task::Say { line } | Task::Build { line, .. } => line.id == id,
                Task::Notice { notice, .. } => notice.id == id,
                _ => false,
            };
            round.tasks.iter().any(is)
        };
        let free = |id: &str| has(id) && !used(id);
        let mut lines: Vec<_> = near.iter().flat_map(|s| s.lines.iter().copied()).filter(|l| free(&l.id)).collect();
        let notices = near.iter().flat_map(|s| &s.units).flat_map(|u| &u.notices);
        let mut notices: Vec<&'static Notice> = notices.filter(|n| n.heard && free(&n.id)).collect();
        self.rng.shuffle(&mut lines);
        self.rng.shuffle(&mut notices);
        // The last ones are taken first, and those are what did not come today.
        lines.sort_by_cached_key(|l| std::cmp::Reverse(self.times(l)));
        notices.sort_by_cached_key(|n| std::cmp::Reverse(self.came(&n.text)));
        // Lines with a voice are too good to be only built while others cannot be repeated.
        let mut silent = round.tasks.iter().filter(|t| matches!(t, Task::Say { line } if !has(&line.id))).count();
        silent = silent.saturating_sub(lines.len());
        let mut written: Vec<&str> = Vec::new();
        let mut tasks = Vec::new();
        for task in std::mem::take(&mut round.tasks) {
            let fits = match task {
                Task::Pick { word, cue: Cue::Hear(id), options, right, target } if !has(&id) => {
                    let lang = if target { self.from() } else { self.to() };
                    let cue = Cue::Read(word.text().get(lang).into());
                    Some(Task::Pick { word, cue, options, right, target })
                }
                Task::Build { line, .. } if silent > 0 && has(&line.id) => {
                    silent -= 1;
                    Some(Task::Say { line })
                }
                Task::Say { line } if !has(&line.id) => match lines.pop() {
                    Some(line) => Some(Task::Say { line }),
                    None if exam => None,
                    None => self.instead(line, place, &mut written),
                },
                Task::Notice { notice, .. } if exam && notice.heard && !has(&notice.id) => {
                    notices.pop().map(|n| self.notice(n))
                }
                task => Some(task),
            };
            tasks.extend(fits);
        }
        round.tasks = tasks;
        round
    }

    /// Practises a line without its voice: by turns one of its words is written and the line is built.
    fn instead(&mut self, line: &'static Line, at: usize, written: &mut Vec<&'static str>) -> Option<Task> {
        let long = pieces(line.text().get(self.to())).len() >= 2;
        let course = self.course;
        let words: Vec<&'static Word> = line.uses.iter().filter_map(|id| course.word(id)).collect();
        let word = words.iter().copied().find(|w| self.can_type(w) && !written.contains(&w.id.as_str()));
        match word {
            Some(word) if !long || written.len().is_multiple_of(2) && self.rng.below(2) == 0 => {
                written.push(&word.id);
                Some(Task::Write { word })
            }
            _ if long => Some(self.build(line)),
            _ => words.first().map(|w| self.pick(w, at, false)),
        }
    }

    /// The mock exam: six tasks for each skill.
    pub fn exam(&mut self) -> Round {
        const EACH: usize = EXAM_EACH;
        let last = self.stops.len() - 1;
        let mut tasks: Vec<Task> = Vec::new();
        let units: Vec<_> = self.course.units.iter().collect();
        let mut heard: Vec<_> = units.iter().flat_map(|u| &u.notices).filter(|n| n.heard).collect();
        let mut read: Vec<_> = units.iter().flat_map(|u| &u.notices).filter(|n| !n.heard).collect();
        self.rng.shuffle(&mut heard);
        self.rng.shuffle(&mut read);
        // Who tries again on the same day is asked for something else, as far as there is any.
        heard.sort_by_cached_key(|n| self.came(&n.text));
        read.sort_by_cached_key(|n| self.came(&n.text));
        for notice in heard.into_iter().take(EACH).chain(read.into_iter().take(EACH)) {
            tasks.push(self.notice(notice));
        }
        let mut lines: Vec<_> = self.stops.iter().flat_map(|s| s.lines.iter().copied()).collect();
        self.rng.shuffle(&mut lines);
        lines.retain(|l| pieces(l.text().get(self.to())).len() >= 4);
        lines.sort_by_cached_key(|l| self.times(l));
        for line in lines.iter().take(EACH) {
            tasks.push(self.build(line));
        }
        tasks.extend(lines.iter().skip(EACH).take(EACH).map(|line| Task::Say { line }));
        let mut fills: Vec<Task> = units.iter().flat_map(|u| self.fills(&u.letter.lines)).collect();
        self.rng.shuffle(&mut fills);
        fills.sort_by_cached_key(|t| t.sentence(self.to()).map_or(0, |s| self.journey.times(&s, self.now)));
        tasks.extend(fills.into_iter().take(EACH));
        // Top up from words where the course is still short of notices or letters.
        let mut words = self.stops[last].words.clone();
        self.rng.shuffle(&mut words);
        while tasks.len() < EXAM_LONG {
            let Some(word) = words.pop() else { break };
            let task = self.pick(word, last, true);
            tasks.push(task);
        }
        Round { game: Game::Exam, at: None, meet: Vec::new(), tasks, talk: None }
    }

    fn catch(&mut self, fresh: &[&'static Word], at: usize) -> Vec<Task> {
        let mut tasks = Vec::new();
        for pass in 0..2 {
            let mut words = fresh.to_vec();
            // First hear it and find its meaning, in the order of the course. Then hear it and find its spelling.
            if pass == 1 {
                self.rng.shuffle(&mut words);
            }
            for word in words {
                let options = self.options(word, at, 4, false);
                let right = options.iter().position(|w| w.id == word.id).unwrap_or(0);
                tasks.push(Task::Pick { word, cue: Cue::Hear(word.id.clone()), options, right, target: pass == 1 });
            }
        }
        tasks
    }

    fn lookout(&mut self, fresh: &[&'static Word], at: usize) -> Vec<Task> {
        let drawn: Vec<_> = fresh.iter().copied().filter(|w| w.drawn).collect();
        // Once for each new word, then things met before, here or in other places.
        let words = fresh.iter().map(|w| if w.drawn { self.find(w, at) } else { self.pick(w, at, true) }).collect();
        let mut old: Vec<&'static Word> =
            self.stops[..=at].iter().rev().flat_map(|s| s.words.iter().copied()).collect();
        old.retain(|w| w.drawn && !drawn.contains(w) && self.has_met(w, at, 1));
        old.truncate(16);
        self.rng.shuffle(&mut old);
        old.truncate(10usize.saturating_sub(drawn.len()));
        let mut finds: Vec<Task> = Vec::new();
        for word in old {
            finds.push(self.find(word, at));
        }
        weave(words, finds, fresh)
    }

    fn odd(&mut self, fresh: &[&'static Word], at: usize, stage: usize) -> Vec<Task> {
        let words: Vec<Task> = fresh.iter().map(|word| self.pick(word, at, true)).collect();
        let mut tasks: Vec<Task> = Vec::new();
        let mut pool: Vec<&'static Word> = self.stops[..=at].iter().flat_map(|s| s.words.iter().copied()).collect();
        pool.retain(|w| self.has_met(w, at, stage));
        let mut groups: Vec<&str> = Vec::new();
        for group in pool.iter().rev().filter_map(|w| w.group.as_deref()) {
            if !groups.contains(&group) {
                groups.push(group);
            }
        }
        let whole = |g: &&str| pool.iter().filter(|w| w.group.as_deref() == Some(*g)).count() >= 3;
        let groups: Vec<&str> = groups.into_iter().filter(whole).take(8).collect();
        for group in groups {
            let of = |inside: bool| -> Vec<&'static Word> {
                pool.iter()
                    .copied()
                    .filter(|w| match w.group.as_deref() {
                        Some(g) if inside => g == group,
                        Some(g) => g != group && !are_kin(g, group),
                        None => false,
                    })
                    .collect()
            };
            let (mut same, mut other) = (of(true), of(false));
            self.rng.shuffle(&mut same);
            // Four things to handle are better than four words, where there are enough of them.
            let things = |all: &[&Word]| all.iter().filter(|w| w.drawn).count();
            if things(&same) >= 3 && things(&other) > 0 && self.rng.below(4) > 0 {
                same.retain(|w| w.drawn);
                other.retain(|w| w.drawn);
            }
            same.truncate(3);
            let Some(odd) = self.rng.pick(&other).copied() else { continue };
            let mut options = same;
            let right = self.rng.below(4);
            options.insert(right, odd);
            tasks.push(Task::Odd { options, right });
        }
        weave(words, tasks, fresh)
    }

    /// Whether a word has come up by the end of `stage` at stop `at`.
    fn has_met(&self, word: &Word, at: usize, stage: usize) -> bool {
        let here = &self.stops[at];
        let new = (0..=stage.min(3)).any(|s| here.new_words(s).iter().any(|w| w.id == word.id));
        new || self.journey.knows(&word.id) || self.stops[..at].iter().any(|s| s.words.iter().any(|w| w.id == word.id))
    }

    fn causeway(&mut self, stop: &Stop, stage: usize, fresh: &[&'static Word], n: usize) -> Vec<Task> {
        let at = self.stops.iter().position(|s| s.id == stop.id).unwrap_or(0);
        let words: Vec<Task> = fresh.iter().map(|word| self.pick(word, at, true)).collect();
        let mut lines = stop.lines.clone();
        self.rng.shuffle(&mut lines);
        lines.retain(|l| pieces(l.text().get(self.to())).len() >= 2);
        // Lines without unmet words first, then those with today's words; short before long.
        let unmet = |l: &Line| {
            let new = |id: &String| stop.words.iter().any(|w| w.id == *id && !self.has_met(w, at, stage));
            l.uses.iter().filter(|id| new(id)).count()
        };
        let today = |l: &Line| l.uses.iter().any(|u| fresh.iter().any(|w| w.id == **u));
        lines.sort_by_key(|l| (unmet(l), self.times(l), !today(l)));
        lines.truncate(n);
        lines.sort_by_key(|l| pieces(l.text().get(self.to())).len());
        let mut builds: Vec<Task> = Vec::new();
        for line in lines {
            builds.push(self.build(line));
        }
        weave(words, builds, fresh)
    }

    fn counter(&mut self, stop: &Stop, fresh: &[&'static Word], at: usize) -> Vec<Task> {
        let words: Vec<Task> = fresh.iter().map(|word| self.pick(word, at, true)).collect();
        let mut tasks: Vec<Task> = Vec::new();
        let mut orders: Vec<&'static Order> = stop.units.iter().flat_map(|u| &u.orders).collect();
        if let Some(first) = self.stops.iter().position(|s| s.id == stop.id) {
            let mut earlier: Vec<_> =
                self.stops[..first].iter().flat_map(|s| s.units.iter()).flat_map(|u| &u.orders).collect();
            self.rng.shuffle(&mut earlier);
            orders.extend(earlier.into_iter().take(3));
        }
        orders.sort_by_key(|o| o.items.iter().map(|i| u32::from(i.count)).sum::<u32>());
        let things: Vec<&'static Word> = self.course.words().filter(|w| w.drawn).collect();
        for order in orders {
            let mut shelf: Vec<&'static Word> =
                order.items.iter().filter_map(|i| things.iter().copied().find(|w| w.id == i.word)).collect();
            let group = shelf.first().and_then(|w| w.group.as_deref());
            let known = |w: &&&'static Word| {
                self.stops[..=at].iter().any(|s| s.units.iter().any(|u| u.words.iter().any(|x| x.id == w.id)))
            };
            let mut others: Vec<_> = things.iter().filter(known).copied().filter(|w| !shelf.contains(w)).collect();
            self.rng.shuffle(&mut others);
            others.sort_by_key(|w| w.group.as_deref() != group);
            shelf.extend(others.into_iter().take(6usize.saturating_sub(shelf.len())));
            self.rng.shuffle(&mut shelf);
            tasks.push(Task::Serve { order, shelf });
        }
        weave(words, tasks, fresh)
    }

    /// How often a line came today.
    fn times(&self, line: &Line) -> u32 {
        self.came(&line.text())
    }

    /// The same for any text.
    fn came(&self, text: &Text) -> u32 {
        self.journey.times(&answer::words(text.get(self.to())).join(" "), self.now)
    }

    /// The lines of a stop, those that did not come today first.
    fn rested(&mut self, stop: &Stop) -> Vec<&'static Line> {
        let mut lines = stop.lines.clone();
        self.rng.shuffle(&mut lines);
        lines.sort_by_cached_key(|l| self.times(l));
        lines
    }

    fn echo(&mut self, stop: &Stop) -> Vec<Task> {
        let mut lines = self.rested(stop);
        lines.truncate(12);
        self.rng.shuffle(&mut lines);
        let mut tasks = Vec::new();
        for (i, line) in lines.into_iter().enumerate() {
            let long = pieces(line.text().get(self.to())).len() >= 2;
            tasks.push(if i % 3 == 2 && long { self.build(line) } else { Task::Say { line } });
        }
        tasks
    }

    fn letter(&mut self, stop: &Stop) -> Vec<Task> {
        let mut tasks: Vec<Task> = Vec::new();
        for unit in &stop.units {
            for notice in &unit.notices {
                tasks.push(self.notice(notice));
            }
        }
        tasks.truncate(4);
        let mut words: Vec<_> = stop.words.iter().copied().filter(|w| self.can_type(w)).collect();
        self.rng.shuffle(&mut words);
        tasks.extend(words.into_iter().take(5).map(|word| Task::Write { word }));
        let letters = stop.units.iter().flat_map(|u| self.fills(&u.letter.lines));
        tasks.extend(letters.take(6));
        tasks
    }

    /// Puts tasks whose sentences came today behind the others.
    fn rest(&self, tasks: &mut [Task]) {
        let times = |t: &Task| t.sentence(self.to()).map_or(0, |s| self.journey.times(&s, self.now));
        tasks.sort_by_cached_key(times);
    }

    fn checkpoint(&mut self, stop: &Stop, at: usize) -> Vec<Task> {
        let mut words = stop.words.clone();
        self.rng.shuffle(&mut words);
        let lines = self.rested(stop);
        let mut tasks: Vec<Task> = Vec::new();
        for (i, word) in words.iter().take(6).enumerate() {
            tasks.push(self.pick(word, at, i % 2 == 0));
        }
        let mut notices: Vec<Task> = stop.units.iter().flat_map(|u| &u.notices).map(|n| self.notice(n)).collect();
        self.rest(&mut notices);
        tasks.extend(notices);
        tasks.truncate(10);
        if let Some(order) = stop.units.iter().find_map(|u| u.orders.last()) {
            let serve = self.counter(stop, &[], at).into_iter();
            tasks.extend(serve.filter(|t| matches!(t, Task::Serve { order: o, .. } if o.id == order.id)));
        }
        let long: Vec<_> = lines.iter().copied().filter(|l| pieces(l.text().get(self.to())).len() >= 3).collect();
        // Half of them were practised today, as far as any were, and half are new, so that a test is neither a
        // repetition nor a surprise.
        const HALF: usize = 2;
        let (new, practised): (Vec<_>, Vec<_>) = long.into_iter().partition(|l| self.times(l) == 0);
        let halves = practised.iter().take(HALF).chain(new.iter().take(HALF));
        let rest = new.iter().skip(HALF).chain(practised.iter().skip(HALF));
        let mut chosen: Vec<&'static Line> = halves.chain(rest).copied().take(2 * HALF).collect();
        self.rng.shuffle(&mut chosen);
        for line in &chosen {
            tasks.push(self.build(line));
        }
        let built: Vec<_> = chosen.iter().map(|l| l.id.as_str()).collect();
        let others = lines.iter().copied().filter(|l| !built.contains(&l.id.as_str()));
        tasks.extend(others.take(2).map(|line| Task::Say { line }));
        let typed: Vec<_> = words.iter().rev().copied().filter(|w| self.can_type(w)).take(2).collect();
        tasks.extend(typed.into_iter().map(|word| Task::Write { word }));
        let mut fills: Vec<Task> = stop.units.iter().flat_map(|u| self.fills(&u.letter.lines)).collect();
        self.rng.shuffle(&mut fills);
        // What was just laid or said is no question any more.
        let asked: Vec<_> = tasks.iter().filter_map(|t| t.sentence(self.to())).collect();
        self.rest(&mut fills);
        fills.sort_by_cached_key(|t| t.sentence(self.to()).is_some_and(|s| asked.contains(&s)));
        tasks.extend(fills.into_iter().take(2));
        tasks
    }

    fn fills(&self, lines: &'static [Text]) -> Vec<Task> {
        let fill = |text: &'static Text| {
            let (before, answers, after) = blank(text, self.to())?;
            Some(Task::Fill { text, before, answers, after })
        };
        lines.iter().filter_map(fill).collect()
    }

    fn notice(&mut self, notice: &'static Notice) -> Task {
        let mut options: Vec<&'static Text> = notice.wrong.iter().collect();
        let right = self.rng.below(options.len() + 1);
        options.insert(right, &notice.right);
        Task::Notice { notice, options, right }
    }

    /// Choose the meaning of a word, or the word for a meaning.
    fn pick(&mut self, word: &'static Word, at: usize, understand: bool) -> Task {
        // Things are taken in the hand, so they come among things.
        let options = self.options(word, at, 4, word.drawn);
        let right = options.iter().position(|w| w.id == word.id).unwrap_or(0);
        let cue = if understand { Cue::Hear(word.id.clone()) } else { Cue::Read(word.text().get(self.from()).into()) };
        Task::Pick { word, cue, options, right, target: !understand }
    }

    fn find(&mut self, word: &'static Word, at: usize) -> Task {
        let seen = |s: &Stop| s.units.iter().flat_map(|u| &u.words).filter(|w| w.drawn).collect::<Vec<_>>();
        let mut among: Vec<&'static Word> = self.stops[..=at].iter().rev().flat_map(seen).collect();
        among.retain(|w| w.id != word.id);
        among.truncate(24);
        self.rng.shuffle(&mut among);
        among.retain(|w| !clash(w, word, self.direction));
        among.truncate(7);
        among.insert(self.rng.below(among.len() + 1), word);
        Task::Find { word, among }
    }

    fn build(&mut self, line: &'static Line) -> Task {
        let to = self.to();
        let text = line.text();
        let mut own = pieces(text.get(to));
        let used: BTreeSet<String> = text.all(to).flat_map(answer::words).collect();
        let extra = if own.len() <= 3 { 2 } else { 3 };
        // Decoys come from a few lines at or before this one.
        let end = self.stops.iter().position(|s| s.lines.iter().any(|l| l.id == line.id)).unwrap_or(0);
        let mut others: Vec<String> = Vec::new();
        for _ in 0..12 {
            let stop = self.rng.below(end + 1);
            if let Some(other) = self.rng.pick(&self.stops[stop].lines) {
                others.extend(pieces(other.text().get(to)));
            }
        }
        self.rng.shuffle(&mut others);
        for piece in others {
            if own.len() >= pieces(text.get(to)).len() + extra {
                break;
            }
            let plain = answer::words(&piece);
            if !plain.iter().any(|w| used.contains(w)) && !own.contains(&piece) {
                own.push(piece);
            }
        }
        self.rng.shuffle(&mut own);
        Task::Build { line, pieces: own }
    }

    /// `n` words to choose from, `word` among them. The rest are close in kind but never also right, and `things`
    /// asks for those that can be drawn.
    fn options(&mut self, word: &'static Word, at: usize, n: usize, things: bool) -> Vec<&'static Word> {
        let mut pool: Vec<&'static Word> = self.stops[..=at].iter().flat_map(|s| s.words.iter().copied()).collect();
        if pool.len() < 12 {
            pool = self.course.words().take(30).collect();
        }
        self.rng.shuffle(&mut pool);
        let near = |w: &Word| (things && !w.drawn, w.group.is_none() || w.group != word.group, w.kind != word.kind);
        pool.sort_by_key(|w| near(w));
        let mut out: Vec<&'static Word> = vec![word];
        for other in pool {
            if out.len() == n {
                break;
            }
            if out.iter().all(|w| w.id != other.id && !clash(w, other, self.direction)) {
                out.push(other);
            }
        }
        self.rng.shuffle(&mut out);
        out
    }

    /// The shortest sentence that holds the word, if possible just as the card shows it. None is better than one that
    /// says it with another word.
    fn example(&self, stop: &Stop, word: &Word) -> Option<&'static Line> {
        let to = self.to();
        let with = stop.lines.iter().copied().filter(|l| l.uses.contains(&word.id));
        with.filter(|l| shows(word, l.text().get(to), to)).min_by_key(|l| {
            let text = l.text();
            (!shows_as_it_is(word, text.get(to), to), text.get(to).len())
        })
    }

    fn line_with(&mut self, word: &Word) -> Option<&'static Line> {
        let known = |id: &String| self.journey.knows(id);
        let lines: Vec<&'static Line> = self
            .course
            .lines()
            .filter(|l| l.uses.contains(&word.id) && l.uses.iter().all(known) && is_new(&l.text(), self.direction))
            .filter(|l| pieces(l.text().get(self.to())).len() >= 2)
            .collect();
        let least = lines.iter().map(|l| self.times(l)).min();
        let lines: Vec<_> = lines.into_iter().filter(|l| Some(self.times(l)) == least).collect();
        self.rng.pick(&lines).copied()
    }

    /// Short enough to type, and with a prompt that leaves no doubt.
    fn can_type(&self, word: &Word) -> bool {
        word.text().get(self.to()).chars().count() <= 24 && word.kind != Kind::Little
    }

    fn known(&self, at: usize) -> Vec<&'static Word> {
        self.stops[..=at].iter().flat_map(|s| s.words.iter().copied()).filter(|w| self.journey.knows(&w.id)).collect()
    }

    fn fade(&self, word: &Word) -> f64 {
        let made = format!("{}!", word.id);
        let recall = self.journey.recall(&word.id, self.now);
        if self.journey.knows(&made) {
            recall.min(self.journey.recall(&made, self.now))
        } else {
            recall
        }
    }

    /// Whether a word that comes again is asked by ear. It has two memories, and the one that is due is asked, or the
    /// weaker one. Otherwise the other one stays due, and the word comes back for ever.
    fn hears(&self, word: &Word) -> bool {
        let made = format!("{}!", word.id);
        let rank = |key: &str| (!self.journey.is_due(key, self.now), self.journey.recall(key, self.now));
        !self.journey.knows(&made) || rank(&word.id) <= rank(&made)
    }

    fn due(&self, at: usize, n: usize) -> Vec<&'static Word> {
        let due = |id: &str| self.journey.is_due(id, self.now) || self.journey.is_due(&format!("{id}!"), self.now);
        let mut words: Vec<_> = self.known(at).into_iter().filter(|w| due(&w.id)).collect();
        words.sort_by(|a, b| self.fade(a).total_cmp(&self.fade(b)));
        words.truncate(n);
        words
    }
}

/// Groups that overlap: an apple is food too, so it is never the odd one among food. So do groups with a word that
/// means something else as well, in any language: an orange is a colour, and `língua` is also the tongue.
const KIN: [&[&str]; 42] = [
    &["animal", "food"],
    &["clothes", "face"],
    &["door", "state"],
    &["feel", "feeling"],
    &["media", "music", "party"],
    &["media", "school-thing", "trip"],
    &["size-heat", "weather", "illness"],
    &["time", "number", "amount"],
    &["food", "fruit", "drink", "meal", "dishes", "shopping", "packing", "amount"],
    &["people", "person", "family", "job", "party", "all", "looks", "character"],
    &["home", "room", "furniture", "dishes", "door", "building", "lamp-room"],
    &[
        "position",
        "building",
        "travel-place",
        "workplace",
        "shopping",
        "shore",
        "land",
        "map",
        "direction",
        "trip",
        "home",
    ],
    &["time", "part-of-day", "weekday", "month", "season", "how-often", "past", "morning-routine"],
    &["number", "amount", "how-many", "money", "details", "all"],
    &["papers", "form", "details", "writing", "school-thing", "post", "media", "talk", "talking", "language"],
    &["looks", "character", "feeling", "state", "size-heat", "how", "colour", "face", "body", "illness"],
    &["greeting", "polite", "talking", "contact", "party"],
    &["free-time-verb", "activity", "sport", "music", "movement", "way", "morning-routine", "happen", "travel-place"],
    &["talking", "writing", "contact", "mind", "feel", "paying", "activity", "happen", "shopping", "trip", "movement"],
    &["weather", "sky", "land", "season", "shore", "animal", "lamp-room"],
    &["country", "language", "position", "land", "map", "workplace"],
    &["shore", "food"],
    &["vehicle", "shore", "movement", "travel-place", "trip"],
    &["trip", "free-time-verb"],
    &["colour", "fruit"],
    &["body", "language"],
    &["number", "amount", "clothes"],
    &["packing", "post"],
    &["meal", "building", "workplace", "trip", "map", "shopping", "papers"],
    &["furniture", "room", "school-thing", "media", "time"],
    &["job", "music"],
    &["job", "school-thing", "workplace", "activity"],
    &["job", "illness", "building", "workplace"],
    &["party", "lamp-room", "food", "drink", "tale"],
    &["party", "free-time-verb"],
    &["money", "paying", "shopping"],
    &["direction", "way", "contact"],
    &["time", "month", "form"],
    &["how", "talk", "mind"],
    &["contact", "talking", "tale"],
    &["contact", "lamp-room"],
    &["position", "looks"],
];

/// Whether a word of one group could belong to the other.
pub fn are_kin(a: &str, b: &str) -> bool {
    KIN.iter().any(|kin| kin.contains(&a) && kin.contains(&b))
}

/// What to play now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The stop, by its place, and the stage.
    Stage(usize, usize),
    HighTide,
    Exam,
}

/// What comes next is the next stage. Only once a day, when many words are due, these come first. `last` is the game
/// played before; after high tide there is always something else.
pub fn what_next(stops: &[Stop], journey: &Journey, now: Now, last: Option<Game>) -> Next {
    let at = stops.iter().position(|s| !s.is_passed(journey));
    let r = &journey.repeats;
    let first = r.on == 0 || r.on < now.day && r.stages > 0;
    match at {
        _ if first && last != Some(Game::HighTide) && count_due(stops, journey, now) >= REVIEW => Next::HighTide,
        Some(at) => Next::Stage(at, stops[at].next_stage(journey).unwrap_or(CHECKPOINT)),
        None => Next::Exam,
    }
}

/// Whether old words are offered beside the next stage: after two stages without them, and to those who forget a lot
/// after each.
pub fn offers_repeat(stops: &[Stop], journey: &Journey, now: Now) -> bool {
    let after = if journey.repeats.are_hard(now) { 1 } else { 2 };
    journey.repeats.stages >= after && count_due(stops, journey, now) >= REVIEW
}

/// Puts single words between the main tasks of a game, starting with a word, so that a round has
/// one rhythm from start to end. The words keep their order, and a main task waits until all that is new in it has
/// had its turn.
fn weave(words: Vec<Task>, main: Vec<Task>, fresh: &[&Word]) -> Vec<Task> {
    let (n, m) = (words.len(), main.len());
    let mut out = Vec::with_capacity(n + m);
    let (mut words, mut main) = (words.into_iter().zip(fresh), main);
    let mut unmet: BTreeSet<&str> = fresh.iter().map(|w| w.id.as_str()).collect();
    for i in 0..n + m {
        // Word k of n goes to its even share of the round.
        let share = (i * n).div_ceil(n + m) < ((i + 1) * n).div_ceil(n + m) || (i == 0 && n > 0);
        let ready = main.iter().position(|t| !holds(t, &unmet));
        let word = if share || ready.is_none() { words.next() } else { None };
        if let Some((task, word)) = word {
            unmet.remove(word.id.as_str());
            out.push(task);
        } else if !main.is_empty() {
            out.push(main.remove(ready.unwrap_or(0)));
        } else {
            out.extend(words.next().map(|w| w.0));
        }
    }
    out
}

/// Whether a task needs one of these words, or shows it as a choice that has to be understood.
fn holds(task: &Task, words: &BTreeSet<&str>) -> bool {
    let shown = if let Task::Odd { options, .. } = task { options.as_slice() } else { &[] };
    task.keys().iter().any(|k| words.contains(k.trim_end_matches('!')))
        || shown.iter().any(|w| words.contains(w.id.as_str()))
}

/// Words that are about to be forgotten.
pub fn count_due(stops: &[Stop], journey: &Journey, now: Now) -> usize {
    stops.iter().flat_map(|s| &s.words).filter(|w| journey.is_fading(&w.id, now)).count()
}

/// When the first of the known words wants to be seen again, in seconds as in [`Now`].
pub fn first_due(stops: &[Stop], journey: &Journey) -> Option<i64> {
    let due = |w: &&Word| {
        let cards = [w.id.clone(), format!("{}!", w.id)];
        cards.iter().filter_map(|k| journey.cards.get(k)).map(|c| c.due).min()
    };
    stops.iter().flat_map(|s| s.words.iter().copied()).filter_map(|w| due(&w)).min()
}

/// Two words that share an accepted text in either language cannot stand side by side.
fn clash(a: &Word, b: &Word, direction: Direction) -> bool {
    [direction.from(), direction.to()].into_iter().any(|lang| {
        let (a, b) = (spellings(a, lang), spellings(b, lang));
        a.iter().any(|t| b.contains(t))
    })
}

/// Makes the tables that the first round and the first typed answer would wait for. They take longer than a picture, so
/// this belongs beside the game.
pub fn prepare() {
    if let Some(word) = a1().words().next() {
        spellings(word, Lang::En);
    }
    crate::path::all_stops(crate::Direction::DEFAULT);
    Lang::ALL.into_iter().for_each(|lang| _ = answer::known(lang));
}

/// The accepted texts of a word of the course without case and punctuation. Making a round compares
/// thousands of them.
fn spellings(word: &Word, lang: Lang) -> &'static [String] {
    static ALL: OnceLock<HashMap<&str, [Vec<String>; Lang::ALL.len()]>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let of = |w: &Word| Lang::ALL.map(|lang| w.text().all(lang).map(|t| answer::words(t).join(" ")).collect());
        a1().words().map(|w| (w.id.as_str(), of(w))).collect()
    });
    all.get(word.id.as_str()).map_or(&[], |w| w[lang as usize].as_slice())
}

/// The movable pieces of a sentence: words without the punctuation around them. A capital that only
/// marks the start of a sentence is lowered, so it does not give the order away.
pub fn pieces(text: &str) -> Vec<String> {
    let mut start = true;
    let mut out = Vec::new();
    for raw in text.split_whitespace() {
        let word = raw.trim_matches(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}' || c == '€'));
        if word.is_empty() {
            continue;
        }
        let name = !start || is_name(word);
        out.push(if name { word.to_string() } else { lower_first(word) });
        start = raw.ends_with(['.', '!', '?', ':']);
    }
    out
}

fn lower_first(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or(String::new(), |c| c.to_lowercase().chain(chars).collect())
}

/// Words that keep their capital anywhere: people, places, and what English writes with one.
fn is_name(word: &str) -> bool {
    const NAMES: [&str; 47] = [
        "I",
        "I'm",
        "I'd",
        "I'll",
        "I've",
        "Marta",
        "Bruno",
        "Rosa",
        "Lia",
        "Nuno",
        "Teo",
        "Nipper",
        "Pinça",
        "Pinza",
        "Falatide",
        "Portugal",
        "Brazil",
        "Brasil",
        "Spain",
        "Espanha",
        "España",
        "England",
        "Inglaterra",
        "English",
        "Portuguese",
        "Spanish",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
        "Lisbon",
        "Lisboa",
    ];
    NAMES.contains(&word.split("'s").next().unwrap_or(word)) || NAMES.contains(&word)
}

/// Checks a laid sentence.
pub fn check_build(line: &Line, laid: &[String], to: Lang) -> bool {
    line.text().all(to).any(|t| answer::words(t) == answer::words(&laid.join(" ")))
}

/// The memory grade for an answer. `quick` answers count more only for well-known items.
pub fn grade(right: bool, note: bool, quick: bool, seen: u32) -> Grade {
    match (right, note) {
        (false, _) => Grade::Again,
        (true, true) => Grade::Hard,
        (true, false) if quick && seen >= 3 => Grade::Easy,
        _ => Grade::Good,
    }
}

/// Whether a sentence to lay needs its label: the prompt leaves open who is meant, and the language learned has another
/// word for each. Of `obrigado` and `obrigada` both have to be there.
fn settles(hint: Hint, pieces: &[String], direction: Direction) -> bool {
    let one_you = |l: Lang| matches!(l, Lang::En | Lang::Br);
    let (from, to) = (direction.from(), direction.to());
    match hint {
        Hint::Friend | Hint::Polite => one_you(from) && !one_you(to),
        Hint::Group => from == Lang::En,
        Hint::Woman | Hint::Man => {
            let other = |p: &String| p.strip_suffix('o').is_some_and(|p| pieces.contains(&format!("{p}a")));
            pieces.iter().any(other)
        }
    }
}

/// The label that settles a prompt, if it needs one.
pub fn hint(task: &Task, direction: Direction) -> Option<Hint> {
    match task {
        Task::Build { line, pieces } => line.hint.filter(|h| settles(*h, pieces, direction)),
        Task::Say { line } => line.hint,
        Task::Write { word } | Task::Pick { word, cue: Cue::Read(_), .. } => word.hint,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{path::stops, path::STAGES, progress::Tally};

    fn now(day: i64) -> Now {
        Now { secs: day * 86_400 + 40_000, day }
    }

    fn with_maker<T>(direction: Direction, journey: &Journey, seed: u64, run: impl FnOnce(&mut Maker) -> T) -> T {
        let stops = stops(a1(), direction);
        let rng = Rng::new(seed);
        run(&mut Maker { course: a1(), stops: &stops, direction, journey, now: now(1), rng })
    }

    #[test]
    fn every_stage_can_be_played_in_all_directions() {
        // A contrast stop spans three units, so it needs a course of some length.
        let long = a1().units.len() >= 6;
        for direction in Direction::all().filter(|d| long || !d.is_contrast()) {
            let count = stops(a1(), direction).len();
            for (at, stage) in (0..count).flat_map(|at| (0..STAGES).map(move |s| (at, s))) {
                let round = with_maker(direction, &Journey::default(), 7, |m| m.stage(at, stage));
                let where_ = format!("{} stop {at} stage {stage} {:?}", direction.key(), round.game);
                assert!(round.talk.is_some() || round.tasks.len() >= 4, "{where_}: {} tasks", round.tasks.len());
                assert!(round.tasks.len() <= 26, "{where_}: {} tasks", round.tasks.len());
                round.tasks.iter().for_each(|t| sound(t, direction, &where_));
            }
        }
    }

    /// The right answer is there, once, and can be given.
    fn sound(task: &Task, direction: Direction, at: &str) {
        match task {
            Task::Pick { word, options, right, .. } => {
                assert_eq!(options[*right].id, word.id, "{at}");
                assert_eq!(options.len(), 4, "{at} {}", word.id);
                for lang in [direction.from(), direction.to()] {
                    let texts: BTreeSet<_> = options.iter().map(|w| w.text().get(lang).to_string()).collect();
                    assert_eq!(texts.len(), 4, "{at} {}: {texts:?}", word.id);
                }
            }
            Task::Build { line, pieces } => {
                let own = super::pieces(line.text().get(direction.to()));
                assert!(own.iter().all(|p| pieces.contains(p)) && pieces.len() > own.len(), "{at} {}", line.id);
                assert!(check_build(line, &own, direction.to()), "{at} {}", line.id);
                let mut wrong = own.clone();
                wrong.push("xyz".into());
                assert!(!check_build(line, &wrong, direction.to()));
            }
            Task::Serve { order, shelf } => {
                assert!(order.items.iter().all(|i| shelf.iter().any(|w| w.id == i.word)), "{at} {}", order.id);
            }
            Task::Find { word, among } => assert!(among.iter().filter(|w| w.id == word.id).count() == 1, "{at}"),
            Task::Notice { notice, options, right } => assert_eq!(options[*right], &notice.right, "{at}"),
            Task::Odd { options, right } => {
                let rest: BTreeSet<_> = (0..4).filter(|i| i != right).map(|i| &options[i].group).collect();
                assert!(rest.len() == 1 && !rest.contains(&options[*right].group), "{at}");
            }
            Task::Fill { answers, .. } => assert!(!answers.is_empty(), "{at}"),
            Task::Write { .. } | Task::Say { .. } => {}
        }
    }

    #[test]
    fn things_come_among_things() {
        let direction = Direction::DEFAULT;
        for at in [3, 4, 6, 9, 14] {
            let journey = Journey::default();
            let tasks: Vec<Task> =
                (0..4).flat_map(|stage| with_maker(direction, &journey, 2, |m| m.stage(at, stage)).tasks).collect();
            let picks = tasks.iter().filter_map(|t| match t {
                Task::Pick { word, options, .. } if word.drawn => Some(options.iter().all(|w| w.drawn)),
                _ => None,
            });
            let picks: Vec<bool> = picks.collect();
            assert!(picks.iter().filter(|all| **all).count() * 2 >= picks.len(), "stop {at}: {picks:?}");
        }
    }

    #[test]
    fn new_words_come_before_the_tasks_that_need_them() {
        let direction = Direction::DEFAULT;
        for (at, stop) in stops(a1(), direction).iter().enumerate() {
            for stage in 1..4 {
                let round = with_maker(direction, &Journey::default(), 5, |m| m.stage(at, stage));
                let met: BTreeSet<&str> = (0..=stage).flat_map(|s| stop.new_words(s)).map(|w| w.id.as_str()).collect();
                let new = |id: &str| stop.words.iter().any(|w| w.id == id) && !met.contains(id);
                for task in &round.tasks {
                    match task {
                        Task::Find { word, .. } | Task::Pick { word, .. } => {
                            assert!(!new(&word.id), "{} {stage}: {}", stop.id, word.id)
                        }
                        _ => {}
                    }
                }
                let kinds: BTreeSet<_> =
                    round.tasks.iter().map(std::mem::discriminant).map(|d| format!("{d:?}")).collect();
                assert!(
                    round.game == Game::Catch || kinds.len() >= 2 || stop.new_words(stage).iter().all(|w| w.drawn),
                    "{} {stage}: one game after another",
                    stop.id
                );
            }
        }
    }

    #[test]
    fn a_seed_always_gives_the_same_round() {
        let make = |seed| with_maker(Direction::DEFAULT, &Journey::default(), seed, |m| m.stage(0, 0));
        assert_eq!(make(3), make(3));
        assert_ne!(make(3), make(4));
    }

    #[test]
    fn due_words_come_back_in_other_games() {
        let mut journey = Journey::default();
        for word in &a1().units[0].words {
            journey.learn(&word.id, Grade::Good, Now { secs: 0, day: 0 });
        }
        let round = with_maker(Direction::DEFAULT, &journey, 1, |m| m.high_tide());
        assert_eq!(round.tasks.len(), REVIEW);
        let kinds: BTreeSet<_> = round.tasks.iter().map(|t| format!("{:?}", t.skill())).collect();
        assert!(kinds.len() >= 3, "{kinds:?}");
        let stage = with_maker(Direction::DEFAULT, &journey, 1, |m| m.stage(0, 2));
        assert!(stage.meet.iter().all(|m| matches!(m, Meet::Tip(_))), "known words are not introduced again");
    }

    #[test]
    fn bottles_alone_bring_every_word_of_the_course() {
        let direction = Direction::DEFAULT;
        let mut journey = Journey::default();
        let mut rounds = 0;
        while journey.words() < a1().words().count() {
            let round = with_maker(direction, &journey, rounds, |m| m.adrift());
            assert!((8..=10).contains(&round.tasks.len()), "round {rounds}: {}", round.tasks.len());
            assert!(!round.meet.is_empty(), "round {rounds} brings nothing new");
            for (i, task) in round.tasks.iter().enumerate() {
                sound(task, direction, &format!("round {rounds} task {i}"));
                let Task::Pick { word, target, .. } = task else { panic!("{task:?}") };
                let before = round.tasks[..i].iter().any(|t| t.keys() == task.keys());
                assert!(journey.knows(&word.id) || before == *target, "{}: meaning first, then spelling", word.id);
            }
            for key in round.tasks.iter().flat_map(Task::keys) {
                journey.learn(&key, Grade::Good, now(1));
            }
            rounds += 1;
        }
        assert!(rounds < 220, "{rounds}");
        for direction in Direction::all() {
            let round = with_maker(direction, &Journey::default(), 3, |m| m.adrift());
            round.tasks.iter().for_each(|t| sound(t, direction, &direction.key()));
        }
        let after = with_maker(direction, &journey, 1, |m| m.adrift());
        assert!(after.meet.is_empty() && after.tasks.len() == 10);
    }

    #[test]
    fn pieces_do_not_give_the_order_away() {
        assert_eq!(pieces("Hello! Who are you?"), ["hello", "who", "are", "you"]);
        assert_eq!(pieces("I'm Lia."), ["I'm", "Lia"]);
        assert_eq!(pieces("¿Qué es? ¡Es un cangrejo!"), ["qué", "es", "es", "un", "cangrejo"]);
        assert_eq!(pieces("Marta's boat"), ["Marta's", "boat"]);
    }

    #[test]
    fn a_round_books_its_points() {
        let mut save = crate::progress::Save::default();
        let report = save.finish_round(&Tally { right: 14, combo: 6, ..Tally::default() }, true, now(1));
        assert_eq!(report.points.total(), 140 + 12 + 20 + 30);
    }
}
