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
    /// The clip a listener was least sure about. Nobody asks that about `you`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub least_sure: Option<Heard>,
}

/// How sure a model that tells men from women is about a clip.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Heard {
    pub clip: String,
    /// That the clip is spoken by somebody of the person's sex.
    pub percent: f32,
    /// Of the pack with the clip.
    pub pack: String,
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
/// So sure a listener must be of every clip that a man speaks as a man and a woman as a woman.
const SURE: f32 = 95.0;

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

/// What was heard of each recording: the SHA-256 of its file, and how likely a man speaks in it, from 0 to 1.
/// The model that listens is far too big to run here, so the voice build leaves this list beside the recordings.
pub fn heard(list: &str) -> Result<BTreeMap<String, f32>> {
    list.lines()
        .map(|line| {
            let (sum, man) = line.split_once('\t').ok_or_else(|| format!("not a checksum and a number: {line}"))?;
            let man =
                man.parse().ok().filter(|m| (0.0..=1.0).contains(m)).ok_or_else(|| format!("{line}: no share"))?;
            Ok((sum.to_string(), man))
        })
        .collect()
}

/// Looks up every clip, by the checksum of its recording, and gives the least sure one of each person. It is an
/// error when nobody has listened to a clip, or when it does not sound like somebody of the person's sex.
pub fn listened(
    sums: &BTreeMap<String, String>,
    heard: &BTreeMap<String, f32>,
    plan: &BTreeMap<String, Person>,
) -> Result<BTreeMap<String, (String, f32)>> {
    let who: BTreeMap<String, Who> = a1().units.iter().flat_map(speakers).collect();
    let mut wrong = Vec::new();
    let mut out: BTreeMap<String, (String, f32)> = BTreeMap::new();
    for (key, sum) in sums {
        let Some(who) = who.get(key.trim_end_matches('~')).map(|w| name(*w)) else {
            wrong.push(format!("nobody speaks {key}"));
            continue;
        };
        let sex = plan.get(&who).ok_or_else(|| format!("{who} is not in content/cast.toml"))?.sex;
        let Some(man) = heard.get(sum) else {
            wrong.push(format!("{who} {key}: nobody has listened to this recording"));
            continue;
        };
        let percent = match sex {
            Sex::Male => man * 100.0,
            Sex::Female => (1.0 - man) * 100.0,
            Sex::Any => continue,
        };
        if percent < SURE {
            wrong.push(format!("{who} {key}: {}", unsure(sex, percent)));
        }
        let least = out.entry(who).or_insert_with(|| (key.clone(), percent));
        if percent < least.1 {
            *least = (key.clone(), percent);
        }
    }
    if wrong.is_empty() {
        Ok(out)
    } else {
        Err(format!("{} clips are not heard as they should be\n{}", wrong.len(), wrong.join("\n")))
    }
}

fn unsure(sex: Sex, percent: f32) -> String {
    format!("only {percent:.1} percent sure to be {}", if sex == Sex::Male { "a man" } else { "a woman" })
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
    pub least_sure: BTreeMap<String, (String, f32)>,
}

/// Writes `content/voices-made.toml`: who speaks in the packs, how much, how high, how low and how surely.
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
                least_sure: pack.least_sure.get(who).map(|(clip, percent)| Heard {
                    clip: clip.clone(),
                    // Rounded down, so that nothing looks surer than it is.
                    percent: (percent * 10.0).floor() / 10.0,
                    pack: pack.sha256.clone(),
                }),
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
                let sex = plan.get(who).map_or(Sex::Any, |p| p.sex);
                match &part.least_sure {
                    None if sex != Sex::Any => out.push(format!("nobody has listened to {who} in {key}")),
                    Some(heard) if heard.pack != made.sha256 => {
                        out.push(format!("{who} was heard in another {key} pack"));
                    }
                    Some(heard) if sex != Sex::Any && heard.percent < SURE => {
                        out.push(format!("{who} speaks {} in {key}, {}", heard.clip, unsure(sex, heard.percent)));
                    }
                    _ => {}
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

    /// The card about thanks says so, and the voices must not say the opposite.
    #[test]
    fn a_man_says_obrigado_and_a_woman_obrigada() {
        let plan = plan().unwrap();
        for unit in &a1().units {
            let who = speakers(unit);
            for (id, text) in spoken(unit) {
                // The word itself is taught with both.
                let (who, false) = (who[&id], unit.words.iter().any(|w| w.id == id)) else { continue };
                let sex = plan[&name(who)].sex;
                for lang in [Lang::Pt, Lang::Br] {
                    let text = text.get(lang).to_lowercase();
                    assert!(!text.contains("obrigado") || sex == Sex::Male, "{id} by {who:?}: {text}");
                    assert!(!text.contains("obrigada") || sex != Sex::Male, "{id} by {who:?}: {text}");
                }
            }
        }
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
    fn a_man_who_sounds_like_a_woman_is_found() {
        let plan = plan().unwrap();
        let mut made = made();
        let sums = made.iter().map(|(l, m)| (*l, m.sha256.clone())).collect();
        let pack = &made[&Lang::Pt].sha256.clone();
        let mut nuno = |heard: Option<Heard>| {
            made.get_mut(&Lang::Pt).unwrap().cast.get_mut("nuno").unwrap().least_sure = heard;
            problems(&plan, &made, &sums).join("\n")
        };
        let heard = |percent, pack: &str| Some(Heard { clip: "u09-l04~".into(), percent, pack: pack.into() });
        assert_eq!(nuno(heard(95.0, pack)), "");
        assert!(nuno(heard(94.9, pack)).contains("nuno speaks u09-l04~ in pt, only 94.9 percent sure to be a man"));
        assert!(nuno(heard(99.0, "0")).contains("nuno was heard in another pt pack"));
        assert!(nuno(None).contains("nobody has listened to nuno in pt"));
    }

    #[test]
    fn a_recording_nobody_heard_is_refused() {
        let plan = plan().unwrap();
        let unit = &a1().units[0];
        let of = |who: &str| speakers(unit).into_iter().find(|(_, w)| name(*w) == who).unwrap().0;
        let sums: BTreeMap<String, String> =
            ["nuno", "lia", "you"].iter().map(|who| (of(who), format!("sum of {who}"))).collect();
        let list = |nuno: &str| heard(&format!("sum of nuno\t{nuno}\nsum of lia\t0.02\nsum of you\t0.6")).unwrap();
        let least = listened(&sums, &list("0.99"), &plan).unwrap();
        assert_eq!(least["nuno"].0, of("nuno"));
        assert!((least["lia"].1 - 98.0).abs() < 0.01 && !least.contains_key("you"));
        assert!(listened(&sums, &list("0.94"), &plan).unwrap_err().contains("only 94.0 percent sure to be a man"));
        let mut deaf = list("0.99");
        deaf.remove("sum of you");
        assert!(listened(&sums, &deaf, &plan).unwrap_err().contains("nobody has listened to this recording"));
        assert!(heard("abc\t95").is_err() && heard("abc").is_err());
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
