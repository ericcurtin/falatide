// SPDX-License-Identifier: Apache-2.0
//! Turns the course and the player's memory into the tasks of one round.

use crate::{
    answer,
    content::{a1, blank, is_new, Course, Hint, Kind, Line, Notice, Order, Skill, Talk, Text, Word},
    forms::{shows, shows_as_it_is},
    fsrs::Grade,
    kept::Kept,
    mix::{arrange, is_own, kind, too_many, Kind as Way},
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
const OLD: (usize, usize) = (7, 4);
/// Sentences in a stage that is about them.
const LINES: usize = 9;
/// Puzzles of the crab in a stage that is about them.
const ODD: usize = 9;
/// Orders at the counter.
const ORDERS: usize = 13;
/// So many tasks of another kind are added at the most where one kind would come too often in a row.
const MORE: usize = 4;
/// A stage with fewer tasks gets more sentences.
const SHORT: usize = 10;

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

    /// A stage of a stop. Now and then the draw leaves too much of one kind in a row, and then it is dealt again.
    pub fn stage(&mut self, at: usize, stage: usize) -> Round {
        const TIMES: usize = 4;
        let mut round = self.deal(at, stage);
        for _ in 0..TIMES {
            // The very first round is made to be simple.
            if at + stage == 0 || too_many(&round.tasks).is_none() {
                break;
            }
            round = self.deal(at, stage);
        }
        round
    }

    fn deal(&mut self, at: usize, stage: usize) -> Round {
        let stop = &self.stops[at];
        let game = stop.games()[stage];
        let fresh: Vec<&'static Word> = stop.new_words(stage).to_vec();
        let mut meet = Vec::new();
        for word in fresh.iter().filter(|w| !self.journey.knows(&w.id)) {
            meet.push(Meet::Word { word, line: self.example(stop, word) });
        }
        let cards = stop.cards(stage, self.direction);
        meet.extend(cards.iter().map(|(point, _)| Meet::Tip(point)));
        let is_first = at == 0 && stage == 0 && self.journey.is_fresh();
        let mut talk = None;
        // One task for each new word, and the others.
        let (first, mut rest) = match game {
            Game::Catch if is_first => (vec![], self.beginning(stop, &fresh)),
            Game::Catch => self.catch(stop, stage, &fresh, at),
            Game::Lookout => self.lookout(&fresh, at),
            Game::Odd => self.odd(&fresh, at, stage),
            Game::Causeway => self.causeway(stop, stage, &fresh, LINES),
            Game::Counter => self.counter(stop, &fresh, at),
            Game::Echo => (vec![], self.echo(stop)),
            Game::Letter => (vec![], self.letter(stop)),
            Game::Checkpoint => (vec![], self.checkpoint(stop, at)),
            Game::Talk => {
                let unit = self.rng.pick(&stop.units).copied().unwrap_or(stop.units[0]);
                talk = Some((unit.id.as_str(), &unit.talk));
                (vec![], vec![])
            }
            Game::HighTide | Game::Exam => (vec![], vec![]),
        };
        // The contrast course can be short of new words, but not of sentences that differ. A card about none of the
        // words brings a sentence that shows what it explains.
        for (point, _) in cards.iter().filter(|(_, words)| words.is_empty()) {
            let mut lines = stop.shown(point, self.direction);
            lines.retain(|l| stop.ready(l) <= stage);
            let there = |t: &Task| matches!(t, Task::Build { line, .. } if lines.contains(line));
            if let (false, Some(line)) = (rest.iter().any(there), self.rng.pick(&lines).copied()) {
                let task = self.build(line);
                rest.push(task);
            }
        }
        if stage < 4 && first.len() + rest.len() < SHORT {
            // Not more of them than of its own game.
            let own = first.iter().chain(&rest).filter(|t| is_own(game, t)).count() * 2;
            let there = first.len() + rest.len();
            let room = if game == Game::Causeway { SHORT } else { own.min(SHORT) };
            let mut more = self.causeway(stop, stage, &[], room.saturating_sub(there)).1;
            // Nothing asks for a word that nobody has shown.
            more.retain(|t| !matches!(t, Task::Build { line, .. } if stop.ready(line) > stage));
            more.retain(|t| first.iter().chain(&rest).all(|o| o.keys() != t.keys()));
            rest.extend(more);
        }
        // Old words between the new ones, and a few where lines are said and letters are written. Most of a stage is
        // what its name says, so they come in its own game where they can, and else only as far as there is room.
        let old = match game {
            _ if stage < 4 => OLD.0,
            Game::Echo | Game::Letter => OLD.1,
            _ => 0,
        };
        if old > 0 {
            let own = |t: &&Task| is_own(game, t);
            let mut room = first.iter().chain(&rest).filter(own).count() * 2;
            room = room.saturating_sub(first.len() + rest.len());
            for word in self.due(at, old) {
                let task = self.again(word, game, at, stage, &rest);
                if is_own(game, &task) {
                    room += 1;
                } else if room > 0 {
                    room -= 1;
                } else {
                    // One more of its own game makes room for it, or it would wait and there were more rounds of old
                    // words.
                    let Some(more) = self.more(word, game, at, stage, &rest) else { continue };
                    rest.push(more);
                }
                rest.push(task);
            }
        }
        if is_first {
            let tasks = rest;
            return Round { game, at: Some((stop.id, stage)), meet, tasks, talk };
        }
        let mut tasks = arrange(game, first.clone(), &fresh, rest.clone());
        for _ in 0..MORE {
            let Some(many) = too_many(&tasks) else { break };
            let Some(task) = self.other(many, stop, at, stage, &fresh, &tasks) else { break };
            rest.push(task);
            tasks = arrange(game, first.clone(), &fresh, rest.clone());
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
        let (mut tasks, twice) = self.twice(&fresh, at);
        tasks.extend(twice);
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
        let tasks = arrange(Game::HighTide, vec![], &[], tasks);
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

    /// First hear each word and find its meaning, in the order of the course. Then hear it and find its spelling.
    fn twice(&mut self, fresh: &[&'static Word], at: usize) -> (Vec<Task>, Vec<Task>) {
        let first = fresh.iter().map(|w| self.hear(w, at, false)).collect();
        let mut words = fresh.to_vec();
        self.rng.shuffle(&mut words);
        (first, words.iter().map(|w| self.hear(w, at, true)).collect())
    }

    /// Hear a word and choose from any words, by their meaning or by their spelling.
    fn hear(&mut self, word: &'static Word, at: usize, target: bool) -> Task {
        let options = self.options(word, at, 4, false);
        let right = options.iter().position(|w| w.id == word.id).unwrap_or(0);
        Task::Pick { word, cue: Cue::Hear(word.id.clone()), options, right, target }
    }

    /// The very first round is short: after four words these four are told apart, some of the others come twice, and
    /// what it ends with is a whole sentence of words that were just learned.
    fn beginning(&mut self, stop: &Stop, fresh: &[&'static Word]) -> Vec<Task> {
        const FOUR: usize = 4;
        let mut out: Vec<Task> = Vec::new();
        let mut spare = SHORT.saturating_sub(fresh.len() + 1);
        for (i, word) in fresh.iter().enumerate() {
            out.push(self.hear(word, 0, false));
            // After the fourth word, and then after every second one.
            if spare == 0 || i + 1 < FOUR || !(i + 1 - FOUR).is_multiple_of(2) {
                continue;
            }
            let mut few = fresh[i + 1 - FOUR..=i].to_vec();
            self.rng.shuffle(&mut few);
            let unlike = (0..FOUR).all(|a| (0..a).all(|b| !clash(few[a], few[b], self.direction)));
            let right = self.rng.below(FOUR);
            let word = few[right];
            out.push(if unlike {
                Task::Pick { word, cue: Cue::Hear(word.id.clone()), options: few, right, target: true }
            } else {
                self.hear(word, 0, true)
            });
            spare -= 1;
        }
        let ready = |l: &&Line| l.uses.iter().all(|u| fresh.iter().any(|w| w.id == *u));
        let long = |l: &Line| pieces(l.text().get(self.to())).len();
        let lines = stop.lines.iter().copied().filter(|l| ready(l) && stop.ready(l) == 0 && long(l) >= 2);
        if let Some(line) = lines.min_by_key(|l| long(l)) {
            // What misleads is among the new words too.
            let used: BTreeSet<String> = line.text().all(self.to()).flat_map(answer::words).collect();
            let mut all = pieces(line.text().get(self.to()));
            let count = all.len() + 2;
            let mut others: Vec<String> = fresh.iter().flat_map(|w| pieces(w.text().get(self.to()))).collect();
            self.rng.shuffle(&mut others);
            for piece in others {
                if all.len() < count && !all.contains(&piece) && !answer::words(&piece).iter().any(|w| used.contains(w))
                {
                    all.push(piece);
                }
            }
            self.rng.shuffle(&mut all);
            out.push(Task::Build { line, pieces: all });
        }
        out
    }

    /// Something of another kind than there is too much of: a new or a known word once more in another way, or a
    /// sentence.
    fn other(
        &mut self,
        many: Way,
        stop: &Stop,
        at: usize,
        stage: usize,
        fresh: &[&'static Word],
        there: &[Task],
    ) -> Option<Task> {
        let (met, pool) = (self.met(at, stage), self.beside(at, stage));
        let mut words = fresh.to_vec();
        self.rng.shuffle(&mut words);
        words.truncate(3);
        let mut known: Vec<_> = met.iter().copied().filter(|w| !fresh.contains(w)).collect();
        self.rng.shuffle(&mut known);
        let before: Vec<_> = pool.iter().copied().filter(|w| !fresh.contains(w)).collect();
        // Something known is ready at any time.
        words.splice(0..0, known.into_iter().take(12));
        let is_new = |t: &Task| there.iter().all(|o| o.keys() != t.keys());
        if many != Way::Odd {
            for word in &words {
                if let Some(task) = self.odd_one(word, &before).filter(is_new) {
                    return Some(task);
                }
            }
        }
        if many != Way::Pick {
            let word = *words.first()?;
            return Some(self.hear(word, at, true));
        }
        let mut lines = self.rested(stop);
        lines.retain(|l| stop.ready(l) <= stage && pieces(l.text().get(self.to())).len() >= 2);
        lines.into_iter().map(|l| self.build(l)).find(is_new)
    }

    /// Each new word twice: found by its meaning, and then by its spelling or in some other way, so that it is not all
    /// the same.
    fn catch(&mut self, stop: &Stop, stage: usize, fresh: &[&'static Word], at: usize) -> (Vec<Task>, Vec<Task>) {
        const OTHERS: usize = 3;
        let (first, mut rest) = self.twice(fresh, at);
        let pool = self.beside(at, stage);
        let mut others = 0;
        let lines: Vec<&'static Line> = stop.lines.iter().copied().filter(|l| stop.ready(l) <= stage).collect();
        // Every second of the new words, from the first on, so that something else is ready soon.
        for word in fresh.iter().copied().step_by(2) {
            if others == OTHERS.min(fresh.len() / 2) {
                break;
            }
            let Some(task) = rest.iter_mut().find(|t| t.keys().contains(&word.id)) else { continue };
            let with = lines.iter().copied().filter(|l| l.uses.contains(&word.id));
            let with: Vec<_> = with.filter(|l| pieces(l.text().get(self.to())).len() >= 2).collect();
            let other = match word.drawn {
                true => Some(self.find(word, at)),
                false => {
                    let at = fresh.iter().position(|w| w.id == word.id).unwrap_or(0);
                    let before: Vec<_> = pool.iter().copied().filter(|w| !fresh[at..].contains(w)).collect();
                    self.odd_one(word, &before)
                }
            };
            let other = other.or_else(|| self.rng.pick(&with).copied().map(|l| self.build(l)));
            if let Some(other) = other {
                (*task, others) = (other, others + 1);
            }
        }
        (first, rest)
    }

    fn lookout(&mut self, fresh: &[&'static Word], at: usize) -> (Vec<Task>, Vec<Task>) {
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
        (words, finds)
    }

    /// A word that comes again, in the game of the stage where it can be asked that way.
    fn again(&mut self, word: &'static Word, game: Game, at: usize, stage: usize, there: &[Task]) -> Task {
        let hears = self.hears(word);
        let own = match game {
            Game::Lookout if hears && word.drawn => Some(self.find(word, at)),
            Game::Odd if hears => {
                let pool = self.beside(at, stage);
                self.odd_one(word, &pool)
            }
            Game::Causeway if !hears => self.line_with(word).map(|line| self.build(line)),
            Game::Counter if hears && word.drawn => {
                let mut orders: Vec<&'static Order> =
                    self.stops[..=at].iter().flat_map(|s| s.units.iter()).flat_map(|u| &u.orders).collect();
                let is_there =
                    |o: &Order| there.iter().any(|t| matches!(t, Task::Serve { order, .. } if order.id == o.id));
                orders.retain(|o| o.items.iter().any(|i| i.word == word.id) && !is_there(o));
                self.rng.pick(&orders).copied().map(|o| self.serve(o, at))
            }
            _ => None,
        };
        let is_new = |t: &Task| {
            there.iter().all(|o| o.sentence(self.to()).is_none() || o.sentence(self.to()) != t.sentence(self.to()))
        };
        match own {
            Some(task) if is_new(&task) => task,
            _ => self.pick(word, at, hears),
        }
    }

    /// One more task of the game of a stage, with this word in it if there is one.
    fn more(&mut self, word: &'static Word, game: Game, at: usize, stage: usize, there: &[Task]) -> Option<Task> {
        let task = match game {
            Game::Causeway => self.line_with(word).map(|line| self.build(line)),
            Game::Odd => {
                let (mut known, pool) = (self.met(at, stage), self.beside(at, stage));
                self.rng.shuffle(&mut known);
                known.into_iter().filter(|w| self.journey.knows(&w.id)).find_map(|w| self.odd_one(w, &pool))
            }
            Game::Counter => {
                let orders: Vec<&'static Order> =
                    self.stops[..=at].iter().flat_map(|s| s.units.iter()).flat_map(|u| &u.orders).collect();
                self.rng.pick(&orders).copied().map(|o| self.serve(o, at))
            }
            _ => None,
        };
        let said = |t: &Task| t.sentence(self.to());
        let is_new = |t: &Task| {
            let same = |o: &Task| match (o, t) {
                (Task::Serve { order: a, .. }, Task::Serve { order: b, .. }) => a.id == b.id,
                _ => said(t).is_some() && said(o) == said(t),
            };
            !there.iter().any(same)
        };
        task.filter(is_new)
    }

    /// Everything that has come up by the end of a stage.
    fn met(&self, at: usize, stage: usize) -> Vec<&'static Word> {
        let all = self.stops[..=at].iter().flat_map(|s| s.words.iter().copied());
        all.filter(|w| self.has_met(w, at, stage)).collect()
    }

    /// What may lie beside a word that is asked for. Between the two kinds of Portuguese the words that are the same are
    /// no news, but everybody understands them.
    fn beside(&self, at: usize, stage: usize) -> Vec<&'static Word> {
        let mut out = self.met(at, stage);
        if self.direction.is_contrast() {
            let new = |w: &Word| self.stops.iter().any(|s| s.words.iter().any(|n| n.id == w.id));
            let all = self.stops[..=at].iter().flat_map(|s| s.units.iter()).flat_map(|u| &u.words);
            out.extend(all.filter(|w| !new(w)));
        }
        out
    }

    /// The crab's word once more, among others than in the puzzle that was missed. Only what was met is there: `seen` are
    /// the tasks so far, and `all` those of the whole round.
    pub(crate) fn odd_again(&mut self, word: &'static Word, seen: &[&Task], all: &[Task]) -> Option<Task> {
        let shown = seen.iter().filter_map(|t| company(t)).flatten().copied();
        let known = self.stops.iter().flat_map(|s| &s.units).flat_map(|u| &u.words);
        let mut pool: Vec<&'static Word> = known.filter(|w| self.journey.knows(&w.id)).chain(shown).collect();
        pool.sort_by(|a, b| a.id.cmp(&b.id));
        pool.dedup_by(|a, b| a.id == b.id);
        let there: Vec<_> = all.iter().filter_map(company).collect();
        self.odd_unlike(word, &pool, &there)
    }

    /// A puzzle of the crab with other company than those that are `there`, as far as there is any.
    fn odd_unlike(&mut self, word: &'static Word, pool: &[&'static Word], there: &[&[&'static Word]]) -> Option<Task> {
        const TRIES: usize = 6;
        let alike = |task: &Task| {
            let Task::Odd { options, .. } = task else { return 0 };
            let others = |all: &[&'static Word]| {
                let same = |w: &&&Word| w.id != word.id && all.iter().any(|o| o.id == w.id);
                options.iter().filter(same).count()
            };
            there.iter().map(|all| others(all)).max().unwrap_or(0)
        };
        (0..TRIES).filter_map(|_| self.odd_one(word, pool)).min_by_key(alike)
    }

    /// A word among three that belong together and that it does not belong to.
    fn odd_one(&mut self, word: &'static Word, pool: &[&'static Word]) -> Option<Task> {
        let own = word.group.as_deref()?;
        let mut groups: Vec<&str> = Vec::new();
        for group in pool.iter().filter_map(|w| w.group.as_deref()) {
            if group != own && !groups.contains(&group) {
                groups.push(group);
            }
        }
        let of = |g: &str| {
            let all = pool.iter().copied().filter(|w| w.group.as_deref() == Some(g));
            all.filter(|w| is_odd_among(word, w)).collect::<Vec<_>>()
        };
        groups.retain(|g| three(word, of(g)).is_some());
        let drawn = |words: Vec<&'static Word>| words.into_iter().filter(|w| w.drawn).collect::<Vec<_>>();
        // Four things to handle are better than four words, where there are enough of them.
        let things: Vec<&str> = groups.iter().copied().filter(|g| three(word, drawn(of(g))).is_some()).collect();
        let shown = word.drawn && !things.is_empty() && self.rng.below(4) > 0;
        let group = *self.rng.pick(if shown { &things } else { &groups })?;
        let mut options = if shown { drawn(of(group)) } else { of(group) };
        self.rng.shuffle(&mut options);
        let mut options = three(word, options)?;
        let right = self.rng.below(4);
        options.insert(right, word);
        Some(Task::Odd { options, right })
    }

    fn odd(&mut self, fresh: &[&'static Word], at: usize, stage: usize) -> (Vec<Task>, Vec<Task>) {
        let mut words: Vec<Task> = fresh.iter().map(|word| self.pick(word, at, true)).collect();
        let (met, pool) = (self.met(at, stage), self.beside(at, stage));
        let most = ODD.max(fresh.len());
        let mut tasks: Vec<Task> = Vec::new();
        // One with what is known and the first new words, so that the game begins soon.
        let is_later = |w: &Word| fresh.iter().skip(2).any(|f| f.id == w.id);
        let soon: Vec<_> = pool.iter().copied().filter(|w| !is_later(w)).collect();
        let mut turn: Vec<&'static Word> = fresh.iter().copied().take(2).collect();
        let mut others: Vec<&'static Word> =
            met.iter().copied().filter(|w| !is_later(w)).filter(|w| !turn.contains(w)).collect();
        self.rng.shuffle(&mut others);
        turn.extend(others);
        let early = turn.into_iter().find_map(|w| self.odd_one(w, &soon));
        tasks.extend(early);
        // Then the new words, and what was met before.
        let mut new = fresh.to_vec();
        self.rng.shuffle(&mut new);
        let mut known: Vec<_> = met.iter().copied().filter(|w| !fresh.contains(w)).collect();
        self.rng.shuffle(&mut known);
        for word in new.into_iter().chain(known) {
            if tasks.len() >= most {
                break;
            }
            let there = |t: &Task| t.keys().contains(&word.id);
            if !tasks.iter().any(there) {
                let there: Vec<&[&'static Word]> = tasks.iter().filter_map(company).collect();
                let task = self.odd_unlike(word, &pool, &there);
                tasks.extend(task);
            }
        }
        // Too few of them: some of the new words are shown and then found by the crab at once.
        for (i, word) in fresh.iter().enumerate() {
            if tasks.len() + words.iter().filter(|t| kind(t) == Way::Odd).count() * 2 > words.len() {
                break;
            }
            let before: Vec<_> = pool.iter().copied().filter(|w| !fresh[i..].contains(w)).collect();
            let there: Vec<&[&'static Word]> = tasks.iter().chain(&words).filter_map(company).collect();
            if let Some(task) = self.odd_unlike(word, &before, &there) {
                words[i] = task;
            }
        }
        (words, tasks)
    }

    /// Whether a word has come up by the end of `stage` at stop `at`.
    fn has_met(&self, word: &Word, at: usize, stage: usize) -> bool {
        let here = &self.stops[at];
        let new = (0..=stage.min(3)).any(|s| here.new_words(s).iter().any(|w| w.id == word.id));
        new || self.journey.knows(&word.id) || self.stops[..at].iter().any(|s| s.words.iter().any(|w| w.id == word.id))
    }

    fn causeway(&mut self, stop: &Stop, stage: usize, fresh: &[&'static Word], n: usize) -> (Vec<Task>, Vec<Task>) {
        let at = self.stops.iter().position(|s| s.id == stop.id).unwrap_or(0);
        let words: Vec<Task> = fresh.iter().map(|word| self.pick(word, at, true)).collect();
        let mut lines = stop.lines.clone();
        self.rng.shuffle(&mut lines);
        lines.retain(|l| stop.ready(l) <= stage && pieces(l.text().get(self.to())).len() >= 2);
        // Lines without unmet words first, then those with today's words; short before long.
        let unmet = |l: &Line| {
            let new = |id: &String| stop.words.iter().any(|w| w.id == *id && !self.has_met(w, at, stage));
            l.uses.iter().filter(|id| new(id)).count()
        };
        let today = |l: &Line| l.uses.iter().any(|u| fresh.iter().any(|w| w.id == **u));
        // A grammar point that nobody has practised yet does not wait for luck.
        let practised = |l: &Line| l.point.as_ref().is_none_or(|p| self.journey.knows(&format!("#{p}")));
        lines.sort_by_key(|l| (unmet(l), self.times(l), practised(l), !today(l)));
        lines.truncate(n);
        // One that needs no more than the first two new words, so that the game begins soon.
        let soon = |l: &Line| !l.uses.iter().any(|u| fresh.iter().skip(2).any(|w| w.id == *u));
        if !fresh.is_empty() && !lines.iter().any(|l| unmet(l) == 0 && soon(l)) {
            let here = stop.lines.iter().copied().filter(|l| stop.ready(l) <= stage && unmet(l) == 0 && soon(l));
            let before = self.stops[..at].iter().rev().flat_map(|s| s.lines.iter().copied());
            let long = |l: &&Line| pieces(l.text().get(self.to())).len() >= 2;
            lines.extend(here.chain(before).find(long));
        }
        lines.sort_by_key(|l| pieces(l.text().get(self.to())).len());
        let mut builds: Vec<Task> = Vec::new();
        for line in lines {
            builds.push(self.build(line));
        }
        (words, builds)
    }

    fn counter(&mut self, stop: &Stop, fresh: &[&'static Word], at: usize) -> (Vec<Task>, Vec<Task>) {
        let words: Vec<Task> = fresh.iter().map(|word| self.pick(word, at, true)).collect();
        let mut tasks: Vec<Task> = Vec::new();
        let mut orders: Vec<&'static Order> = stop.units.iter().flat_map(|u| &u.orders).collect();
        if let Some(first) = self.stops.iter().position(|s| s.id == stop.id) {
            let mut earlier: Vec<_> =
                self.stops[..first].iter().flat_map(|s| s.units.iter()).flat_map(|u| &u.orders).collect();
            self.rng.shuffle(&mut earlier);
            let more = (fresh.len() + 1).saturating_sub(orders.len()).max(3);
            self.rng.shuffle(&mut orders);
            orders.truncate(ORDERS);
            orders.extend(earlier.into_iter().take(more.min((ORDERS + 1).saturating_sub(orders.len()))));
        }
        orders.sort_by_key(|o| o.items.iter().map(|i| u32::from(i.count)).sum::<u32>());
        // The first counter has no earlier orders, so somebody asks for the same once more.
        let missing = fresh.len().saturating_sub(orders.len());
        orders.extend_from_within(..missing.min(orders.len()));
        for order in orders {
            tasks.push(self.serve(order, at));
        }
        (words, tasks)
    }

    /// An order with what is asked for on the shelf, among things that are like it.
    fn serve(&mut self, order: &'static Order, at: usize) -> Task {
        let things: Vec<&'static Word> = self.course.words().filter(|w| w.drawn).collect();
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
        Task::Serve { order, shelf }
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
            tasks.push(self.serve(order, at));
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
const KIN: [&[&str]; 84] = [
    &["animal", "food"],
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
    &["greeting", "talking", "contact", "party"],
    &["polite", "talking", "contact", "party"],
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
    &["how", "talk", "mind"],
    &["contact", "talking", "tale"],
    &["contact", "lamp-room"],
    &["position", "looks"],
    // A form asks for the street and the country.
    &["details", "map"],
    // Big, small and few are sizes, and then hot is the odd one.
    &["size-heat", "how-many"],
    // Whoever eats out pays.
    &["meal", "money", "paying"],
    // See you soon, good night.
    &["greeting", "time", "part-of-day"],
    // Signs stand in the street and at the station too.
    &["door", "map", "direction", "way", "movement", "happen", "travel-place", "trip"],
    &["clothes", "body", "face"],
    // Boots and shirts: a team wears them.
    &["clothes", "sport"],
    &["time", "part-of-day", "weekday", "month", "season", "form"],
    // The night has a moon, a star and a light.
    &["time", "part-of-day", "past", "sky", "lamp-room", "tale"],
    // Maybe, soon, sometimes.
    &["time", "how-often", "past", "mind"],
    // Never, nobody, nothing.
    &["how-often", "how-many", "all"],
    // Lunch is at noon.
    &["meal", "time", "part-of-day", "morning-routine"],
    &["meal", "dishes", "party"],
    &["job", "shopping"],
    // `Fresco` is cool.
    &["state", "size-heat", "season", "weather"],
    // Near, far and long are distances, and then left is the odd one.
    &["size-heat", "looks", "direction"],
    // A hotel has rooms, and a home can have an office.
    &["room", "trip", "workplace"],
    &["furniture", "trip"],
    // Books, letters, films and songs tell stories.
    &["tale", "school-thing", "papers", "writing", "media", "music", "post", "talk"],
    // A gift comes in a box.
    &["packing", "tale", "lamp-room"],
    &["packing", "furniture"],
    // The cinema.
    &["building", "media", "party"],
    &["sport", "media", "party"],
    &["contact", "talk"],
    &["feel", "polite"],
    // `Esperar` is to wait too.
    &["feel", "way"],
    &["feel", "party", "tale", "free-time-verb"],
    &["feeling", "party"],
    // A form asks for the country.
    &["form", "country", "map", "trip"],
    &["form", "party"],
    // Forbidden, possible.
    &["door", "how"],
    &["door", "papers"],
    // `Farol` is a headlight, and `vela` a sail.
    &["vehicle", "lamp-room", "party"],
    &["party", "trip", "sky"],
    &["party", "furniture"],
    // Look for, find, forget. Look for, find, buy.
    &["way", "mind", "paying"],
    // Turn, turn on.
    &["way", "lamp-room", "happen"],
    &["free-time-verb", "writing"],
    // `Todo mundo` is everyone.
    &["sky", "all"],
    &["details", "trip"],
    // Nobody is sorted by colour.
    &["colour", "people", "family"],
    &["fruit", "land"],
    // `Baixo` and `bajo` are a bass.
    &["looks", "music"],
];

/// A word of the first group belongs to the second as well, but not the other way round: "good morning" is polite, and
/// "please" is no greeting. `O português` is a man too, but "he" is no language.
const WITHIN: [(&str, &str); 2] = [("greeting", "polite"), ("language", "people")];

/// Single words that somebody could count among another group too, in at least one language, while the rest of their
/// group is clear: `caixa` is where one pays, `concha` a ladle, `estação` a season, `entrada` a starter and a ticket,
/// a date is a fruit, and matches are played.
const ALSO: [(&str, &[&str]); 64] = [
    ("polite", &["welcome", "nice-to-meet-you", "nothing", "kind", "nice"]),
    ("shore", &["water", "restaurant", "bottle", "candle"]),
    ("map", &["water", "world", "coffee", "lost"]),
    ("people", &["one", "village", "surname", "team", "hero", "star", "love"]),
    ("family", &["surname", "hero", "love"]),
    ("job", &["hero", "star", "team"]),
    ("animal", &["farmer"]),
    ("number", &["bedroom", "to-tell"]),
    ("amount", &["bedroom"]),
    ("country", &["harbour", "world"]),
    ("direction", &["address", "lost", "back", "last"]),
    ("way", &["address", "lost"]),
    ("position", &["back", "last"]),
    ("door", &["welcome", "between", "tall", "password"]),
    ("home", &["address", "clock"]),
    ("building", &["address", "coffee"]),
    ("workplace", &["coffee", "team", "signature"]),
    ("trip", &["coffee", "bag", "mobile"]),
    ("travel-place", &["passport", "bag", "restaurant"]),
    ("vehicle", &["passport", "horse", "sign"]),
    ("sport", &["juice", "basket", "cup", "half", "card", "bicycle", "horse", "matches", "reservation"]),
    ("music", &["piece", "rope", "star"]),
    ("media", &["star", "artist", "sign", "platform", "station"]),
    ("post", &["cloud", "card", "office", "post-office", "platform", "sign", "to-turn-off"]),
    ("tale", &["card"]),
    ("form", &["card", "sign"]),
    ("party", &["card", "parcel", "platform", "bottle"]),
    ("clothes", &["bag", "clock"]),
    ("furniture", &["telephone"]),
    ("school-thing", &["table", "bag", "library", "to-turn-off"]),
    ("papers", &["card", "packet"]),
    ("contact", &["telephone", "post-office", "to-play-music", "to-sing", "date"]),
    ("talking", &["to-sing"]),
    ("details", &["post-office"]),
    ("dishes", &["shell", "glasses"]),
    ("drink", &["glasses", "harbour"]),
    ("food", &["date", "cook", "entrance", "language"]),
    ("fruit", &["date"]),
    ("meal", &["cook", "entrance", "date"]),
    ("money", &["box", "bag", "bank", "to-win", "entrance"]),
    ("paying", &["box", "bank", "entrance"]),
    ("colour", &["coffee", "wine", "chocolate", "olive", "light"]),
    ("size-heat", &["half", "light"]),
    ("how", &["light", "soon"]),
    ("looks", &["light", "age"]),
    ("character", &["still", "false"]),
    ("feeling", &["sorry", "still", "surprise"]),
    ("time", &["ready", "sock"]),
    ("part-of-day", &["sock"]),
    ("season", &["station"]),
    ("month", &["station"]),
    ("land", &["water", "pink", "skirt", "ship"]),
    ("weather", &["water", "station"]),
    ("happen", &["change"]),
    ("how-many", &["alone", "elderly"]),
    ("all", &["alone"]),
    ("talk", &["right"]),
    ("illness", &["cheers"]),
    ("face", &["view"]),
    ("body", &["view"]),
    ("mind", &["to-wake-up"]),
    ("feel", &["date"]),
    ("shopping", &["open", "closed", "gift"]),
    ("lamp-room", &["television"]),
];

/// The four words of a puzzle of the crab.
fn company(task: &Task) -> Option<&[&'static Word]> {
    if let Task::Odd { options, .. } = task {
        Some(options)
    } else {
        None
    }
}

/// The first three that can lie beside the crab's word. When two of them are verbs as it is and one is not, that one is
/// the odd one just as well.
fn three(odd: &Word, words: Vec<&'static Word>) -> Option<Vec<&'static Word>> {
    let (mut like, mut unlike): (Vec<_>, Vec<_>) = words.iter().copied().partition(|w| w.kind == odd.kind);
    let count = words.iter().take(3).filter(|w| w.kind == odd.kind).count();
    let out = match count {
        2 if like.len() >= 3 => like.drain(..3).collect(),
        2 => like.drain(..1).chain(unlike.drain(..2.min(unlike.len()))).collect(),
        _ => words.into_iter().take(3).collect::<Vec<_>>(),
    };
    (out.len() == 3).then_some(out)
}

/// Whether nobody can say that the crab's word belongs to `other`, one of the three beside it, just as well.
pub fn is_odd_among(odd: &Word, other: &Word) -> bool {
    let (Some(own), Some(group)) = (odd.group.as_deref(), other.group.as_deref()) else { return false };
    let also =
        |word: &Word, group: &str| ALSO.iter().any(|(g, words)| *g == group && words.contains(&word.id.as_str()));
    own != group && !are_kin(own, group) && !WITHIN.contains(&(own, group)) && !also(odd, group) && !also(other, own)
}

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
