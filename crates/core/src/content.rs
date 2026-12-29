// SPDX-License-Identifier: Apache-2.0
//! The course that is built into the program, and the rules its files must keep.

pub use crate::course::*;
use crate::{Direction, Lang};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

/// Who asked for the course, and how often. To go through it takes longer than anything a picture should do, so in debug
/// builds the game looks after itself. In others nothing is counted.
pub mod asked {
    use std::{cell::Cell, panic::Location, sync::Mutex};

    type Last = Option<&'static Location<'static>>;
    static ALL: Mutex<(usize, Last)> = Mutex::new((0, None));
    thread_local!(static HERE: Cell<(usize, Last)> = const { Cell::new((0, None)) });

    pub(crate) fn note(who: &'static Location<'static>) {
        if cfg!(debug_assertions) {
            if let Ok(mut all) = ALL.lock() {
                *all = (all.0 + 1, Some(who));
            }
            HERE.with(|h| h.set((h.get().0 + 1, Some(who))));
        }
    }

    /// How often anybody has asked, and who was the last.
    pub fn count() -> (usize, Last) {
        ALL.lock().map_or((0, None), |a| *a)
    }

    /// The same for this thread alone, for tests that run beside others.
    pub fn count_here() -> (usize, Last) {
        HERE.with(Cell::get)
    }
}

/// The A1 course.
#[track_caller]
pub fn a1() -> &'static Course {
    asked::note(std::panic::Location::caller());
    static COURSE: OnceLock<Course> = OnceLock::new();
    COURSE.get_or_init(|| {
        postcard::from_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/a1.bin"))).expect("packed by the build")
    })
}

/// A text of the interface, or none if the key is unknown.
pub fn interface(key: &str, lang: Lang) -> Option<&'static str> {
    static TEXTS: OnceLock<Interface> = OnceLock::new();
    let texts = TEXTS.get_or_init(|| {
        postcard::from_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/interface.bin"))).expect("packed by the build")
    });
    texts.text.get(key).map(|t| t.get(lang))
}

/// What the stages of a place win back, in the order of play, or nothing if that is not written yet. Places are named
/// as in the interface: `harbour`, `cafe`.
pub fn pieces(place: &str) -> &'static [Piece] {
    static PIECES: OnceLock<BTreeMap<String, Vec<Piece>>> = OnceLock::new();
    let all = PIECES.get_or_init(|| {
        postcard::from_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/pieces.bin"))).expect("packed by the build")
    });
    all.get(place).map_or(&[], Vec::as_slice)
}

/// Whether an entry is new to the player. Between the two kinds of Portuguese only what differs is.
pub fn is_new(text: &Text, direction: Direction) -> bool {
    !direction.is_contrast() || !text.same_in(direction.from(), direction.to())
}

/// Everything with a voice: its id and text.
pub fn spoken(unit: &Unit) -> Vec<(String, Text)> {
    let mut out: Vec<(String, Text)> = Vec::new();
    out.extend(unit.words.iter().map(|w| (w.id.clone(), w.text())));
    out.extend(unit.lines.iter().map(|l| (l.id.clone(), l.text())));
    out.extend(unit.orders.iter().map(|o| (o.id.clone(), o.text())));
    out.extend(unit.notices.iter().map(|n| (n.id.clone(), n.text.clone())));
    for step in &unit.talk.steps {
        let id = format!("{}-t-{}", unit.id, step.id);
        out.extend(step.choices.iter().enumerate().map(|(i, c)| (format!("{id}{i}"), c.text())));
        out.push((id, step.text()));
    }
    out
}

