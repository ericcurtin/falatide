// SPDX-License-Identifier: Apache-2.0
//! Recorded voices: one pack of Opus clips for each language, decoded when they are needed.
//!
//! A pack is `FALAVOX1`, a u32 clip count, one index entry per clip, then the data. An entry is a u8 key
//! length, the key (`ID`, or `ID~` for the slow reading), u32 offset into the data, u32 length, u32 samples
//! and u16 pre-skip, both at 24 kHz. A clip is Opus packets, each led by its u16 length. Numbers are little-endian.
//!
//! Of a pack that is a file only the index is in memory, and each clip is read when somebody asks for it.
//!
//! What is downloaded comes in blocks: small packs with the clips of one unit each, whose names are their checksums. So a
//! new clip changes one block and no other. A voice is made of as many packs as there are.

use crate::{said, Lang};
use ropus::{Channels, DecodeMode, Decoder};
use std::{
    borrow::Cow,
    collections::HashMap,
    fs::File,
    io::{self, BufReader, ErrorKind, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        Arc, OnceLock, PoisonError, RwLock,
    },
};

/// Samples a second in every decoded clip.
pub const RATE: u32 = 24_000;
pub const MAGIC: &[u8; 8] = b"FALAVOX1";
/// The longest Opus packet, 120 ms, at 24 kHz.
const LONGEST: usize = 2_880;

include!(concat!(env!("OUT_DIR"), "/voices.rs"));

/// What is published of a language's voices, and what of it the program lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remote {
    pub url: &'static str,
    /// The size of the whole file.
    pub bytes: u64,
    /// In the order of the course.
    pub blocks: &'static [Block],
}

/// The clips of one unit, a small pack that is packed for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    /// From 1.
    pub unit: usize,
    /// Of what is in it.
    pub sha256: &'static str,
    /// Where it begins in the file, and how long it is there.
    pub at: u64,
    pub packed: u64,
    /// Unpacked.
    pub bytes: u64,
}

#[derive(Default)]
pub struct Voices {
    packs: Vec<Pack>,
    clips: HashMap<Box<str>, Clip>,
    /// A file could not be read any more.
    lost: AtomicBool,
}

