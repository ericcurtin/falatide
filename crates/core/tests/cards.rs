// SPDX-License-Identifier: Apache-2.0
//! The grammar cards: short enough for a small phone, and the first ones shorter still.

use falatide_core::{
    card::Part,
    content::{a1, Note},
    path::{stops, STAGES},
    Direction, Lang,
};
use std::collections::BTreeSet;

/// How wide each letter is in thousandths of its size, in the font for texts and in the bold one, as measured in the
/// fonts of the game.
const WIDTHS: &[(char, u16, u16)] = &[
    (' ', 246, 220),
    ('!', 266, 299),
    ('"', 317, 376),
    ('#', 612, 630),
    ('$', 630, 638),
    ('%', 947, 987),
    ('&', 756, 747),
    ('\'', 158, 185),
    ('(', 305, 326),
    (')', 290, 326),
    ('+', 516, 528),
    (',', 165, 209),
    ('-', 339, 353),
    ('.', 196, 251),
    ('/', 353, 363),
    ('0', 656, 661),
    ('1', 320, 354),
    ('2', 583, 606),
    ('3', 595, 605),
    ('4', 595, 634),
    ('5', 599, 609),
    ('6', 646, 654),
    ('7', 493, 514),
    ('8', 645, 654),
    ('9', 640, 651),
    (':', 207, 260),
    (';', 187, 237),
    ('<', 516, 528),
    ('=', 516, 528),
    ('>', 516, 528),
    ('?', 413, 422),
    ('@', 952, 996),
    ('A', 671, 705),
    ('B', 666, 682),
    ('C', 670, 678),
    ('D', 691, 695),
    ('E', 599, 621),
    ('F', 578, 590),
    ('G', 706, 719),
    ('H', 708, 718),
    ('I', 274, 295),
    ('J', 357, 374),
    ('K', 666, 688),
    ('L', 508, 503),
    ('M', 908, 939),
    ('N', 746, 778),
    ('O', 716, 718),
    ('P', 629, 646),
    ('Q', 719, 718),
    ('R', 660, 679),
    ('S', 641, 649),
    ('T', 553, 572),
    ('U', 719, 720),
    ('V', 657, 676),
    ('W', 957, 990),
    ('X', 652, 707),
    ('Y', 600, 654),
    ('Z', 560, 573),
    ('[', 315, 325),
    ('\\', 341, 363),
    (']', 300, 325),
    ('^', 546, 578),
    ('_', 578, 541),
    ('`', 283, 283),
    ('a', 567, 588),
    ('b', 618, 639),
    ('c', 555, 567),
    ('d', 617, 640),
    ('e', 570, 581),
    ('f', 380, 404),
    ('g', 588, 600),
    ('h', 608, 633),
    ('i', 259, 279),
    ('j', 266, 283),
    ('k', 561, 598),
    ('l', 257, 277),
    ('m', 912, 950),
    ('n', 608, 633),
    ('o', 604, 606),
    ('p', 618, 639),
    ('q', 617, 640),
    ('r', 411, 440),
    ('s', 535, 545),
    ('t', 380, 401),
    ('u', 599, 625),
    ('v', 546, 578),
    ('w', 827, 871),
    ('x', 534, 582),
    ('y', 591, 600),
    ('z', 500, 530),
    ('{', 353, 344),
    ('|', 259, 269),
    ('}', 331, 344),
    ('~', 516, 528),
    ('¡', 266, 299),
    ('ª', 414, 427),
    ('«', 420, 481),
    ('º', 414, 425),
    ('»', 420, 481),
    ('¿', 404, 420),
    ('À', 671, 705),
    ('Á', 671, 705),
    ('É', 599, 621),
    ('à', 567, 588),
    ('á', 567, 588),
    ('â', 567, 588),
    ('ã', 567, 588),
    ('ç', 555, 567),
    ('é', 570, 581),
    ('ê', 570, 581),
    ('í', 258, 279),
    ('ñ', 608, 633),
    ('ó', 604, 606),
    ('ô', 604, 606),
    ('õ', 604, 606),
    ('ú', 599, 625),
    ('“', 346, 421),
    ('”', 346, 421),
    ('…', 706, 790),
    ('€', 738, 741),
];

/// The most that a card may be high, in the units of the game. On a screen of 360 by 640 so much is free between the
/// lowest chin of the eight places and the button, with the bar of a phone below: 372. The count is up to 6 short.
const HIGH: f32 = 365.0;

fn wide(text: &str, size: f32, bold: bool) -> f32 {
    let letter = |c: char| {
        let row = WIDTHS.iter().find(|w| w.0 == c).unwrap_or_else(|| panic!("how wide is {c:?}? Add it to WIDTHS"));
        f32::from(if bold { row.2 } else { row.1 })
    };
    text.chars().map(letter).sum::<f32>() * size / 1000.0
}

/// How high a text is that breaks between words. The pieces follow each other, plain or bold.
fn high(pieces: &[(&str, bool)], size: f32, room: f32) -> f32 {
    let (mut lines, mut at, mut word) = (1.0, 0.0, 0.0);
    let space = wide(" ", size, false);
    let mut put = |word: &mut f32| {
        if at > 0.0 && at + space + *word > room {
            (lines, at) = (lines + 1.0, *word);
        } else {
            at += if at > 0.0 { space } else { 0.0 } + *word;
        }
        *word = 0.0;
    };
    for (text, bold) in pieces {
        for (n, part) in text.split(' ').enumerate() {
            if n > 0 {
                put(&mut word);
            }
            word += wide(part, size, *bold);
        }
    }
    put(&mut word);
    lines * size * 1.2
}

