// SPDX-License-Identifier: Apache-2.0
//! The exam of a level: how many tasks each can-do has in it, how they are drawn, and what is enough to pass.
//! `docs/rules.md` says why.

use crate::{
    answer::{self, Verdict},
    content::{blank, Course, Kind, Letter, Line, Notice, Skill, Text, Word},
    path::Game,
    round::{pieces, Maker, Round, Task},
    Direction,
};
use std::collections::BTreeSet;

/// The parts of the exam, in their order. Speaking is judged by the player and does not count.
pub const PARTS: [Skill; 5] = [Skill::Listening, Skill::Reading, Skill::Interaction, Skill::Writing, Skill::Speaking];
/// So many of each skill have to be right, out of so many. In all it is [`crate::path::PASS`].
pub const NEED_EACH: (u32, u32) = (7, 12);

/// How a can-do is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A question on something that is heard.
    Heard,
    Order,
    /// A question on something to read.
    Read,
    Reply,
    /// Pieces of a sentence to put in order.
    Build,
    /// A missing word in a letter or form.
    Gap,
    /// A whole sentence to type.
    Sentence,
    Say,
}

/// What every exam asks for a can-do.
pub struct Share {
    pub can: &'static str,
    pub way: Way,
    pub count: usize,
    /// How many of these are met nowhere but in the exam.
    pub only_here: usize,
}

const fn share(can: &'static str, way: Way, count: usize, only_here: usize) -> Share {
    Share { can, way, count, only_here }
}

/// The A1 exam: twelve tasks for each skill that counts, and one for each can-do of speaking.
pub const A1: [Share; 25] = [
    share("L1", Way::Heard, 4, 2),
    share("L2", Way::Heard, 2, 1),
    share("L3", Way::Order, 2, 0),
    share("L3", Way::Heard, 1, 0),
    share("L4", Way::Heard, 3, 0),
    share("R1", Way::Read, 3, 0),
    share("R2", Way::Read, 3, 0),
    share("R3", Way::Read, 3, 0),
    share("R4", Way::Read, 3, 2),
    share("I2", Way::Reply, 1, 1),
    share("I2", Way::Build, 1, 0),
    share("I3", Way::Reply, 1, 1),
    share("I3", Way::Build, 1, 0),
    share("I6", Way::Reply, 1, 1),
    share("I6", Way::Build, 1, 0),
    share("W1", Way::Gap, 3, 2),
    share("W2", Way::Gap, 3, 0),
    share("W3", Way::Gap, 1, 0),
    share("W3", Way::Sentence, 2, 2),
    share("W4", Way::Gap, 2, 0),
    share("W4", Way::Sentence, 1, 1),
    share("S1", Way::Say, 1, 0),
    share("S2", Way::Say, 1, 0),
    share("S3", Way::Say, 1, 0),
    share("S4", Way::Say, 1, 0),
];
/// These have one task each: half of them, others each time, as a reply and half in pieces.
pub const EITHER: [&str; 6] = ["I1", "I4", "I5", "I7", "I8", "I9"];
/// The player reads this one aloud and does not say it from its meaning.
pub const ALOUD: &str = "S5";

