// SPDX-License-Identifier: Apache-2.0
//! Recorded voices: one pack of Opus clips for each language, decoded when they are needed.
//!
//! A pack is `FALAVOX1`, a u32 clip count, one index entry per clip, then the data. An entry is a u8 key
//! length, the key (`ID`, or `ID~` for the slow reading), u32 offset into the data, u32 length, u32 samples
//! and u16 pre-skip, both at 24 kHz. A clip is Opus packets, each led by its u16 length. Numbers are little-endian.

use crate::Lang;
use opus_decoder::OpusDecoder;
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
        let mut decoder = OpusDecoder::new(RATE, 1).ok()?;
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
            let samples = decoder.decode(packet, &mut frame, false).ok()?;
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
