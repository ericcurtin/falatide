// SPDX-License-Identifier: Apache-2.0
//! Tells whether a sentence holds a word of the course, in whatever form. It is made for sentences that are known to
//! use the word, and only has to tell "Usas o computador?" from "Que tamanho vestes?" for `usar`.

use crate::{
    answer::{plain, words},
    content::{Kind, Word},
    Lang,
};

/// Left out where a word of the course has more to it, as in "em cima de".
fn small(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::En => &["to", "a", "an", "the", "your", "of", "be", "from"],
        Lang::Pt | Lang::Br => &["o", "a", "os", "as", "um", "uma", "de", "se"],
        Lang::Es => &["el", "la", "los", "las", "un", "una", "de", "se"],
    }
}

/// Forms that no rule below gives, each row led by the word itself.
fn odd(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::En => &[
            "be am is are was were i'm it's that's he's she's",
            "foot feet",
            "child children",
            "break broke",
            "win won",
            "fall fell",
        ],
        Lang::Pt | Lang::Br => &[
            "ser sou és é somos são era foi",
            "saber sei",
            "ler lê lês leio",
            "rir ri rindo",
            "pé pés",
            "poder posso",
            "ter tenho tens tem têm temos",
            "ir vou vais vai vamos vão",
            "vir vem vens venho",
            "ver vejo vê vês",
            "dar dá dou",
            "pôr põe pus puseste",
            "em no na nos nas num numa",
            "de do da dos das",
        ],
        Lang::Es => &[
            "ser soy eres es somos son era fue",
            "saber sé",
            "tener tengo",
            "ir voy vas va vamos van",
            "ver veo ves ve",
            "dar da doy",
            "reír riendo",
            "sonreír sonriendo",
        ],
    }
}

/// What a noun, an adjective or a small word may end in after the part that stays.
const ENDS: [&str; 20] = [
    "", "a", "o", "e", "s", "as", "os", "es", "is", "ns", "ã", "ães", "ões", "ãos", "ês", "ces", "ies", "inha", "er",
    "ny",
];

fn bare(text: &str) -> String {
    text.chars().map(plain).collect()
}

/// The stems of a verb: that of the dictionary, and those with another vowel or spelling, as in "costar", "cuesta".
fn stems(verb: &str, lang: Lang) -> Vec<String> {
    let verb = bare(verb);
    if lang == Lang::En {
        let last = verb.chars().last().map(String::from).unwrap_or_default();
        let mut out = vec![verb.trim_end_matches('e').to_string(), format!("{verb}{last}")];
        out.extend(verb.strip_suffix('y').map(|v| format!("{v}i")));
        return out;
    }
    let whole = verb.strip_suffix("-se").or(verb.strip_suffix("se")).filter(|v| v.ends_with('r')).unwrap_or(&verb);
    let stem = ["ar", "er", "ir", "or"].iter().find_map(|e| whole.strip_suffix(e)).unwrap_or(whole);
    let mut out = vec![stem.to_string()];
    if let Some((at, vowel)) = stem.char_indices().rfind(|(_, c)| "eou".contains(*c)) {
        let others: &[&str] = match vowel {
            'e' => &["ie", "i"],
            'o' => &["ue", "u"],
            _ => &["ue"],
        };
        out.extend(others.iter().map(|o| format!("{}{o}{}", &stem[..at], &stem[at + 1..])));
    }
    for stem in out.clone() {
        let others: &[&str] = match stem.chars().last() {
            Some('c') => &["qu", "z"],
            Some('z') => &["c"],
            Some('g') => &["j", "gu"],
            _ => &[],
        };
        out.extend(others.iter().map(|o| format!("{}{o}", &stem[..stem.len() - 1])));
    }
    out
}

fn is_form(word: &str, other: &str, verb: bool, lang: Lang) -> bool {
    let listed = |row: &str| {
        let mut row = row.split(' ');
        row.next() == Some(word) && row.any(|f| f == other)
    };
    if word == other || odd(lang).iter().any(|row| listed(row)) {
        return true;
    }
    let (a, b) = (bare(word), bare(other));
    if verb {
        return stems(word, lang).iter().any(|s| s.len() >= 2 && b.starts_with(s.as_str()));
    }
    let a = if a.len() > 3 { a.trim_end_matches('s') } else { &a };
    let same = a.chars().zip(b.chars()).take_while(|(a, b)| a == b).count();
    let changes = if a.ends_with("ao") { 2 } else { 1 };
    let end: String = other.chars().skip(same).collect();
    same >= 3 && same + changes >= a.chars().count() && ENDS.contains(&end.as_str())
}

/// Whether the sentence holds the word just as its card shows it.
pub fn shows_as_it_is(word: &Word, sentence: &str, lang: Lang) -> bool {
    let (word, sentence) = (words(word.text().get(lang)), words(sentence));
    // Without the article of a noun.
    let word = if word.len() == 2 && small(lang).contains(&word[0].as_str()) { &word[1..] } else { &word };
    sentence.windows(word.len().max(1)).any(|part| part == word)
}

/// Whether the sentence holds the word as its card shows it, or another form of that.
pub fn shows(word: &Word, sentence: &str, lang: Lang) -> bool {
    // The days: "segunda-feira", or "segunda" for short. And "seventy" in "seventy-eight".
    let short = |w: String| match w.split_once('-') {
        Some((first, rest)) if rest.starts_with("feira") || first.ends_with("ty") => first.to_string(),
        _ => w,
    };
    let mut parts = words(word.text().get(lang));
    if parts.iter().any(|p| !small(lang).contains(&p.as_str())) {
        parts.retain(|p| !small(lang).contains(&p.as_str()));
    }
    let sentence: Vec<String> = words(sentence).into_iter().map(short).collect();
    parts.into_iter().map(short).any(|part| {
        let ends = ["ar", "er", "ir", "arse", "erse", "irse", "ar-se", "er-se", "ir-se"];
        let verb = word.kind == Kind::Verb || word.kind == Kind::Phrase && ends.iter().any(|e| part.ends_with(e));
        sentence.iter().any(|other| is_form(&part, other, verb, lang))
    })
}
