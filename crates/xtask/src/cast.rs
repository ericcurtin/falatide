// SPDX-License-Identifier: Apache-2.0
//! Who speaks with which voice: the plan in `content/cast.toml`, and in `content/voices-made.toml` what the
//! published packs really hold. A test keeps the two together, and a woman from ever having a man's voice.

use crate::{read, root, write, Result};
use falatide_core::{
    content::{a1, Unit, Who},
    Lang,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    Female,
    Male,
    /// Only for `you`, who is nobody on the screen.
    Any,
}

/// What a finished pack holds.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Made {
    /// Of the pack this was counted in.
    pub sha256: String,
    pub cast: BTreeMap<String, Part>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub voice: String,
    pub sex: Sex,
    pub clips: usize,
    pub needed: usize,
    /// The median pitch of all clips in Hz.
    pub pitch: u32,
}

pub fn name(who: Who) -> String {
    format!("{who:?}").to_lowercase()
}

/// Everything spoken in a unit: id and speaker. Lia says the single words. A notice that nobody signs, and the
/// player's own answers, belong to `you`.
pub fn speakers(unit: &Unit) -> BTreeMap<String, Who> {
    let mut out = BTreeMap::new();
    out.extend(unit.words.iter().map(|w| (w.id.clone(), Who::Lia)));
    out.extend(unit.lines.iter().filter_map(|l| Some((l.id.clone(), l.who?))));
    out.extend(unit.orders.iter().map(|o| (o.id.clone(), o.who)));
    out.extend(unit.notices.iter().map(|n| (n.id.clone(), n.who.unwrap_or(Who::You))));
    for step in &unit.talk.steps {
        let id = format!("{}-t-{}", unit.id, step.id);
        out.extend((0..step.choices.len()).map(|i| (format!("{id}{i}"), Who::You)));
        out.insert(id, step.who);
    }
    out
}

/// How many clips each person has to say in one language, normal and slow.
pub fn needed() -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for who in a1().units.iter().flat_map(|u| speakers(u).into_values()) {
        *out.entry(name(who)).or_insert(0) += 2;
    }
    out
}

