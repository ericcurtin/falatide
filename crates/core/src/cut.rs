// SPDX-License-Identifier: Apache-2.0
//! Makes a voice pack smaller. The build script uses it too, so it needs nothing else from here.

use std::collections::HashSet;

/// Whether a clip belongs to the first units. Sentences carry the number of their unit in the id, words do not.
pub fn is_early(id: &str, units: usize, words: &HashSet<&str>) -> bool {
    let unit = id.strip_prefix('u').and_then(|r| r.split_once('-')).and_then(|(n, _)| n.parse::<usize>().ok());
    unit.map_or_else(|| words.contains(id), |n| n <= units)
}

/// A pack with only the clips whose id is wanted, or `None` when it is damaged. `voice.rs` describes the format.
pub fn cut(pack: &[u8], wanted: impl Fn(&str) -> bool) -> Option<Vec<u8>> {
    let number = |at: usize| Some(u32::from_le_bytes(pack.get(at..at + 4)?.try_into().ok()?));
    let (mut at, mut kept) = (12, Vec::new());
    for _ in 0..number(8)? {
        let end = at + 1 + usize::from(*pack.get(at)?);
        let key = std::str::from_utf8(pack.get(at + 1..end)?).ok()?;
        if wanted(key.trim_end_matches('~')) {
            kept.push((at..end, number(end)? as usize, number(end + 4)? as usize, end + 8..end + 14));
        }
        at = end + 14;
    }
    let mut out = pack[..8].to_vec();
    out.extend(u32::try_from(kept.len()).ok()?.to_le_bytes());
    let mut data: Vec<u8> = Vec::new();
    for (key, from, length, rest) in kept {
        out.extend(pack.get(key)?);
        out.extend(u32::try_from(data.len()).ok()?.to_le_bytes());
        out.extend(u32::try_from(length).ok()?.to_le_bytes());
        out.extend(pack.get(rest)?);
        data.extend(pack.get(at + from..at + from + length)?);
    }
    out.extend(data);
    Some(out)
}
