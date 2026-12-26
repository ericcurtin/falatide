// SPDX-License-Identifier: Apache-2.0
//! Recorded voices: one pack of Opus clips for each language, decoded when they are needed.
//!
//! A pack is `FALAVOX1`, a u32 clip count, one index entry per clip, then the data. An entry is a u8 key
//! length, the key (`ID`, or `ID~` for the slow reading), u32 offset into the data, u32 length, u32 samples
//! and u16 pre-skip, both at 24 kHz. A clip is Opus packets, each led by its u16 length. Numbers are little-endian.

use crate::Lang;
use ropus::{Channels, DecodeMode, Decoder};
use std::{collections::HashMap, sync::OnceLock};

/// Samples a second in every decoded clip.
pub const RATE: u32 = 24_000;
pub const MAGIC: &[u8; 8] = b"FALAVOX1";
/// The longest Opus packet, 120 ms, at 24 kHz.
const LONGEST: usize = 2_880;

include!(concat!(env!("OUT_DIR"), "/voices.rs"));

pub struct Voices {
    clips: HashMap<&'static str, Clip>,
}

struct Clip {
    packets: &'static [u8],
    samples: usize,
    skip: usize,
}

/// The voice of a language, or `None` when the program was built without it.
pub fn pack(lang: Lang) -> Option<&'static Voices> {
    static PACKS: [OnceLock<Option<Voices>>; 4] = [const { OnceLock::new() }; 4];
    PACKS[lang as usize].get_or_init(|| Voices::open(embedded(lang)?)).as_ref()
}

impl Voices {
    pub fn open(pack: &'static [u8]) -> Option<Voices> {
        let mut rest = pack.strip_prefix(MAGIC)?;
        let count = u32::from_le_bytes(take(&mut rest)?);
        let mut index = Vec::new();
        for _ in 0..count {
            let [length] = take(&mut rest)?;
            let (key, after) = rest.split_at_checked(length.into())?;
            rest = after;
            let key = std::str::from_utf8(key).ok()?;
            let [offset, length, samples] = [take(&mut rest)?, take(&mut rest)?, take(&mut rest)?]
                .map(|bytes| usize::try_from(u32::from_le_bytes(bytes)).unwrap_or(usize::MAX));
            index.push((key, offset, length, samples, u16::from_le_bytes(take(&mut rest)?).into()));
        }
        let clip = |(key, offset, length, samples, skip): (_, usize, usize, _, _)| {
            Some((key, Clip { packets: rest.get(offset..offset.checked_add(length)?)?, samples, skip }))
        };
        Some(Voices { clips: index.into_iter().map(clip).collect::<Option<_>>()? })
    }

    pub fn has(&self, id: &str) -> bool {
        self.clips.contains_key(id)
    }

    /// The clip as 24 kHz mono, or `None` when there is none or it is damaged.
    pub fn clip(&self, id: &str, slow: bool) -> Option<Vec<i16>> {
        let clip = if slow { self.clips.get(format!("{id}~").as_str()) } else { self.clips.get(id) }?;
        let mut decoder = Decoder::new(RATE, Channels::Mono).ok()?;
        let mut pcm = Vec::new();
        let mut frame = [0; LONGEST];
        let mut rest = clip.packets;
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
        out.extend(2u32.to_le_bytes());
        for (key, samples) in [("tone", 2_880u32), ("tone~", 1_000)] {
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
        let voices = Voices::open(tiny_pack().leak()).unwrap();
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
    fn a_pack_cut_for_phones_sounds_the_same() {
        let less = crate::cut::cut(&tiny_pack(), |id| id == "tone").unwrap();
        let (less, all) = (Voices::open(less.leak()).unwrap(), Voices::open(tiny_pack().leak()).unwrap());
        assert_eq!(less.clip("tone", false).unwrap(), all.clip("tone", false).unwrap());
        assert_eq!(less.clip("tone", true).unwrap(), all.clip("tone", true).unwrap());
        let none = Voices::open(crate::cut::cut(&tiny_pack(), |_| false).unwrap().leak()).unwrap();
        assert!(!none.has("tone"));
        // With real recordings, when the program is built with them.
        for lang in Lang::ALL {
            let (Some(whole), Some(all)) = (embedded(lang), pack(lang)) else { continue };
            let some = ["hello", "goodbye", "tomorrow"];
            let less = crate::cut::cut(whole, |id| some.contains(&id)).unwrap();
            assert!(less.len() < whole.len() / 2, "{}", lang.key());
            let less = Voices::open(less.leak()).unwrap();
            for id in some.into_iter().filter(|id| all.has(id)) {
                assert_eq!(less.clip(id, false), all.clip(id, false), "{} {id}", lang.key());
                assert_eq!(less.clip(id, true), all.clip(id, true), "{} {id} slow", lang.key());
            }
            assert!(less.has("hello") && !less.has("yes"));
        }
    }

    #[test]
    fn a_damaged_pack_never_panics() {
        let pack = tiny_pack();
        for n in 0..pack.len() {
            assert!(Voices::open(pack[..n].to_vec().leak()).is_none(), "cut at {n}");
        }
        for at in 0..pack.len() {
            for value in [0, 1, 127, 128, 255] {
                let mut bad = pack.clone();
                bad[at] = value;
                if let Some(voices) = Voices::open(bad.leak()) {
                    voices.clip("tone", false);
                    voices.clip("tone", true);
                }
            }
        }
    }

    #[test]
    fn packs_in_the_program_open() {
        for lang in Lang::ALL {
            assert_eq!(pack(lang).is_some(), embedded(lang).is_some(), "{}", lang.key());
        }
    }
}
