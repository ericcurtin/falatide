// SPDX-License-Identifier: Apache-2.0
//! Checks typed answers. Case, punctuation and spacing never matter. A missing accent is accepted
//! with a note, and so is a missing hyphen. A different word is wrong, even if it is only one letter away.

use crate::Lang;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Right,
    /// Right apart from accents or hyphens. Holds the correct spelling.
    Accents(String),
    Wrong,
}

impl Verdict {
    pub fn is_right(&self) -> bool {
        *self != Verdict::Wrong
    }
}

/// The base letter of an accented one.
fn plain(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c => c,
    }
}

/// Joins letters and separate accent marks, which some keyboards send.
fn compose(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let row = match c {
            '\u{300}' => "aàeèiìoòuù",
            '\u{301}' => "aáeéiíoóuú",
            '\u{302}' => "aâeêiîoôuû",
            '\u{303}' => "aãoõnñ",
            '\u{308}' => "aäeëiïoöuü",
            '\u{327}' => "cç",
            _ => {
                out.push(c);
                continue;
            }
        };
        let Some(last) = out.pop() else { continue };
        let pairs: Vec<char> = row.chars().collect();
        out.push(pairs.chunks(2).find(|p| p[0] == last).map_or(last, |p| p[1]));
    }
    out
}

/// Lower-case words without punctuation. Apostrophes and hyphens inside a word stay.
pub fn words(text: &str) -> Vec<String> {
    let text = compose(&text.to_lowercase()).replace(['\u{2019}', '\u{2018}', '`', '\u{b4}'], "'");
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-'))
        .map(|w| w.trim_matches(['\'', '-']).to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

/// The same words with some accents left out. An accent that was typed must be the right one:
/// "avó" is not a careless "avô", it is somebody else.
fn only_misses_accents(typed: &[String], answer: &[String]) -> bool {
    let same = |t: &String, a: &String| {
        t.chars().count() == a.chars().count() && t.chars().zip(a.chars()).all(|(t, a)| t == a || t == plain(a))
    };
    typed.len() == answer.len() && typed.iter().zip(answer).all(|(t, a)| same(t, a))
}

fn without_article(words: &[String], lang: Lang) -> &[String] {
    match words {
        [first, rest @ ..] if !rest.is_empty() && lang.articles().contains(&first.as_str()) => rest,
        all => all,
    }
}

/// The words with hyphens opened up, so that a forgotten or an extra one can be forgiven.
fn open_hyphens(words: &[String]) -> Vec<String> {
    words.iter().flat_map(|w| w.split('-')).map(str::to_string).collect()
}

/// Compares `typed` with the accepted answers; the first one is the model answer.
/// For a single noun, `noun` lets the article be left out, but a wrong one is still wrong.
pub fn check<'a>(typed: &str, accepted: impl IntoIterator<Item = &'a str>, lang: Lang, noun: bool) -> Verdict {
    let typed = words(typed);
    if typed.is_empty() {
        return Verdict::Wrong;
    }
    let mut near = None;
    for answer in accepted {
        let full = words(answer);
        let bare = without_article(&full, lang);
        let options: &[&[String]] = if noun { &[&full, bare] } else { &[&full] };
        for option in options {
            if typed == *option {
                return Verdict::Right;
            }
            if near.is_none() && only_misses_accents(&open_hyphens(&typed), &open_hyphens(option)) {
                near = Some(answer.to_string());
            }
        }
    }
    near.map_or(Verdict::Wrong, Verdict::Accents)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(typed: &str, answer: &str) -> Verdict {
        check(typed, [answer], Lang::Pt, false)
    }

    #[test]
    fn case_punctuation_and_spaces_do_not_matter() {
        assert_eq!(pt("  bom dia ", "Bom dia!"), Verdict::Right);
        assert_eq!(check("¿Cómo estás", ["¿Cómo estás?"], Lang::Es, false), Verdict::Right);
        assert_eq!(check("I\u{2019}m fine", ["I'm fine."], Lang::En, false), Verdict::Right);
    }

    #[test]
    fn missing_accents_get_a_note() {
        assert_eq!(pt("o pao", "o pão"), Verdict::Accents("o pão".into()));
        assert_eq!(pt("pequeno-almoco", "pequeno-almoço"), Verdict::Accents("pequeno-almoço".into()));
        assert_eq!(pt("o pequeno almoço", "o pequeno-almoço"), Verdict::Accents("o pequeno-almoço".into()));
        assert_eq!(pt("o pa\u{303}o", "o pão"), Verdict::Right);
    }

    #[test]
    fn another_word_is_wrong() {
        assert_eq!(pt("o pau", "o pão"), Verdict::Wrong);
        assert_eq!(pt("a avó", "a avô"), Verdict::Wrong);
        assert_eq!(pt("está", "esta"), Verdict::Wrong);
        assert_eq!(pt("", "o pão"), Verdict::Wrong);
        assert_eq!(pt("Eu estou bem", "Estou bem"), Verdict::Wrong);
    }

    #[test]
    fn a_noun_may_lose_its_article_but_not_change_it() {
        let noun = |typed| check(typed, ["o barco"], Lang::Pt, true);
        assert_eq!(noun("barco"), Verdict::Right);
        assert_eq!(noun("o barco"), Verdict::Right);
        assert_eq!(noun("a barco"), Verdict::Wrong);
    }

    #[test]
    fn an_exact_alternative_beats_a_near_one() {
        assert_eq!(check("esta", ["está", "esta"], Lang::Pt, false), Verdict::Right);
    }
}
