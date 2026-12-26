// SPDX-License-Identifier: Apache-2.0
//! Which things a line of a talk names, so that they can be seen as they are said. It is found in the English
//! text, which every line has, whatever language is learned.

use falatide_core::{
    Lang,
    content::{Kind, Talk, Word, a1},
};

fn words(text: &str) -> Vec<String> {
    let text = text.split('|').next().unwrap_or_default().to_lowercase();
    text.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(String::from).collect()
}

/// One of a thing or more of it.
fn is_one_of(said: &str, word: &str) -> bool {
    said == word || said.strip_prefix(word).is_some_and(|end| matches!(end, "s" | "es"))
}

/// How many words of the text, from the first on, name this thing.
fn names(text: &[String], thing: &Word) -> usize {
    let word = thing.text();
    let fits = |name: &str| {
        let name = words(name);
        let (Some(last), true) = (name.len().checked_sub(1), text.len() >= name.len()) else { return 0 };
        let same =
            name.iter().zip(text).enumerate().all(|(i, (n, t))| if i == last { is_one_of(t, n) } else { t == n });
        if same { name.len() } else { 0 }
    };
    word.all(Lang::En).map(fits).max().unwrap_or(0)
}

/// The things in a text, by id, and how far into it each is named, 0 to 1. Each comes once.
pub fn named(text: &str) -> Vec<(&'static str, f32)> {
    let text = words(text);
    let mut out: Vec<(&'static str, f32)> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let things = a1().words().filter(|w| w.drawn && w.kind == Kind::Noun);
        // "Ice cream" and not "ice".
        let best = things.map(|w| (names(&text[i..], w), w)).max_by_key(|b| b.0).filter(|b| b.0 > 0);
        if let Some((n, w)) = best {
            if out.iter().all(|o| o.0 != w.id) {
                out.push((w.id.as_str(), i as f32 / text.len() as f32));
            }
            i += n;
        } else {
            i += 1;
        }
    }
    out
}

/// Everything that is named in a talk.
pub fn in_talk(talk: &'static Talk) -> Vec<&'static str> {
    let lines = talk.steps.iter().flat_map(|s| s.choices.iter().map(|c| &c.en).chain([&s.en]));
    let mut out: Vec<_> = lines.flat_map(|l| named(l)).map(|n| n.0).collect();
    out.sort_unstable();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_are_found_in_what_is_said() {
        let ids = |t: &str| named(t).into_iter().map(|n| n.0).collect::<Vec<_>>();
        assert_eq!(ids("Yes, here is a pen."), ["pen"]);
        assert_eq!(ids("Tea or coffee?"), ["tea", "coffee"]);
        assert_eq!(ids("Five ice creams and a coffee, please!"), ["ice-cream", "coffee"]);
        assert!(ids("Nice to meet you. And you, who are you?").is_empty());
        let all = named("One key, two boats, three friends. And the key is for you.");
        assert_eq!((all[0].0, all[1].0), ("key", "boat"));
        assert!(all[0].1 < all[1].1);
    }

    #[test]
    fn a_talk_needs_few_files() {
        for u in &a1().units {
            let things = in_talk(&u.talk);
            assert!(things.len() < 16, "{}: {things:?}", u.id);
            if std::env::var_os("SHOW").is_some() {
                println!("{} {things:?}", u.id);
            }
        }
    }
}
