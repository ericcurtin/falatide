// SPDX-License-Identifier: Apache-2.0
//! Downloads packs, on a thread of its own. A pack is one file on a server: blocks one behind the other, each packed for
//! itself with zstd, whose size and SHA-256 are known. A block is unpacked, checked and put into its place as soon as it is
//! here, and then it is never fetched again. So what has arrived is what lies there, and a break, a lost connection or a
//! restart costs at most a part of one block.
//!
//! This is the only part of Falatide that uses the network, and it asks for nothing but those files.

use ruzstd::decoding::StreamingDecoder;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed},
        Arc, Mutex, PoisonError,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use ureq::{
    http::{header, StatusCode},
    tls::{RootCerts, TlsConfig, TlsProvider},
    Agent,
};

#[derive(Clone, Debug)]
pub struct Wanted {
    pub url: String,
    /// The size of the whole file.
    pub bytes: u64,
    /// What is needed of it, the most urgent first. What is there already is not fetched.
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug)]
pub struct Block {
    /// Where it begins in the file, and how long it is there.
    pub at: u64,
    pub packed: u64,
    /// Unpacked.
    pub bytes: u64,
    pub sha256: String,
    /// Where it goes.
    pub to: PathBuf,
}

/// What unpacking may keep in memory. No block is packed with more.
const WINDOW: u64 = 4 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Loading,
    /// The connection is gone, and a new try comes by itself.
    Waiting,
    Done,
    /// Called off.
    Stopped,
    Failed(Trouble),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// No connection after several tries. What has arrived stays.
    Network,
    /// The server does not have the file, or not yet.
    Gone,
    /// Something else arrived, again and again.
    Damaged,
    /// The device is full.
    Space,
    /// The device cannot write for another reason.
    Disk,
}

/// How patient a download is.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// Tests use a server without a certificate.
    pub https_only: bool,
    /// Tries in a row that bring nothing.
    pub tries: u32,
    /// Before the second try. Each further pause is twice as long, up to 15 seconds.
    pub pause: Duration,
    /// A connection that is silent for so long is dead.
    pub silence: Duration,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules { https_only: true, tries: 40, pause: Duration::from_secs(1), silence: Duration::from_secs(20) }
    }
}

struct Shared {
    done: AtomicU64,
    /// Blocks that have arrived.
    blocks: AtomicUsize,
    stop: AtomicBool,
    state: Mutex<State>,
}

impl Shared {
    fn say(&self, state: State) {
        *self.state.lock().unwrap_or_else(PoisonError::into_inner) = state;
    }

    fn go_on(&self) -> Result<(), End> {
        if self.stop.load(Relaxed) {
            Err(End::Stop)
        } else {
            Ok(())
        }
    }
}

/// A download at work. Dropping it stops it and keeps the blocks that have arrived.
pub struct Download {
    shared: Arc<Shared>,
    bytes: u64,
    thread: Option<JoinHandle<()>>,
}

/// Blocks that are being written. Another download that has the same one waits for it.
static BUSY: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

struct Hold<'a>(&'a Path);

impl Hold<'_> {
    fn get<'a>(part: &'a Path, shared: &Shared) -> Result<Hold<'a>, End> {
        loop {
            shared.go_on()?;
            let mut busy = BUSY.lock().unwrap_or_else(PoisonError::into_inner);
            if !busy.iter().any(|p| p == part) {
                busy.push(part.into());
                return Ok(Hold(part));
            }
            drop(busy);
            thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        BUSY.lock().unwrap_or_else(PoisonError::into_inner).retain(|p| p != self.0);
    }
}

/// Why a try ended before the file was complete.
enum End {
    Again,
    Stop,
    For(Trouble),
}

impl Download {
    pub fn start(wanted: Wanted, rules: Rules) -> Download {
        let shared = Arc::new(Shared {
            done: AtomicU64::new(here(&wanted)),
            blocks: AtomicUsize::new(0),
            stop: AtomicBool::new(false),
            state: Mutex::new(State::Loading),
        });
        let (bytes, own) = (wanted.blocks.iter().map(|b| b.packed).sum(), shared.clone());
        let work = move || {
            step_back();
            own.say(match load(&wanted, rules, &own) {
                Ok(()) => State::Done,
                Err(End::For(trouble)) => State::Failed(trouble),
                Err(End::Stop) => State::Stopped,
                Err(End::Again) => State::Failed(Trouble::Network),
            });
        };
        let thread = thread::Builder::new().name("download".into()).spawn(work).ok();
        if thread.is_none() {
            shared.say(State::Failed(Trouble::Disk));
        }
        Download { shared, bytes, thread }
    }

