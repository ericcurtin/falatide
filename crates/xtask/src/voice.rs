// SPDX-License-Identifier: Apache-2.0
//! Voice packs: the texts to record, packing the recordings, and downloading finished packs.

use crate::{read, root, run, write, Result};
use falatide_core::{
    content::{a1, spoken, Unit, Who},
    voice::{Voices, MAGIC, RATE},
    Lang,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    process::Command,
};

pub fn list() -> Result {
    for unit in &a1().units {
        let who = speakers(unit);
        for (id, text) in spoken(unit) {
            let who = who.get(&id).map(|w| format!("{w:?}").to_lowercase()).unwrap_or_default();
            for lang in Lang::ALL {
                println!("{id}\t{}\t{}\t{who}", lang.key(), text.get(lang));
            }
        }
    }
    Ok(())
}

fn speakers(unit: &Unit) -> HashMap<String, Who> {
    let mut out = HashMap::new();
    out.extend(unit.lines.iter().filter_map(|l| Some((l.id.clone(), l.who?))));
    out.extend(unit.orders.iter().map(|o| (o.id.clone(), o.who)));
    for step in &unit.talk.steps {
        let id = format!("{}-t-{}", unit.id, step.id);
        out.extend((0..step.choices.len()).map(|i| (format!("{id}{i}"), Who::You)));
        out.insert(id, step.who);
    }
    out
}

