// SPDX-License-Identifier: Apache-2.0
//! How somebody says a line of a talk: with which gesture, and with which face. The course does not tell, but
//! its English text gives it away, whatever language is learned.

use crate::person::Mood;
use falatide_core::content::{Ending, Step};

/// What body and face do with a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Manner {
    /// A clip to play once. Without one they just talk.
    pub act: Option<&'static str>,
    pub mood: Mood,
}

/// Sentences in small letters, without the signs at their ends, and those.
fn sentences(text: &str) -> Vec<(String, char)> {
    let text = text.split('|').next().unwrap_or_default().to_lowercase();
    let mut out = Vec::new();
    let mut now = String::new();
    for c in text.chars() {
        if matches!(c, '.' | '!' | '?' | ':') {
            let own = now.trim().trim_start_matches(['\u{2026}', '"']).trim().to_string();
            if !own.is_empty() {
                out.push((own, c));
            }
            now.clear();
        } else {
            now.push(c);
        }
    }
    let rest = now.trim();
    if !rest.is_empty() {
        out.push((rest.into(), '.'));
    }
    out
}

fn begins(text: &str, words: &[&str]) -> bool {
    let is = |w: &&str| text.strip_prefix(*w).is_some_and(|rest| !rest.starts_with(char::is_alphanumeric));
    words.iter().any(|w| is(&w))
}

/// Whether one of these is in the text, and not only as a part of other words: "where is" has no "here is".
fn has(text: &str, words: &[&str]) -> bool {
    let whole = |w: &&str| text.match_indices(*w).any(|(i, _)| !text[..i].ends_with(char::is_alphanumeric));
    words.iter().any(|w| whole(&w))
}

/// Whether the player hands something over with these words.
pub fn gives(text: &str) -> bool {
    has(&text.to_lowercase(), &["here is", "here are", "here's", "here you are", "i have an umbrella for you"])
}

/// How a line is said. `opens` is for the first one of a talk, `given` if the player has just handed something over.
pub fn manner(step: &Step, opens: bool, given: bool) -> Manner {
    let all = sentences(&step.en);
    let whole = step.en.to_lowercase();
    let first = all.first().map_or("", |s| s.0.as_str());
    let words = first.split_whitespace().count();
    let say = |act: &'static str, mood| Manner { act: Some(act), mood };
    let hands = has(&whole, &["here is", "here are", "here's", "here it is", "here you are"]);
    let bye = has(&whole, &["goodbye", "see you later", "see you soon"]);
    match step.ending {
        _ if given => return say("take", Mood::Glad),
        Some(Ending::Great) if hands || has(&whole, &["is for you", "for you, a", "for you, very"]) => {
            return say("give", Mood::Glad);
        }
        Some(Ending::Great) if has(&whole, &["hero", "party", "cheers", "won", "very good", "good!", "good to"]) => {
            return say("cheer", Mood::Glad);
        }
        Some(Ending::Great) => return say("laugh", Mood::Glad),
        Some(Ending::Odd) if first == "no" || begins(first, &["then it isn't", "small", "sometimes"]) => {
            return say("shake-head", Mood::Wow);
        }
        Some(Ending::Odd) if has(&whole, &["i don't know"]) => return say("think", Mood::Wow),
        Some(Ending::Odd) => return say("laugh", Mood::Wow),
        Some(Ending::Fine) if bye => return say("wave", Mood::Glad),
        Some(Ending::Fine) if hands => return say("give", Mood::Glad),
        Some(Ending::Fine) if begins(first, &["no problem"]) => return say("nod", Mood::Glad),
        Some(Ending::Fine) if begins(first, &["no", "without sugar"]) => return say("shake-head", Mood::Calm),
        Some(Ending::Fine) if has(&whole, &["hmm", "sorry"]) => return say("think", Mood::Calm),
        Some(Ending::Fine) => return say("nod", Mood::Glad),
        None => {}
    }
    if opens {
        let greets = begins(first, &["hello", "good morning", "good afternoon", "good evening"]);
        return if greets { say("wave", Mood::Glad) } else { Manner { act: None, mood: Mood::Glad } };
    }
    match all.first() {
        Some(_) if has(&whole, &["sorry", "oh dear"]) => say("sorry", Mood::Sorry),
        Some(_) if hands => say("give", Mood::Glad),
        Some((s, '?')) if begins(s, &["no"]) => say("shake-head", Mood::Wow),
        // Said again with wide eyes: they did not expect that.
        Some((_, '?')) if words <= 5 && all.len() > 1 => say("think", Mood::Wow),
        Some((s, _)) if begins(s, &["no", "at noon", "oh"]) => say("shake-head", Mood::Wow),
        Some((s, _)) if begins(s, &["hmm"]) => say("think", Mood::Calm),
        Some((s, _)) if begins(s, &["of course"]) => say("nod", Mood::Glad),
        // Where something is, they show.
        Some((s, _)) if has(s, &["turn left", "behind this", "next to"]) => say("point-left", Mood::Glad),
        Some((s, _)) if has(s, &["look", "there, in", "is here, under"]) => say("point-right", Mood::Glad),
        Some((s, _))
            if begins(s, &["good", "very good", "ok", "yes", "perfect", "fine", "thank you", "me", "beautiful"]) =>
        {
            say("nod", Mood::Glad)
        }
        Some((_, '?')) => Manner { act: None, mood: Mood::Calm },
        Some((_, '!')) if words <= 3 => say("laugh", Mood::Glad),
        _ => Manner { act: None, mood: Mood::Glad },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::content::a1;

    fn step(unit: &str, id: &str) -> &'static Step {
        a1().unit(unit).unwrap().talk.step(id).unwrap()
    }

    #[test]
    fn a_line_shows_how_it_is_meant() {
        let of = |unit, id| manner(step(unit, id), id == "a", false);
        assert_eq!(of("u01", "a").act, Some("wave"));
        assert_eq!(of("u02", "b"), Manner { act: Some("sorry"), mood: Mood::Sorry });
        assert_eq!(of("u05", "e"), Manner { act: Some("shake-head"), mood: Mood::Wow });
        assert_eq!(of("u04", "e").act, Some("give"));
        assert_eq!(of("u24", "h").act, Some("cheer"));
        assert_eq!(manner(step("u03", "b"), false, true).act, Some("take"));
        assert!(gives("Yes, here is a pen.") && !gives("The town hall. Where is it, please?"));
    }

    #[test]
    fn everybody_moves_and_not_always_the_same_way() {
        for u in &a1().units {
            let steps = &u.talk.steps;
            let acts: Vec<_> = steps.iter().enumerate().map(|(i, s)| manner(s, i == 0, false).act).collect();
            let mut kinds = acts.clone();
            kinds.sort_unstable();
            kinds.dedup();
            assert!(kinds.len() >= 3, "{}: {acts:?}", u.id);
            for (s, a) in steps.iter().zip(&acts) {
                assert!(s.ending.is_none() || a.is_some(), "{} {}", u.id, s.id);
                if std::env::var_os("SHOW").is_some() {
                    println!("{} {} {:<14} {:?} {}", u.id, s.id, a.unwrap_or("-"), manner(s, false, false).mood, s.en);
                }
            }
        }
    }
}
