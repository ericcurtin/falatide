// SPDX-License-Identifier: Apache-2.0
//! Recorded voices: one pack of Opus clips for each language, decoded when they are needed.
//!
//! A pack is `FALAVOX1`, a u32 clip count, one index entry per clip, then the data. An entry is a u8 key
//! length, the key (`ID`, or `ID~` for the slow reading), u32 offset into the data, u32 length, u32 samples
//! and u16 pre-skip, both at 24 kHz. A clip is Opus packets, each led by its u16 length. Numbers are little-endian.

use crate::Lang;
use ropus::{Channels, DecodeMode, Decoder};
use std::{
    borrow::Cow,
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc, OnceLock, PoisonError, RwLock,
    },
};

/// Samples a second in every decoded clip.
pub const RATE: u32 = 24_000;
pub const MAGIC: &[u8; 8] = b"FALAVOX1";
/// The longest Opus packet, 120 ms, at 24 kHz.
const LONGEST: usize = 2_880;

include!(concat!(env!("OUT_DIR"), "/voices.rs"));

/// A published pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remote {
    pub url: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
}

pub struct Voices {
    pack: Cow<'static, [u8]>,
    clips: HashMap<Box<str>, Clip>,
}

struct Clip {
    /// Place in the pack.
    start: usize,
    length: usize,
    samples: usize,
    skip: usize,
}

/// For each language nothing yet, or what was found.
type Packs = [Option<Option<Arc<Voices>>>; 4];
static PACKS: RwLock<Packs> = RwLock::new([const { None }; 4]);

/// The languages whose downloaded pack is in use.
static TAKEN: [AtomicBool; 4] = [const { AtomicBool::new(false) }; 4];

/// Whole packs that lie beside the program instead of in it.
static BESIDE: OnceLock<[Option<PathBuf>; 4]> = OnceLock::new();

/// Tells where to look for packs that are not in the program. Only the first call counts.
pub fn look_in(folder: &Path) {
    BESIDE.get_or_init(|| {
        Lang::ALL.map(|l| Some(folder.join(format!("voices-a1-{}.bin", l.key()))).filter(|p| p.is_file()))
    });
}

fn beside(lang: Lang) -> Option<&'static PathBuf> {
    BESIDE.get()?[lang as usize].as_ref()
}

/// Where the whole pack can be fetched, when there is less here.
pub fn remote(lang: Lang) -> Option<Remote> {
    if beside(lang).is_some() {
        None
    } else {
        published(lang)
    }
}

/// How many units can be heard without the rest of the pack, when there is less here.
pub fn inside(lang: Lang) -> Option<usize> {
    remote(lang).and(units_inside(lang))
}

/// The voice of a language, or `None` when there is none.
pub fn pack(lang: Lang) -> Option<Arc<Voices>> {
    if let Some(found) = &PACKS.read().unwrap_or_else(PoisonError::into_inner)[lang as usize] {
        return found.clone();
    }
    let read = || Voices::open(std::fs::read(beside(lang)?).ok()?);
    let found = embedded(lang).and_then(Voices::open).or_else(read).map(Arc::new);
    // A download may have been faster.
    PACKS.write().unwrap_or_else(PoisonError::into_inner)[lang as usize].get_or_insert(found).clone()
}

/// Whether all voices of a language are here, from the start or since a download.
pub fn is_whole(lang: Lang) -> bool {
    inside(lang).is_none() || TAKEN[lang as usize].load(Relaxed)
}

/// Uses a downloaded pack from now on. A damaged one is refused.
pub fn take_over(lang: Lang, pack: Vec<u8>) -> bool {
    let Some(new) = Voices::open(pack) else { return false };
    PACKS.write().unwrap_or_else(PoisonError::into_inner)[lang as usize] = Some(Some(Arc::new(new)));
    TAKEN[lang as usize].store(true, Relaxed);
    true
}

impl Voices {
    pub fn open(pack: impl Into<Cow<'static, [u8]>>) -> Option<Voices> {
        let pack = pack.into();
        let mut rest = pack.strip_prefix(MAGIC)?;
        let count = u32::from_le_bytes(take(&mut rest)?);
        let mut clips = HashMap::new();
        for _ in 0..count {
            let [length] = take(&mut rest)?;
            let (key, after) = rest.split_at_checked(length.into())?;
            rest = after;
            let [start, length, samples] = [take(&mut rest)?, take(&mut rest)?, take(&mut rest)?]
                .map(|bytes| usize::try_from(u32::from_le_bytes(bytes)).unwrap_or(usize::MAX));
            let skip = u16::from_le_bytes(take(&mut rest)?).into();
            clips.insert(std::str::from_utf8(key).ok()?.into(), Clip { start, length, samples, skip });
        }
        // Until here places count from the end of the index.
        let index = pack.len() - rest.len();
        for clip in clips.values_mut() {
            rest.get(clip.start..clip.start.checked_add(clip.length)?)?;
            clip.start += index;
        }
        Some(Voices { pack, clips })
    }

