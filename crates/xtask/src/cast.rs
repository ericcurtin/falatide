// SPDX-License-Identifier: Apache-2.0
//! Who speaks with which voice: the plan in `content/cast.toml`, and in `content/voices-made.toml` what the
//! published packs really hold. A test keeps the two together, and a woman from ever having a man's voice.
//! Names are not enough for that: single clips can come out far too high, so each one is measured.

use crate::{pitch, read, root, write, Result};
use falatide_core::{
    content::{a1, Unit, Who},
    voice::Voices,
    Lang,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    Female,
    Male,
    /// Only for `you`, who is nobody on the screen.
    Any,
}

#[derive(Deserialize)]
pub struct Person {
    pub sex: Sex,
    #[serde(flatten)]
    pub voices: BTreeMap<Lang, Voice>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct Voice {
    pub voice: String,
    pub sex: Sex,
    /// The recordings the voice comes from, and under which licence.
    pub source: String,
    pub licence: String,
    pub model: String,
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
    /// The median pitch of all clips in Hz, measured in the finished pack.
    pub pitch: f32,
    pub lowest: Clip,
    pub highest: Clip,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    /// The id, with `~` for the slow reading.
    pub clip: String,
    pub hz: f32,
}

/// How far one clip may lie from the middle of its speaker's clips, up or down.
const FAR: f32 = 1.35;
/// No man speaks above this and no woman below that, in Hz.
const MAN_AT_MOST: f32 = 170.0;
const WOMAN_AT_LEAST: f32 = 150.0;

/// What is wrong with a clip at `hz` when the speaker's median is `middle`.
fn misfit(sex: Sex, hz: f32, middle: f32) -> Option<String> {
    if hz > middle * FAR || hz < middle / FAR {
        return Some(format!("at {hz:.0} Hz, too far from the median of {middle:.0} Hz"));
    }
    match sex {
        Sex::Male if hz > MAN_AT_MOST => Some(format!("at {hz:.0} Hz, too high for a man")),
        Sex::Female if hz < WOMAN_AT_LEAST => Some(format!("at {hz:.0} Hz, too low for a woman")),
        _ => None,
    }
}

pub fn plan() -> Result<BTreeMap<String, Person>> {
    let path = root().join("content/cast.toml");
    toml::from_str(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))
}