enum Pack {
    Memory(Cow<'static, [u8]>),
    /// It is opened for each clip. A course in many blocks would keep more files open than a phone allows.
    File(PathBuf),
}

struct Clip {
    /// Which of the packs it is in.
    pack: usize,
    /// Place in the pack.
    start: u64,
    length: usize,
    samples: usize,
    skip: usize,
}

/// For each language nothing yet, or what was found.
type Packs = [Option<Option<Arc<Voices>>>; 4];
static PACKS: RwLock<Packs> = RwLock::new([const { None }; 4]);

/// The languages of which every block is in use.
static TAKEN: [AtomicBool; 4] = [const { AtomicBool::new(false) }; 4];

/// How often the voices in use have become others.
static CHANGES: AtomicU32 = AtomicU32::new(0);

/// Whoever remembers what a pack has asks again once this is another number.
pub fn changes() -> u32 {
    CHANGES.load(Relaxed)
}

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

/// Where the rest can be fetched, when the program has less than all.
pub fn remote(lang: Lang) -> Option<Remote> {
    if beside(lang).is_some() {
        None
    } else {
        published(lang)
    }
}

/// How many units can be heard without a download, when the program has less than all.
pub fn inside(lang: Lang) -> Option<usize> {
    remote(lang).and(units_inside(lang))
}

/// The voice of a language, or `None` when there is none. After a file is lost, it is what the program has.
pub fn pack(lang: Lang) -> Option<Arc<Voices>> {
    let is_lost = |found: &Option<Arc<Voices>>| found.as_ref().is_some_and(|v| v.is_lost());
    if let Some(found) = &PACKS.read().unwrap_or_else(PoisonError::into_inner)[lang as usize] {
        if !is_lost(found) {
            return found.clone();
        }
    }
    let read = || Voices::at(beside(lang)?).ok();
    let found = embedded(lang).and_then(Voices::open).or_else(read).map(Arc::new);
    let mut all = PACKS.write().unwrap_or_else(PoisonError::into_inner);
    let place = &mut all[lang as usize];
    if place.as_ref().is_some_and(is_lost) {
        *place = None;
        TAKEN[lang as usize].store(false, Relaxed);
        CHANGES.fetch_add(1, Relaxed);
    }
    // A download may have been faster.
    place.get_or_insert(found).clone()
}

/// What is played when somebody asks for a clip, at 24 kHz. It may read a file, so no picture should wait for it.
pub fn sound(lang: Lang, id: &str, slow: bool) -> Option<Vec<i16>> {
    let voices = pack(lang)?;
    voices.best(id, slow).or_else(|| pack(lang).filter(|_| voices.is_lost())?.best(id, slow))
}

/// Whether all voices of a language are here, from the start or since a download.
pub fn is_whole(lang: Lang) -> bool {
    inside(lang).is_none() || TAKEN[lang as usize].load(Relaxed)
}

/// The voices in the program, and none when it has none.
pub fn built_in(lang: Lang) -> Voices {
    embedded(lang).and_then(Voices::open).unwrap_or_default()
}

/// Uses these voices from now on. They are `whole` when nothing is missing any more.
pub fn change(lang: Lang, new: Voices, whole: bool) {
    let new = Some(new).filter(|v| !v.clips.is_empty()).map(Arc::new);
    PACKS.write().unwrap_or_else(PoisonError::into_inner)[lang as usize] = Some(new);
    TAKEN[lang as usize].store(whole, Relaxed);
    CHANGES.fetch_add(1, Relaxed);
}

/// Reads the index of a pack with so many bytes.
fn index(mut from: impl Read, size: u64) -> io::Result<HashMap<Box<str>, Clip>> {
    let damaged = || io::Error::from(ErrorKind::InvalidData);
    if take(&mut from)? != *MAGIC {
        return Err(damaged());
    }
    let count = u32::from_le_bytes(take(&mut from)?);
    let mut clips = HashMap::new();
    // Until the end of the index is known, places count from there.
    let mut end = 12;
    for _ in 0..count {
        let [length] = take(&mut from)?;
        let mut key = vec![0; length.into()];
        from.read_exact(&mut key)?;
        let key = String::from_utf8(key).map_err(|_| damaged())?;
        let [start, length, samples] = [take(&mut from)?, take(&mut from)?, take(&mut from)?].map(u32::from_le_bytes);
        let skip = u16::from_le_bytes(take(&mut from)?).into();
        end += 1 + key.len() as u64 + 14;
        let (start, length, samples) = (start.into(), length as usize, samples as usize);
        clips.insert(key.into(), Clip { pack: 0, start, length, samples, skip });
    }
    for clip in clips.values_mut() {
        clip.start += end;
        if clip.start + clip.length as u64 > size {
            return Err(damaged());
        }
    }
    Ok(clips)
}

impl Voices {
    pub fn open(pack: impl Into<Cow<'static, [u8]>>) -> Option<Voices> {
        let pack = pack.into();
        let clips = index(&*pack, pack.len() as u64).ok()?;
        Some(Voices { packs: vec![Pack::Memory(pack)], clips, lost: false.into() })
    }

    /// The pack in a file. For one that is damaged the error is `InvalidData` or `UnexpectedEof`.
    pub fn at(path: &Path) -> io::Result<Voices> {
        let file = File::open(path)?;
        let clips = index(BufReader::new(&file), file.metadata()?.len())?;
        Ok(Voices { packs: vec![Pack::File(path.into())], clips, lost: false.into() })
    }

    /// Adds what others have and this one has not.
    pub fn and(mut self, more: Voices) -> Voices {
        let before = self.packs.len();
        self.packs.extend(more.packs);
        for (key, clip) in more.clips {
            self.clips.entry(key).or_insert(Clip { pack: before + clip.pack, ..clip });
        }
        self
    }

