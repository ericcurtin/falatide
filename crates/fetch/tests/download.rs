// SPDX-License-Identifier: Apache-2.0
//! Downloads from a small server on this computer that behaves badly in the ways servers do.

// Lists of ranges are what this is about.
#![allow(clippy::single_range_in_vec_init)]

use falatide_fetch::{Block, Download, Rules, State, Trouble, Wanted};
use ruzstd::encoding::{compress_to_vec, CompressionLevel};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    ops::Range,
    path::Path,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

/// What the server does with one request.
#[derive(Clone, Copy, Debug)]
enum Deed {
    /// Sends what was asked for.
    Serve,
    /// Hangs up after so many bytes.
    Break(usize),
    /// Sends so many bytes and then nothing more, without hanging up.
    Fall(usize),
    /// Sends the whole file whatever was asked for.
    NoParts(usize),
    /// Another part than the one asked for.
    WrongPart,
    Status(&'static str),
    /// Sends to another address.
    Elsewhere(&'static str),
}

struct Server {
    address: String,
    /// The range of each request.
    asked: Arc<Mutex<Vec<Range<usize>>>>,
}

/// Each request gets the next deed, and the last one is for all that follow.
fn server(file: Vec<u8>, deeds: &[Deed]) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/voices.pack", listener.local_addr().unwrap());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (deeds, log) = (deeds.to_vec(), asked.clone());
    thread::spawn(move || {
        for (n, stream) in listener.incoming().enumerate() {
            let deed = *deeds.get(n).or(deeds.last()).unwrap();
            let (file, log) = (file.clone(), log.clone());
            thread::spawn(move || answer(stream.unwrap(), &file, deed, &log));
        }
    });
    Server { address, asked }
}

fn answer(mut stream: TcpStream, file: &[u8], deed: Deed, log: &Mutex<Vec<Range<usize>>>) {
    let all = file.len();
    let mut asked = 0..all;
    for line in BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|l| !l.is_empty())
    {
        if let Some((from, to)) = line.to_lowercase().strip_prefix("range: bytes=").and_then(|r| r.split_once('-')) {
            asked = from.parse().unwrap()..to.parse::<usize>().unwrap() + 1;
        }
    }
    log.lock().unwrap().push(asked.clone());
    let head = |status: &str, more: &str, length: usize| {
        format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n{more}\r\n")
    };
    let part = |r: Range<usize>| {
        let range = format!("Content-Range: bytes {}-{}/{all}\r\n", r.start, r.end - 1);
        head("206 Partial Content", &range, r.len())
    };
    let mut send = |head: String, body: &[u8]| {
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(body);
    };
    match deed {
        Deed::Serve => send(part(asked.clone()), &file[asked]),
        Deed::Break(n) => send(part(asked.clone()), &file[asked][..n]),
        Deed::Fall(n) => {
            send(part(asked.clone()), &file[asked][..n]);
            thread::sleep(Duration::from_secs(20));
        }
        Deed::NoParts(n) => send(head("200 OK", "", all), &file[..n.min(all)]),
        Deed::WrongPart => send(part(asked.start + 1..asked.end), &file[asked.start + 1..asked.end]),
        Deed::Status(status) => send(head(status, "", 0), b""),
        Deed::Elsewhere(to) => send(head("302 Found", &format!("Location: {to}\r\n"), 0), b""),
    }
}

/// What the blocks hold. Half of it can be packed, as an index can.
fn contents(seed: u32) -> Vec<Vec<u8>> {
    let mix = |n: u32| (n.wrapping_mul(2_654_435_761) >> 13) as u8;
    let byte = |b: u32, n: u32| if n % 2000 < 1000 { b as u8 } else { mix(n * 7 + b * 1_000_003 + seed) };
    [40_000, 90_000, 3_000, 200_000, 66_000]
        .into_iter()
        .zip(0..)
        .map(|(long, b)| (0..long).map(|n| byte(b, n)).collect())
        .collect()
}