    pub fn state(&self) -> State {
        *self.shared.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Bytes that are here, and all.
    pub fn progress(&self) -> (u64, u64) {
        (self.shared.done.load(Relaxed).min(self.bytes), self.bytes)
    }

    /// How many blocks have arrived since the start.
    pub fn arrived(&self) -> usize {
        self.shared.blocks.load(Relaxed)
    }

    /// Waits for the end.
    pub fn wait(&mut self) -> State {
        self.thread.take().map(JoinHandle::join);
        self.state()
    }
}

impl Drop for Download {
    fn drop(&mut self) {
        self.shared.stop.store(true, Relaxed);
    }
}

/// Pictures and sound go first.
fn step_back() {
    #[cfg(any(target_os = "android", target_os = "linux"))]
    // SAFETY: it changes how urgent this thread is, and nothing else.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 10);
    }
}

fn part(to: &Path) -> PathBuf {
    let mut name = to.as_os_str().to_owned();
    name.push(".part");
    name.into()
}

/// Bytes of the file that need not be fetched any more.
fn here(wanted: &Wanted) -> u64 {
    wanted.blocks.iter().filter(|b| b.to.is_file()).map(|b| b.packed).sum()
}

fn trouble(e: std::io::Error) -> End {
    End::For(match e.kind() {
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Trouble::Space,
        _ => Trouble::Disk,
    })
}

/// `ring` is marked as old because it lacks protection against future quantum computers. This download
/// is no secret, and its checksum is in the program.
#[allow(deprecated)]
fn agent(rules: Rules) -> Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::WebPki)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    let config = Agent::config_builder()
        .https_only(rules.https_only)
        .http_status_as_error(false)
        .user_agent("Falatide")
        .timeout_resolve(Some(rules.silence))
        .timeout_connect(Some(rules.silence))
        .timeout_recv_response(Some(rules.silence))
        .timeout_per_read(Some(rules.silence))
        .tls_config(tls);
    config.build().into()
}

/// The beginning of a block whose rest was cut off. It goes on from there while the program runs.
#[derive(Default)]
struct Begun {
    at: u64,
    bytes: Vec<u8>,
}

fn load(wanted: &Wanted, rules: Rules, shared: &Shared) -> Result<(), End> {
    for folder in wanted.blocks.iter().filter_map(|b| b.to.parent()) {
        fs::create_dir_all(folder).map_err(trouble)?;
    }
    let agent = agent(rules);
    let (mut begun, mut in_vain, mut damaged) = (Begun::default(), 0, 0);
    while wanted.blocks.iter().any(|b| !b.to.is_file()) {
        shared.go_on()?;
        shared.say(State::Loading);
        let before = shared.done.load(Relaxed);
        match try_once(&agent, wanted, &mut begun, shared) {
            Ok(()) => continue,
            Err(End::Again) => {}
            // A bad line may have done it, a wrong file on the server stays wrong.
            Err(End::For(Trouble::Damaged)) if damaged < 2 => damaged += 1,
            Err(end) => return Err(end),
        }
        in_vain = if shared.done.load(Relaxed) > before { 1 } else { in_vain + 1 };
        if in_vain >= rules.tries {
            return Err(End::For(Trouble::Network));
        }
        shared.say(State::Waiting);
        pause(rules.pause.saturating_mul(1 << (in_vain - 1).min(16)).min(Duration::from_secs(15)), shared)?;
    }
    Ok(())
}

fn pause(time: Duration, shared: &Shared) -> Result<(), End> {
    let end = Instant::now() + time;
    while Instant::now() < end {
        shared.go_on()?;
        thread::sleep(Duration::from_millis(50).min(time));
    }
    Ok(())
}

