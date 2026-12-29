// SPDX-License-Identifier: Apache-2.0
//! Checks typed answers. Punctuation and spacing never matter. A missing accent, hyphen or capital is
//! accepted with a note. A different word is wrong, even if it is only one letter away.

use crate::{
    content::{a1, spoken},
    round::pieces,
    Lang,
};
use std::{collections::HashSet, sync::OnceLock};

/// What is right holds the accepted answer that was meant, in its correct spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Right(String),
    /// Right apart from a capital that belongs to the word, as in a name.
    Capitals(String),
    /// Right apart from accents or hyphens.
    Accents(String),
    /// One letter is off, and no word of the course is spelled that way. Holds the part before the slip.
    Typo(String),
    Wrong,
}

impl Verdict {
    pub fn is_right(&self) -> bool {
        matches!(self, Verdict::Right(_) | Verdict::Capitals(_) | Verdict::Accents(_))
    }

    /// One letter is off.
    pub fn is_near(&self) -> bool {
        matches!(self, Verdict::Typo(_))
    }
}

/// The base letter of an accented one.
pub(crate) fn plain(c: char) -> char {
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

/// Whether two texts are the same words. For a noun the second may carry an article the first lacks.
pub fn same(typed: &str, answer: &str, lang: Lang, noun: bool) -> bool {
    let (typed, answer) = (words(typed), words(answer));
    typed == answer || noun && typed == without_article(&answer, lang)
}

/// Compares `typed` with the accepted answers; the first one is the model answer.
/// For a single noun, `noun` lets the article be left out, but a wrong one is still wrong.
pub fn check<'a>(typed: &str, accepted: impl IntoIterator<Item = &'a str>, lang: Lang, noun: bool) -> Verdict {
    let raw = typed;
    let mut typed = words(typed);
    if noun && lang == Lang::En {
        typed = without_article(&typed, lang).to_vec();
    }
    if typed.is_empty() {
        return Verdict::Wrong;
    }
    let (mut near, mut typo) = (None, None);
    for answer in accepted {
        let full = words(answer);
        let bare = without_article(&full, lang);
        let options: &[&[String]] = if noun { &[&full, bare] } else { &[&full] };
        for option in options {
            if typed == *option {
                let answer = answer.to_string();
                return if misses_capital(raw, &answer) { Verdict::Capitals(answer) } else { Verdict::Right(answer) };
            }
            if near.is_none() && only_misses_accents(&open_hyphens(&typed), &open_hyphens(option)) {
                near = Some(answer.to_string());
            }
            if typo.is_none() && is_typo(&typed, option, lang) {
                typo = Some(start(&typed.join(" "), &option.join(" ")));
            }
        }
    }
    near.map(Verdict::Accents).or(typo.map(Verdict::Typo)).unwrap_or(Verdict::Wrong)
}

/// Whether a capital is missing that the word has anywhere, not only at the start of a sentence.
fn misses_capital(typed: &str, answer: &str) -> bool {
    let first = |w: &str| w.chars().find(|c| c.is_alphabetic());
    let answer = pieces(answer);
    let typed: Vec<&str> = typed.split_whitespace().filter(|w| first(w).is_some()).collect();
    // With an article left out the words are compared from the end.
    typed.iter().rev().zip(answer.iter().rev()).any(|(t, a)| {
        let (t, a) = (first(t), first(a));
        a.is_some_and(char::is_uppercase) && t.is_some_and(char::is_lowercase)
    })
}

/// Every word that is spoken in the course, in one language.
pub(crate) fn known(lang: Lang) -> &'static HashSet<String> {
    static ALL: [OnceLock<HashSet<String>>; Lang::ALL.len()] = [const { OnceLock::new() }; Lang::ALL.len()];
    ALL[lang as usize].get_or_init(|| {
        let texts = a1().units.iter().flat_map(spoken);
        texts.flat_map(|(_, text)| text.all(lang).flat_map(words).collect::<Vec<_>>()).collect()
    })
}

/// One slip in one longer word, or only the spaces are wrong.
fn is_typo(typed: &[String], answer: &[String], lang: Lang) -> bool {
    const SHORTEST: usize = 4;
    if typed.len() != answer.len() {
        return typed.concat() == answer.concat() && answer.concat().chars().count() >= SHORTEST;
    }
    let mut off = typed.iter().zip(answer).filter(|(t, a)| t != a);
    let (Some((t, a)), None) = (off.next(), off.next()) else { return false };
    let (t_plain, a_plain): (Vec<char>, Vec<char>) = (t.chars().map(plain).collect(), a.chars().map(plain).collect());
    if a_plain.len() + 1 == SHORTEST {
        // Of a short word only a letter that was left out is a slip, and not where another word is left, with or
        // without its accents.
        let is_word = |w: &String| w.chars().map(plain).eq(t_plain.iter().copied());
        return t_plain.len() + 1 == a_plain.len() && one_slip(&t_plain, &a_plain) && !known(lang).iter().any(is_word);
    }
    a_plain.len() >= SHORTEST && !known(lang).contains(t) && one_slip(&t_plain, &a_plain)
}

