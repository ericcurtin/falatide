// SPDX-License-Identifier: Apache-2.0
//! The shape of the course files. `docs/content.md` explains them for writers.

use crate::lang::Lang;
use serde::{Deserialize, Serialize};

/// One meaning in every language. `|` separates the model text from other accepted answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Text {
    pub en: String,
    pub pt: String,
    pub br: String,
    pub es: String,
}

impl Text {
    pub fn all(&self, lang: Lang) -> impl Iterator<Item = &str> {
        let text = match lang {
            Lang::En => &self.en,
            Lang::Pt => &self.pt,
            Lang::Br => &self.br,
            Lang::Es => &self.es,
        };
        text.split('|').map(str::trim)
    }

    /// The model text, which is shown and spoken.
    pub fn get(&self, lang: Lang) -> &str {
        self.all(lang).next().unwrap_or_default()
    }

    pub fn same_in(&self, a: Lang, b: Lang) -> bool {
        self.get(a) == self.get(b)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Noun,
    Verb,
    Adjective,
    Phrase,
    Number,
    /// Small words: pronouns, prepositions, adverbs, question words.
    Little,
}

/// Settles which "you", or whose voice, a sentence means when the prompt cannot show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hint {
    Friend,
    Polite,
    Group,
    Woman,
    Man,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    Marta,
    Bruno,
    Rosa,
    Lia,
    Nuno,
    Teo,
    You,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    pub id: String,
    pub kind: Kind,
    /// A group for the odd-one-out game, such as `food`.
    #[serde(default)]
    pub group: Option<String>,
    /// Can be drawn, so it can be found in a scene. The drawing has the word's id.
    #[serde(default)]
    pub drawn: bool,
    #[serde(default)]
    pub hint: Option<Hint>,
    pub en: String,
    pub pt: String,
    pub br: String,
    pub es: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub id: String,
    #[serde(default)]
    pub who: Option<Who>,
    /// The words this sentence practises, by id.
    pub uses: Vec<String>,
    /// The grammar point it shows, by id.
    #[serde(default)]
    pub point: Option<String>,
    /// The can-dos it tests in the exam. Their skill says how: put in order, typed or said. Without any it is not asked there.
    #[serde(default)]
    pub can: Vec<String>,
    #[serde(default)]
    pub hint: Option<Hint>,
    pub en: String,
    pub pt: String,
    pub br: String,
    pub es: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub word: String,
    pub count: u8,
}

/// Something a customer asks for at the counter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    pub id: String,
    /// The can-do it tests, by id.
    pub can: Vec<String>,
    pub who: Who,
    pub items: Vec<Item>,
    pub en: String,
    pub pt: String,
    pub br: String,
    pub es: String,
}

/// A short text to read or an announcement to hear, with one question.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notice {
    pub id: String,
    /// The can-do it tests, by id. The first one counts.
    pub can: Vec<String>,
    /// Who wrote or says it. Without anybody the calm voice of `you` reads it.
    #[serde(default)]
    pub who: Option<Who>,
    /// Heard and not shown.
    #[serde(default)]
    pub heard: bool,
    pub text: Text,
    pub ask: Text,
    pub right: Text,
    pub wrong: Vec<Text>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ending {
    /// The best way out, with a small reward in the story.
    Great,
    Fine,
    /// Something went amusingly wrong.
    Odd,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub go: String,
    pub en: String,
    pub pt: String,
    pub br: String,
    pub es: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub who: Who,
    pub en: String,
    pub pt: String,
    pub br: String,
    pub es: String,
    #[serde(default)]
    pub choices: Vec<Choice>,
    #[serde(default)]
    pub ending: Option<Ending>,
}

/// A conversation. It starts at the first step and each choice leads on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Talk {
    pub title: Text,
    pub steps: Vec<Step>,
}

