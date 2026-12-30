// SPDX-License-Identifier: Apache-2.0
//! What the clips of a pack say, written beside it by the version whose pack it is. A later version plays only those
//! clips of it whose text is still the same.
//!
//! A list is `FALASAID`, then a number of eight bytes for each clip, made of its id and its text. So a damaged list can
//! only lose clips, and never lets one say something else.

use crate::{
    content::{a1, spoken},
    Lang,
};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{self, ErrorKind},
    path::Path,
};

const MAGIC: &[u8; 8] = b"FALASAID";

/// FNV-1a, which will be the same in every version.
fn mark(id: &str, text: &str) -> u64 {
    let all = id.bytes().chain([0]).chain(text.bytes());
    all.fold(0xcbf2_9ce4_8422_2325, |sum, b| (sum ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// The mark of every clip of this version, by its id.
pub fn now(lang: Lang) -> HashMap<String, u64> {
    let all = a1().units.iter().flat_map(spoken);
    all.map(|(id, text)| {
        let mark = mark(&id, text.get(lang));
        (id, mark)
    })
    .collect()
}

/// The id of a key in a pack, which has `~` after it for the slow reading.
pub fn id(key: &str) -> &str {
    key.trim_end_matches('~')
}

/// Writes what clips with these keys say in this version, whose marks are given. Either all of it is there or nothing.
pub fn write<'a>(list: &Path, now: &HashMap<String, u64>, keys: impl Iterator<Item = &'a str>) -> io::Result<()> {
    let marks: HashSet<u64> = keys.filter_map(|key| now.get(id(key)).copied()).collect();
    let bytes: Vec<u8> = MAGIC.iter().copied().chain(marks.into_iter().flat_map(u64::to_le_bytes)).collect();
    let part = list.with_extension("said.part");
    fs::write(&part, bytes)?;
    fs::rename(part, list)
}

pub fn read(list: &Path) -> io::Result<HashSet<u64>> {
    let bytes = fs::read(list)?;
    let marks = bytes.strip_prefix(MAGIC).ok_or(ErrorKind::InvalidData)?;
    Ok(marks.as_chunks().0.iter().map(|m| u64::from_le_bytes(*m)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_knows_id_and_text() {
        // Lists of older versions have to stay readable.
        assert_eq!(mark("", ""), 0xaf63_bd4c_8601_b7df);
        assert_ne!(mark("a", "bc"), mark("ab", "c"));
        assert_ne!(mark("u01-l01", "Olá!"), mark("u01-l01", "Olá."));
        assert_ne!(mark("u01-l01", "Olá!"), mark("u01-l02", "Olá!"));
        for lang in Lang::ALL {
            let all = now(lang);
            assert_eq!(all.values().collect::<HashSet<_>>().len(), all.len(), "{lang:?}: two clips with one mark");
        }
    }
}