/// Everything the exam may ask: its id, the can-dos it tests, and the skills that such a task can test.
fn tested(unit: &Unit) -> Vec<(&str, &[String], &'static [Skill])> {
    let mut out: Vec<(&str, &[String], &'static [Skill])> = Vec::new();
    for notice in &unit.notices {
        let skill: &[Skill] = if notice.heard { &[Skill::Listening] } else { &[Skill::Reading] };
        out.push((&notice.id, &notice.can, skill));
    }
    out.extend(unit.orders.iter().map(|o| (o.id.as_str(), o.can.as_slice(), [Skill::Listening].as_slice())));
    let line: &[Skill] = &[Skill::Interaction, Skill::Writing, Skill::Speaking];
    out.extend(unit.lines.iter().filter(|l| !l.can.is_empty()).map(|l| (l.id.as_str(), l.can.as_slice(), line)));
    out.push(("the letter", &unit.letter.can, &[Skill::Writing]));
    out
}

impl Course {
    pub fn unit(&self, id: &str) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id)
    }

    pub fn word(&self, id: &str) -> Option<&Word> {
        self.words().find(|w| w.id == id)
    }

    pub fn words(&self) -> impl Iterator<Item = &Word> {
        self.units.iter().flat_map(|u| &u.words)
    }

    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.units.iter().flat_map(|u| &u.lines)
    }

    pub fn line(&self, id: &str) -> Option<&Line> {
        self.lines().find(|l| l.id == id)
    }

    /// The skill of a can-do.
    pub fn skill(&self, can: &str) -> Option<Skill> {
        self.can_do.iter().find(|c| c.id == can).map(|c| c.skill)
    }

    pub fn note(&self, point: &str, direction: Direction) -> Option<&Note> {
        self.tips.iter().find(|(to, tip)| *to == direction.to() && tip.id == point)?.1.note(direction.from())
    }

    /// One or two can-dos that exist, of the skills that such a task can test.
    fn check_can(&self, id: &str, can: &[String], skills: &[Skill], say: &mut dyn FnMut(String)) {
        if can.len() > 2 || can.is_empty() || can.first() == can.get(1) {
            say(format!("{id} needs one or two different can-dos"));
        }
        for can in can {
            match self.can_do.iter().find(|c| c.id == *can) {
                None => say(format!("{id} tests can-do {can}, which does not exist")),
                Some(c) if !skills.contains(&c.skill) => say(format!("{id} cannot test {can}")),
                Some(_) => {}
            }
        }
    }

    /// What is wrong with the tasks that come only in the exam.
    fn check_exam(&self, say: &mut dyn FnMut(String)) {
        let mut ids: BTreeSet<&str> = self.units.iter().flat_map(|u| &u.notices).map(|n| n.id.as_str()).collect();
        for notice in &self.exam.notices {
            let skill: &[Skill] = if notice.heard { &[Skill::Listening] } else { &[Skill::Reading] };
            self.check_can(&notice.id, &notice.can, skill, say);
            check_text(&notice.id, &notice.text, say);
            check_notice(notice, say);
            if !ids.insert(&notice.id) {
                say(format!("id {} is used twice", notice.id));
            }
        }
        for reply in &self.exam.replies {
            self.check_can(&reply.id, &reply.can, &[Skill::Interaction], say);
            if !ids.insert(&reply.id) {
                say(format!("id {} is used twice", reply.id));
            }
            let all = [&reply.hear, &reply.right].into_iter().chain(&reply.wrong);
            let lines: Vec<&Line> = all.filter_map(|id| self.lines().find(|l| l.id == *id)).collect();
            if reply.wrong.len() != 2 || lines.len() != 4 {
                say(format!("{} needs a line to hear, a right and two wrong ones that exist", reply.id));
                continue;
            }
            if lines[0].who == lines[1].who {
                say(format!("{} is asked and answered by the same person", reply.id));
            }
            for lang in Lang::ALL {
                let texts: BTreeSet<String> = lines.iter().map(|l| l.text().get(lang).to_string()).collect();
                if texts.len() != 4 {
                    say(format!("{} says the same twice in {}", reply.id, lang.key()));
                }
            }
        }
        for letter in &self.exam.letters {
            self.check_can(&letter.title.en, &letter.can, &[Skill::Writing], say);
            check_letter(letter, say);
        }
    }

    /// Everything wrong with the course, in words a content writer can act on.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut ids: BTreeMap<String, &str> = BTreeMap::new();
        let mut known: BTreeSet<&str> = BTreeSet::new();
        let statements: BTreeSet<&str> = self.can_do.iter().map(|c| c.id.as_str()).collect();
        for unit in &self.units {
            let at = unit.id.as_str();
            let mut say = |text: String| out.push(format!("{at}: {text}"));
            for (id, text) in spoken(unit) {
                if let Some(other) = ids.insert(id.clone(), at) {
                    say(format!("id {id} is already used in {other}"));
                }
                check_text(&id, &text, &mut say);
            }
            for (name, text) in [("title", &unit.title), ("goal", &unit.goal), ("story", &unit.story)] {
                check_text(name, text, &mut say);
            }
            for id in unit.can_do.iter().filter(|id| !statements.contains(id.as_str())) {
                say(format!("can-do {id} does not exist"));
            }
            for (id, can, skills) in tested(unit) {
                self.check_can(id, can, skills, &mut say);
            }
            known.extend(unit.words.iter().map(|w| w.id.as_str()));
            let mut used: BTreeSet<&str> = BTreeSet::new();
            for line in &unit.lines {
                used.extend(line.uses.iter().map(String::as_str));
                for word in line.uses.iter().filter(|w| !known.contains(w.as_str())) {
                    say(format!("{} uses {word}, which is not taught by then", line.id));
                }
                if let Some(point) = &line.point {
                    for direction in Direction::all().filter(|d| !d.is_contrast()) {
                        let started = self.tips.iter().any(|(to, _)| *to == direction.to());
                        if started && self.note(point, direction).is_none() {
                            let (from, to) = (direction.from().key(), direction.to().key());
                            say(format!("{} shows {point}, which has no tip from {from} to {to}", line.id));
                        }
                    }
                }
            }
            for (point, words) in &unit.about {
                if !unit.lines.iter().any(|l| l.point.as_ref() == Some(point)) {
                    say(format!("the card {point} is shown by no line"));
                }
                for word in words.iter().filter(|w| !unit.words.iter().any(|x| x.id == **w)) {
                    say(format!("the card {point} is about {word}, which is not taught here"));
                }
            }
            for (_, tip) in self.tips.iter().filter(|(to, tip)| *to == Lang::En && tip.unit == unit.id) {
                if unit.about.get(&tip.id).is_none_or(Vec::is_empty) {
                    say(format!("nothing says which words the card {} is about", tip.id));
                }
            }
            for word in unit.words.iter().filter(|w| !used.contains(w.id.as_str())) {
                say(format!("word {} is in no line of its unit", word.id));
            }
            for order in &unit.orders {
                for item in &order.items {
                    match self.words().find(|w| w.id == item.word) {
                        Some(w) if known.contains(w.id.as_str()) && w.drawn && item.count > 0 => {}
                        _ => say(format!("{} needs {}, which is not a drawn word taught by then", order.id, item.word)),
                    }
                }
            }
            unit.notices.iter().for_each(|n| check_notice(n, &mut say));
            check_talk(&unit.talk, &mut say);
            check_letter(&unit.letter, &mut say);
        }
        self.check_exam(&mut |text| out.push(format!("exam: {text}")));
        for (to, tip) in &self.tips {
            for from in Lang::ALL {
                let faults = tip.note(from).map(|n| n.faults()).unwrap_or_default();
                let card = format!("card {} from {} to {}", tip.id, from.key(), to.key());
                out.extend(faults.into_iter().map(|f| format!("{}: {card}: {f}", tip.unit)));
            }
        }
        out
    }
}