    /// A pack of the clips whose id is wanted, in the order of their keys. The same clips always make the same bytes.
    /// `None` when there are none, or when one cannot be read.
    pub fn part(&self, wanted: impl Fn(&str) -> bool) -> Option<Vec<u8>> {
        let mut clips: Vec<_> = self.clips.iter().filter(|(key, _)| wanted(said::id(key))).collect();
        clips.sort_unstable_by_key(|(key, _)| *key);
        let (mut out, mut data) = (MAGIC.to_vec(), Vec::new());
        out.extend(u32::try_from(clips.len()).ok().filter(|n| *n > 0)?.to_le_bytes());
        for (key, clip) in clips {
            out.push(key.len().try_into().ok()?);
            out.extend(key.as_bytes());
            for n in [data.len(), clip.length, clip.samples] {
                out.extend(u32::try_from(n).ok()?.to_le_bytes());
            }
            out.extend(u16::try_from(clip.skip).ok()?.to_le_bytes());
            data.extend_from_slice(&self.read(clip)?);
        }
        out.extend(data);
        Some(out)
    }

    /// The pack that an older version left in a file. Of its clips only those count whose text has not changed since, by the
    /// `list` beside it and what is said `now`. For a pack or a list that is damaged, and for one that has nothing to say any
    /// more, the error is `InvalidData` or `UnexpectedEof`.
    pub fn older(file: &Path, list: &Path, now: &HashMap<String, u64>) -> io::Result<Voices> {
        let (said, mut old) = (said::read(list)?, Voices::at(file)?);
        old.clips.retain(|key, _| now.get(said::id(key)).is_some_and(|mark| said.contains(mark)));
        if old.clips.is_empty() {
            return Err(ErrorKind::InvalidData.into());
        }
        Ok(old)
    }

    /// Whether others have a clip that this one has not.
    pub fn lacks(&self, more: &Voices) -> bool {
        more.clips.keys().any(|key| !self.clips.contains_key(key))
    }

    fn is_lost(&self) -> bool {
        self.lost.load(Relaxed)
    }

    /// The packets of a clip.
    fn read(&self, clip: &Clip) -> Option<Cow<'_, [u8]>> {
        match self.packs.get(clip.pack)? {
            Pack::Memory(all) => all.get(clip.start as usize..)?.get(..clip.length).map(Cow::Borrowed),
            Pack::File(path) => {
                let mut bytes = vec![0; clip.length];
                let read = File::open(path).and_then(|mut file| {
                    file.seek(SeekFrom::Start(clip.start))?;
                    file.read_exact(&mut bytes)
                });
                if read.is_err() {
                    self.lost.store(true, Relaxed);
                }
                read.ok().map(|()| bytes.into())
            }
        }
    }

