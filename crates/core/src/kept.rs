// SPDX-License-Identifier: Apache-2.0
//! A round as it stands in a save: the ids of its parts instead of the parts. Opening it fails when
//! the course no longer has one of them.

use crate::{
    content::{a1, blank, Letter, Line, Notice, Text, Word},
    path::Game,
    round::{Cue, Meet, Round, Task},
    Lang,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) struct Kept {
    game: Game,
    at: Option<(String, usize)>,
    meet: Vec<KeptMeet>,
    tasks: Vec<KeptTask>,
    talk: Option<String>,
    /// Exams up to 0.1.79 had no can-dos.
    #[serde(default)]
    can: Vec<String>,
}

#[derive(Serialize, Deserialize)]
enum KeptMeet {
    Word(String, Option<String>),
    Tip(String),
}

#[derive(Serialize, Deserialize)]
enum KeptTask {
    Pick {
        word: String,
        cue: Cue,
        options: Vec<String>,
        right: usize,
        target: bool,
    },
    Find {
        word: String,
        among: Vec<String>,
    },
    Odd {
        options: Vec<String>,
        right: usize,
    },
    Build {
        line: String,
        pieces: Vec<String>,
    },
    Serve {
        order: String,
        shelf: Vec<String>,
    },
    Write {
        word: String,
    },
    /// The unit, the place in its letter and the language it is written in.
    Fill {
        unit: String,
        place: usize,
        to: Lang,
    },
    Say {
        line: String,
    },
    Sentence {
        line: String,
    },
    /// The options by number: 0 is the right one.
    Reply {
        reply: String,
        options: Vec<usize>,
    },
    /// The options by number: 0 is the right one.
    Notice {
        notice: String,
        options: Vec<usize>,
    },
}

fn ids(words: &[&Word]) -> Vec<String> {
    words.iter().map(|w| w.id.clone()).collect()
}

impl From<Round> for Kept {
    fn from(round: Round) -> Kept {
        let meet = |m: &Meet| match m {
            Meet::Word { word, line } => KeptMeet::Word(word.id.clone(), line.map(|l| l.id.clone())),
            Meet::Tip(point) => KeptMeet::Tip(point.to_string()),
        };
        Kept {
            game: round.game,
            at: round.at.map(|(id, stage)| (id.into(), stage)),
            meet: round.meet.iter().map(meet).collect(),
            tasks: round.tasks.into_iter().map(KeptTask::from).collect(),
            talk: round.talk.map(|(unit, _)| unit.into()),
            can: round.can.iter().map(|c| c.to_string()).collect(),
        }
    }
}

impl From<Task> for KeptTask {
    fn from(task: Task) -> KeptTask {
        match task {
            Task::Pick { word, cue, options, right, target } => {
                KeptTask::Pick { word: word.id.clone(), cue, options: ids(&options), right, target }
            }
            Task::Find { word, among } => KeptTask::Find { word: word.id.clone(), among: ids(&among) },
            Task::Odd { options, right } => KeptTask::Odd { options: ids(&options), right },
            Task::Build { line, pieces } => KeptTask::Build { line: line.id.clone(), pieces },
            Task::Serve { order, shelf } => KeptTask::Serve { order: order.id.clone(), shelf: ids(&shelf) },
            Task::Write { word } => KeptTask::Write { word: word.id.clone() },
            Task::Fill { text, before, answers, after } => {
                let (unit, place) = letter_of(text).unwrap_or_default();
                let filled = Some((before, answers, after));
                let to = Lang::ALL.into_iter().find(|l| blank(text, *l) == filled).unwrap_or(Lang::En);
                KeptTask::Fill { unit: unit.into(), place, to }
            }
            Task::Say { line } => KeptTask::Say { line: line.id.clone() },
            Task::Sentence { line } => KeptTask::Sentence { line: line.id.clone() },
            Task::Reply { reply, options, .. } => {
                let number = |o: &&Line| reply.wrong.iter().position(|w| *w == o.id).map_or(0, |i| i + 1);
                KeptTask::Reply { reply: reply.id.clone(), options: options.iter().map(number).collect() }
            }
            Task::Notice { notice, options, .. } => {
                let number = |o: &&Text| notice.wrong.iter().position(|w| w == *o).map_or(0, |i| i + 1);
                KeptTask::Notice { notice: notice.id.clone(), options: options.iter().map(number).collect() }
            }
        }
    }
}

/// All letters with the id of their unit. Those of the exam have none and follow under its name.
fn letters() -> impl Iterator<Item = (&'static str, &'static Letter)> {
    let units = a1().units.iter().map(|u| (u.id.as_str(), &u.letter));
    units.chain(["exam-a", "exam-b", "exam-c", "exam-d"].into_iter().zip(&a1().exam.letters))
}

/// The unit a letter line stands in, and its place there.
pub(crate) fn letter_of(text: &Text) -> Option<(&'static str, usize)> {
    letters().find_map(|(unit, letter)| Some((unit, letter.lines.iter().position(|l| l == text)?)))
}

