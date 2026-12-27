// SPDX-License-Identifier: Apache-2.0
//! The texts of the interface and the code of the game: none is there for nothing, and none is missing.

use falatide_core::{
    content::{a1, interface, Hint, Skill, Who},
    progress::QuestKind,
    Lang,
};
use std::{collections::BTreeSet, fs, path::Path};

/// Functions of the game that are given the key of a text.
const ASK: [&str; 5] = ["tr", "interface", "say", "word", "on_with"];

/// What stands between quotation marks in a source, each with the name before the last open bracket around it.
/// Comments and the tests at the end are left out.
fn quoted(source: &str) -> Vec<(String, String)> {
    let source = source.split("#[cfg(test)]\nmod tests").next().unwrap_or_default();
    let all: Vec<char> = source.chars().collect();
    let (mut out, mut open, mut name) = (Vec::new(), Vec::new(), String::new());
    let mut i = 0;
    while i < all.len() {
        let c = all[i];
        match c {
            '/' if all.get(i + 1) == Some(&'/') => {
                while i < all.len() && all[i] != '\n' {
                    i += 1;
                }
            }
            // A letter such as '"', but not a lifetime.
            '\'' if all.get(i + 1) == Some(&'\\') => {
                i += 3;
                while i < all.len() && all[i] != '\'' {
                    i += 1;
                }
            }
            '\'' if all.get(i + 2) == Some(&'\'') => i += 2,
            '"' => {
                let from = i + 1;
                i += 1;
                while i < all.len() && all[i] != '"' {
                    i += if all[i] == '\\' { 2 } else { 1 };
                }
                let text = all[from..i.min(all.len())].iter().collect();
                out.push((open.last().cloned().unwrap_or_default(), text));
            }
            '(' => open.push(std::mem::take(&mut name)),
            ')' => _ = open.pop(),
            _ => {}
        }
        match c {
            c if c.is_alphanumeric() || c == '_' => name.push(c),
            '!' => {}
            _ => name.clear(),
        }
        i += 1;
    }
    out
}

/// All that the game has between quotation marks.
fn game() -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../game/src");
    let files = fs::read_dir(folder).unwrap().map(|f| f.unwrap().path());
    // This one is all tests.
    let files = files.filter(|f| f.extension().is_some_and(|e| e == "rs") && !f.ends_with("stays.rs"));
    files.flat_map(|f| quoted(&fs::read_to_string(f).unwrap())).collect()
}

fn keys() -> BTreeSet<String> {
    let source = include_str!("../../../content/interface.toml");
    source.lines().filter_map(|l| Some(l.strip_prefix('"')?.split('"').next()?.to_string())).collect()
}

fn low(names: &[impl std::fmt::Debug]) -> Vec<String> {
    names.iter().map(|n| format!("{n:?}").to_lowercase()).collect()
}

/// Keys that the game puts together: how they begin, and every end they can have.
fn families() -> Vec<(&'static str, Vec<String>)> {
    use QuestKind::*;
    let all: Vec<&str> = a1().words().filter_map(|w| w.group.as_deref()).collect();
    // A smaller group never comes up: the odd one out needs three that belong together.
    let is_whole = |g: &&&str| all.iter().filter(|other| other == g).count() >= 3;
    let groups: BTreeSet<String> = all.iter().filter(is_whole).map(|g| g.to_string()).collect();
    let places = ["harbour", "cafe", "market", "house", "station", "school", "townhall", "island"];
    vec![
        ("back", (1..=4).map(|n| n.to_string()).collect()),
        ("group", groups.into_iter().collect()),
        ("hint", low(&[Hint::Friend, Hint::Polite, Hint::Group, Hint::Woman, Hint::Man])),
        ("lang", Lang::ALL.iter().map(|l| l.key().to_string()).collect()),
        ("place", places.map(String::from).to_vec()),
        ("quest", low(&[Rounds, Right, Heard, Typed, Met, Reviewed, Combo])),
        ("skill", low(&[Skill::Listening, Skill::Reading, Skill::Interaction, Skill::Speaking, Skill::Writing])),
        ("who", low(&[Who::Marta, Who::Bruno, Who::Rosa, Who::Lia, Who::Nuno, Who::Teo, Who::You])),
    ]
}

/// Whether a text has the form of a key with a dot, such as `plan.goal`.
fn is_dotted(text: &str) -> bool {
    let part = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    text.contains('.') && text.split('.').all(part)
}

#[test]
fn every_text_of_the_interface_is_used() {
    let game = game();
    let mut used: BTreeSet<String> = BTreeSet::new();
    for (start, ends) in families() {
        assert!(game.iter().any(|(_, t)| t.starts_with(&format!("{start}.{{"))), "nothing asks for {start}.*");
        used.extend(ends.iter().map(|end| format!("{start}.{end}")));
    }
    // A key without a dot could be any word, so it has to be where a key belongs.
    used.extend(game.into_iter().filter(|(ask, t)| is_dotted(t) || ASK.contains(&ask.as_str())).map(|(_, t)| t));
    let idle: Vec<String> = keys().into_iter().filter(|k| !used.contains(k)).collect();
    assert!(idle.is_empty(), "nothing uses {idle:?}");
}

#[test]
fn every_text_that_the_game_asks_for_exists() {
    let (keys, families) = (keys(), families());
    let mut starts: BTreeSet<&str> = keys.iter().filter_map(|k| Some(k.split_once('.')?.0)).collect();
    let mut asked: BTreeSet<String> = BTreeSet::new();
    for (start, ends) in &families {
        starts.insert(start);
        asked.extend(ends.iter().map(|end| format!("{start}.{end}")));
    }
    for (ask, text) in game() {
        if let Some((start, _)) = text.split_once(".{").filter(|_| ["format", "tr"].contains(&ask.as_str())) {
            let known = families.iter().any(|f| f.0 == start) || !starts.contains(start);
            assert!(known, "which texts are {text}? Add them to families()");
        } else if ["tr", "interface"].contains(&ask.as_str())
            || is_dotted(&text) && starts.contains(text.split('.').next().unwrap_or_default())
        {
            asked.insert(text);
        }
    }
    assert!(asked.len() > 150, "only {} found", asked.len());
    let missing: Vec<&String> = asked.iter().filter(|k| Lang::ALL.iter().any(|l| interface(k, *l).is_none())).collect();
    assert!(missing.is_empty(), "there is no text for {missing:?}");
}

#[test]
fn quotation_marks_are_found_with_the_name_before_them() {
    let source = "// \"no\"\nfn a<'a>() { tr(&book, \"yes\"); one(tr(b, if x { \"p.q\" } else { \"r\" }), \"s\\\"\", '\"', '('); }\n\
                  #[cfg(test)]\nmod tests { tr(\"never\") }";
    let found: Vec<String> = quoted(source).into_iter().map(|(ask, t)| format!("{ask}:{t}")).collect();
    assert_eq!(found, ["tr:yes", "tr:p.q", "tr:r", "one:s\\\""]);
}