/// Asks for the first block that is missing and for those that lie behind it.
fn try_once(agent: &Agent, wanted: &Wanted, begun: &mut Begun, shared: &Shared) -> Result<(), End> {
    let mut missing: Vec<&Block> = wanted.blocks.iter().filter(|b| !b.to.is_file()).collect();
    let Some(first) = missing.first() else { return Ok(()) };
    let run = 1 + missing.windows(2).take_while(|w| w[1].at == w[0].at + w[0].packed).count();
    let last = missing[run - 1];
    if begun.at != first.at {
        *begun = Begun { at: first.at, bytes: Vec::new() };
    }
    let mut at = first.at + begun.bytes.len() as u64;
    let end = last.at + last.packed;
    let request = agent.get(&wanted.url).header(header::RANGE, format!("bytes={at}-{}", end - 1));
    let answer = request.call().map_err(|_| End::Again)?;
    let header = |name| answer.headers().get(name).and_then(|v| v.to_str().ok());
    match answer.status() {
        StatusCode::PARTIAL_CONTENT => {
            if header(header::CONTENT_RANGE) != Some(&format!("bytes {at}-{}/{}", end - 1, wanted.bytes)) {
                return Err(End::For(Trouble::Damaged));
            }
            missing.truncate(run);
        }
        // The whole file, from a server that cannot send parts. What is here already is passed over.
        StatusCode::OK => {
            let length = header(header::CONTENT_LENGTH).and_then(|l| l.parse::<u64>().ok());
            if length.is_some_and(|l| l != wanted.bytes) {
                return Err(End::For(Trouble::Damaged));
            }
            at = 0;
            missing.sort_by_key(|b| b.at);
        }
        StatusCode::RANGE_NOT_SATISFIABLE => return Err(End::For(Trouble::Damaged)),
        // An address to which the server sent on is valid for a short time only.
        StatusCode::FORBIDDEN | StatusCode::REQUEST_TIMEOUT | StatusCode::TOO_MANY_REQUESTS => return Err(End::Again),
        status if status.is_server_error() => return Err(End::Again),
        _ => return Err(End::For(Trouble::Gone)),
    }
    let mut body = answer.into_body().into_with_config().limit(u64::MAX).reader();
    let mut buffer = vec![0; 64 * 1024];
    let mut read = |most: u64, buffer: &mut [u8]| {
        shared.go_on()?;
        let most = most.min(buffer.len() as u64) as usize;
        match body.read(&mut buffer[..most]) {
            Ok(0) | Err(_) => Err(End::Again),
            Ok(n) => Ok(n),
        }
    };
    for block in missing {
        if begun.at != block.at {
            *begun = Begun { at: block.at, bytes: Vec::new() };
        }
        let before = here(wanted);
        while at < block.at + begun.bytes.len() as u64 {
            at += read(block.at + begun.bytes.len() as u64 - at, &mut buffer)? as u64;
        }
        while (begun.bytes.len() as u64) < block.packed {
            shared.done.store(before + begun.bytes.len() as u64, Relaxed);
            let n = read(block.packed - begun.bytes.len() as u64, &mut buffer)?;
            begun.bytes.extend_from_slice(&buffer[..n]);
            at += n as u64;
        }
        let packed = std::mem::take(&mut begun.bytes);
        let end = finish(block, &packed, &mut buffer, shared);
        shared.done.store(here(wanted), Relaxed);
        end?;
        shared.blocks.fetch_add(1, Relaxed);
    }
    Ok(())
}

/// Unpacks a block beside its place, and moves it there when it is right. Nothing else is left.
fn finish(block: &Block, packed: &[u8], buffer: &mut [u8], shared: &Shared) -> Result<(), End> {
    let part = part(&block.to);
    let _hold = Hold::get(&part, shared)?;
    if block.to.is_file() {
        return Ok(());
    }
    let end = unpack(block, packed, &part, buffer)
        // Whoever has just called it off may be removing what is there.
        .and_then(|()| shared.go_on())
        .and_then(|()| fs::rename(&part, &block.to).map_err(trouble));
    if end.is_err() {
        let _ = fs::remove_file(&part);
    }
    end
}

fn unpack(block: &Block, packed: &[u8], part: &Path, buffer: &mut [u8]) -> Result<(), End> {
    let damaged = || End::For(Trouble::Damaged);
    let mut from = StreamingDecoder::new_with_max_window_size(packed, WINDOW).map_err(|_| damaged())?;
    let mut file = File::create(part).map_err(trouble)?;
    let (mut sum, mut bytes) = (Sha256::new(), 0);
    loop {
        let n = from.read(buffer).map_err(|_| damaged())?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        if bytes > block.bytes {
            return Err(damaged());
        }
        sum.update(&buffer[..n]);
        file.write_all(&buffer[..n]).map_err(trouble)?;
    }
    if sum.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>() != block.sha256 {
        return Err(damaged());
    }
    // Otherwise a power cut could leave the name without the content.
    file.sync_all().map_err(trouble)
}
