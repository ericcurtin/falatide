// SPDX-License-Identifier: Apache-2.0
//! Downloads from a small server on this computer that behaves badly in the ways servers do.

use falatide_fetch::{begun, Download, Rules, State, Trouble, Wanted};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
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
    /// The start of each request's range.
    asked: Arc<Mutex<Vec<Option<usize>>>>,
}

/// Each request gets the next deed, and the last one is for all that follow.
fn server(file: Vec<u8>, deeds: &[Deed]) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/voices.bin", listener.local_addr().unwrap());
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

fn answer(mut stream: TcpStream, file: &[u8], deed: Deed, log: &Mutex<Vec<Option<usize>>>) {
    let mut from = None;
    for line in BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|l| !l.is_empty())
    {
        if let Some(range) = line.to_lowercase().strip_prefix("range: bytes=") {
            from = range.trim_end_matches('-').parse().ok();
        }
    }
    log.lock().unwrap().push(from);
    let (all, start) = (file.len(), from.unwrap_or(0));
    let head = |status: &str, more: &str, length: usize| {
        format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n{more}\r\n")
    };
    let part = |start: usize| match from {
        Some(_) => {
            head("206 Partial Content", &format!("Content-Range: bytes {start}-{}/{all}\r\n", all - 1), all - start)
        }
        None => head("200 OK", "", all),
    };
    let mut send = |head: String, body: &[u8]| {
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(body);
    };
    match deed {
        Deed::Serve => send(part(start), &file[start..]),
        Deed::Break(n) => send(part(start), &file[start..start + n]),
        Deed::Fall(n) => {
            send(part(start), &file[start..start + n]);
            thread::sleep(Duration::from_secs(20));
        }
        Deed::NoParts(n) => send(head("200 OK", "", all), &file[..n]),
        Deed::WrongPart => send(part(start - 1), &file[start - 1..]),
        Deed::Status(status) => send(head(status, "", 0), b""),
        Deed::Elsewhere(to) => send(head("302 Found", &format!("Location: {to}\r\n"), 0), b""),
    }
}

fn voices() -> Vec<u8> {
    (0..300_000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 13) as u8).collect()
}

fn wanted(server: &Server, file: &[u8], dir: &Path) -> Wanted {
    let sha256 = Sha256::digest(file).iter().map(|b| format!("{b:02x}")).collect();
    Wanted { url: server.address.clone(), sha256, bytes: file.len() as u64, to: dir.join("voices/es.bin") }
}

const QUICK: Rules =
    Rules { https_only: false, tries: 4, pause: Duration::from_millis(5), silence: Duration::from_millis(400) };

/// Runs a download to its end: the state, whether the right file is there, whether a part is left, what was asked.
fn run(deeds: &[Deed]) -> (State, bool, bool, Vec<Option<usize>>) {
    let (file, dir) = (voices(), tempfile::tempdir().unwrap());
    let server = server(file.clone(), deeds);
    let wanted = wanted(&server, &file, dir.path());
    let state = Download::start(wanted.clone(), QUICK).wait();
    let there = fs::read(&wanted.to).is_ok_and(|f| f == file);
    let asked = server.asked.lock().unwrap().clone();
    (state, there, begun(&wanted.to), asked)
}

#[test]
fn a_whole_file_arrives() {
    assert_eq!(run(&[Deed::Serve]), (State::Done, true, false, vec![None]));
}

#[test]
fn a_broken_connection_goes_on_where_it_stopped() {
    let deeds = [Deed::Break(100_000), Deed::Status("503 Busy"), Deed::Break(50_000), Deed::Serve];
    assert_eq!(run(&deeds), (State::Done, true, false, vec![None, Some(100_000), Some(100_000), Some(150_000)]));
}

#[test]
fn a_silent_connection_is_given_up() {
    let begin = Instant::now();
    assert_eq!(run(&[Deed::Fall(90_000), Deed::Serve]), (State::Done, true, false, vec![None, Some(90_000)]));
    assert!(begin.elapsed() < Duration::from_secs(10));
}

#[test]
fn a_server_without_parts_starts_again() {
    let deeds = [Deed::NoParts(200_000), Deed::NoParts(300_000)];
    assert_eq!(run(&deeds), (State::Done, true, false, vec![None, Some(200_000)]));
    // It must not go on for ever when the connection never lasts.
    let (state, there, part, asked) = run(&[Deed::NoParts(200_000)]);
    assert_eq!((state, there, part, asked.len()), (State::Failed(Trouble::Network), false, true, 4));
}

#[test]
fn another_part_than_asked_for_is_not_used() {
    let deeds = [Deed::Break(1_000), Deed::WrongPart, Deed::Serve];
    assert_eq!(run(&deeds), (State::Done, true, false, vec![None, Some(1_000), None]));
}

#[test]
fn a_missing_file_is_told_at_once() {
    assert_eq!(run(&[Deed::Status("404 Not Found")]), (State::Failed(Trouble::Gone), false, false, vec![None]));
}