fn sum(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The file on the server, and what is wanted of it.
fn pack(contents: &[Vec<u8>], dir: &Path) -> (Vec<u8>, Wanted) {
    let (mut file, mut blocks) = (Vec::new(), Vec::new());
    for content in contents {
        let packed = compress_to_vec(&content[..], CompressionLevel::Fastest);
        let sha256 = sum(content);
        blocks.push(Block {
            at: file.len() as u64,
            packed: packed.len() as u64,
            bytes: content.len() as u64,
            to: dir.join("voices").join(&sha256),
            sha256,
        });
        file.extend(packed);
    }
    let wanted = Wanted { url: String::new(), bytes: file.len() as u64, blocks };
    (file, wanted)
}

const QUICK: Rules =
    Rules { https_only: false, tries: 4, pause: Duration::from_millis(5), silence: Duration::from_millis(400) };

/// Which blocks are in their places. Each has to be right, and nothing else may lie there.
fn there(wanted: &Wanted) -> Vec<usize> {
    let folder = wanted.blocks[0].to.parent().unwrap();
    let names: Vec<_> = fs::read_dir(folder).into_iter().flatten().map(|e| e.unwrap().path()).collect();
    for name in &names {
        assert_eq!(sum(&fs::read(name).unwrap()), name.file_name().unwrap().to_string_lossy());
    }
    let all: Vec<_> = (0..wanted.blocks.len()).filter(|n| names.contains(&wanted.blocks[*n].to)).collect();
    assert_eq!(all.len(), names.len(), "{names:?}");
    all
}

/// Runs a download to its end: the state, which blocks are there, what was asked.
fn run(deeds: &[Deed]) -> (State, Vec<usize>, Vec<Range<usize>>) {
    let dir = tempfile::tempdir().unwrap();
    let (file, mut wanted) = pack(&contents(1), dir.path());
    let server = server(file, deeds);
    wanted.url = server.address.clone();
    let state = Download::start(wanted.clone(), QUICK).wait();
    let asked = server.asked.lock().unwrap().clone();
    (state, there(&wanted), asked)
}

/// Where each block begins in the file, and where the last one ends.
fn places() -> Vec<usize> {
    let (file, wanted) = pack(&contents(1), Path::new(""));
    wanted.blocks.iter().map(|b| b.at as usize).chain([file.len()]).collect()
}

const ALL: [usize; 5] = [0, 1, 2, 3, 4];

#[test]
fn neighbours_come_with_one_request() {
    let end = places()[5];
    assert_eq!(run(&[Deed::Serve]), (State::Done, ALL.into(), vec![0..end]));
}

#[test]
fn it_goes_on_after_a_break_in_every_block() {
    let at = places();
    for block in ALL {
        for cut in [at[block], at[block] + 1, (at[block] + at[block + 1]) / 2, at[block + 1] - 1] {
            let (state, there, asked) = run(&[Deed::Break(cut), Deed::Status("503 Busy"), Deed::Serve]);
            assert_eq!((state, there), (State::Done, ALL.into()), "cut at {cut}");
            assert_eq!(asked, [0..at[5], cut..at[5], cut..at[5]], "not a byte twice");
        }
    }
}

#[test]
fn a_connection_that_breaks_all_the_time_gets_there() {
    let end = places()[5];
    // The last piece is shorter than what this server sends.
    let mut deeds = vec![Deed::Break(5_000); end / 5_000];
    deeds.push(Deed::Serve);
    let (state, there, asked) = run(&deeds);
    assert_eq!((state, there, asked.len()), (State::Done, ALL.into(), end / 5_000 + 1));
}

#[test]
fn a_silent_connection_is_given_up() {
    let (begin, end) = (Instant::now(), places()[5]);
    let asked = vec![0..end, 30_000..end];
    assert_eq!(run(&[Deed::Fall(30_000), Deed::Serve]), (State::Done, ALL.into(), asked));
    assert!(begin.elapsed() < Duration::from_secs(10));
}

#[test]
fn a_server_without_parts_is_enough() {
    let at = places();
    let (state, there, asked) = run(&[Deed::NoParts(at[3] + 10), Deed::NoParts(usize::MAX)]);
    assert_eq!((state, there, asked.len()), (State::Done, ALL.into(), 2));
    // It must not go on for ever when the connection never lasts, and what has arrived stays.
    let (state, there, asked) = run(&[Deed::NoParts(at[3] + 10)]);
    assert_eq!((state, there, asked.len()), (State::Failed(Trouble::Network), vec![0, 1, 2], 4));
}

#[test]
fn only_what_is_missing_is_fetched() {
    let at = places();
    let ranges = [vec![at[0]..at[1], at[2]..at[4]], vec![0..at[1]]];
    for (deed, asked) in [Deed::Serve, Deed::NoParts(usize::MAX)].into_iter().zip(ranges) {
        let dir = tempfile::tempdir().unwrap();
        let contents = contents(1);
        let (file, mut wanted) = pack(&contents, dir.path());
        fs::create_dir_all(dir.path().join("voices")).unwrap();
        for n in [1, 4] {
            fs::write(&wanted.blocks[n].to, &contents[n]).unwrap();
        }
        let server = server(file, &[deed]);
        wanted.url = server.address.clone();
        let mut download = Download::start(wanted.clone(), QUICK);
        assert_eq!((download.wait(), download.arrived(), there(&wanted)), (State::Done, 3, ALL.into()));
        assert_eq!(download.progress(), (at[5] as u64, at[5] as u64));
        assert_eq!(*server.asked.lock().unwrap(), asked);
    }
}

#[test]
fn the_most_urgent_comes_first() {
    let (at, dir) = (places(), tempfile::tempdir().unwrap());
    let (file, mut wanted) = pack(&contents(1), dir.path());
    wanted.blocks.rotate_left(3);
    let server = server(file, &[Deed::Serve]);
    wanted.url = server.address.clone();
    assert_eq!(Download::start(wanted, QUICK).wait(), State::Done);
    assert_eq!(*server.asked.lock().unwrap(), [at[3]..at[5], 0..at[3]]);
}

#[test]
fn a_damaged_block_is_fetched_again_and_no_other() {
    let (at, dir) = (places(), tempfile::tempdir().unwrap());
    let (file, mut wanted) = pack(&contents(1), dir.path());
    for block in ALL {
        // One wrong byte in the head, in the middle, at the end.
        for wrong in [at[block], (at[block] + at[block + 1]) / 2, at[block + 1] - 1] {
            let _ = fs::remove_dir_all(dir.path().join("voices"));
            let mut bad = file.clone();
            bad[wrong] ^= 0x55;
            let (bad, good) = (server(bad, &[Deed::Serve]), server(file.clone(), &[Deed::Serve]));
            // It stays wrong: given up after three times, and those before it are there.
            wanted.url = bad.address.clone();
            assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Failed(Trouble::Damaged), "{wrong}");
            assert_eq!(there(&wanted), ALL[..block]);
            let rest = at[block]..at[5];
            assert_eq!(*bad.asked.lock().unwrap(), [0..at[5], rest.clone(), rest.clone()]);
            wanted.url = good.address.clone();
            assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Done);
            assert_eq!((there(&wanted), good.asked.lock().unwrap().clone()), (ALL.into(), vec![rest]));
        }
    }
}