/// A postcard or form. `[brackets]` mark the part the player types.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Letter {
    /// The can-do that its gaps test, by id.
    pub can: Vec<String>,
    pub title: Text,
    pub lines: Vec<Text>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    pub id: String,
    /// The part of town this unit brings back.
    pub place: String,
    pub title: Text,
    /// What the player can do afterwards, in one sentence.
    pub goal: Text,
    /// What changes in the town when the unit is done.
    pub story: Text,
    /// The can-do statements taught and tested here, by id.
    pub can_do: Vec<String>,
    /// The words that each grammar card of the unit is about, by the id of its point.
    #[serde(default)]
    pub about: std::collections::BTreeMap<String, Vec<String>>,
    pub words: Vec<Word>,
    pub lines: Vec<Line>,
    pub orders: Vec<Order>,
    pub notices: Vec<Notice>,
    pub talk: Talk,
    pub letter: Letter,
}

/// Somebody says something, and one of three lines answers it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reply {
    pub id: String,
    /// The can-do it tests, by id.
    pub can: Vec<String>,
    /// The line that is heard, by id. The answers are lines too.
    pub hear: String,
    pub right: String,
    pub wrong: Vec<String>,
}

/// A question on a line of the course, which is heard and not shown.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heard {
    pub can: Vec<String>,
    pub hear: String,
    pub ask: Text,
    pub right: Text,
    pub wrong: Vec<Text>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExamFile {
    pub replies: Vec<Reply>,
    pub heard: Vec<Heard>,
    pub notices: Vec<Notice>,
    pub letters: Vec<Letter>,
}

/// What comes in the exam and nowhere else.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExamOnly {
    pub replies: Vec<Reply>,
    /// To read, and to hear. What is heard is a line of the course and has its id, so its recording is found by it.
    pub notices: Vec<Notice>,
    pub letters: Vec<Letter>,
}

impl ExamFile {
    /// With the lines that are heard as notices. The error names a line that does not exist.
    pub fn with(self, units: &[Unit]) -> Result<ExamOnly, String> {
        let mut notices = self.notices;
        for heard in self.heard {
            let line = units.iter().flat_map(|u| &u.lines).find(|l| l.id == heard.hear);
            let line = line.ok_or_else(|| format!("no line {}", heard.hear))?;
            let Heard { can, ask, right, wrong, .. } = heard;
            notices.push(Notice {
                id: line.id.clone(),
                can,
                who: line.who,
                heard: true,
                text: line.text(),
                ask,
                right,
                wrong,
            });
        }
        Ok(ExamOnly { replies: self.replies, notices, letters: self.letters })
    }
}

/// One screen about one point, for each language it is explained in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tip {
    /// The point, as named by the lines.
    pub id: String,
    pub unit: String,
    #[serde(default)]
    pub en: Option<Note>,
    #[serde(default)]
    pub pt: Option<Note>,
    #[serde(default)]
    pub br: Option<Note>,
    #[serde(default)]
    pub es: Option<Note>,
}

impl Tip {
    pub fn note(&self, from: Lang) -> Option<&Note> {
        match from {
            Lang::En => self.en.as_ref(),
            Lang::Pt => self.pt.as_ref(),
            Lang::Br => self.br.as_ref(),
            Lang::Es => self.es.as_ref(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub title: String,
    /// With stars around what the examples show. Everybody else asks for `text()` or `parts()`.
    #[serde(rename = "text")]
    pub(crate) marked: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Skill {
    Listening,
    Reading,
    Interaction,
    Speaking,
    Writing,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanDo {
    pub id: String,
    pub skill: Skill,
    pub text: Text,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TipFile {
    pub tips: Vec<Tip>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanDoFile {
    pub can_do: Vec<CanDo>,
}

/// What a stage wins back in its place for good.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    /// Short, as on the way page: "the tram".
    pub name: Text,
    /// What lives now, in one sentence: "The tram runs again."
    pub line: Text,
}

/// The words of the interface, by key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interface {
    pub text: std::collections::BTreeMap<String, Text>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Course {
    pub units: Vec<Unit>,
    /// Each tip with the language it is about.
    pub tips: Vec<(Lang, Tip)>,
    pub can_do: Vec<CanDo>,
    pub exam: ExamOnly,
}

macro_rules! texts {
    ($($kind:ty),*) => {$(
        impl $kind {
            pub fn text(&self) -> Text {
                Text { en: self.en.clone(), pt: self.pt.clone(), br: self.br.clone(), es: self.es.clone() }
            }
        }
    )*};
}
texts!(Word, Line, Order, Choice, Step);