    /// Every clip: its id, with `~` after it for the slow reading.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.clips.keys().map(AsRef::as_ref)
    }

    pub fn has(&self, id: &str) -> bool {
        self.clips.contains_key(id)
    }

    /// Whether this clip has a slow reading of its own.
    pub fn has_slow(&self, id: &str) -> bool {
        self.has(&format!("{id}~"))
    }

    /// Whether nearly everything has one, so that one may promise it.
    pub fn is_slow(&self) -> bool {
        let (slow, usual): (Vec<&str>, Vec<&str>) = self.keys().partition(|k| k.ends_with('~'));
        slow.len() * 10 >= usual.len() * 9
    }

    /// What is played when somebody asks for a clip. Where nobody has read it slowly yet, the usual reading is better than
    /// silence.
    pub fn best(&self, id: &str, slow: bool) -> Option<Vec<i16>> {
        self.clip(id, slow).or_else(|| self.clip(id, false))
    }

    /// The clip as 24 kHz mono, or `None` when there is none or it is damaged.
    pub fn clip(&self, id: &str, slow: bool) -> Option<Vec<i16>> {
        let clip = if slow { self.clips.get(&*format!("{id}~")) } else { self.clips.get(id) }?;
        let mut decoder = Decoder::new(RATE, Channels::Mono).ok()?;
        let mut pcm = Vec::new();
        let mut frame = [0; LONGEST];
        let bytes = self.read(clip)?;
        let mut rest = &*bytes;
        while !rest.is_empty() {
            let length = u16::from_le_bytes(take(&mut rest).ok()?);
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

fn take<const N: usize>(from: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    from.read_exact(&mut bytes)?;
    Ok(bytes)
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
        assert!(voices.has_slow("tone") && !voices.has_slow("fast") && !voices.has_slow("bell"));
        assert!(!voices.is_slow(), "one of two");
    }

    /// Everything of the first units is there, before the edge and at it, and nothing of the others.
    #[test]
    fn a_cut_pack_ends_with_a_unit() {
        use crate::{
            content::a1,
            cut::{cut, unit, words},
        };
        for (lang, count) in Lang::ALL.into_iter().flat_map(|l| [3, 12].map(|n| (l, n))) {
            let Some(pack) = embedded(lang) else { continue };
            let words = words(a1().units.iter().map(|u| u.words.iter().map(|w| w.id.as_str())));
            let all = Voices::open(pack).unwrap();
            let is_early = |id: &str| unit(id, &words).is_some_and(|unit| unit <= count);
            let some = Voices::open(cut(pack, is_early).unwrap()).unwrap();
            for (at, unit) in a1().units.iter().enumerate() {
                let sentences = all.keys().filter(|k| k.starts_with(&format!("{}-", unit.id)));
                for key in unit.words.iter().map(|w| w.id.as_str()).chain(sentences.map(|k| k.trim_end_matches('~'))) {
                    let wanted = all.has(key) && (at < count || words.get(key).is_some_and(|unit| *unit <= count));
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
    fn what_arrives_is_heard_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let good = dir.path().join("good");
        std::fs::write(&good, tiny_pack()).unwrap();
        let count = || pack(Lang::Br).map(|v| v.clips.len());
        let (before, times) = (count(), changes());
        let use_it = || change(Lang::Br, built_in(Lang::Br).and(Voices::at(&good).unwrap()), true);
        use_it();
        assert!(count() > before);
        assert_ne!(changes(), times);
        assert!(TAKEN[Lang::Br as usize].load(Relaxed));
        let tone = sound(Lang::Br, "tone", false).unwrap();
        // More arrives again and again while clips are read.
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| (0..50).for_each(|_| assert_eq!(sound(Lang::Br, "tone", false).unwrap(), tone)));
            }
            (0..50).for_each(|_| use_it());
        });

        // Somebody cuts the file: silence, and from then on what the program has.
        File::options().write(true).open(&good).unwrap().set_len(100).unwrap();
        assert_eq!(sound(Lang::Br, "tone", false), None);
        assert_eq!(count(), before);
        assert!(!TAKEN[Lang::Br as usize].load(Relaxed));
    }

    #[test]
    fn blocks_make_one_voice() {
        let one = Voices::open(tiny_pack()).unwrap();
        let part = |wanted: &str| Voices::open(one.part(|id| id == wanted).unwrap()).unwrap();
        let both = part("fast").and(part("tone"));
        assert_eq!(both.part(|_| true), one.part(|_| true), "whatever the clips lie in");
        assert_eq!((both.clips["fast"].pack, both.clips["tone~"].pack), (0, 1));
        assert_eq!(both.clip("tone", true), one.clip("tone", true));
        assert!(part("fast").lacks(&one) && !one.lacks(&part("fast")) && !both.lacks(&one));
        assert_eq!(one.part(|_| false), None);
        // The first one that has a clip counts.
        let other = Voices::open(tiny_pack()).unwrap().and(part("tone"));
        assert!(other.clips.values().all(|c| c.pack == 0));
    }

    /// The keys that can be heard from the old pack, after the list that its version wrote and what is said today.
    #[test]
    fn an_older_pack_says_only_what_is_still_on_the_screen() {
        let dir = tempfile::tempdir().unwrap();
        let (file, list) = (dir.path().join("pack"), dir.path().join("list"));
        std::fs::write(&file, tiny_pack()).unwrap();
        let now = |texts: &[(&str, u64)]| texts.iter().map(|(id, mark)| (id.to_string(), *mark)).collect();
        let old = |said: &[u64], texts: &[(&str, u64)]| {
            let marks: Vec<u8> = said.iter().flat_map(|mark| mark.to_le_bytes()).collect();
            std::fs::write(&list, [&b"FALASAID"[..], &marks].concat()).unwrap();
            Voices::older(&file, &list, &now(texts))
        };
        let heard = |v: &Voices| {
            let mut all: Vec<_> = v.keys().map(String::from).collect();
            all.sort();
            all
        };
        let v = old(&[1, 2], &[("tone", 1), ("fast", 2)]).unwrap();
        assert_eq!(heard(&v), ["fast", "tone", "tone~"]);
        assert!(v.clip("tone", false).is_some() && v.clip("tone", true).is_some());
        // The text of one is another now, so neither of its readings is heard. A clip that no text knows is not, either.
        let v = old(&[1, 2], &[("tone", 3), ("fast", 2)]).unwrap();
        assert_eq!(heard(&v), ["fast"]);
        assert!(!v.has("tone") && !v.has("tone~") && v.best("tone", true).is_none() && v.best("fast", true).is_some());
        assert_eq!(heard(&old(&[1, 2], &[("tone", 1)]).unwrap()), ["tone", "tone~"]);
        let kind = |v: io::Result<Voices>| v.err().unwrap().kind();
        assert_eq!(kind(old(&[], &[("tone", 1)])), ErrorKind::InvalidData, "nothing is left of it");

        // With a list as it is written, of what is said today.
        said::write(&list, &said::now(Lang::Es), ["hello", "u20-l01~", "not an id"].into_iter()).unwrap();
        let (marks, all) = (said::read(&list).unwrap(), said::now(Lang::Es));
        assert_eq!(marks, [all["hello"], all["u20-l01"]].into());
        // Whatever happens to it, no mark appears that fits a text by chance.
        let good = std::fs::read(&list).unwrap();
        for n in 0..good.len() {
            std::fs::write(&list, &good[..n]).unwrap();
            assert!(said::read(&list).map_or(n < 8, |m| m.is_subset(&marks)), "cut at {n}");
            let mut bad = good.clone();
            bad[n] ^= 1;
            std::fs::write(&list, &bad).unwrap();
            let still = said::read(&list).map_or(0, |m| all.values().filter(|t| m.contains(t)).count());
            assert_eq!(still, if n < 8 { 0 } else { 1 }, "wrong at {n}");
        }

        std::fs::write(&file, b"FALAVOX1 but not really").unwrap();
        assert_eq!(kind(old(&[1], &[("tone", 1)])), ErrorKind::UnexpectedEof);
    }

    /// Otherwise an older pack would lose clips for no reason.
    #[test]
    fn every_clip_has_a_text() {
        for lang in Lang::ALL {
            let Some(all) = embedded(lang).and_then(Voices::open) else { continue };
            let now = said::now(lang);
            let without: Vec<_> = all.keys().filter(|k| !now.contains_key(said::id(k))).collect();
            assert!(without.is_empty(), "{lang:?}: {without:?}");
        }
    }

    #[test]
    fn a_file_sounds_like_the_pack_in_memory() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("pack");
        let real = Lang::ALL.into_iter().filter_map(embedded).map(<[u8]>::to_vec);
        for pack in real.chain([tiny_pack()]) {
            std::fs::write(&path, &pack).unwrap();
            let (file, memory) = (Voices::at(&path).unwrap(), Voices::open(pack).unwrap());
            assert_eq!(file.clips.len(), memory.clips.len());
            for (key, clip) in &memory.clips {
                assert_eq!(file.read(&file.clips[key]), memory.read(clip), "{key}");
            }
            for key in memory.keys().take(20) {
                assert_eq!(file.clip(key, false), memory.clip(key, false), "{key}");
            }
            assert!(!file.is_lost());
        }
    }

    #[test]
    fn a_damaged_file_never_panics() {
        let dir = tempfile::tempdir().unwrap();
        let (path, pack) = (dir.path().join("pack"), tiny_pack());
        for n in 0..pack.len() {
            std::fs::write(&path, &pack[..n]).unwrap();
            let kind = Voices::at(&path).err().unwrap().kind();
            assert!(matches!(kind, ErrorKind::InvalidData | ErrorKind::UnexpectedEof), "cut at {n}: {kind}");
        }
        for n in 0..pack.len() {
            std::fs::write(&path, &pack).unwrap();
            let voices = Voices::at(&path).unwrap();
            File::options().write(true).open(&path).unwrap().set_len(n as u64).unwrap();
            assert_eq!(voices.best("tone", true), None, "cut at {n} while it is open");
            assert!(voices.is_lost());
        }
    }
}