#[test]
fn a_wrong_file_is_deleted() {
    let (file, dir) = (voices(), tempfile::tempdir().unwrap());
    let mut other = file.clone();
    other[299_999] ^= 1;
    let server = server(other, &[Deed::Break(200_000), Deed::Serve]);
    let wanted = wanted(&server, &file, dir.path());
    assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Failed(Trouble::Damaged));
    assert!(!wanted.to.exists() && !begun(&wanted.to));
    // Another length is not even begun.
    let longer = Wanted { bytes: 299_000, ..wanted.clone() };
    assert_eq!(Download::start(longer, QUICK).wait(), State::Failed(Trouble::Damaged));
    assert!(!wanted.to.exists() && !begun(&wanted.to));
}

#[test]
fn a_restart_goes_on_and_ends() {
    let (file, dir) = (voices(), tempfile::tempdir().unwrap());
    let silent = server(file.clone(), &[Deed::Fall(120_000)]);
    let first = wanted(&silent, &file, dir.path());
    let patient = Rules { silence: Duration::from_secs(2), ..QUICK };
    let download = Download::start(first.clone(), patient);
    let end = Instant::now() + Duration::from_secs(5);
    while download.progress().0 < 120_000 && Instant::now() < end {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(download.progress(), (120_000, 300_000));
    // The program ends here.
    drop(download);
    assert!(begun(&first.to));
    let good = server(file.clone(), &[Deed::Serve]);
    let mut again = Download::start(Wanted { url: good.address.clone(), ..first.clone() }, QUICK);
    assert_eq!((again.wait(), again.progress()), (State::Done, (300_000, 300_000)));
    assert_eq!(*good.asked.lock().unwrap(), [Some(120_000)]);
    assert_eq!(fs::read(&first.to).unwrap(), file);
}

#[test]
fn calling_off_leaves_nothing() {
    let (file, dir) = (voices(), tempfile::tempdir().unwrap());
    let server = server(file.clone(), &[Deed::Fall(120_000)]);
    let wanted = wanted(&server, &file, dir.path());
    let download = Download::start(wanted.clone(), QUICK);
    let end = Instant::now() + Duration::from_secs(5);
    while !begun(&wanted.to) && Instant::now() < end {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(begun(&wanted.to));
    download.call_off();
    while begun(&wanted.to) && Instant::now() < end {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(!begun(&wanted.to) && !wanted.to.exists());
}

#[test]
fn a_new_download_waits_for_the_one_called_off() {
    let (file, dir) = (voices(), tempfile::tempdir().unwrap());
    let server = server(file.clone(), &[Deed::Fall(120_000), Deed::Serve]);
    let wanted = wanted(&server, &file, dir.path());
    let first = Download::start(wanted.clone(), QUICK);
    let end = Instant::now() + Duration::from_secs(5);
    while first.progress().0 == 0 && Instant::now() < end {
        thread::sleep(Duration::from_millis(1));
    }
    first.call_off();
    assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Done);
    assert_eq!(fs::read(&wanted.to).unwrap(), file);
    assert_eq!(*server.asked.lock().unwrap(), [None, None]);
}

#[test]
fn only_safe_addresses_are_used() {
    let (file, dir) = (voices(), tempfile::tempdir().unwrap());
    let plain = server(file.clone(), &[Deed::Serve]);
    let wanted = wanted(&plain, &file, dir.path());
    assert_eq!(Download::start(wanted, Rules { https_only: true, ..QUICK }).wait(), State::Failed(Trouble::Network));
    assert!(plain.asked.lock().unwrap().is_empty());
}

#[test]
fn a_moved_file_is_followed() {
    let (file, dir) = (voices(), tempfile::tempdir().unwrap());
    let good = server(file.clone(), &[Deed::Break(1_000), Deed::Serve]);
    let door = server(vec![], &[Deed::Elsewhere(good.address.clone().leak())]);
    let mut wanted = wanted(&good, &file, dir.path());
    wanted.url = door.address.clone();
    assert_eq!(Download::start(wanted.clone(), QUICK).wait(), State::Done);
    assert_eq!(*good.asked.lock().unwrap(), [None, Some(1_000)]);
    assert_eq!(fs::read(&wanted.to).unwrap(), file);
}

#[test]
#[cfg(target_os = "linux")]
fn a_full_device_is_told() {
    let (file, dir) = (voices(), tempfile::tempdir().unwrap());
    let server = server(file.clone(), &[Deed::Serve]);
    let wanted = wanted(&server, &file, dir.path());
    fs::create_dir_all(wanted.to.parent().unwrap()).unwrap();
    // Every write to this device fails as if it was full.
    std::os::unix::fs::symlink("/dev/full", dir.path().join("voices/es.bin.part")).unwrap();
    assert_eq!(Download::start(wanted, QUICK).wait(), State::Failed(Trouble::Space));
}
