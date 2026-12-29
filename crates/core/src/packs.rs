// SPDX-License-Identifier: Apache-2.0
//! The downloaded packs in a folder beside the saves. Each has a list of what it says beside it, so that the next version of
//! the game can go on playing it until its own pack is here.

use crate::{
    content::a1,
    cut, said,
    voice::{lean_on, pack, take_over, Voices},
    Lang,
};
use std::{
    collections::HashMap,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    sync::OnceLock,
};

/// The block of a unit, which counts from 1: a pack with its clips and no others.
pub fn block(voices: &Voices, unit: usize) -> Option<Vec<u8>> {
    static WORDS: OnceLock<HashMap<&str, usize>> = OnceLock::new();
    let words = WORDS.get_or_init(|| cut::words(a1().units.iter().map(|u| u.words.iter().map(|w| w.id.as_str()))));
    voices.part(|id| cut::unit(id, words) == Some(unit))
}

/// What a language can play beside the clips in the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Nothing,
    /// The pack of this version.
    New,
    /// That of an older one, which plays what has not changed.
    Older,
}

/// Enough of a checksum to tell packs apart.
pub fn short(sha256: &str) -> &str {
    sha256.get(..16).unwrap_or(sha256)
}

/// The name holds the checksum, so a newer pack never meets an older one.
pub fn place(folder: &Path, lang: Lang, sha256: &str) -> PathBuf {
    folder.join(format!("{}-{}.bin", lang.key(), short(sha256)))
}

/// The list of what a pack says lies beside it.
fn list(pack: &Path) -> PathBuf {
    pack.with_extension("said")
}

/// The pack that an older version left, with its list. Without one nobody knows what it says. Of several the last to arrive
/// counts.
fn older(folder: &Path, lang: Lang, new: &Path) -> Option<PathBuf> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path());
    let own = format!("{}-", lang.key());
    all.filter(|p| p != new && p.extension().is_some_and(|e| e == "bin") && list(p).is_file())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&own)))
        .max_by_key(|p| (fs::metadata(p).and_then(|m| m.modified()).ok(), p.clone()))
}

fn remove(pack: &Path) {
    let _ = fs::remove_file(pack);
    let _ = fs::remove_file(list(pack));
}

/// Finds out which pack of a language is here and uses it. The older one goes when the new one is complete.
pub fn settle(folder: &Path, lang: Lang, sha256: &str) -> Found {
    let useless = |e: &io::Error| matches!(e.kind(), ErrorKind::InvalidData | ErrorKind::UnexpectedEof);
    let new = place(folder, lang, sha256);
    match take_over(lang, &new) {
        Ok(()) => {
            // For the versions to come. The one that wrote it first knew best.
            if !list(&new).is_file() {
                if let Some(voices) = pack(lang) {
                    let _ = said::write(&list(&new), lang, voices.keys());
                }
            }
            while let Some(old) = older(folder, lang, &new) {
                remove(&old);
                if old.exists() {
                    break;
                }
            }
            return Found::New;
        }
        // It cannot be used, so it can be fetched again.
        Err(e) if useless(&e) => remove(&new),
        Err(_) => {}
    }
    let Some(old) = older(folder, lang, &new) else { return Found::Nothing };
    match lean_on(lang, &old, &list(&old)) {
        Ok(()) => Found::Older,
        Err(e) => {
            if useless(&e) {
                remove(&old);
            }
            Found::Nothing
        }
    }
}