/// One thing that the exam can ask.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Item {
    Notice(&'static Notice),
    Order(&'static crate::content::Order),
    Reply(&'static crate::content::Reply),
    Line(&'static Line),
    Gap(&'static Text),
    Word(&'static Word),
}

/// All that may be asked for a can-do in one way: what the course has as well, and what comes only here.
pub(crate) fn pool(course: &'static Course, direction: Direction, can: &str, way: Way) -> [Vec<Item>; 2] {
    let first = |all: &[String]| all.first().is_some_and(|c| c == can);
    let notices = |all: &'static [Notice], heard: bool| {
        let fits = move |n: &&Notice| n.heard == heard && first(&n.can);
        all.iter().filter(fits).map(Item::Notice).collect::<Vec<_>>()
    };
    let both = |heard: bool| {
        let own = course.units.iter().flat_map(|u| notices(&u.notices, heard)).collect();
        [own, notices(&course.exam.notices, heard)]
    };
    let lines = |fits: &dyn Fn(&Line) -> bool| {
        let all = course.lines().filter(|l| l.can.iter().any(|c| c == can) && fits(l));
        all.map(Item::Line).collect::<Vec<_>>()
    };
    let gaps =
        |letter: &'static Letter| letter.lines.iter().filter(|_| first(&letter.can)).map(Item::Gap).collect::<Vec<_>>();
    match way {
        Way::Heard => both(true),
        Way::Read => both(false),
        Way::Order => {
            let all = course.units.iter().flat_map(|u| &u.orders).filter(|o| first(&o.can));
            [all.map(Item::Order).collect(), Vec::new()]
        }
        Way::Reply => {
            let all = course.exam.replies.iter().filter(|r| first(&r.can));
            [Vec::new(), all.map(Item::Reply).collect()]
        }
        Way::Build => [lines(&|l| pieces(l.text().get(direction.to())).len() >= 4), Vec::new()],
        Way::Gap => [
            course.units.iter().flat_map(|u| gaps(&u.letter)).collect(),
            course.exam.letters.iter().flat_map(gaps).collect(),
        ],
        // The line is known, but to type it as a whole is new.
        Way::Sentence => [Vec::new(), lines(&|_| true)],
        Way::Say => [lines(&|_| true), Vec::new()],
    }
}

/// How many tasks every exam has for a can-do, and how many the course has to choose from.
pub fn stock(course: &'static Course, direction: Direction, can: &str) -> (usize, usize) {
    let fixed = A1.iter().filter(|s| s.can == can).map(|s| (s.way, s.count));
    let either = EITHER.iter().filter(|c| **c == can).flat_map(|_| [(Way::Reply, 1), (Way::Build, 0)]);
    let aloud = (can == ALOUD).then_some((Way::Say, 1));
    fixed.chain(either).chain(aloud).fold((0, 0), |sum, (way, count)| {
        (sum.0 + count, sum.1 + pool(course, direction, can, way).iter().map(Vec::len).sum::<usize>())
    })
}

/// Every recording that an exam may ask for, by id.
pub fn clips(course: &'static Course, direction: Direction) -> BTreeSet<&'static str> {
    if direction.is_contrast() {
        return words(course, direction).into_iter().map(|w| w.id.as_str()).collect();
    }
    let notices = course.units.iter().flat_map(|u| &u.notices).chain(&course.exam.notices);
    let mut all: BTreeSet<&str> = notices.filter(|n| n.heard).map(|n| n.id.as_str()).collect();
    all.extend(course.units.iter().flat_map(|u| &u.orders).map(|o| o.id.as_str()));
    all.extend(course.exam.replies.iter().flat_map(|r| [r.hear.as_str(), r.right.as_str()]));
    let said = |l: &&Line| l.can.iter().any(|c| course.skill(c) == Some(Skill::Speaking));
    all.extend(course.lines().filter(said).map(|l| l.id.as_str()));
    all
}

/// The recordings that an item cannot be asked without.
fn needs(item: Item, way: Way) -> Vec<&'static str> {
    match (item, way) {
        (Item::Notice(n), Way::Heard) => vec![&n.id],
        (Item::Order(o), _) => vec![&o.id],
        (Item::Reply(r), _) => vec![&r.hear, &r.right],
        (Item::Line(l), Way::Say) => vec![&l.id],
        _ => Vec::new(),
    }
}

/// Whether there are recordings for a whole exam. What has none is not asked, but nothing may be left out for that: a pass
/// without listening would promise too much.
pub fn can_examine(course: &'static Course, direction: Direction, has: impl Fn(&str) -> bool) -> bool {
    if direction.is_contrast() {
        return words(course, direction).iter().filter(|w| has(&w.id)).count() >= EACH;
    }
    let either = EITHER.iter().flat_map(|can| [share(can, Way::Reply, 1, 1), share(can, Way::Build, 1, 0)]);
    A1.into_iter().chain(either).chain([share(ALOUD, Way::Say, 1, 0)]).all(|s| {
        let [own, only_here] = pool(course, direction, s.can, s.way)
            .map(|all| all.into_iter().filter(|i| needs(*i, s.way).into_iter().all(&has)).count());
        only_here >= s.only_here && own + only_here >= s.count
    })
}

/// Tasks for each of the three parts of the exam between the two kinds of Portuguese: hearing, words and sentences. It asks
/// only for what somebody would get wrong who writes as at home, because everything else they could do before.
const EACH: usize = 12;
/// The longest sentence there to type, in words.
const SHORT: usize = 6;

/// How many tasks count in the exam of a direction. Speaking does not.
pub fn counts(direction: Direction) -> u32 {
    let level = A1.iter().filter(|s| s.way != Way::Say).map(|s| s.count).sum::<usize>() + EITHER.len();
    (if direction.is_contrast() { 3 * EACH } else { level }) as u32
}

/// How what somebody writes at home is judged in the other country.
fn at_home(text: &Text, direction: Direction, noun: bool) -> Verdict {
    answer::check(text.get(direction.from()), text.all(direction.to()), direction.to(), noun)
}

/// Words of which neither form is accepted in the other country, such as `comboio` and `trem`.
pub fn words(course: &'static Course, direction: Direction) -> Vec<&'static Word> {
    let back = Direction::new(direction.to(), direction.from()).unwrap_or(direction);
    let differs = |w: &&Word| {
        let (text, noun) = (w.text(), w.kind == Kind::Noun);
        [direction, back].into_iter().all(|d| !at_home(&text, d, noun).is_right())
    };
    course.words().filter(differs).collect()
}

/// Sentences to type that are wrong in the other country if they are written as at home, by more than the one letter that is
/// forgiven.
fn sentences(course: &'static Course, direction: Direction) -> Vec<Item> {
    let differs = |l: &&Line| {
        let text = l.text();
        let home = at_home(&text, direction, false);
        !home.is_right() && !home.is_near() && answer::words(text.get(direction.to())).len() <= SHORT
    };
    course.lines().filter(differs).map(Item::Line).collect()
}

/// Gaps of which the same holds.
fn gaps(course: &'static Course, direction: Direction) -> Vec<Item> {
    let letters = course.units.iter().map(|u| &u.letter).chain(&course.exam.letters);
    let differs = |t: &&Text| {
        let (Some(home), Some(there)) = (blank(t, direction.from()), blank(t, direction.to())) else { return false };
        !answer::check(&home.1[0], there.1.iter().map(String::as_str), direction.to(), false).is_right()
    };
    letters.flat_map(|l| &l.lines).filter(differs).map(Item::Gap).collect()
}

/// The name under which a task is remembered, so that the next exam asks for something else.
pub(crate) fn name(task: &Task) -> Option<String> {
    match task {
        Task::Notice { notice, .. } => Some(notice.id.clone()),
        Task::Serve { order, .. } => Some(order.id.clone()),
        Task::Reply { reply, .. } => Some(reply.id.clone()),
        Task::Build { line, .. } | Task::Sentence { line } | Task::Say { line } => Some(line.id.clone()),
        Task::Fill { text, .. } => crate::kept::letter_of(text).map(|(unit, place)| format!("{unit}-w{place}")),
        Task::Pick { word, .. } | Task::Write { word } => Some(word.id.clone()),
        _ => None,
    }
}

impl Maker<'_> {
    /// Every can-do of the level in every exam, in the parts of [`PARTS`]. What did not come in the last exams is asked first.
    pub fn exam(&mut self) -> Round {
        self.exam_with(&|_| true)
    }

    /// The same with these recordings only.
    pub(crate) fn exam_with(&mut self, has: &dyn Fn(&str) -> bool) -> Round {
        if self.direction.is_contrast() {
            return self.differences(has);
        }
        let mut either = EITHER;
        self.rng.shuffle(&mut either);
        let half = either.len() / 2;
        let either = either.into_iter().enumerate();
        let either =
            either.map(|(i, can)| if i < half { share(can, Way::Reply, 1, 1) } else { share(can, Way::Build, 1, 0) });
        let shares: Vec<Share> = A1.into_iter().chain(either).chain([share(ALOUD, Way::Say, 1, 0)]).collect();
        let mut used: BTreeSet<String> = BTreeSet::new();
        let mut all: Vec<(&'static str, Task)> = Vec::new();
        // What there is least of chooses first, or something else could take it away.
        let mut order: Vec<&Share> = shares.iter().collect();
        order.sort_by_cached_key(|s| {
            pool(self.course, self.direction, s.can, s.way).iter().map(Vec::len).sum::<usize>()
        });
        for share in &order {
            self.draw(share, has, &mut used, &mut all);
        }
        self.rng.shuffle(&mut all);
        // Part after part, and in writing the whole sentences come last.
        let part = |t: &Task| PARTS.iter().position(|s| *s == t.skill());
        all.sort_by_key(|(_, t)| (part(t), matches!(t, Task::Sentence { .. })));
        let (can, tasks) = all.into_iter().unzip();
        Round { game: Game::Exam, at: None, meet: Vec::new(), tasks, talk: None, can }
    }

    /// What somebody has to know who speaks one kind of Portuguese and learns the other.
    fn differences(&mut self, has: &dyn Fn(&str) -> bool) -> Round {
        let (course, direction) = (self.course, self.direction);
        let mut tasks: Vec<Task> = Vec::new();
        let known: Vec<Item> = words(course, direction).into_iter().map(Item::Word).collect();
        let last = self.stops.len() - 1;
        let mut known = self.fresh(known);
        let mut heard: Vec<&'static Word> = Vec::new();
        known.retain(|item| match item {
            Item::Word(word) if heard.len() < EACH && has(&word.id) => {
                heard.push(word);
                false
            }
            _ => true,
        });
        tasks.extend(heard.into_iter().map(|word| self.pick(word, last, true)));
        tasks.extend(known.into_iter().take(EACH).filter_map(|i| self.ask(i, Way::Gap)));
        let mut used: BTreeSet<String> = BTreeSet::new();
        let half = EACH / 2;
        for (items, way) in [(gaps(course, direction), Way::Gap), (sentences(course, direction), Way::Sentence)] {
            let mut left = half;
            for item in self.fresh(items) {
                let texts = self.texts(item);
                if left > 0 && !texts.iter().any(|t| used.contains(t)) {
                    used.extend(texts);
                    tasks.extend(self.ask(item, way));
                    left -= 1;
                }
            }
        }
        let can = vec![""; tasks.len()];
        Round { game: Game::Exam, at: None, meet: Vec::new(), tasks, talk: None, can }
    }

    /// Adds the tasks for a can-do.
    fn draw(
        &mut self,
        share: &Share,
        has: &dyn Fn(&str) -> bool,
        used: &mut BTreeSet<String>,
        all: &mut Vec<(&'static str, Task)>,
    ) {
        let [own, only_here] = pool(self.course, self.direction, share.can, share.way)
            .map(|all| all.into_iter().filter(|i| needs(*i, share.way).into_iter().all(has)).collect());
        let (mut own, mut only_here) = (self.fresh(own), self.fresh(only_here));
        let mut left = share.count;
        // Where one kind runs short the other helps out.
        for (here, most) in [(true, share.only_here), (false, usize::MAX), (true, usize::MAX)] {
            let from = if here { &mut only_here } else { &mut own };
            let mut most = most.min(left);
            while most > 0 && !from.is_empty() {
                let item = from.remove(0);
                let texts = self.texts(item);
                if texts.iter().any(|t| used.contains(t)) {
                    continue;
                }
                if let Some(task) = self.ask(item, share.way) {
                    used.extend(texts);
                    all.push((share.can, task));
                    (left, most) = (left - 1, most - 1);
                }
            }
        }
    }

    /// In any order, but what came in an earlier exam or today comes later.
    fn fresh(&mut self, mut items: Vec<Item>) -> Vec<Item> {
        self.rng.shuffle(&mut items);
        items.sort_by_cached_key(|i| {
            let asked = self.item_name(*i).and_then(|n| self.journey.examined.get(&n).copied());
            let today = self.texts(*i).iter().map(|t| self.journey.times(t, self.now)).max();
            (asked, today)
        });
        items
    }

    fn item_name(&self, item: Item) -> Option<String> {
        match item {
            Item::Notice(n) => Some(n.id.clone()),
            Item::Order(o) => Some(o.id.clone()),
            Item::Reply(r) => Some(r.id.clone()),
            Item::Line(l) => Some(l.id.clone()),
            Item::Word(w) => Some(w.id.clone()),
            Item::Gap(text) => crate::kept::letter_of(text).map(|(unit, place)| format!("{unit}-w{place}")),
        }
    }

    /// The sentences that an item gives away. None of them comes twice in an exam.
    fn texts(&self, item: Item) -> Vec<String> {
        let to = self.direction.to();
        let plain = |t: &str| answer::words(t).join(" ");
        let line = |id: &str| self.course.line(id).map(|l| plain(l.text().get(to)));
        match item {
            Item::Notice(n) => vec![plain(n.text.get(to))],
            Item::Order(o) => vec![plain(o.text().get(to))],
            Item::Reply(r) => [&r.hear, &r.right].into_iter().filter_map(|id| line(id)).collect(),
            Item::Line(l) => vec![plain(l.text().get(to))],
            Item::Word(w) => vec![plain(w.text().get(to))],
            Item::Gap(t) => blank(t, to).map(|(a, all, b)| plain(&format!("{a}{}{b}", all[0]))).into_iter().collect(),
        }
    }

    fn ask(&mut self, item: Item, way: Way) -> Option<Task> {
        Some(match (item, way) {
            (Item::Notice(notice), _) => self.notice(notice),
            (Item::Order(order), _) => self.serve(order, self.stops.len() - 1),
            (Item::Reply(reply), _) => {
                let mut options: Vec<&'static Line> =
                    reply.wrong.iter().map(|id| self.course.line(id)).collect::<Option<_>>()?;
                let right = self.rng.below(options.len() + 1);
                options.insert(right, self.course.line(&reply.right)?);
                Task::Reply { reply, options, right }
            }
            (Item::Word(word), _) => Task::Write { word },
            (Item::Line(line), Way::Build) => self.build(line),
            (Item::Line(line), Way::Sentence) => Task::Sentence { line },
            (Item::Line(line), _) => Task::Say { line },
            (Item::Gap(text), _) => {
                let (before, answers, after) = blank(text, self.direction.to())?;
                Task::Fill { text, before, answers, after }
            }
        })
    }
}