fn word(id: &str) -> Result<&'static Word, String> {
    a1().word(id).ok_or_else(|| gone(id))
}

fn words(ids: &[String]) -> Result<Vec<&'static Word>, String> {
    ids.iter().map(|id| word(id)).collect()
}

fn line(id: &str) -> Result<&'static Line, String> {
    a1().lines().find(|l| l.id == id).ok_or_else(|| gone(id))
}

fn gone(id: &str) -> String {
    format!("the course has no {id}")
}

impl TryFrom<Kept> for Round {
    type Error = String;

    fn try_from(kept: Kept) -> Result<Round, String> {
        let unit = |id: &str| a1().unit(id).ok_or_else(|| gone(id));
        let meet = |m: KeptMeet| match m {
            KeptMeet::Word(id, example) => {
                Ok(Meet::Word { word: word(&id)?, line: example.map(|id| line(&id)).transpose()? })
            }
            KeptMeet::Tip(id) => {
                let point = a1().lines().filter_map(|l| l.point.as_deref()).find(|p| *p == id);
                Ok(Meet::Tip(point.ok_or_else(|| gone(&id))?))
            }
        };
        // An exam that an older version began is another one.
        if kept.game == Game::Exam && kept.can.len() != kept.tasks.len() {
            return Err(gone("exam like this"));
        }
        let known = || a1().can_do.iter().map(|c| c.id.as_str()).chain([""]);
        let can = |id: String| known().find(|c| *c == id).ok_or_else(|| gone(&id));
        Ok(Round {
            can: kept.can.into_iter().map(can).collect::<Result<_, String>>()?,
            game: kept.game,
            at: kept.at.map(|(id, stage)| unit(&id).map(|u| (u.id.as_str(), stage))).transpose()?,
            meet: kept.meet.into_iter().map(meet).collect::<Result<_, String>>()?,
            tasks: kept.tasks.into_iter().map(Task::try_from).collect::<Result<_, String>>()?,
            talk: kept.talk.map(|id| unit(&id).map(|u| (u.id.as_str(), &u.talk))).transpose()?,
        })
    }
}

impl TryFrom<KeptTask> for Task {
    type Error = String;

    fn try_from(kept: KeptTask) -> Result<Task, String> {
        let inside = |right: usize, count: usize| if right < count { Ok(right) } else { Err(gone("such option")) };
        Ok(match kept {
            KeptTask::Pick { word: id, cue, options, right, target } => {
                let right = inside(right, options.len())?;
                Task::Pick { word: word(&id)?, cue, options: words(&options)?, right, target }
            }
            KeptTask::Find { word: id, among } => Task::Find { word: word(&id)?, among: words(&among)? },
            KeptTask::Odd { options, right } => {
                Task::Odd { right: inside(right, options.len())?, options: words(&options)? }
            }
            KeptTask::Build { line: id, pieces } => Task::Build { line: line(&id)?, pieces },
            KeptTask::Serve { order: id, shelf } => {
                let order = a1().units.iter().flat_map(|u| &u.orders).find(|o| o.id == id);
                Task::Serve { order: order.ok_or_else(|| gone(&id))?, shelf: words(&shelf)? }
            }
            KeptTask::Write { word: id } => Task::Write { word: word(&id)? },
            KeptTask::Fill { unit, place, to } => {
                let text = letters()
                    .find(|(u, _)| *u == unit)
                    .and_then(|(_, l)| l.lines.get(place))
                    .ok_or_else(|| gone(&unit))?;
                let (before, answers, after) = blank(text, to).ok_or_else(|| gone(&unit))?;
                Task::Fill { text, before, answers, after }
            }
            KeptTask::Say { line: id } => Task::Say { line: line(&id)? },
            KeptTask::Sentence { line: id } => Task::Sentence { line: line(&id)? },
            KeptTask::Reply { reply: id, options } => {
                let reply = a1().exam.replies.iter().find(|r| r.id == id).ok_or_else(|| gone(&id))?;
                let option = |i: &usize| if *i == 0 { Some(&reply.right) } else { reply.wrong.get(*i - 1) };
                let right = options.iter().position(|i| *i == 0).ok_or_else(|| gone(&id))?;
                let options = options.iter().map(|i| line(option(i).ok_or_else(|| gone(&id))?));
                Task::Reply { reply, options: options.collect::<Result<_, _>>()?, right }
            }
            KeptTask::Notice { notice: id, options } => {
                let notice: &'static Notice = a1()
                    .units
                    .iter()
                    .flat_map(|u| &u.notices)
                    .chain(&a1().exam.notices)
                    .find(|n| n.id == id)
                    .ok_or_else(|| gone(&id))?;
                let option = |i: &usize| if *i == 0 { Some(&notice.right) } else { notice.wrong.get(*i - 1) };
                let right = options.iter().position(|i| *i == 0).ok_or_else(|| gone(&id))?;
                let options = options.iter().map(option).collect::<Option<_>>().ok_or_else(|| gone(&id))?;
                Task::Notice { notice, options, right }
            }
        })
    }
}
