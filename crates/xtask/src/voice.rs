// SPDX-License-Identifier: Apache-2.0
//! Voice packs: the texts to record, packing the recordings, and downloading finished packs.

use crate::{cast, fetch, read, root, write, Result};
use falatide_core::{
    content::{a1, spoken},
    packs::block,
    voice::{Voices, MAGIC, RATE},
    Lang,
};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashMap},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub fn list() -> Result {
    for unit in &a1().units {
        let who = cast::speakers(unit);
        for (id, text) in spoken(unit) {
            let who = who.get(&id).map(|w| cast::name(*w)).ok_or_else(|| format!("nobody speaks {id}"))?;
            for lang in Lang::ALL {
                println!("{id}\t{}\t{}\t{who}", lang.key(), text.get(lang));
            }
        }
    }
    Ok(())
}

/// Packs `DIR/LANG/ID.opus`. `DIR/heard.tsv` says how each recording was heard, see `cast::heard`.
/// A clip may be missing: the game then shows the text, which is better than somebody else's voice.
pub fn pack(dir: &Path) -> Result {
    let plan = cast::plan()?;
    let heard = cast::heard(&read(&dir.join("heard.tsv"))?)?;
    let mut packs = BTreeMap::new();
    for lang in Lang::ALL {
        let from = dir.join(lang.key());
        if !from.is_dir() {
            println!("{}: no recordings", lang.key());
            continue;
        }
        let mut clips = BTreeMap::new();
        let mut sums = BTreeMap::new();
        for entry in std::fs::read_dir(&from).map_err(|e| format!("{}: {e}", from.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let Some(id) = name.strip_suffix(".opus") else { continue };
            let key = id.strip_suffix(".slow").map_or_else(|| id.to_string(), |id| format!("{id}~"));
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            sums.insert(key.clone(), fetch::sum_of(&bytes));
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
        let list = file(lang).with_extension("missing.txt");
        if missing.is_empty() {
            let _ = std::fs::remove_file(&list);
        } else {
            println!("{}: {} clips not recorded, see {}", lang.key(), missing.len(), list.display());
            write(&list, (missing.join("\n") + "\n").as_bytes())?;
        }
        let voices = Voices::open(bytes.clone()).ok_or("the new pack does not open")?;
        for key in clips.keys() {
            let (id, slow) = key.strip_suffix('~').map_or((key.as_str(), false), |id| (id, true));
            voices.clip(id, slow).ok_or_else(|| format!("{key} does not decode"))?;
        }
        let refused = |e| format!("the {} pack is refused: {e}", lang.key());
        let least_sure = cast::listened(&sums, &heard, &plan).map_err(refused)?;
        let speakers = cast::measure(&voices, &plan).map_err(refused)?;
        write(&file(lang), &bytes)?;
        packs.insert(lang, cast::Measured { sha256: fetch::sum_of(&bytes), speakers, least_sure });
    }
    cast::record(&packs, &plan)
}

/// Measures packs that are finished: DIR/voices-a1-LANG.bin.
pub fn check(dir: &Path) -> Result {
    let plan = cast::plan()?;
    let mut refused = 0;
    for lang in Lang::ALL {
        let path = dir.join(file(lang).file_name().unwrap_or_default());
        let Ok(bytes) = std::fs::read(&path) else { continue };
        match cast::measure(&Voices::open(bytes).ok_or_else(|| format!("{}: damaged", path.display()))?, &plan) {
            Ok(speakers) => {
                for (who, clips) in speakers {
                    let (low, high) = (&clips[0], &clips[clips.len() - 1]);
                    let (n, key) = (clips.len(), lang.key());
                    println!(
                        "{key} {who}: {n} clips from {} Hz ({}) to {} Hz ({})",
                        low.hz, low.clip, high.hz, high.clip
                    );
                }
            }
            Err(e) => {
                refused += 1;
                println!("{}: {e}", lang.key());
            }
        }
    }
    if refused > 0 {
        Err(format!("{refused} packs are refused"))
    } else {
        Ok(())
    }
}

/// Makes the files of the release `assets-NUMBER` from the packs in `generated`, in `dist/assets-NUMBER`, and names them in
/// `content/voices.toml`: for each language the whole pack, for building, and the same clips in blocks, for players. A
/// language whose voices are still the same stays in the release where it is.
pub fn publish(number: &str) -> Result {
    let table = root().join("content/voices.toml");
    let text = read(&table)?;
    let mut sources = sources(&text).map_err(|e| format!("{}: {e}", table.display()))?;
    let to = crate::dist().join(format!("assets-{number}"));
    let _ = std::fs::remove_dir_all(&to);
    for lang in Lang::ALL {
        let bytes = std::fs::read(file(lang)).map_err(|e| format!("{}: {e}", file(lang).display()))?;
        let sha256 = fetch::sum_of(&bytes);
        if sources.get(&lang).is_some_and(|s| s.sha256 == sha256 && !s.blocks.is_empty()) {
            println!("{}: still the same, nothing to publish", lang.key());
            continue;
        }
        let voices = Voices::open(bytes.clone()).ok_or_else(|| format!("{}: damaged", file(lang).display()))?;
        let (mut all, mut blocks) = (Vec::new(), Vec::new());
        for unit in 1..=a1().units.len() {
            let block = block(&voices, unit).ok_or_else(|| format!("{}: unit {unit} says nothing", lang.key()))?;
            let packed = squeeze(&block)?;
            blocks.push((fetch::sum_of(&block), packed.len(), block.len()));
            all.extend(packed);
        }
        let old = sources.get(&lang).map_or(&[][..], |s| &s.blocks);
        let new: Vec<_> = blocks.iter().filter(|b| !old.iter().any(|o| o.0 == b.0)).collect();
        println!(
            "{}: {} of {} blocks are new, players fetch {} of {} bytes",
            lang.key(),
            new.len(),
            blocks.len(),
            new.iter().map(|b| b.1).sum::<usize>(),
            all.len()
        );
        let name = |end: &str| format!("voices-a1-{}.{end}", lang.key());
        write(&to.join(name("bin")), &bytes)?;
        write(&to.join(name("pack")), &all)?;
        let url = |end: &str| format!("{RELEASES}/assets-{number}/{}", name(end));
        let source = Source { url: url("bin"), sha256, bytes: bytes.len() as u64, pack: url("pack"), blocks };
        sources.insert(lang, source);
    }
    let head: String = text.lines().take_while(|l| l.starts_with('#')).map(|l| format!("{l}\n")).collect();
    write(&table, (head + &told(&sources)).as_bytes())
}

const RELEASES: &str = "https://github.com/ericcurtin/falatide/releases/download";

fn sources(text: &str) -> std::result::Result<BTreeMap<Lang, Source>, toml::de::Error> {
    toml::from_str(text)
}

/// The table, with a line for each block, so that a change can be read.
fn told(sources: &BTreeMap<Lang, Source>) -> String {
    let mut out = String::new();
    for (lang, s) in sources {
        out += &format!("\n[{}]\nurl = {:?}\nsha256 = {:?}\nbytes = {}\n", lang.key(), s.url, s.sha256, s.bytes);
        out += &format!("pack = {:?}\nblocks = [\n", s.pack);
        for (sha256, packed, bytes) in &s.blocks {
            out += &format!("  [{sha256:?}, {packed}, {bytes}],\n");
        }
        out += "]\n";
    }
    out
}

/// As small as zstd can make it. A window of 4 MB is what a phone has to keep in memory at most.
fn squeeze(bytes: &[u8]) -> Result<Vec<u8>> {
    let failed = |e| format!("zstd: {e}");
    let mut zstd = Command::new("zstd")
        .args(["--ultra", "-22", "--zstd=wlog=22", "--no-check", "--quiet", "--stdout"])
        .arg(format!("--stream-size={}", bytes.len()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    let mut to = zstd.stdin.take().ok_or("zstd takes nothing")?;
    let out = std::thread::scope(|s| {
        s.spawn(move || _ = to.write_all(bytes));
        zstd.wait_with_output().map_err(failed)
    })?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!("zstd ended with {}", out.status))
    }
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

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Source {
    url: String,
    sha256: String,
    bytes: u64,
    /// The same clips in blocks, for players.
    #[serde(default)]
    pack: String,
    /// Of each unit's block the checksum, the size in the pack and the size unpacked.
    #[serde(default)]
    blocks: Vec<(String, usize, usize)>,
}

pub fn fetch() -> Result {
    let table = root().join("content/voices.toml");
    let sources = sources(&read(&table)?).map_err(|e| format!("{}: {e}", table.display()))?;
    if sources.is_empty() {
        println!("content/voices.toml names no voice packs, so the program will be built without voices");
    }
    for (lang, source) in sources {
        let path = file(lang);
        if !fetch::file(&source.url, &source.sha256, &path)? {
            println!("{}: already here", lang.key());
        }
        // Players see this number before they download.
        let bytes = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
        if bytes != source.bytes {
            return Err(format!("{}: {} bytes, but {} says {}", lang.key(), bytes, table.display(), source.bytes));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Otherwise players would download other clips than those in the program.
    #[test]
    fn the_blocks_are_those_of_the_packs() {
        let text = read(&root().join("content/voices.toml")).unwrap();
        let sources = sources(&text).unwrap();
        assert!(text.ends_with(&told(&sources)), "`voices publish` would write it in another way");
        for (lang, source) in sources {
            assert_eq!(source.blocks.len(), a1().units.len(), "{lang:?}");
            assert!(source.pack.starts_with("https://"));
            // A build without voices has nothing to compare, and new ones are published later.
            if fetch::sum(&super::file(lang)) != Some(source.sha256) {
                continue;
            }
            let voices = Voices::at(&super::file(lang)).unwrap();
            for (unit, (sum, _, bytes)) in (1..).zip(source.blocks) {
                let block = block(&voices, unit).unwrap();
                assert_eq!((fetch::sum_of(&block), block.len()), (sum, bytes), "{lang:?} unit {unit}");
            }
        }
    }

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

    /// A clip of a hum, encoded as the recordings are.
    fn hum(hz: f32) -> Clip {
        let pcm = crate::pitch::tests::hum(hz, &[1.0, 0.7, 0.5, 0.3, 0.2]);
        let mut encoder =
            ropus::Encoder::builder(RATE, ropus::Channels::Mono, ropus::Application::Voip).build().unwrap();
        let mut packets = Vec::new();
        let mut packet = [0; 1500];
        for frame in pcm.as_chunks::<{ RATE as usize / 50 }>().0 {
            let n = encoder.encode(frame, &mut packet).unwrap();
            packets.extend((n as u16).to_le_bytes());
            packets.extend(&packet[..n]);
        }
        Clip { packets, samples: pcm.len() as u32 - 1000, skip: 0 }
    }

    #[test]
    fn a_pack_with_one_wrong_clip_is_refused() {
        let plan = cast::plan().unwrap();
        let unit = &a1().units[0];
        let nuno: Vec<String> =
            cast::speakers(unit).into_iter().filter(|(_, w)| cast::name(*w) == "nuno").map(|(id, _)| id).collect();
        assert!(nuno.len() >= 3);
        let mut clips: BTreeMap<String, Clip> =
            nuno.iter().enumerate().map(|(i, id)| (id.clone(), hum(125.0 + 5.0 * i as f32))).collect();
        let open = |clips: &BTreeMap<String, Clip>| Voices::open(join(clips).unwrap()).unwrap();
        let speakers = cast::measure(&open(&clips), &plan).unwrap();
        assert_eq!(speakers["nuno"].len(), nuno.len());
        clips.insert(format!("{}~", nuno[1]), hum(235.0));
        let refused = cast::measure(&open(&clips), &plan).unwrap_err();
        assert!(refused.contains(&format!("nuno {}~: at 235 Hz", nuno[1])), "{refused}");
        assert!(refused.starts_with("1 clips do not fit"), "{refused}");
    }
}