impl Talk {
    pub fn step(&self, id: &str) -> Option<&Step> {
        self.steps.iter().find(|s| s.id == id)
    }

    /// The steps that can follow `id`, with itself.
    fn from(&self, id: &str) -> Vec<&Step> {
        let mut out: Vec<&Step> = self.step(id).into_iter().collect();
        let mut at = 0;
        while let Some(step) = out.get(at).copied() {
            for next in step.choices.iter().filter_map(|c| self.step(&c.go)) {
                if out.iter().all(|s| s.id != next.id) {
                    out.push(next);
                }
            }
            at += 1;
        }
        out
    }

    fn can_end(&self, id: &str) -> bool {
        self.from(id).iter().any(|s| s.ending.is_some())
    }

    /// The endings that `id` can lead to.
    pub fn endings(&self, id: &str) -> Vec<(&str, Ending)> {
        self.from(id).into_iter().filter_map(|s| Some((s.id.as_str(), s.ending?))).collect()
    }
}

/// A letter line as text before the blank, accepted answers, and text after it.
pub fn blank(line: &Text, lang: Lang) -> Option<(String, Vec<String>, String)> {
    let raw = match lang {
        Lang::En => &line.en,
        Lang::Pt => &line.pt,
        Lang::Br => &line.br,
        Lang::Es => &line.es,
    };
    let (before, rest) = raw.split_once('[')?;
    let (inside, after) = rest.split_once(']')?;
    let answers: Vec<String> = inside.split('|').map(|a| a.trim().to_string()).collect();
    let whole = !after.contains('[') && answers.iter().all(|a| !a.is_empty());
    whole.then(|| (before.to_string(), answers, after.to_string()))
}

fn check_text(id: &str, text: &Text, say: &mut dyn FnMut(String)) {
    for lang in Lang::ALL {
        let all: Vec<&str> = text.all(lang).collect();
        let key = lang.key();
        if all.iter().any(|t| t.is_empty()) {
            say(format!("{id} has an empty answer in {key}"));
        }
        if all.iter().any(|t| t.contains("  ") || t.contains(" ,") || t.contains(" .")) {
            say(format!("{id} is badly spaced in {key}"));
        }
        if all.iter().collect::<BTreeSet<_>>().len() != all.len() {
            say(format!("{id} repeats an answer in {key}"));
        }
        if lang == Lang::Es {
            for t in &all {
                if t.matches('?').count() != t.matches('¿').count() || t.matches('!').count() != t.matches('¡').count()
                {
                    say(format!("{id} misses an opening ¿ or ¡ in es: {t}"));
                }
            }
        }
    }
}