/// A letter changed, left out, added, or two neighbours swapped.
fn one_slip(a: &[char], b: &[char]) -> bool {
    let from = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    let (a, b) = (&a[from..], &b[from..]);
    match (a, b) {
        ([], []) => false,
        _ if a.len() == b.len() => a[1..] == b[1..] || a.len() >= 2 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..],
        _ if a.len() == b.len() + 1 => a[1..] == *b,
        _ => a.len() + 1 == b.len() && *a == b[1..],
    }
}

/// The part of `answer` that `typed` has right from the start.
fn start(typed: &str, answer: &str) -> String {
    let same = typed.chars().zip(answer.chars()).take_while(|(t, a)| plain(*t) == plain(*a)).count();
    answer.chars().take(same).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(typed: &str, answer: &str) -> Verdict {
        check(typed, [answer], Lang::Pt, false)
    }

    fn right(answer: &str) -> Verdict {
        Verdict::Right(answer.into())
    }

    #[test]
    fn case_punctuation_and_spaces_do_not_matter() {
        assert_eq!(pt("  bom dia ", "Bom dia!"), right("Bom dia!"));
        assert_eq!(check("¿Cómo estás", ["¿Cómo estás?"], Lang::Es, false), right("¿Cómo estás?"));
        assert_eq!(check("I\u{2019}m fine", ["I'm fine."], Lang::En, false), right("I'm fine."));
    }

    #[test]
    fn missing_accents_get_a_note() {
        assert_eq!(pt("o pao", "o pão"), Verdict::Accents("o pão".into()));
        assert_eq!(pt("pequeno-almoco", "pequeno-almoço"), Verdict::Accents("pequeno-almoço".into()));
        assert_eq!(pt("o pequeno almoço", "o pequeno-almoço"), Verdict::Accents("o pequeno-almoço".into()));
        assert_eq!(pt("o pa\u{303}o", "o pão"), right("o pão"));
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
        assert_eq!(noun("barco"), right("o barco"));
        assert_eq!(noun("o barco"), right("o barco"));
        assert_eq!(noun("a barco"), Verdict::Wrong);
        for typed in ["boat", "a boat", "the boat"] {
            assert_eq!(check(typed, ["boat"], Lang::En, true), right("boat"));
        }
    }

    #[test]
    fn an_exact_alternative_beats_a_near_one() {
        assert_eq!(check("esta", ["está", "esta"], Lang::Pt, false), right("esta"));
        let thanks = |typed| check(typed, ["obrigado", "obrigada"], Lang::Pt, false);
        assert_eq!((thanks("Obrigada"), thanks("obrigado!")), (right("obrigada"), right("obrigado")));
    }

    #[test]
    fn a_missing_capital_gets_a_note_only_where_the_word_has_one() {
        let en = |typed, answer| check(typed, [answer], Lang::En, false);
        assert_eq!(en("i'm fine", "I'm fine."), Verdict::Capitals("I'm fine.".into()));
        assert_eq!(en("monday", "Monday"), Verdict::Capitals("Monday".into()));
        assert_eq!(en("see you later", "See you later!"), right("See you later!"));
        assert_eq!(check("lisboa", ["Lisboa"], Lang::Pt, true), Verdict::Capitals("Lisboa".into()));
    }

    #[test]
    fn a_slip_of_one_letter_is_close_but_not_right() {
        let start = |typed, answer| match pt(typed, answer) {
            Verdict::Typo(start) => start,
            other => panic!("{typed}: {other:?}"),
        };
        assert_eq!(start("o barko", "o barco"), "o bar");
        assert_eq!(start("o caranguejjo", "o caranguejo"), "o caranguej");
        assert_eq!(start("a pria", "a praia"), "a pr");
        assert_eq!(start("o braco", "o barco"), "o b");
        assert_eq!(start("atélogo", "até logo"), "até");
        // Of a short word a letter may be missing, but no other one be there instead.
        assert_eq!(start("o mr", "o mar"), "o m");
        assert_eq!(pt("o mor", "o mar"), Verdict::Wrong);
        assert_eq!(pt("s", "sim"), Verdict::Wrong);
        // "s\u{f3}" is a word, and "sol" without its last letter looks like it.
        assert_eq!(pt("a", "as"), Verdict::Wrong);
        // A word of the course is never a slip.
        assert_eq!(pt("a gata", "o gato"), Verdict::Wrong);
        assert_eq!(pt("quatro", "quarto"), Verdict::Wrong);
        assert_eq!(pt("barcos e mais", "barco"), Verdict::Wrong);
    }
}
