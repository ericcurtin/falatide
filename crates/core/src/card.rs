// SPDX-License-Identifier: Apache-2.0
//! A grammar card in parts: the rule in one sentence, what else there is to know, and each example with its meaning.
//! In an example the text has a star before and after what shows the point: `Eu *gosto de* peixe.` In a sentence they
//! stand around each word of the language learned: `“To like” is *gostar de*.` Nobody sees the stars.

use crate::course::Note;

const STAR: char = '*';

/// Pieces of a text one after the other, and whether each of them stands out.
pub type Pieces<'a> = Vec<(&'a str, bool)>;

#[derive(Clone, Debug, PartialEq)]
pub enum Part<'a> {
    /// The first sentence, which says it.
    Rule(Pieces<'a>),
    More(Pieces<'a>),
    Example {
        text: Pieces<'a>,
        /// Nothing below a sum such as "de + o = do", which is one line.
        meaning: &'a str,
    },
}

/// What follows a sign. A star behind it belongs to what is before: `Ask *¿Quieres?* first.`
fn behind(text: &str, i: usize, c: char) -> &str {
    let after = &text[i + c.len_utf8()..];
    after.strip_prefix(STAR).unwrap_or(after)
}

/// Behind each sentence of a text.
fn ends(text: &str) -> Vec<usize> {
    let mut out: Vec<usize> = text
        .char_indices()
        .filter(|(i, c)| {
            // What stands in brackets belongs to what is before it, and so does what goes on with a small letter: "Ask Onde
            // fica…? for a building."
            let after = behind(text, *i, *c);
            let next = after.trim_start().trim_start_matches(STAR);
            let goes_on = next.starts_with(|c: char| c == '(' || c.is_lowercase());
            ".!?\u{2026}".contains(*c) && after.starts_with(' ') && !goes_on
        })
        .map(|(i, c)| text.len() - behind(text, i, c).len())
        .collect();
    out.push(text.len());
    out
}

fn pieces(own: &str) -> Pieces<'_> {
    own.split(STAR).enumerate().map(|(i, t)| (t, i % 2 == 1)).filter(|t| !t.0.is_empty()).collect()
}

/// Adds what is told. The first sentence of all is the rule.
fn tell<'a>(out: &mut Vec<Part<'a>>, text: &'a str) {
    let is_first = !out.iter().any(|p| matches!(p, Part::Rule(_)));
    let (rule, more) = text.split_at(if is_first { ends(text)[0] } else { 0 });
    if !rule.is_empty() {
        out.push(Part::Rule(pieces(rule)));
    }
    if !more.trim().is_empty() {
        out.push(Part::More(pieces(more.trim())));
    }
}

fn joined(pieces: &Pieces) -> String {
    pieces.iter().map(|t| t.0).collect()
}

impl Note {
    /// All of it, as it is read.
    pub fn text(&self) -> String {
        self.marked.replace(STAR, "")
    }

