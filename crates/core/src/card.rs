// SPDX-License-Identifier: Apache-2.0
//! A grammar card in parts: the rule in one sentence, what else there is to know, and each example with its meaning.
//! The words that show the point are marked: those that the card itself talks about, as far as that can be told.

use crate::course::Note;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub enum Part<'a> {
    /// The first sentence, which says it.
    Rule(&'a str),
    More(&'a str),
    Example {
        /// Pieces of the example one after the other, and whether each of them shows the point.
        text: Vec<(&'a str, bool)>,
        meaning: &'a str,
    },
}

/// Letters, with a hyphen or an apostrophe between them.
fn words(text: &str) -> Vec<&str> {
    let inside = |c: char| c.is_alphabetic() || matches!(c, '-' | '\'' | '\u{2019}');
    let all = text.split(|c: char| !inside(c)).map(|w| w.trim_matches(|c: char| !c.is_alphabetic()));
    all.filter(|w| !w.is_empty()).collect()
}

fn low(text: &str) -> BTreeSet<String> {
    words(text).into_iter().map(str::to_lowercase).collect()
}

/// Behind each sentence of a text.
fn ends(text: &str) -> Vec<usize> {
    let mut out: Vec<usize> = text
        .char_indices()
        .filter(|(i, c)| {
            // What stands in brackets belongs to what is before it.
            let after = &text[i + c.len_utf8()..];
            ".!?\u{2026}".contains(*c) && after.starts_with(' ') && !after.starts_with(" (")
        })
        .map(|(i, c)| i + c.len_utf8())
        .collect();
    out.push(text.len());
    out
}

/// What stands in quotes, and the text without the long quotes: these are mostly what one should not say.
fn quotes(text: &str) -> (BTreeSet<String>, String) {
    let (mut said, mut rest, mut left) = (BTreeSet::new(), String::new(), text);
    while let Some((before, open)) = left.find(['\u{201c}', '\u{ab}', '"']).map(|i| left.split_at(i)) {
        let mark = open.chars().next().map_or(0, char::len_utf8);
        let Some(end) = open[mark..].find(['\u{201d}', '\u{bb}', '"']) else { break };
        let inside = &open[mark..mark + end];
        rest.push_str(before);
        if words(inside).len() <= 2 {
            said.extend(low(inside));
            rest.push_str(inside);
        }
        rest.push(' ');
        left = &open[mark + end..];
        left = &left[left.chars().next().map_or(0, char::len_utf8)..];
    }
    rest.push_str(left);
    (said, rest)
}

impl Note {
    /// The parts in their order. Nothing is left out but the signs between an example and its meaning.
    pub fn parts(&self) -> Vec<Part<'_>> {
        let mut out: Vec<Part> = Vec::new();
        let mut examples: Vec<(usize, &str)> = Vec::new();
        for line in self.text.lines() {
            let Some((own, meaning)) = line.split_once(" = ").filter(|p| !p.1.contains(" = ")) else {
                out.push(Part::More(line));
                continue;
            };
            // Words before a colon lead to the example.
            let own = match own.split_once(": ") {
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
            examples.push((out.len(), own));
            out.push(Part::Example { text: vec![], meaning });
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
                examples.iter_mut().filter(|e| e.0 > at).for_each(|e| e.0 += 1);
            }
        }
        let told: Vec<&str> =
            out.iter().filter_map(|p| if let Part::Rule(t) | Part::More(t) = p { Some(*t) } else { None }).collect();
        let (mut said, rest) = quotes(&told.join("\n"));
        let (more, title) = quotes(&self.title);
        said.extend(more);
        let (title, rest) = (low(&title), low(&rest));
        for (at, own) in examples {
            if let Part::Example { text, meaning } = &mut out[at] {
                *text = marked(own, meaning, [&title, &said, &rest]);
            }
        }
        out
    }
}

/// So small and common in one of the languages that they say nothing about another one.
const COMMON: [&str; 21] = [
    "do", "no", "as", "me", "to", "of", "in", "on", "de", "so", "is", "it", "an", "at", "he", "we", "my", "or", "a",
    "o", "e",
];

/// Splits an example at the words that show the point: those of the title, or else in quotes, or else of the rule.
fn marked<'a>(own: &'a str, meaning: &str, [title, said, rule]: [&BTreeSet<String>; 3]) -> Vec<(&'a str, bool)> {
    let all = words(own);
    // A word that is the same in both languages needs no mark, nor does somebody's name.
    let mut same = low(meaning);
    same.extend(words(meaning).iter().filter_map(|w| w.strip_suffix("'s")).map(str::to_lowercase));
    let find = |shows: &dyn Fn(&String) -> bool| -> Vec<&str> {
        all.iter().copied().filter(|w| shows(&w.to_lowercase())).collect()
    };
    let long = |w: &String| w.chars().count();
    let steps: [&dyn Fn(&String) -> bool; 3] = [
        &|w| title.contains(w) && !same.contains(w) && long(w) > 1 && !COMMON.contains(&w.as_str()),
        &|w| said.contains(w) && (long(w) <= 3 || !same.contains(w)),
        &|w| rule.contains(w) && !same.contains(w) && long(w) > 2,
    ];
    let points = steps.into_iter().map(find).find(|p| !p.is_empty()).unwrap_or_default();
    // Where everything is marked nothing is.
    if points.is_empty() || points.len() == all.len() {
        return vec![(own, false)];
    }
    let (mut out, mut from) = (Vec::new(), 0);
    for w in all {
        let at = w.as_ptr() as usize - own.as_ptr() as usize;
        if points.contains(&w) {
            if at > from {
                out.push((&own[from..at], false));
            }
            out.push((w, true));
            from = at + w.len();
        }
    }
    if from < own.len() {
        out.push((&own[from..], false));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{content::a1, Lang};

    fn note(title: &str, text: &str) -> Note {
        Note { title: title.into(), text: text.into() }
    }

    #[test]
    fn a_card_falls_into_rule_and_examples() {
        let n = note(
            "Vire, siga",
            "Change the end: virar, vire. “Seguir” becomes “siga”.\nVire à esquerda. = Turn left.\nAnd so: Siga em frente. = Go on. It is short.",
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
    fn every_card_keeps_its_words_and_most_show_their_point() {
        let (mut all, mut shown, mut plain) = (0, 0, vec![]);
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
                assert_eq!(bare(&text), bare(&n.text), "{to:?} {}", tip.id);
                assert_eq!(parts.iter().filter(|p| matches!(p, Part::Rule(_))).count(), 1, "{to:?} {}", tip.id);
                all += 1;
                let points = |p: &Part| matches!(p, Part::Example { text, .. } if text.iter().any(|t| t.1));
                if parts.iter().any(points) {
                    shown += 1;
                } else {
                    plain.push(format!("{to:?} {}", tip.id));
                }
            }
        }
        assert!(shown * 100 > all * 85, "{shown} of {all}, not {plain:?}");
    }
}