    /// Every clip: its id, with `~` after it for the slow reading.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.clips.keys().map(|key| key.as_ref())
    }

    pub fn has(&self, id: &str) -> bool {
        self.clips.contains_key(id)
    }

    /// What is played when somebody asks for a clip. Where nobody has read it slowly yet, the usual reading is better than
    /// silence.
    pub fn best(&self, id: &str, slow: bool) -> Option<Vec<i16>> {
        self.clip(id, slow).or_else(|| self.clip(id, false))
    }

    /// The clip as 24 kHz mono, or `None` when there is none or it is damaged.
    pub fn clip(&self, id: &str, slow: bool) -> Option<Vec<i16>> {
        let clip = if slow { self.clips.get(format!("{id}~").as_str()) } else { self.clips.get(id) }?;
        let mut decoder = Decoder::new(RATE, Channels::Mono).ok()?;
        let mut pcm = Vec::new();
        let mut frame = [0; LONGEST];
        let mut rest = self.pack.get(clip.start..clip.start + clip.length)?;
        while !rest.is_empty() {
            let length = u16::from_le_bytes(take(&mut rest)?);
            let (packet, after) = rest.split_at_checked(length.into())?;
            rest = after;
            // An empty packet would ask the decoder to guess what was lost.
            if packet.is_empty() {
                return None;
            }
            let samples = decoder.decode(packet, &mut frame, DecodeMode::Normal).ok()?;
            pcm.extend_from_slice(frame.get(..samples)?);
        }
        let end = clip.skip.checked_add(clip.samples)?;
        pcm.get(clip.skip..end).map(<[i16]>::to_vec)
    }
}