pub fn pack(dir: &Path) -> Result {
    for lang in Lang::ALL {
        let from = dir.join(lang.key());
        if !from.is_dir() {
            println!("{}: no recordings", lang.key());
            continue;
        }
        let mut clips = BTreeMap::new();
        for entry in std::fs::read_dir(&from).map_err(|e| format!("{}: {e}", from.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let Some(id) = name.strip_suffix(".opus") else { continue };
            let key = id.strip_suffix(".slow").map_or_else(|| id.to_string(), |id| format!("{id}~"));
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            clips.insert(key, clip(&bytes).map_err(|e| format!("{}: {e}", path.display()))?);
        }
        let bytes = join(&clips)?;
        let missing: Vec<String> = a1()
            .units
            .iter()
            .flat_map(spoken)
            .flat_map(|(id, _)| [id.clone(), id + "~"])
            .filter(|key| !clips.contains_key(key))
            .collect();
        let minutes = clips.values().map(|c| f64::from(c.samples)).sum::<f64>() / f64::from(RATE) / 60.0;
        let size = bytes.len();
        println!("{}: {} clips, {minutes:.1} minutes, {size} bytes", lang.key(), clips.len());
        if !missing.is_empty() {
            println!("{}: {} not recorded: {}", lang.key(), missing.len(), missing.join(" "));
        }
        write(&file(lang), &bytes)?;
        let voices = Voices::open(bytes.leak()).ok_or("the new pack does not open")?;
        for key in clips.keys() {
            let (id, slow) = key.strip_suffix('~').map_or((key.as_str(), false), |id| (id, true));
            voices.clip(id, slow).ok_or_else(|| format!("{key} does not decode"))?;
        }
    }
    Ok(())
}

fn file(lang: Lang) -> PathBuf {
    root().join("generated").join(format!("voices-a1-{}.bin", lang.key()))
}

struct Clip {
    packets: Vec<u8>,
    samples: u32,
    skip: u16,
}

/// The pack layout is described in `falatide_core::voice`. Clips with the same sound share their data.
fn join(clips: &BTreeMap<String, Clip>) -> Result<Vec<u8>> {
    let small = |n: usize| u32::try_from(n).map_err(|_| "the pack is too big".to_string());
    let mut out = MAGIC.to_vec();
    out.extend(small(clips.len())?.to_le_bytes());
    let mut data: Vec<u8> = Vec::new();
    let mut seen: HashMap<&[u8], u32> = HashMap::new();
    for (key, clip) in clips {
        let start = small(data.len())?;
        let offset = *seen.entry(&clip.packets).or_insert_with(|| {
            data.extend(&clip.packets);
            start
        });
        out.push(u8::try_from(key.len()).map_err(|_| format!("{key} is too long a name"))?);
        out.extend(key.as_bytes());
        for n in [offset, small(clip.packets.len())?, clip.samples] {
            out.extend(n.to_le_bytes());
        }
        out.extend(clip.skip.to_le_bytes());
    }
    small(data.len())?;
    out.extend(data);
    Ok(out)
}

/// Takes the Opus packets out of an Ogg file.
fn clip(ogg: &[u8]) -> Result<Clip> {
    let mut packets: Vec<Vec<u8>> = Vec::new();
    let mut packet = Vec::new();
    let mut end = 0;
    let mut rest = ogg;
    while !rest.is_empty() {
        let head = rest.get(..27).filter(|h| h.starts_with(b"OggS\0")).ok_or("not an Ogg page")?;
        let position = i64::from_le_bytes(head[6..14].try_into().unwrap());
        let sizes = rest.get(27..27 + usize::from(head[26])).ok_or("a cut page")?;
        let mut at = 27 + sizes.len();
        for size in sizes {
            packet.extend(rest.get(at..at + usize::from(*size)).ok_or("a cut page")?);
            at += usize::from(*size);
            if *size < 255 {
                packets.push(std::mem::take(&mut packet));
            }
        }
        // A page that ends no packet has position -1.
        end = end.max(position);
        rest = &rest[at..];
    }
    let mut packets = packets.into_iter();
    let head = packets.next().filter(|h| h.len() >= 19 && h.starts_with(b"OpusHead")).ok_or("no Opus header")?;
    if head[9] != 1 {
        return Err("not mono".into());
    }
    packets.next().filter(|t| t.starts_with(b"OpusTags")).ok_or("no Opus tags")?;
    // Ogg counts at 48 kHz.
    let skip = u16::from_le_bytes([head[10], head[11]]);
    let samples = u32::try_from((end - i64::from(skip)) / 2).map_err(|_| "a wrong length")?;
    let mut out = Vec::new();
    for packet in packets {
        out.extend(u16::try_from(packet.len()).map_err(|_| "a packet is too long")?.to_le_bytes());
        out.extend(packet);
    }
    if samples == 0 || out.is_empty() {
        return Err("no sound".into());
    }
    Ok(Clip { packets: out, samples, skip: skip / 2 })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    url: String,
    sha256: String,
}

pub fn fetch() -> Result {
    let table = root().join("content/voices.toml");
    let sources: BTreeMap<Lang, Source> =
        toml::from_str(&read(&table)?).map_err(|e| format!("{}: {e}", table.display()))?;
    if sources.is_empty() {
        println!("content/voices.toml names no voice packs, so the program will be built without voices");
    }
    for (lang, source) in sources {
        let path = file(lang);
        if sum(&path).is_some_and(|s| s.eq_ignore_ascii_case(&source.sha256)) {
            println!("{}: already here", lang.key());
            continue;
        }
        let part = path.with_extension("part");
        write(&part, b"")?;
        let options = ["--fail", "--location", "--silent", "--show-error", "--retry", "3", "--output"];
        run(Command::new("curl").args(options).arg(&part).arg("--").arg(&source.url))?;
        let got = sum(&part).unwrap_or_default();
        if !got.eq_ignore_ascii_case(&source.sha256) {
            let _ = std::fs::remove_file(&part);
            return Err(format!("{}: sha256 is {got}, not {}", source.url, source.sha256));
        }
        std::fs::rename(&part, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn sum(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(position: i64, sizes: &[u8], body: &[u8]) -> Vec<u8> {
        let mut out = b"OggS\0\0".to_vec();
        out.extend(position.to_le_bytes());
        out.extend([0; 12]);
        out.push(sizes.len() as u8);
        out.extend(sizes);
        out.extend(body);
        out
    }

    fn file() -> Vec<u8> {
        let mut head = b"OpusHead\x01\x01".to_vec();
        head.extend(312u16.to_le_bytes());
        head.extend([0; 7]);
        let mut out = page(0, &[19], &head);
        out.extend(page(0, &[8], b"OpusTags"));
        // The second packet runs over the end of its page.
        out.extend(page(-1, &[3, 255], &[&[1, 2, 3][..], &[7; 255]].concat()));
        out.extend(page(2312, &[5], &[7; 5]));
        out
    }

    #[test]
    fn packets_come_out_of_ogg() {
        let clip = clip(&file()).unwrap();
        assert_eq!((clip.samples, clip.skip), (1000, 156));
        assert_eq!(clip.packets[..7], [3, 0, 1, 2, 3, 4, 1]);
        assert_eq!(clip.packets.len(), 5 + 2 + 260);
    }

    #[test]
    fn a_cut_file_is_an_error() {
        let file = file();
        for n in 0..file.len() {
            // Only a cut between two pages leaves a readable file, and that one lacks its length.
            assert!(clip(&file[..n]).is_err(), "cut at {n}");
        }
    }

    #[test]
    fn the_same_sound_is_stored_once() {
        let clip = || Clip { packets: vec![9; 100], samples: 5, skip: 0 };
        let one = join(&BTreeMap::from([("a".to_string(), clip())])).unwrap();
        let two = join(&BTreeMap::from([("a".to_string(), clip()), ("b".to_string(), clip())])).unwrap();
        assert_eq!(two.len(), one.len() + 1 + 1 + 14);
    }
}
