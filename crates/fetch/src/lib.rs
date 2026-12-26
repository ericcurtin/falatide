// SPDX-License-Identifier: Apache-2.0
//! Downloads one file whose size and SHA-256 are known, on a thread of its own. What has arrived is
//! kept in a `.part` file, so a break, a lost connection or a restart costs nothing.
//!
//! This is the only part of Falatide that uses the network, and it asks for nothing but that file.

use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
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
    pub sha256: String,
    pub bytes: u64,
    /// Where the complete file goes.
    pub to: PathBuf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Loading,
    /// The connection is gone, and a new try comes by itself.
    Waiting,
    Checking,
    Done,
    /// Called off.
    Stopped,
    Failed(Trouble),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// No connection after several tries. What has arrived stays.
    Network,
    /// The server does not have the file.
    Gone,
    /// Something else arrived. It was deleted.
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
    stop: AtomicBool,
    /// Delete what has arrived.
    forget: AtomicBool,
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

/// A download at work. Dropping it stops it and keeps what has arrived.
pub struct Download {
    shared: Arc<Shared>,
    bytes: u64,
    thread: Option<JoinHandle<()>>,
}

/// Files that a download writes. A new one for the same file waits until the old one has let go,
/// which can take as long as a silent connection.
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
            done: AtomicU64::new(size(&part(&wanted.to))),
            stop: AtomicBool::new(false),
            forget: AtomicBool::new(false),
            state: Mutex::new(State::Loading),
        });
        let (bytes, own) = (wanted.bytes, shared.clone());
        let work = move || {
            let part = part(&wanted.to);
            let end = Hold::get(&part, &own).and_then(|_hold| {
                let end = load(&wanted, &part, rules, &own);
                if own.forget.load(Relaxed) {
                    let _ = fs::remove_file(&part);
                }
                end
            });
            let end = match end {
                Ok(()) => State::Done,
                Err(End::For(trouble)) => State::Failed(trouble),
                Err(End::Stop) => State::Stopped,
                Err(End::Again) => State::Failed(Trouble::Network),
            };
            own.say(end);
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

    /// Stops for good and deletes what has arrived. Does not wait for that.
    pub fn call_off(self) {
        self.shared.forget.store(true, Relaxed);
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

/// Whether a download to this place was begun and not called off.
pub fn begun(to: &Path) -> bool {
    part(to).is_file()
}

fn part(to: &Path) -> PathBuf {
    let mut name = to.as_os_str().to_owned();
    name.push(".part");
    name.into()
}

fn size(path: &Path) -> u64 {
    fs::metadata(path).map_or(0, |m| m.len())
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

fn load(wanted: &Wanted, part: &Path, rules: Rules, shared: &Shared) -> Result<(), End> {
    if let Some(folder) = part.parent() {
        fs::create_dir_all(folder).map_err(trouble)?;
    }
    let agent = agent(rules);
    let mut in_vain = 0;
    while size(part) != wanted.bytes {
        shared.go_on()?;
        shared.say(State::Loading);
        let before = size(part);
        match try_once(&agent, wanted, part, shared) {
            Ok(()) | Err(End::Again) => {}
            Err(end) => return Err(end),
        }
        let now = size(part);
        if now == wanted.bytes {
            break;
        }
        in_vain = if now > before { 1 } else { in_vain + 1 };
        if in_vain >= rules.tries {
            return Err(End::For(Trouble::Network));
        }
        shared.say(State::Waiting);
        pause(rules.pause.saturating_mul(1 << (in_vain - 1).min(16)).min(Duration::from_secs(15)), shared)?;
    }
    shared.say(State::Checking);
    if sum(part, shared)? != wanted.sha256.to_lowercase() {
        fs::remove_file(part).map_err(trouble)?;
        return Err(End::For(Trouble::Damaged));
    }
    fs::rename(part, &wanted.to).map_err(trouble)
}

fn pause(time: Duration, shared: &Shared) -> Result<(), End> {
    let end = Instant::now() + time;
    while Instant::now() < end {
        shared.go_on()?;
        thread::sleep(Duration::from_millis(50).min(time));
    }
    Ok(())
}

/// Asks for what is missing and adds it to the `.part` file.
fn try_once(agent: &Agent, wanted: &Wanted, part: &Path, shared: &Shared) -> Result<(), End> {
    let mut have = size(part);
    if have > wanted.bytes {
        fs::remove_file(part).map_err(trouble)?;
        have = 0;
    }
    let mut request = agent.get(&wanted.url);
    if have > 0 {
        request = request.header(header::RANGE, format!("bytes={have}-"));
    }
    let answer = request.call().map_err(|_| End::Again)?;
    let header = |name| answer.headers().get(name).and_then(|v| v.to_str().ok());
    let mut file = OpenOptions::new();
    match answer.status() {
        StatusCode::PARTIAL_CONTENT if have > 0 => {
            if header(header::CONTENT_RANGE) != Some(&format!("bytes {have}-{}/{}", wanted.bytes - 1, wanted.bytes)) {
                // Another part than the one asked for: begin again.
                fs::remove_file(part).map_err(trouble)?;
                return Err(End::Again);
            }
            file.append(true);
        }
        // The whole file, from a server that cannot send parts or was not asked for one.
        StatusCode::OK => {
            let length = header(header::CONTENT_LENGTH).and_then(|l| l.parse::<u64>().ok());
            if length.is_some_and(|l| l != wanted.bytes) {
                let _ = fs::remove_file(part);
                return Err(End::For(Trouble::Damaged));
            }
            have = 0;
            file.write(true).truncate(true);
        }
        StatusCode::RANGE_NOT_SATISFIABLE => {
            fs::remove_file(part).map_err(trouble)?;
            return Err(End::Again);
        }
        StatusCode::REQUEST_TIMEOUT | StatusCode::TOO_MANY_REQUESTS => return Err(End::Again),
        status if status.is_server_error() => return Err(End::Again),
        _ => return Err(End::For(Trouble::Gone)),
    }
    let mut file = file.create(true).open(part).map_err(trouble)?;
    let mut body = answer.into_body().into_with_config().limit(u64::MAX).reader();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        shared.done.store(have, Relaxed);
        shared.go_on()?;
        let n = body.read(&mut buffer).map_err(|_| End::Again)?;
        if n == 0 {
            return file.sync_all().map_err(trouble);
        }
        have += n as u64;
        if have > wanted.bytes {
            let _ = fs::remove_file(part);
            return Err(End::For(Trouble::Damaged));
        }
        file.write_all(&buffer[..n]).map_err(trouble)?;
    }
}

fn sum(path: &Path, shared: &Shared) -> Result<String, End> {
    let mut file = File::open(path).map_err(trouble)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    loop {
        shared.go_on()?;
        let n = file.read(&mut buffer).map_err(trouble)?;
        if n == 0 {
            return Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect());
        }
        hash.update(&buffer[..n]);
    }
}