fn take<const N: usize>(from: &mut &[u8]) -> Option<[u8; N]> {
    let (head, rest) = from.split_first_chunk()?;
    *from = rest;
    Some(*head)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 500 Hz tone of 120 ms: three packets, 156 samples of pre-skip.
    const TONE: [&[u8]; 3] = [
        &[
            24, 225, 39, 107, 147, 234, 152, 96, 95, 230, 44, 99, 249, 114, 106, 47, 173, 132, 136, 161, 220, 194, 150,
            31, 40, 248, 159, 227, 87, 101, 2, 220, 224, 44, 63, 43, 77, 18, 218, 42, 0, 207, 106, 148, 224, 199, 45,
            15, 221, 107, 5, 59, 214, 44, 30, 36, 141, 200, 93, 56, 57, 185, 201, 6,
        ],
        &[
            24, 233, 242, 30, 66, 29, 62, 200, 164, 182, 28, 220, 35, 248, 153, 49, 144, 196, 202, 56, 224, 160, 131,
            243, 54, 71, 90, 196, 154, 197, 151, 230, 170, 9, 67, 145, 128, 23, 192, 4, 33, 243, 206, 187, 152, 29,
            213, 132, 165, 203, 223, 116, 10, 32,
        ],
        &[
            8, 167, 115, 10, 249, 238, 153, 200, 25, 163, 43, 221, 30, 240, 195, 106, 115, 246, 95, 129, 243, 219, 111,
            48, 255, 144, 46, 144, 251, 217, 33, 104, 14, 67, 234, 71, 162, 130, 200,
        ],
    ];

    fn tiny_pack() -> Vec<u8> {
        let tone: Vec<u8> = TONE.iter().flat_map(|p| [&(p.len() as u16).to_le_bytes()[..], p].concat()).collect();
        let mut out = MAGIC.to_vec();
        out.extend(3u32.to_le_bytes());
        for (key, samples) in [("tone", 2_880u32), ("tone~", 1_000), ("fast", 2_880)] {
            out.push(key.len() as u8);
            out.extend(key.as_bytes());
            out.extend([0, tone.len() as u32, samples].map(u32::to_le_bytes).concat());
            out.extend(156u16.to_le_bytes());
        }
        out.extend(tone);
        out
    }

    #[test]
    fn a_clip_decodes_to_its_sound() {
        let voices = Voices::open(tiny_pack()).unwrap();
        let tone = voices.clip("tone", false).unwrap();
        assert_eq!(tone.len(), 2_880);
        assert_eq!(voices.clip("tone", true).unwrap(), tone[..1_000]);
        let middle = &tone[480..2_400];
        let rises = middle.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        assert!((38..=42).contains(&rises), "{rises} waves in 80 ms of 500 Hz");
        assert!(middle.iter().any(|s| *s > 12_000));
        assert!(voices.has("tone") && !voices.has("bell") && voices.clip("bell", false).is_none());
    }

    #[test]
    fn what_nobody_has_read_slowly_is_heard_as_usual() {
        let voices = Voices::open(tiny_pack()).unwrap();
        assert_eq!(voices.best("tone", true), voices.clip("tone", true));
        assert_eq!(voices.clip("fast", true), None);
        assert_eq!(voices.best("fast", true), voices.clip("fast", false));
        assert!(voices.best("fast", true).is_some() && voices.best("bell", true).is_none());
    }

    /// Everything of the first units is there, before the edge and at it, and nothing of the others.
    #[test]
    fn a_cut_pack_ends_with_a_unit() {
        use crate::{
            content::a1,
            cut::{cut, is_early},
        };
        for (lang, count) in Lang::ALL.into_iter().flat_map(|l| [3, 12].map(|n| (l, n))) {
            let Some(pack) = embedded(lang) else { continue };
            let words: std::collections::HashSet<&str> =
                a1().units.iter().take(count).flat_map(|u| &u.words).map(|w| w.id.as_str()).collect();
            let all = Voices::open(pack).unwrap();
            let some = Voices::open(cut(pack, |id| is_early(id, count, &words)).unwrap()).unwrap();
            for (at, unit) in a1().units.iter().enumerate() {
                let sentences = all.keys().filter(|k| k.starts_with(&format!("{}-", unit.id)));
                for key in unit.words.iter().map(|w| w.id.as_str()).chain(sentences.map(|k| k.trim_end_matches('~'))) {
                    let wanted = all.has(key) && (at < count || words.contains(key));
                    assert_eq!(some.has(key), wanted, "{lang:?} {} {key} with {count} units", unit.id);
                }
            }
        }
    }

    #[test]
    fn a_pack_cut_for_phones_sounds_the_same() {
        let less = crate::cut::cut(&tiny_pack(), |id| id == "tone").unwrap();
        let (less, all) = (Voices::open(less).unwrap(), Voices::open(tiny_pack()).unwrap());
        assert_eq!(less.clip("tone", false).unwrap(), all.clip("tone", false).unwrap());
        assert_eq!(less.clip("tone", true).unwrap(), all.clip("tone", true).unwrap());
        let none = Voices::open(crate::cut::cut(&tiny_pack(), |_| false).unwrap()).unwrap();
        assert!(!none.has("tone"));
        // With real recordings, when the program is built with them. Which ones there are changes.
        for lang in Lang::ALL {
            let Some(whole) = embedded(lang) else { continue };
            let all = Voices::open(whole).unwrap();
            let mut ids: Vec<&str> = all.clips.keys().map(AsRef::as_ref).filter(|k| !k.ends_with('~')).collect();
            ids.sort_unstable();
            let Some((other, some)) = ids.split_last().map(|(o, s)| (*o, &s[..s.len().min(3)])) else { continue };
            let less = crate::cut::cut(whole, |id| some.contains(&id)).unwrap();
            assert!(less.len() < whole.len(), "{}", lang.key());
            let less = Voices::open(less).unwrap();
            for id in some {
                assert!(less.clip(id, false).is_some(), "{} {id}", lang.key());
                assert_eq!(less.clip(id, false), all.clip(id, false), "{} {id}", lang.key());
                assert_eq!(less.clip(id, true), all.clip(id, true), "{} {id} slow", lang.key());
            }
            assert!(!less.has(other));
        }
    }

    #[test]
    fn a_damaged_pack_never_panics() {
        let pack = tiny_pack();
        for n in 0..pack.len() {
            assert!(Voices::open(pack[..n].to_vec()).is_none(), "cut at {n}");
        }
        for at in 0..pack.len() {
            for value in [0, 1, 127, 128, 255] {
                let mut bad = pack.clone();
                bad[at] = value;
                if let Some(voices) = Voices::open(bad) {
                    voices.clip("tone", false);
                    voices.clip("tone", true);
                }
            }
        }
    }

    #[test]
    fn packs_in_the_program_open() {
        for lang in Lang::ALL {
            assert!(embedded(lang).is_none_or(|p| Voices::open(p).is_some()), "{}", lang.key());
            // A computer that has a pack has all of it.
            assert!(embedded(lang).is_none() || remote(lang).is_none());
        }
    }

    #[test]
    fn a_download_takes_over_at_once() {
        let before = pack(Lang::Br);
        assert!(!take_over(Lang::Br, b"FALAVOX1 but not really".to_vec()));
        assert_eq!(pack(Lang::Br).is_some(), before.is_some());
        assert!(take_over(Lang::Br, tiny_pack()));
        assert!(pack(Lang::Br).unwrap().clip("tone", false).is_some());
        if let Some(old) = embedded(Lang::Br) {
            assert!(take_over(Lang::Br, old.to_vec()));
        }
    }
}