fn check_notice(notice: &Notice, say: &mut dyn FnMut(String)) {
    let texts = [&notice.ask, &notice.right].into_iter().chain(&notice.wrong);
    texts.for_each(|t| check_text(&notice.id, t, say));
    if notice.wrong.len() != 2 || notice.wrong.contains(&notice.right) || notice.wrong[0] == notice.wrong[1] {
        say(format!("{} needs exactly two wrong answers", notice.id));
    }
}

fn check_letter(letter: &Letter, say: &mut dyn FnMut(String)) {
    check_text("letter title", &letter.title, say);
    for line in &letter.lines {
        check_text("letter line", line, &mut |t| {
            // Inside brackets "|" separates answers, so only spacing is checked there.
            if t.contains("spaced") {
                say(t);
            }
        });
        for lang in Lang::ALL {
            if blank(line, lang).is_none() {
                say(format!("letter line \"{}\" needs one [blank] in {}", line.en, lang.key()));
            }
        }
    }
}

fn check_talk(talk: &Talk, say: &mut dyn FnMut(String)) {
    check_text("talk title", &talk.title, say);
    let mut reached = BTreeSet::from([talk.steps.first().map_or("", |s| s.id.as_str())]);
    let mut next: Vec<&str> = reached.iter().copied().collect();
    while let Some(id) = next.pop() {
        let Some(step) = talk.steps.iter().find(|s| s.id == id) else {
            say(format!("talk leads to {id}, which does not exist"));
            continue;
        };
        next.extend(step.choices.iter().map(|c| c.go.as_str()).filter(|go| reached.insert(go)));
    }
    for step in &talk.steps {
        if !reached.contains(step.id.as_str()) {
            say(format!("talk never reaches {}", step.id));
        }
        if !talk.can_end(&step.id) {
            say(format!("talk has no way out of {}", step.id));
        }
        let fits = if step.ending.is_some() { step.choices.is_empty() } else { (2..=3).contains(&step.choices.len()) };
        if !fits {
            say(format!("talk step {} needs 2 or 3 choices, or an ending and none", step.id));
        }
    }
    let endings: Vec<Ending> = talk.steps.iter().filter_map(|s| s.ending).collect();
    if endings.len() < 2 || !endings.contains(&Ending::Great) {
        say("talk needs two or more endings, one of them great".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_course_keeps_its_rules() {
        let problems = a1().problems();
        assert!(problems.is_empty(), "{} problems\n{}", problems.len(), problems.join("\n"));
    }

    #[test]
    fn mistakes_are_named() {
        let mut course = a1().clone();
        let unit = &mut course.units[0];
        unit.lines[0].uses.push("tea-cosy".into());
        unit.lines[1].es = "Hola!".into();
        unit.talk.steps[0].choices[0].go = "nowhere".into();
        unit.letter.lines[0].pt = "Olá, Lia!".into();
        unit.letter.can = vec!["L1".into()];
        unit.notices[0].can.clear();
        unit.notices[1].can = vec!["L9".into()];
        course.exam.replies[0].wrong[0] = "u99-l01".into();
        course.exam.replies[1].can = vec!["S1".into()];
        course.exam.replies[2].right = course.exam.replies[2].hear.clone();
        for choice in &mut course.units[1].talk.steps[1].choices {
            choice.go = "b".into();
        }
        let text = course.problems().join("\n");
        for part in [
            "uses tea-cosy",
            "opening ¿ or ¡",
            "leads to nowhere",
            "needs one [blank] in pt",
            "no way out of b",
            "the letter cannot test L1",
            "u01-n1 needs one or two different can-dos",
            "u01-n2 tests can-do L9, which does not exist",
            "a1-r01 needs a line to hear",
            "a1-r02 cannot test S1",
            "a1-r03 is asked and answered by the same person",
        ] {
            assert!(text.contains(part), "{part} not in\n{text}");
        }
    }

    #[test]
    fn the_contrast_course_skips_what_is_the_same() {
        let contrast = Direction::new(Lang::Br, Lang::Pt).unwrap();
        let word = |id: &str| a1().words().find(|w| w.id == id).unwrap().text();
        assert!(is_new(&word("hello"), contrast));
        assert!(!is_new(&word("good-morning"), contrast));
        assert!(is_new(&word("good-morning"), Direction::new(Lang::En, Lang::Pt).unwrap()));
    }

    #[test]
    fn blanks_hold_every_accepted_answer() {
        let text = |s: &str| Text { en: s.into(), pt: s.into(), br: s.into(), es: s.into() };
        let (before, answers, after) = blank(&text("Bem, [obrigado|obrigada]."), Lang::Pt).unwrap();
        assert_eq!((before.as_str(), after.as_str(), answers.len()), ("Bem, ", ".", 2));
        assert!(blank(&text("no blank"), Lang::Pt).is_none());
    }
}
