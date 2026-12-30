// SPDX-License-Identifier: Apache-2.0
//! The downloaded voices in a folder beside the saves: a small pack for each unit. The name of each holds its checksum, so
//! whatever is there is right and never fetched again, also after an update. Beside it is a list of what it says, so that
//! the next version of the game can go on playing it until its own voices are here.
//!
//! Until 0.1.82 a language was one pack with all units, with such a name and such a list too.

use crate::{
    content::a1,
    cut, said,
    voice::{built_in, change, Block, Remote, Voices},
    Lang,
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};

/// The block of a unit, which counts from 1: a pack with its clips and no others.
pub fn block(voices: &Voices, unit: usize) -> Option<Vec<u8>> {
    static WORDS: OnceLock<HashMap<&str, usize>> = OnceLock::new();
    let words = WORDS.get_or_init(|| cut::words(a1().units.iter().map(|u| u.words.iter().map(|w| w.id.as_str()))));
    voices.part(|id| cut::unit(id, words) == Some(unit))
}

/// What a language lacks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// In the order of the course.
    pub missing: Vec<Block>,
    /// Voices of an older version play for them as far as they can.
    pub older: bool,
}

impl Found {
    /// Bytes to fetch.
    pub fn bytes(&self) -> u64 {
        self.missing.iter().map(|b| b.packed).sum()
    }
}

/// Where a block lies.
pub fn place(folder: &Path, lang: Lang, sha256: &str) -> PathBuf {
    // Enough of a checksum to tell them apart.
    folder.join(format!("{}-{}.bin", lang.key(), sha256.get(..16).unwrap_or(sha256)))
}

/// The list of what a pack says lies beside it.
fn list(pack: &Path) -> PathBuf {
    pack.with_extension("said")
}

fn files(folder: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path())
}

/// Every file of a language, whatever its version.
fn own(folder: &Path, lang: Lang) -> impl Iterator<Item = PathBuf> {
    let own = format!("{}-", lang.key());
    files(folder).filter(move |p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&own)))
}

/// The packs that older versions left, the last to arrive first. Without a list nobody knows what one says.
fn older(folder: &Path, lang: Lang, from: &Remote) -> Vec<PathBuf> {
    let new: Vec<_> = from.blocks.iter().map(|b| place(folder, lang, b.sha256)).collect();
    let is_old = |p: &PathBuf| p.extension().is_some_and(|e| e == "bin") && !new.contains(p) && list(p).is_file();
    let mut all: Vec<_> = own(folder, lang).filter(is_old).collect();
    all.sort_by_cached_key(|p| std::cmp::Reverse((fs::metadata(p).and_then(|m| m.modified()).ok(), p.clone())));
    all
}

fn remove(pack: &Path) {
    let _ = fs::remove_file(pack);
    let _ = fs::remove_file(list(pack));
}

/// Takes the blocks that are missing out of the packs of older versions, as far as they are still the same. That costs no
/// download. When the device is full, the older packs go on playing as they are.
pub fn rescue(folder: &Path, lang: Lang, from: &Remote) {
    let is_missing = |b: &&Block| !place(folder, lang, b.sha256).is_file();
    if !from.blocks.iter().any(|b| is_missing(&b)) {
        return;
    }
    for old in older(folder, lang, from) {
        let Ok(voices) = Voices::at(&old) else { continue };
        for b in from.blocks.iter().filter(is_missing) {
            let same = |bytes: &Vec<u8>| bytes.len() as u64 == b.bytes && sum(bytes) == b.sha256;
            let Some(bytes) = block(&voices, b.unit).filter(same) else { continue };
            if write(&place(folder, lang, b.sha256), &bytes).is_err() {
                return;
            }
        }
    }
}

fn sum(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// All of it or nothing.
fn write(to: &Path, bytes: &[u8]) -> io::Result<()> {
    let part = to.with_extension("bin.part");
    let written = File::create(&part).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&part, to)
    });
    if written.is_err() {
        let _ = fs::remove_file(part);
    }
    written
}