/// Writes `content/voices-made.toml` from the list beside the recordings: language, id, slow, speaker, voice, sex, pitch.
pub fn record(list: &Path, sums: &BTreeMap<Lang, String>) -> Result {
    struct Clip {
        voice: String,
        sex: String,
        pitch: u32,
    }
    let mut clips: BTreeMap<(Lang, String), Vec<Clip>> = BTreeMap::new();
    for line in read(list)?.lines() {
        let [lang, _, _, who, voice, sex, pitch] = line.split('\t').collect::<Vec<_>>()[..] else {
            return Err(format!("{}: {line}", list.display()));
        };
        let lang = Lang::from_key(lang).ok_or_else(|| format!("no language {lang}"))?;
        let pitch = pitch.parse().map_err(|e| format!("{line}: {e}"))?;
        let clip = Clip { voice: voice.into(), sex: sex.into(), pitch };
        clips.entry((lang, who.to_string())).or_default().push(clip);
    }
    let needed = needed();
    let mut made: BTreeMap<Lang, Made> =
        sums.iter().map(|(l, s)| (*l, Made { sha256: s.clone(), cast: BTreeMap::new() })).collect();
    for ((lang, who), clips) in clips {
        let Clip { voice, sex, .. } = &clips[0];
        if clips.iter().any(|c| (&c.voice, &c.sex) != (voice, sex)) {
            return Err(format!("{who} has more than one voice in {}", lang.key()));
        }
        let mut pitches: Vec<u32> = clips.iter().map(|c| c.pitch).filter(|p| *p > 0).collect();
        pitches.sort_unstable();
        let part = Part {
            voice: voice.clone(),
            sex: toml::Value::String(sex.clone()).try_into().map_err(|e| format!("{who}: {e}"))?,
            clips: clips.len(),
            needed: needed.get(&who).copied().unwrap_or_default(),
            pitch: pitches.get(pitches.len() / 2).copied().unwrap_or_default(),
        };
        if let Some(made) = made.get_mut(&lang) {
            made.cast.insert(who, part);
        }
    }
    let made: BTreeMap<&str, Made> = made.into_iter().map(|(l, m)| (l.key(), m)).collect();
    let text = toml::to_string(&made).map_err(|e| e.to_string())?;
    let head = "# SPDX-License-Identifier: Apache-2.0\n# Who speaks in the voice packs, counted by `cargo xtask voices pack`.\n\n";
    write(&root().join("content/voices-made.toml"), (head.to_string() + &text).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::content::spoken;

    #[derive(Deserialize)]
    struct Person {
        sex: Sex,
        #[serde(flatten)]
        voices: BTreeMap<Lang, Voice>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    #[allow(dead_code)]
    struct Voice {
        voice: String,
        sex: Sex,
        /// The recordings the voice comes from, and under which licence.
        source: String,
        licence: String,
        model: String,
    }

    /// Everything wrong with the voices, in words somebody can act on.
    fn problems(
        plan: &BTreeMap<String, Person>,
        made: &BTreeMap<Lang, Made>,
        sums: &BTreeMap<Lang, String>,
    ) -> Vec<String> {
        let mut out = Vec::new();
        for unit in &a1().units {
            let speakers = speakers(unit);
            out.extend(
                spoken(unit)
                    .iter()
                    .filter(|(id, _)| !speakers.contains_key(id))
                    .map(|(id, _)| format!("nobody speaks {id}")),
            );
        }
        out.extend(
            needed().keys().filter(|who| !plan.contains_key(*who)).map(|who| format!("{who} is not in the cast")),
        );
        let fits =
            |who: &str, voice: Sex| plan.get(who).is_some_and(|p| p.sex == voice || p.sex == Sex::Any && who == "you");
        for (who, person) in plan {
            for (lang, voice) in &person.voices {
                if !fits(who, voice.sex) {
                    out.push(format!(
                        "{who} is {:?} and would speak {} with the {:?} voice {}",
                        person.sex,
                        lang.key(),
                        voice.sex,
                        voice.voice
                    ));
                }
                let mut others =
                    plan.iter().filter(|(other, _)| *other > who).filter_map(|(o, p)| Some((o, p.voices.get(lang)?)));
                if let Some((other, _)) = others.find(|(_, v)| v.voice == voice.voice) {
                    out.push(format!("{who} and {other} share the voice {} in {}", voice.voice, lang.key()));
                }
            }
        }
        for (lang, sum) in sums {
            let key = lang.key();
            let Some(made) = made.get(lang) else {
                out.push(format!("nobody counted who speaks in the {key} pack"));
                continue;
            };
            if made.sha256 != *sum {
                out.push(format!("content/voices-made.toml is about another {key} pack than content/voices.toml"));
            }
            for (who, part) in &made.cast {
                if !fits(who, part.sex) {
                    out.push(format!("{who} speaks {key} with the {:?} voice {}", part.sex, part.voice));
                }
                if plan
                    .get(who)
                    .and_then(|p| p.voices.get(lang))
                    .is_none_or(|v| v.voice != part.voice || v.sex != part.sex)
                {
                    out.push(format!("{who} speaks {key} with {}, which is not in the cast", part.voice));
                }
            }
        }
        out
    }

    fn plan() -> BTreeMap<String, Person> {
        toml::from_str(&read(&root().join("content/cast.toml")).unwrap()).unwrap()
    }

    fn made() -> BTreeMap<Lang, Made> {
        toml::from_str(&read(&root().join("content/voices-made.toml")).unwrap()).unwrap()
    }

    #[test]
    fn everybody_has_a_voice_of_their_own_sex() {
        #[derive(Deserialize)]
        struct Pack {
            sha256: String,
        }
        let packs: BTreeMap<Lang, Pack> = toml::from_str(&read(&root().join("content/voices.toml")).unwrap()).unwrap();
        let sums = packs.into_iter().map(|(l, p)| (l, p.sha256)).collect();
        let problems = problems(&plan(), &made(), &sums);
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn a_wrong_voice_is_found() {
        let mut plan = plan();
        let mut made = made();
        let sums = made.iter().map(|(l, m)| (*l, m.sha256.clone())).collect();
        assert!(problems(&plan, &made, &sums).is_empty());
        let lia = made.get_mut(&Lang::Pt).unwrap().cast.get_mut("lia").unwrap();
        lia.sex = Sex::Male;
        assert!(problems(&plan, &made, &sums).iter().any(|p| p.starts_with("lia speaks pt with the Male voice")));
        let lia = plan["lia"].voices[&Lang::Pt].voice.clone();
        plan.get_mut("nuno").unwrap().voices.get_mut(&Lang::Pt).unwrap().voice = lia;
        assert!(problems(&plan, &made, &sums).iter().any(|p| p.starts_with("lia and nuno share the voice")));
        assert!(problems(&plan, &made, &BTreeMap::from([(Lang::Pt, "0".into())]))
            .iter()
            .any(|p| p.contains("another pt pack")));
    }
}