/// Keeps the new pack of each language or what has arrived of it, and one older pack.
pub fn clear(folder: &Path, new: &[Option<(Lang, PathBuf)>]) {
    let mut used = Vec::new();
    for (lang, new) in new.iter().flatten() {
        for pack in older(folder, *lang, new).iter().chain([new]) {
            used.extend([pack.clone(), list(pack), pack.with_extension("bin.part"), pack.with_extension("said.part")]);
        }
    }
    for file in fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()) {
        if !used.contains(&file) {
            let _ = fs::remove_file(file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::{sound, MAGIC};
    use std::time::{Duration, SystemTime};

    const LANG: Lang = Lang::Es;

    /// A pack of empty clips.
    fn tiny(keys: &[&str]) -> Vec<u8> {
        let mut out = [&MAGIC[..], &(keys.len() as u32).to_le_bytes()].concat();
        for key in keys {
            out.push(key.len() as u8);
            out.extend(key.as_bytes());
            out.extend([0; 14]);
        }
        out
    }

    fn sum(c: char) -> String {
        c.to_string().repeat(64)
    }

    /// Everything in the folder, by the first letter of its checksum.
    fn all(folder: &Path) -> Vec<String> {
        let mut all: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|e| {
                let name = e.unwrap().file_name().into_string().unwrap();
                let (lang, rest) = name.split_once('-').unwrap();
                format!("{lang}-{}{}", &rest[..1], &rest[16..])
            })
            .collect();
        all.sort();
        all
    }

    /// The game is updated again and again. Only one test may do so, as the packs in use are the same for all.
    #[test]
    fn nobody_loses_voices_with_an_update() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path();
        let arrives = |c: char, keys: &[&str], age: u64| {
            let path = place(folder, LANG, &sum(c));
            fs::write(&path, tiny(keys)).unwrap();
            let when = SystemTime::now() - Duration::from_secs(age);
            fs::File::options().write(true).open(&path).unwrap().set_modified(when).unwrap();
            path
        };
        let tidies = |c: char| clear(folder, &[Some((LANG, place(folder, LANG, &sum(c)))), None]);
        let starts = |c: char| settle(folder, LANG, &sum(c));
        let plays = |id: &str| sound(LANG, id, false).is_some();
        // No pack in the program has these ids, so whatever is heard comes from the folder.
        let (same, other) = ("u23-l01", "u24-l01");
        let inside = |id: &str| crate::voice::pack(LANG).is_some_and(|p| p.has(id));
        let bare = !inside(same);

        assert_eq!(starts('a'), Found::Nothing);
        let a = arrives('a', &[same, other], 100);
        assert_eq!((starts('a'), all(folder)), (Found::New, vec!["es-a.bin".into(), "es-a.said".into()]));
        assert!(plays(same) && plays(other));

        // A new version with another pack, in which one text is another. The list is as if it had been different then.
        said::write(&list(&a), LANG, [same].into_iter()).unwrap();
        tidies('b');
        assert_eq!((starts('b'), all(folder).len()), (Found::Older, 2));
        assert!(plays(same), "the same text is heard");
        assert!(!bare || !plays(other), "another text is not");

        // The download breaks off, and the next version comes before it goes on.
        let part = place(folder, LANG, &sum('b')).with_extension("bin.part");
        fs::write(&part, "half").unwrap();
        tidies('b');
        assert_eq!((starts('b'), all(folder)[2].as_str()), (Found::Older, "es-b.bin.part"));
        assert!(plays(same));
        tidies('c');
        assert!(!part.exists(), "nobody asks for that one any more");
        assert_eq!((starts('c'), all(folder).len()), (Found::Older, 2));
        assert!(plays(same), "two versions later");

        // The new one is damaged, and then it is complete.
        fs::write(place(folder, LANG, &sum('c')), "FALAVOX1 but not really").unwrap();
        assert_eq!((starts('c'), all(folder)), (Found::Older, vec!["es-a.bin".into(), "es-a.said".into()]));
        arrives('c', &[same, other], 50);
        assert_eq!((starts('c'), all(folder)), (Found::New, vec!["es-c.bin".into(), "es-c.said".into()]));
        assert!(plays(same) && plays(other));

        // Of two old ones the last to arrive stays, and what belongs to nobody goes. Another language is not touched.
        let d = arrives('d', &[same], 20);
        said::write(&list(&d), LANG, [same].into_iter()).unwrap();
        arrives('9', &[same], 10);
        let pt = place(folder, Lang::Pt, &sum('c'));
        fs::write(&pt, "x").unwrap();
        clear(folder, &[Some((LANG, place(folder, LANG, &sum('e')))), Some((Lang::Pt, pt))]);
        assert_eq!(all(folder), ["es-d.bin", "es-d.said", "pt-c.bin"], "9 has no list");
        assert_eq!(starts('e'), Found::Older);

        // Neither a damaged list nor a damaged pack stops anything, and nothing wrong is heard.
        for (pack, said) in
            [(tiny(&[same]), &b"nonsense"[..]), (tiny(&[same]), &b""[..]), (b"FALAVOX1".into(), b"FALASAID")]
        {
            fs::write(&d, &pack).unwrap();
            fs::write(list(&d), said).unwrap();
            assert_eq!((starts('e'), all(folder)), (Found::Nothing, vec!["pt-c.bin".into()]));
        }
        // From a version that wrote no list.
        arrives('f', &[same], 5);
        assert_eq!(starts('e'), Found::Nothing);
        tidies('e');
        assert!(all(folder).is_empty());
    }
}