/// Finds out which blocks of a language are here and uses them: first the voices in the program, then the blocks, then what
/// an older version left and nobody else says. What nobody needs any more goes.
pub fn settle(folder: &Path, lang: Lang, from: &Remote) -> Found {
    let (voices, found) = gather(folder, lang, from, built_in(lang));
    change(lang, voices, found.missing.is_empty());
    found
}

fn gather(folder: &Path, lang: Lang, from: &Remote, mut voices: Voices) -> (Voices, Found) {
    let mut found = Found::default();
    // Once for all blocks: it goes through the whole course.
    let now = said::now(lang);
    let useless = |e: &io::Error| matches!(e.kind(), ErrorKind::InvalidData | ErrorKind::UnexpectedEof);
    for block in from.blocks {
        let path = place(folder, lang, block.sha256);
        match Voices::at(&path) {
            Ok(new) => {
                // For the versions to come.
                if !list(&path).is_file() {
                    let _ = said::write(&list(&path), &now, new.keys());
                }
                voices = voices.and(new);
            }
            Err(e) => {
                // It cannot be used, so it can be fetched again.
                if useless(&e) {
                    remove(&path);
                }
                found.missing.push(*block);
            }
        }
    }
    for old in older(folder, lang, from) {
        match Voices::older(&old, &list(&old), &now) {
            Ok(more) if !found.missing.is_empty() && voices.lacks(&more) => {
                voices = voices.and(more);
                found.older = true;
            }
            Err(e) if !found.missing.is_empty() && !useless(&e) => {}
            _ => remove(&old),
        }
    }
    (voices, found)
}

/// Deletes what no version needs: the voices of languages that the program has all of, and what was broken off.
pub fn clear(folder: &Path, remote: impl Fn(Lang) -> Option<Remote>) {
    let mut used = Vec::new();
    for (lang, from) in Lang::ALL.into_iter().filter_map(|l| Some((l, remote(l)?))) {
        used.extend(older(folder, lang, &from).into_iter().flat_map(|p| [list(&p), p]));
        // A block may be arriving just now.
        used.extend(from.blocks.iter().flat_map(|b| {
            let p = place(folder, lang, b.sha256);
            [list(&p), p.with_extension("said.part"), p.with_extension("bin.part"), p]
        }));
    }
    for file in files(folder).filter(|f| !used.contains(f)) {
        let _ = fs::remove_file(file);
    }
}

/// Bytes that a language has on the device beside the program.
pub fn stored(folder: &Path, lang: Lang) -> u64 {
    own(folder, lang).filter_map(|p| Some(fs::metadata(p).ok()?.len())).sum()
}