/// Measures every clip of a pack and gives the clips of each speaker, lowest first. It is an error when a clip
/// has no speaker, cannot be measured, or does not fit its speaker.
pub fn measure(voices: &Voices, plan: &BTreeMap<String, Person>) -> Result<BTreeMap<String, Vec<Clip>>> {
    let keys: Vec<&str> = voices.keys().collect();
    let who: BTreeMap<String, Who> = a1().units.iter().flat_map(speakers).collect();
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let measured: Vec<(&str, Option<f32>)> = std::thread::scope(|s| {
        let parts = keys.chunks(keys.len().div_ceil(threads).max(1));
        let jobs: Vec<_> = parts
            .map(|part| {
                s.spawn(move || {
                    let hz = |key: &str| {
                        let (id, slow) = key.strip_suffix('~').map_or((key, false), |id| (id, true));
                        voices.clip(id, slow).and_then(|pcm| pitch::median(&pcm))
                    };
                    part.iter().map(|key| (*key, hz(key))).collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter().flat_map(|job| job.join().expect("measuring does not panic")).collect()
    });
    let mut wrong = Vec::new();
    let mut out: BTreeMap<String, Vec<Clip>> = BTreeMap::new();
    for (key, hz) in measured {
        match (who.get(key.trim_end_matches('~')), hz) {
            (None, _) => wrong.push(format!("nobody speaks {key}")),
            (Some(who), None) => wrong.push(format!("{} {key}: nothing in it has a pitch", name(*who))),
            (Some(who), Some(hz)) => {
                out.entry(name(*who)).or_default().push(Clip { clip: key.into(), hz: (hz * 10.0).round() / 10.0 })
            }
        }
    }
    for (who, clips) in &mut out {
        let sex = plan.get(who).ok_or_else(|| format!("{who} is not in content/cast.toml"))?.sex;
        clips.sort_by(|a, b| a.hz.total_cmp(&b.hz));
        let middle = median(clips);
        wrong.extend(clips.iter().filter_map(|c| Some(format!("{who} {}: {}", c.clip, misfit(sex, c.hz, middle)?))));
    }
    if wrong.is_empty() {
        Ok(out)
    } else {
        Err(format!("{} clips do not fit\n{}", wrong.len(), wrong.join("\n")))
    }
}

fn median(clips: &[Clip]) -> f32 {
    pitch::middle(clips.iter().map(|c| c.hz).collect()).unwrap_or_default()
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

/// A pack as it was measured.
pub struct Measured {
    pub sha256: String,
    pub speakers: BTreeMap<String, Vec<Clip>>,
}

/// Writes `content/voices-made.toml`: who speaks in the packs, how much, how high and how low.
pub fn record(packs: &BTreeMap<Lang, Measured>, plan: &BTreeMap<String, Person>) -> Result {
    let needed = needed();
    let mut made: BTreeMap<&str, Made> = BTreeMap::new();
    for (lang, pack) in packs {
        let mut cast = BTreeMap::new();
        for (who, clips) in &pack.speakers {
            let voice = plan.get(who).and_then(|p| p.voices.get(lang));
            let voice = voice.ok_or_else(|| format!("{who} has clips in {} and no voice in the cast", lang.key()))?;
            let part = Part {
                voice: voice.voice.clone(),
                sex: voice.sex,
                clips: clips.len(),
                needed: needed.get(who).copied().unwrap_or_default(),
                pitch: median(clips),
                lowest: clips[0].clone(),
                highest: clips[clips.len() - 1].clone(),
            };
            cast.insert(who.clone(), part);
        }
        made.insert(lang.key(), Made { sha256: pack.sha256.clone(), cast });
    }
    let text = toml::to_string(&made).map_err(|e| e.to_string())?;
    let head = "# SPDX-License-Identifier: Apache-2.0\n# Who speaks in the voice packs, measured by `cargo xtask voices pack`.\n\n";
    write(&root().join("content/voices-made.toml"), (head.to_string() + &text).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::content::spoken;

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
                for end in [&part.lowest, &part.highest] {
                    if let Some(why) = plan.get(who).and_then(|p| misfit(p.sex, end.hz, part.pitch)) {
                        out.push(format!("{who} speaks {} in {key} {why}", end.clip));
                    }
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
        let problems = problems(&plan().unwrap(), &made(), &sums);
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn a_wrong_voice_is_found() {
        let mut plan = plan().unwrap();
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

    #[test]
    fn a_clip_far_from_its_speaker_is_found() {
        let plan = plan().unwrap();
        let mut made = made();
        let sums = made.iter().map(|(l, m)| (*l, m.sha256.clone())).collect();
        let nuno = made.get_mut(&Lang::Pt).unwrap().cast.get_mut("nuno").unwrap();
        nuno.highest = Clip { clip: "u13-o1~".into(), hz: 235.0 };
        assert!(problems(&plan, &made, &sums).iter().any(|p| p.starts_with("nuno speaks u13-o1~ in pt at 235 Hz")));
    }

    #[test]
    fn the_limits_hold_on_both_sides() {
        assert!(misfit(Sex::Male, 165.0, 130.0).is_none());
        assert!(misfit(Sex::Male, 171.0, 150.0).is_some());
        assert!(misfit(Sex::Male, 176.0, 130.0).is_some());
        assert!(misfit(Sex::Male, 90.0, 130.0).is_some());
        assert!(misfit(Sex::Female, 155.0, 200.0).is_none());
        assert!(misfit(Sex::Female, 149.0, 190.0).is_some());
        assert!(misfit(Sex::Female, 310.0, 225.0).is_some());
        assert!(misfit(Sex::Any, 149.0, 180.0).is_none());
        assert!(misfit(Sex::Any, 250.0, 180.0).is_some());
    }
}