    /// The parts in their order. Nothing is left out but the stars and the signs between an example and its meaning.
    pub fn parts(&self) -> Vec<Part<'_>> {
        let mut out: Vec<Part> = Vec::new();
        for line in self.marked.lines() {
            if line.starts_with(STAR) && line.contains(" + ") {
                out.push(Part::Example { text: pieces(line), meaning: "" });
                continue;
            }
            let Some((own, meaning)) = line.split_once(" = ").filter(|p| !p.1.contains(" = ")) else {
                tell(&mut out, line);
                continue;
            };
            // Words before a colon lead to the example, unless the point is among them: "*Querida* Rosa: ¿cómo estás?"
            let own = match own.split_once(": ").filter(|p| p.1.contains(STAR)) {
                Some((lead, own)) => {
                    tell(&mut out, &line[..=lead.len()]);
                    own
                }
                None => own,
            };
            // The meaning has as many sentences as the example, and what follows is told.
            let own_ends = ends(own).len();
            let at = ends(meaning).get(own_ends - 1).copied().unwrap_or(meaning.len());
            let (meaning, rest) = meaning.split_at(at);
            out.push(Part::Example { text: pieces(own), meaning });
            tell(&mut out, rest);
        }
        out
    }

    /// What is wrong with the stars, in words a content writer can act on.
    pub fn faults(&self) -> Vec<String> {
        let mut out = Vec::new();
        let lost = |t: &str| t.contains(STAR).then(|| format!("a star in a title or a meaning: {t}"));
        let sum =
            |t: &str| t.contains('+').then(|| format!("a sum needs a line of its own, or it is broken into two: {t}"));
        out.extend(lost(&self.title));
        out.extend(
            self.marked.lines().filter(|l| l.matches(STAR).count() % 2 > 0).map(|l| format!("a star is missing: {l}")),
        );
        for part in self.parts() {
            let (text, meaning) = match part {
                Part::Rule(t) | Part::More(t) => {
                    let own = joined(&t);
                    out.extend(sum(&own));
                    let loose = |t: &&(&str, bool)| t.1 && t.0.trim() != t.0;
                    if t.iter().filter(loose).count() > 0 {
                        out.push(format!("a star is missing, or stands beside a space: {own}"));
                    }
                    continue;
                }
                Part::Example { text, meaning } => (text, meaning),
            };
            out.extend(lost(meaning));
            let own = joined(&text);
            out.extend(sum(&own).filter(|_| !meaning.is_empty()));
            let mut say = |what: &str| out.push(format!("{what}: {own}"));
            let points: Vec<&str> = text.iter().filter(|t| t.1).map(|t| t.0).collect();
            if points.is_empty() {
                say("no star shows the point of the example");
            }
            // A question can be about its sign, and an ending can be 's.
            let sound = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || "?'\u{2019}".contains(c));
            if !points.iter().all(|t| sound(t.chars().next()) && sound(t.chars().last())) {
                say("a star is missing, or stands beside a space or a sign");
            }
            let plain = text.iter().any(|t| !t.1 && t.0.contains(|c: char| c.is_alphanumeric() || c == '+'));
            if !plain && own.contains(' ') {
                say("everything is marked, so nothing stands out");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{content::a1, Lang};

    fn note(title: &str, text: &str) -> Note {
        Note { title: title.into(), marked: text.into() }
    }

    #[test]
    fn a_card_falls_into_rule_and_examples() {
        let n = note(
            "Vire, siga",
            "Change the end: *virar*, *vire*. *Seguir* becomes *siga*.\n*Vire* à esquerda. = Turn left.\nAnd so: *Siga* em frente. = Go on. It is short.",
        );
        assert_eq!(
            n.parts(),
            [
                Part::Rule(vec![
                    ("Change the end: ", false),
                    ("virar", true),
                    (", ", false),
                    ("vire", true),
                    (".", false)
                ]),
                Part::More(vec![("Seguir", true), (" becomes ", false), ("siga", true), (".", false)]),
                Part::Example { text: vec![("Vire", true), (" à esquerda.", false)], meaning: "Turn left." },
                Part::More(vec![("And so:", false)]),
                Part::Example { text: vec![("Siga", true), (" em frente.", false)], meaning: "Go on." },
                Part::More(vec![("It is short.", false)]),
            ]
        );
    }

    #[test]
    fn a_point_can_be_an_ending_or_stand_before_a_colon() {
        let n = note(
            "Letters",
            "It ends in -a.\nmédic*a* = doctor\n*Querida* Rosa: ¿cómo estás? = Dear Rosa, how are you?",
        );
        assert_eq!(n.text(), "It ends in -a.\nmédica = doctor\nQuerida Rosa: ¿cómo estás? = Dear Rosa, how are you?");
        let own: Vec<_> = n
            .parts()
            .into_iter()
            .filter_map(|p| if let Part::Example { text, .. } = p { Some(text) } else { None })
            .collect();
        assert_eq!(own, [[("médic", false), ("a", true)], [("Querida", true), (" Rosa: ¿cómo estás?", false)]]);
        assert_eq!(n.faults(), [""; 0]);
    }

    #[test]
    fn a_sum_is_one_line() {
        let n = note("From", "De joins the word for the.\n*de* + *o* = *do*\n*Do* Brasil. = From Brazil.");
        let sum = vec![("de", true), (" + ", false), ("o", true), (" = ", false), ("do", true)];
        assert_eq!(n.parts()[1], Part::Example { text: sum, meaning: "" });
        assert_eq!(n.faults(), [""; 0]);
        for text in ["A rule: de + o = do.", "A rule: de + o = do, de + a = da."] {
            assert!(note("Here", text).faults()[0].contains("line of its own"), "{text}");
        }
    }

    #[test]
    fn a_question_inside_a_sentence_does_not_end_it() {
        let n = note("Near", "Ask *Onde fica\u{2026}?* for a building. *De* is short.\nFica *longe*? = Is it far?");
        let rule = vec![("Ask ", false), ("Onde fica\u{2026}?", true), (" for a building.", false)];
        assert_eq!(n.parts()[..2], [Part::Rule(rule), Part::More(vec![("De", true), (" is short.", false)])]);
        let n = note("Offer", "Ask *Queres?* It is short.\nWith *de*: *do* Brasil = from Brazil");
        assert_eq!(n.parts()[0], Part::Rule(vec![("Ask ", false), ("Queres?", true)]));
        assert_eq!(n.parts()[2], Part::More(vec![("With ", false), ("de", true), (":", false)]));
        assert_eq!(n.faults(), [""; 0]);
    }

    #[test]
    fn a_wrong_star_is_found() {
        let faults = |text: &str| note("Here", &format!("The rule.\n{text}")).faults();
        assert_eq!(faults("Vire *à* esquerda. = Turn left."), [""; 0]);
        assert_eq!(faults("Tem passaporte*?* = Do you have a passport?"), [""; 0]);
        assert_eq!(faults("*de* + *o* = do"), [""; 0]);
        assert_eq!(faults("Rosa*'s* cat = o gato da Rosa"), [""; 0]);
        for (text, fault) in [
            ("Vire à esquerda. = Turn left.", "no star"),
            ("*Vire à esquerda. = Turn left.", "a star is missing"),
            ("*Vire *à esquerda. = Turn left.", "a star is missing"),
            ("*Vire à esquerda*. = Turn left.", "everything"),
            ("*Vire* à esquerda. = *Turn* left.", "a title or a meaning"),
            ("Say *vire.", "a star is missing"),
            ("Say* vire*.", "beside a space"),
        ] {
            let all = faults(text);
            assert!(all.iter().any(|f| f.contains(fault)), "{text}: {all:?}");
        }
    }

    #[test]
    fn every_card_keeps_its_words() {
        for (to, tip) in &a1().tips {
            for n in Lang::ALL.into_iter().filter_map(|from| tip.note(from)) {
                let parts = n.parts();
                let mut text = String::new();
                for p in &parts {
                    match p {
                        Part::Rule(t) | Part::More(t) => text += &joined(t),
                        Part::Example { text: own, meaning } => {
                            own.iter().for_each(|t| text += t.0);
                            text += meaning;
                        }
                    }
                }
                let bare = |t: &str| t.chars().filter(|c| !c.is_whitespace() && *c != '=').collect::<String>();
                assert_eq!(bare(&text), bare(&n.text()), "{to:?} {}", tip.id);
                assert_eq!(parts.iter().filter(|p| matches!(p, Part::Rule(_))).count(), 1, "{to:?} {}", tip.id);
            }
        }
    }
}