/// Deletes all that was fetched of a language. The program keeps its own voices.
pub fn forget(folder: &Path, lang: Lang) {
    own(folder, lang).for_each(|p| _ = fs::remove_file(p));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::MAGIC;
    use std::time::{Duration, SystemTime};

    const LANG: Lang = Lang::Es;

    /// A pack of clips that are not empty but no sound, with `take` in them.
    fn tiny(keys: &[&str], take: u8) -> Vec<u8> {
        let mut keys = keys.to_vec();
        keys.sort_unstable();
        let mut out = [&MAGIC[..], &(keys.len() as u32).to_le_bytes()].concat();
        for (n, key) in (0u32..).zip(&keys) {
            out.push(key.len() as u8);
            out.extend(key.as_bytes());
            out.extend([n * 3, 3, 0].map(u32::to_le_bytes).concat());
            out.extend([0; 2]);
        }
        for _ in &keys {
            out.extend([1, 0, take]);
        }
        out
    }

    /// What a version of the game wants, from its blocks.
    fn remote(blocks: &[(usize, Vec<u8>)]) -> Remote {
        let blocks = blocks.iter().map(|(unit, bytes)| Block {
            unit: *unit,
            sha256: sum(bytes).leak(),
            at: 0,
            packed: 10,
            bytes: bytes.len() as u64,
        });
        Remote { url: "https://example.org", bytes: 0, blocks: blocks.collect::<Vec<_>>().leak() }
    }

    fn all(folder: &Path) -> Vec<String> {
        let mut all: Vec<_> = files(folder).map(|p| p.file_name().unwrap().to_str().unwrap().into()).collect();
        all.sort();
        all
    }

    /// The names of packs with their lists.
    fn names(paths: &[PathBuf]) -> Vec<String> {
        let mut all: Vec<_> = paths.iter().flat_map(|p| [p.clone(), list(p)]).collect();
        all.sort();
        all.iter().map(|p| p.file_name().unwrap().to_str().unwrap().into()).collect()
    }

    /// The game is updated again and again.
    #[test]
    fn nobody_loses_voices_with_an_update() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path();
        let at = |bytes: &[u8]| place(folder, LANG, &sum(bytes));
        let arrives = |bytes: &[u8], age: u64| {
            let path = at(bytes);
            fs::write(&path, bytes).unwrap();
            let when = SystemTime::now() - Duration::from_secs(age);
            File::options().write(true).open(&path).unwrap().set_modified(when).unwrap();
            path
        };
        // The units that are missing, and the clips that are heard, by their first letters.
        let starts = |from: &Remote| {
            clear(folder, |l| (l == LANG).then_some(*from));
            rescue(folder, LANG, from);
            let (voices, found) = gather(folder, LANG, from, Voices::default());
            let units: Vec<_> = found.missing.iter().map(|b| b.unit).collect();
            let heard: String =
                [('a', A), ('b', B), ('c', C)].iter().filter(|c| voices.has(c.1)).map(|c| c.0).collect();
            (units, found.older, heard)
        };
        let want = |units: &[usize], older: bool, heard: &str| (units.to_vec(), older, heard.to_string());
        const A: &str = "u22-l01";
        const B: &str = "u23-l01";
        const C: &str = "u24-l01";
        let (a1, b1, c1) = (tiny(&[A], 1), tiny(&[B], 1), tiny(&[C], 1));

        // 0.1.82 left one pack with all of it, and in the new version one unit has another clip.
        let old = arrives(&tiny(&[A, B, C], 1), 100);
        assert_eq!(starts(&remote(&[(22, a1.clone())])), want(&[22], false, ""), "nobody knows what it says");
        assert!(!old.exists());
        let old = arrives(&tiny(&[A, B, C], 1), 100);
        said::write(&list(&old), &said::now(LANG), [A, B, C].into_iter()).unwrap();
        let b2 = tiny(&[B], 2);
        let second = remote(&[(22, a1.clone()), (23, b2.clone()), (24, c1.clone())]);
        for _ in 0..2 {
            assert_eq!(starts(&second), want(&[23], true, "abc"));
            assert_eq!(all(folder), names(&[at(&a1), at(&c1), old.clone()]), "two came out of the old one");
        }
        // The rest arrives, and nobody needs the old one any more.
        arrives(&b2, 50);
        assert_eq!((starts(&second), all(folder)), (want(&[], false, "abc"), names(&[at(&a1), at(&b2), at(&c1)])));

        // The next version has another text for one unit, and another clip for the same text of the next one.
        let (a3, b3) = (tiny(&[A], 3), tiny(&[B], 3));
        let third = remote(&[(22, a3.clone()), (23, b3.clone()), (24, c1.clone())]);
        said::write(&list(&at(&a1)), &said::now(LANG), [C].into_iter()).unwrap();
        assert_eq!(starts(&third), want(&[22, 23], true, "bc"), "nothing else is said than what is on the screen");
        assert_eq!(all(folder), names(&[at(&b2), at(&c1)]));
        // One of them arrives, broken first.
        fs::write(at(&b3), "FALAVOX1 but not really").unwrap();
        assert_eq!((starts(&third), all(folder)), (want(&[22, 23], true, "bc"), names(&[at(&b2), at(&c1)])));
        arrives(&b3, 20);
        assert_eq!((starts(&third), all(folder)), (want(&[22], false, "bc"), names(&[at(&b3), at(&c1)])));

        // What was broken off and what belongs to nobody goes, but not what is arriving.
        let arriving = at(&a3).with_extension("bin.part");
        for path in
            [&arriving, &at(b"x").with_extension("bin.part"), &folder.join("pt-1.bin"), &folder.join("es-2.said")]
        {
            fs::write(path, "x").unwrap();
        }
        assert_eq!(starts(&third), want(&[22], false, "bc"));
        assert!(arriving.exists());
        fs::remove_file(arriving).unwrap();
        assert_eq!(all(folder), names(&[at(&b3), at(&c1)]));

        // Neither a damaged list nor a damaged pack stops anything, and nothing wrong is heard.
        let fourth = remote(&[(22, tiny(&[A], 4))]);
        for (pack, said) in [(&b1[..], &b"nonsense"[..]), (&b1, b""), (b"FALAVOX1", b"FALASAID")] {
            forget(folder, LANG);
            fs::write(at(&b1), pack).unwrap();
            fs::write(list(&at(&b1)), said).unwrap();
            assert_eq!((starts(&fourth), all(folder).len()), (want(&[22], false, ""), 0));
        }
        arrives(&b1, 1);
        assert_eq!((stored(folder, LANG), stored(folder, Lang::Pt)), (b1.len() as u64, 0));
        forget(folder, LANG);
        assert!(all(folder).is_empty());
    }

    #[test]
    fn a_full_device_keeps_what_plays() {
        let dir = tempfile::tempdir().unwrap();
        let (folder, clips) = (dir.path(), ["u22-l01", "u23-l01"]);
        let old = place(folder, LANG, "0123456789abcdef");
        fs::write(&old, tiny(&clips, 1)).unwrap();
        said::write(&list(&old), &said::now(LANG), clips.into_iter()).unwrap();
        let from = remote(&[(22, tiny(&clips[..1], 1)), (23, tiny(&clips[1..], 1))]);
        // Nothing can be written where a folder lies.
        fs::create_dir(place(folder, LANG, from.blocks[0].sha256).with_extension("bin.part")).unwrap();
        rescue(folder, LANG, &from);
        let (voices, found) = gather(folder, LANG, &from, Voices::default());
        assert_eq!((found.missing.len(), found.older), (2, true));
        assert!(clips.iter().all(|c| voices.has(c)) && old.exists());
    }

    /// With the packs as they were published, when they are here.
    #[test]
    fn an_old_pack_becomes_blocks_without_a_download() {
        for lang in Lang::ALL {
            let whole =
                Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../generated/voices-a1-{}.bin", lang.key()));
            let Ok(voices) = Voices::at(&whole) else { continue };
            let dir = tempfile::tempdir().unwrap();
            let blocks: Vec<_> = (1..=a1().units.len()).map(|n| (n, block(&voices, n).unwrap())).collect();
            let clips: usize = blocks.iter().map(|(_, b)| Voices::open(b.clone()).unwrap().keys().count()).sum();
            assert_eq!(clips, voices.keys().count(), "each clip is in one block");
            let from = remote(&blocks);
            let old = place(dir.path(), lang, "0123456789abcdef");
            fs::copy(&whole, &old).unwrap();
            said::write(&list(&old), &said::now(lang), voices.keys()).unwrap();
            rescue(dir.path(), lang, &from);
            for (n, bytes) in &blocks {
                assert_eq!(&fs::read(place(dir.path(), lang, &sum(bytes))).unwrap(), bytes, "{lang:?} {n}");
            }
        }
    }
}