#[test]
fn another_part_than_asked_for_is_not_used() {
    let end = places()[5];
    let asked = vec![0..end, 1_000..end, 1_000..end];
    assert_eq!(run(&[Deed::Break(1_000), Deed::WrongPart, Deed::Serve]), (State::Done, ALL.into(), asked));
}

#[test]
fn a_missing_file_is_told_at_once() {
    let (state, there, asked) = run(&[Deed::Status("404 Not Found")]);
    assert_eq!((state, there, asked.len()), (State::Failed(Trouble::Gone), vec![], 1));
    // The address behind the first one is not valid for long.
    let (state, there, asked) = run(&[Deed::Break(1_000), Deed::Status("403 Forbidden"), Deed::Serve]);
    assert_eq!((state, there, asked.len()), (State::Done, ALL.into(), 3));
}

#[test]
fn a_file_of_another_size_is_not_begun() {
    for deed in [Deed::Serve, Deed::NoParts(usize::MAX)] {
        let dir = tempfile::tempdir().unwrap();
        let (mut file, mut wanted) = pack(&contents(1), dir.path());
        file.push(0);
        let server = server(file, &[deed]);
        wanted.url = server.address.clone();
        assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Failed(Trouble::Damaged));
        assert!(there(&wanted).is_empty());
    }
}

/// A new version of the game wants a pack in which one block is another.
#[test]
fn of_a_changed_pack_only_the_change_is_fetched() {
    let dir = tempfile::tempdir().unwrap();
    let mut contents = contents(1);
    let fetch = |contents: &[Vec<u8>]| {
        let (file, mut wanted) = pack(contents, dir.path());
        let server = server(file, &[Deed::Serve]);
        wanted.url = server.address.clone();
        assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Done);
        let asked = server.asked.lock().unwrap().clone();
        (wanted, asked)
    };
    fetch(&contents);
    contents[2].insert(500, 7);
    let (wanted, asked) = fetch(&contents);
    let new = &wanted.blocks[2];
    assert_eq!(asked, [new.at as usize..(new.at + new.packed) as usize]);
    assert!(wanted.blocks.iter().all(|b| b.to.is_file()));
}

fn until(what: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(5);
    while !what() && Instant::now() < end {
        thread::sleep(Duration::from_millis(2));
    }
    assert!(what());
}

