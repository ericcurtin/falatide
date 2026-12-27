// SPDX-License-Identifier: Apache-2.0
//! A grammar card in parts: the rule in one sentence, what else there is to know, and each example with its meaning.
//! In an example the text has a star before and after what shows the point: `Eu *gosto de* peixe.` Nobody sees the stars.

use crate::course::Note;

const STAR: char = '*';

#[derive(Clone, Debug, PartialEq)]
pub enum Part<'a> {
    /// The first sentence, which says it.
    Rule(&'a str),
    More(&'a str),
    Example {
        /// Pieces of the example one after the other, and whether each of them shows the point.
        text: Vec<(&'a str, bool)>,
        /// Nothing below a sum such as "de + o = do", which is one line.
        meaning: &'a str,
    },
}

/// Behind each sentence of a text.
fn ends(text: &str) -> Vec<usize> {
    let mut out: Vec<usize> = text
        .char_indices()
        .filter(|(i, c)| {
            // What stands in brackets belongs to what is before it, and so does what goes on with a small letter: "Ask Onde
            // fica…? for a building."
            let after = &text[i + c.len_utf8()..];
            let goes_on = after.trim_start().starts_with(|c: char| c == '(' || c.is_lowercase());
            ".!?\u{2026}".contains(*c) && after.starts_with(' ') && !goes_on
        })
        .map(|(i, c)| i + c.len_utf8())
        .collect();
    out.push(text.len());
    out
}

fn pieces(own: &str) -> Vec<(&str, bool)> {
    own.split(STAR).enumerate().map(|(i, t)| (t, i % 2 == 1)).filter(|t| !t.0.is_empty()).collect()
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
                out.push(Part::More(line));
                continue;
            };
            // Words before a colon lead to the example, unless the point is among them: "*Querida* Rosa: ¿cómo estás?"
            let own = match own.split_once(": ").filter(|p| !p.0.contains(STAR)) {
                Some((lead, own)) => {
                    out.push(Part::More(&line[..=lead.len()]));
                    own
                }
                None => own,
            };
            // The meaning has as many sentences as the example, and what follows is told.
            let own_ends = ends(own).len();
            let at = ends(meaning).get(own_ends - 1).copied().unwrap_or(meaning.len());
            let (meaning, rest) = meaning.split_at(at);
            out.push(Part::Example { text: pieces(own), meaning });
            if !rest.trim().is_empty() {
                out.push(Part::More(rest.trim()));
            }
        }
        // The first sentence is the rule.
        let first = out.iter().enumerate().find_map(|(i, p)| if let Part::More(t) = p { Some((i, *t)) } else { None });
        if let Some((at, text)) = first {
            let end = ends(text)[0];
            out[at] = Part::Rule(&text[..end]);
            if !text[end..].trim().is_empty() {
                out.insert(at + 1, Part::More(text[end..].trim()));
            }
        }
        out
    }

    /// What is wrong with the stars, in words a content writer can act on.
    pub fn faults(&self) -> Vec<String> {
        let mut out = Vec::new();
        let lost = |t: &str| t.contains(STAR).then(|| format!("a star outside of an example: {t}"));
        let sum =
            |t: &str| t.contains('+').then(|| format!("a sum needs a line of its own, or it is broken into two: {t}"));
        out.extend(lost(&self.title));
        for part in self.parts() {
            let (text, meaning) = match part {
                Part::Rule(t) | Part::More(t) => {
                    out.extend(lost(t));
                    out.extend(sum(t));
                    continue;
                }
                Part::Example { text, meaning } => (text, meaning),
            };
            out.extend(lost(meaning));
            let own: String = text.iter().map(|t| t.0).collect();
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
            "Change the end: virar, vire. “Seguir” becomes “siga”.\n*Vire* à esquerda. = Turn left.\nAnd so: *Siga* em frente. = Go on. It is short.",
        );
        assert_eq!(
            n.parts(),
            [
                Part::Rule("Change the end: virar, vire."),
                Part::More("“Seguir” becomes “siga”."),
                Part::Example { text: vec![("Vire", true), (" à esquerda.", false)], meaning: "Turn left." },
                Part::More("And so:"),
                Part::Example { text: vec![("Siga", true), (" em frente.", false)], meaning: "Go on." },
                Part::More("It is short."),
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
        let n = note("Near", "Ask Onde fica\u{2026}? for a building. It is short.\nFica *longe*? = Is it far?");
        assert_eq!(n.parts()[..2], [Part::Rule("Ask Onde fica\u{2026}? for a building."), Part::More("It is short.")]);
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
            ("*Vire* à esquerda. = *Turn* left.", "outside"),
            ("Say *vire*.", "outside"),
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
                        Part::Rule(t) | Part::More(t) => text += t,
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