/// The height of a card as `tip` and `part` in the game lay it out on a short screen.
fn height(note: &Note) -> f32 {
    let head = 26.0 + 15.0 * 1.2 + 6.0 + high(&[(&note.title, true)], 21.0, 302.0);
    // A sum has nothing below it.
    let below = |t: &str| if t.is_empty() { 0.0 } else { high(&[(t, false)], 15.0, 276.0) };
    let part = |p: &Part| match p {
        Part::Rule(t) => high(t, 19.0, 302.0),
        Part::More(t) => high(t, 15.0, 302.0),
        Part::Example { text, meaning } => 13.0 + high(text, 17.0, 276.0) + below(meaning),
    };
    head + note.parts().iter().map(|p| 6.0 + part(p)).sum::<f32>()
}

#[test]
fn no_card_hides_who_tells_it() {
    let mut long = Vec::new();
    for direction in Direction::all() {
        for (_, tip) in a1().tips.iter().filter(|(to, _)| *to == direction.to()) {
            let Some(note) = tip.note(direction.from()) else { continue };
            let high = height(note);
            if high > HIGH {
                long.push(format!("{} {}: {high:.0}", direction.key(), tip.id));
            }
        }
    }
    assert!(long.is_empty(), "higher than {HIGH}: {long:#?}");
}

#[test]
fn every_card_shows_its_rule_first_and_an_example() {
    for direction in Direction::all() {
        for (_, tip) in a1().tips.iter().filter(|(to, _)| *to == direction.to()) {
            let Some(note) = tip.note(direction.from()) else { continue };
            let parts = note.parts();
            let at = format!("{} {}", direction.key(), tip.id);
            assert!(matches!(parts[0], Part::Rule(_)), "{at} begins with something else");
            assert!(parts.iter().any(|p| matches!(p, Part::Example { .. })), "{at} has no example");
        }
    }
}

/// Whoever has just met the first words reads one sentence and sees it twice.
#[test]
fn the_first_three_cards_are_a_sentence_and_two_examples() {
    let mut long = Vec::new();
    for direction in Direction::all() {
        let all = stops(a1(), direction);
        let stages = all.iter().flat_map(|s| (0..STAGES).flat_map(move |n| s.cards(n, direction)));
        for (point, _) in stages.take(3) {
            let parts = a1().note(point, direction).unwrap().parts();
            let count = |f: fn(&Part) -> bool| parts.iter().filter(|p| f(p)).count();
            let examples = count(|p| matches!(p, Part::Example { .. }));
            if examples != 2 || count(|p| matches!(p, Part::More(_))) > 0 {
                long.push(format!("{} {point}", direction.key()));
            }
        }
    }
    assert!(long.is_empty(), "more or less than that: {long:?}");
}

/// Words of the reader that are written like one of the language learned, and that a sentence uses without naming them.
const SAME: [(Lang, &str); 4] = [
    (Lang::En, "final"),
    (Lang::Pt, "entende for grupo ouve parte pode quer tal tira trabalha"),
    (Lang::Br, "cerca doce marcar nos pelo qualquer tire use vira"),
    (Lang::Es, "e falta final gente has horas parte sea usa"),
];

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    let is_part = |c: char| c.is_alphabetic() || "'-".contains(c);
    text.split(move |c| !is_part(c)).map(|w| w.trim_matches(['\'', '-']).to_lowercase()).filter(|w| !w.is_empty())
}

/// All words of the course in this language.
fn known(lang: Lang) -> BTreeSet<String> {
    let course = a1().words().flat_map(|w| w.text().all(lang).map(str::to_string).collect::<Vec<_>>());
    let lines = a1().lines().map(|l| l.text().get(lang).to_string());
    course.chain(lines).flat_map(|t| words(&t).collect::<Vec<_>>()).collect()
}

/// What is neither marked nor in quotation marks.
fn bare(pieces: &[(&str, bool)]) -> String {
    let plain: String = pieces.iter().map(|(t, marked)| if *marked { "\u{b7}" } else { t }).collect();
    let mut inside = false;
    let out = plain.chars().filter(|c| {
        inside = (inside || "\u{201c}\u{ab}".contains(*c)) && !"\u{201d}\u{bb}".contains(*c);
        !inside
    });
    out.collect()
}

/// "De joins the word for the and becomes do": nobody untangles that. A word or an ending of the language learned that
/// a card names has the mark of the examples. One of the reader's own, and what is wrong, is in quotation marks.
#[test]
fn a_word_that_a_rule_names_stands_out() {
    let mut lost = Vec::new();
    for direction in Direction::all() {
        let (own, new) = (known(direction.from()), known(direction.to()));
        let same: Vec<&str> = SAME.iter().filter(|s| s.0 == direction.from()).flat_map(|s| s.1.split(' ')).collect();
        for (_, tip) in a1().tips.iter().filter(|(to, _)| *to == direction.to()) {
            let Some(note) = tip.note(direction.from()) else { continue };
            for part in note.parts() {
                let (Part::Rule(t) | Part::More(t)) = part else { continue };
                let text = bare(&t);
                let is_named = |w: &String| new.contains(w) && !own.contains(w) && !same.contains(&w.as_str());
                let named: Vec<String> = words(&text).filter(is_named).collect();
                let ending = text.split(' ').any(|w| w.starts_with('-') && w.len() > 1);
                if !named.is_empty() || ending {
                    lost.push(format!("{} {}: {named:?} in {text}", direction.key(), tip.id));
                }
            }
        }
    }
    assert!(lost.is_empty(), "named, but not marked: {lost:#?}");
}