#[test]
fn a_restart_goes_on_with_the_block_that_was_cut() {
    let (at, dir) = (places(), tempfile::tempdir().unwrap());
    let (file, mut wanted) = pack(&contents(1), dir.path());
    let here = at[3] + 10_000;
    let silent = server(file.clone(), &[Deed::Fall(here)]);
    wanted.url = silent.address.clone();
    let download = Download::start(wanted.clone(), Rules { silence: Duration::from_secs(3), ..QUICK });
    until(|| download.progress().0 == here as u64);
    assert_eq!((download.arrived(), there(&wanted)), (3, vec![0, 1, 2]));
    // The program ends here, and it was just writing a block.
    drop(download);
    let part = format!("{}.part", wanted.blocks[3].to.display());
    fs::write(&part, "half").unwrap();
    let good = server(file, &[Deed::Serve]);
    wanted.url = good.address.clone();
    let mut again = Download::start(wanted.clone(), QUICK);
    assert_eq!((again.wait(), again.progress()), (State::Done, (at[5] as u64, at[5] as u64)));
    assert_eq!((there(&wanted), good.asked.lock().unwrap().clone()), (ALL.into(), vec![at[3]..at[5]]));
}

#[test]
fn stopping_keeps_what_has_arrived() {
    let (at, dir) = (places(), tempfile::tempdir().unwrap());
    let (file, mut wanted) = pack(&contents(1), dir.path());
    let server = server(file, &[Deed::Fall(at[2] + 10)]);
    wanted.url = server.address.clone();
    let download = Download::start(wanted.clone(), QUICK);
    until(|| download.arrived() == 2);
    drop(download);
    thread::sleep(Duration::from_millis(500));
    assert_eq!((there(&wanted), server.asked.lock().unwrap().len()), (vec![0, 1], 1));
}

#[test]
fn two_packs_come_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let (one, mut two) = (contents(1), contents(2));
    // They have a block in common.
    two[1] = one[1].clone();
    let all: Vec<_> = [&one, &two, &one]
        .into_iter()
        .map(|contents| {
            let (file, mut wanted) = pack(contents, dir.path());
            let server = server(file, &[Deed::Break(50_000), Deed::Serve]);
            wanted.url = server.address.clone();
            (Download::start(wanted.clone(), QUICK), wanted)
        })
        .collect();
    for (mut download, wanted) in all {
        assert_eq!(download.wait(), State::Done);
        assert!(wanted.blocks.iter().all(|b| sum(&fs::read(&b.to).unwrap()) == b.sha256));
    }
    assert_eq!(fs::read_dir(dir.path().join("voices")).unwrap().count(), 9);
}

#[test]
fn only_safe_addresses_are_used() {
    let dir = tempfile::tempdir().unwrap();
    let (file, mut wanted) = pack(&contents(1), dir.path());
    let plain = server(file, &[Deed::Serve]);
    wanted.url = plain.address.clone();
    assert_eq!(Download::start(wanted, Rules { https_only: true, ..QUICK }).wait(), State::Failed(Trouble::Network));
    assert!(plain.asked.lock().unwrap().is_empty());
}

#[test]
fn a_moved_file_is_followed_from_its_old_address_each_time() {
    let (end, dir) = (places()[5], tempfile::tempdir().unwrap());
    let (file, mut wanted) = pack(&contents(1), dir.path());
    let good = server(file, &[Deed::Break(1_000), Deed::Serve]);
    let door = server(vec![0], &[Deed::Elsewhere(good.address.clone().leak())]);
    wanted.url = door.address.clone();
    assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Done);
    assert_eq!(*good.asked.lock().unwrap(), [0..end, 1_000..end]);
    assert_eq!((there(&wanted), door.asked.lock().unwrap().len()), (ALL.into(), 2));
}

#[test]
#[cfg(target_os = "linux")]
fn a_full_device_is_told_and_goes_on_later() {
    let (at, dir) = (places(), tempfile::tempdir().unwrap());
    let (file, mut wanted) = pack(&contents(1), dir.path());
    let server = server(file, &[Deed::Serve]);
    wanted.url = server.address.clone();
    fs::create_dir_all(dir.path().join("voices")).unwrap();
    // Every write to this device fails as if it was full.
    let part = format!("{}.part", wanted.blocks[2].to.display());
    std::os::unix::fs::symlink("/dev/full", part).unwrap();
    assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Failed(Trouble::Space));
    assert_eq!(there(&wanted), [0, 1], "nothing half is left");
    assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Done);
    assert_eq!((there(&wanted), server.asked.lock().unwrap()[1].clone()), (ALL.into(), at[2]..at[5]));
}
