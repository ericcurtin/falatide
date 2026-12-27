// SPDX-License-Identifier: Apache-2.0
//! The band plays from one stream. A thread of its own decodes the layers that somebody hears, some time ahead, and
//! the sound thread only adds up what is ready: no decoding there, no memory asked for and nothing to wait for.

use bevy::audio::Source;
use lewton::{inside_ogg::OggStreamReader, samples::InterleavedSamples};
use std::{
    io::Cursor,
    num::{NonZeroU16, NonZeroU32},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*},
    },
    thread::{self, Thread},
    time::Duration,
};

/// Moments a second. All layers have this rate.
pub const RATE: u32 = 44_100;
/// How many moments are kept ready, and how many there is room for. The thread may be kept waiting for 0.7 s.
const AHEAD: u64 = RATE as u64 * 8 / 10;
const ROOM: u64 = AHEAD + 720;
const LOOK: Duration = Duration::from_millis(100);
/// The way to the sound thread for a layer that comes in where others are ready already.
const SOON: u64 = RATE as u64 / 20;
/// How often the loudness is looked at, 5 ms.
const LATCH: u64 = RATE as u64 / 200;
const NEVER: u64 = u64::MAX;

type Bytes = Arc<[u8]>;

/// What the game says about a layer, and what the thread answers.
#[derive(Default)]
struct Part {
    /// Its place among the samples of a moment.
    slot: usize,
    stereo: bool,
    /// The bits of a `f32`, as all numbers here that are not whole.
    gain: AtomicU32,
    /// Somebody hears it, or will soon.
    wanted: AtomicBool,
    /// The moment from which it is there.
    from: AtomicU64,
}

/// What the game, the thread and the sound thread share.
pub struct Band {
    parts: Vec<Part>,
    /// Samples for each moment.
    wide: usize,
    ring: Vec<AtomicU32>,
    /// The moment that is played next, and the end of what is ready.
    played: AtomicU64,
    ready: AtomicU64,
    /// How often there was nothing to play.
    gaps: AtomicU32,
    resting: AtomicBool,
}

impl Band {
    /// Tells how loud a layer is, and whether it has to be ready.
    pub fn set(&self, layer: usize, gain: f32, wanted: bool) {
        let part = &self.parts[layer];
        part.gain.store(gain.to_bits(), Relaxed);
        part.wanted.store(wanted, Release);
    }

    pub fn gaps(&self) -> u32 {
        self.gaps.load(Relaxed)
    }

    /// Falls silent, and holds the place.
    pub fn rest(&self, on: bool) {
        self.resting.store(on, Release);
    }

    fn at(&self, moment: u64, slot: usize) -> &AtomicU32 {
        &self.ring[(moment % ROOM) as usize * self.wide + slot]
    }
}

/// A file that is decoded from any place on.
struct Stream {
    bytes: Bytes,
    file: OggStreamReader<Cursor<Bytes>>,
    channels: usize,
    /// Samples of the last packet, and how many of them are used.
    left: Vec<f32>,
    used: usize,
}

fn open(bytes: &Bytes) -> Option<OggStreamReader<Cursor<Bytes>>> {
    OggStreamReader::new(Cursor::new(bytes.clone())).ok()
}

impl Stream {
    fn new(bytes: &Bytes, start: u64) -> Option<Stream> {
        let file = open(bytes)?;
        let channels = usize::from(file.ident_hdr.audio_channels);
        let mut s = Stream { bytes: bytes.clone(), file, channels, left: Vec::new(), used: 0 };
        let mut at = s.jump(start);
        if at > start {
            (s.file, at) = (open(bytes)?, 0);
        }
        // Now it goes on sample by sample.
        for _ in at..start {
            s.next();
        }
        Some(s)
    }

    /// Goes to a page before a place and tells where it is, which is known from the end of that page on.
    fn jump(&mut self, start: u64) -> u64 {
        let early = start.saturating_sub(2 * u64::from(RATE));
        if early == 0 || self.file.seek_absgp_pg(early).is_err() {
            return NEVER;
        }
        loop {
            let packet = self.file.read_dec_packet_generic::<InterleavedSamples<f32>>();
            match (packet, self.file.get_last_absgp()) {
                (Ok(Some(_)), Some(at)) => return at,
                (Ok(Some(_)), None) => {}
                _ => return NEVER,
            }
        }
    }

    /// The next moment, and the first one after the last. A damaged file is silent.
    fn next(&mut self) -> [f32; 2] {
        let mut again = false;
        while self.used >= self.left.len() {
            (self.left, self.used) = (Vec::new(), 0);
            match self.file.read_dec_packet_generic::<InterleavedSamples<f32>>() {
                Ok(Some(more)) => self.left = more.samples,
                _ if again => return [0.0; 2],
                _ => match open(&self.bytes) {
                    Some(file) => (self.file, again) = (file, true),
                    None => return [0.0; 2],
                },
            }
        }
        let first = self.left[self.used];
        let both = [first, if self.channels > 1 { self.left[self.used + 1] } else { first }];
        self.used += self.channels;
        both
    }
}

/// How many moments a file has: the number on its last page.
fn length(bytes: &[u8]) -> Option<u64> {
    let page = bytes.windows(4).rposition(|w| w == b"OggS")?;
    Some(u64::from_le_bytes(bytes.get(page + 6..page + 14)?.try_into().ok()?)).filter(|n| *n > 0)
}

/// Keeps the ring full.
struct Filler {
    band: Arc<Band>,
    files: Vec<(Bytes, u64)>,
    open: Vec<Option<Stream>>,
}

impl Filler {
    fn write(&mut self, layer: usize, moments: std::ops::Range<u64>) {
        let Some(stream) = &mut self.open[layer] else { return };
        let part = &self.band.parts[layer];
        for m in moments {
            let both = stream.next();
            self.band.at(m, part.slot).store(both[0].to_bits(), Relaxed);
            if part.stereo {
                self.band.at(m, part.slot + 1).store(both[1].to_bits(), Relaxed);
            }
        }
    }

    fn fill(&mut self) {
        let band = self.band.clone();
        let ready = band.ready.load(Relaxed);
        for (n, part) in band.parts.iter().enumerate() {
            match (part.wanted.load(Acquire), self.open[n].is_some()) {
                (true, false) => {
                    // It joins the others in what is ready already.
                    let from = (band.played.load(Acquire) + SOON).min(ready);
                    let (bytes, length) = &self.files[n];
                    self.open[n] = Stream::new(bytes, from % length);
                    self.write(n, from..ready);
                    part.from.store(from, Release);
                }
                (false, true) => {
                    part.from.store(NEVER, Release);
                    self.open[n] = None;
                }
                _ => {}
            }
        }
        let end = band.played.load(Acquire) + AHEAD;
        if end > ready {
            (0..self.files.len()).for_each(|n| self.write(n, ready..end));
            band.ready.store(end, Release);
        }
    }

    fn run(mut self) {
        // Nobody else holds the band when the game has ended.
        while Arc::strong_count(&self.band) > 1 {
            if self.band.resting.load(Acquire) {
                thread::park();
                continue;
            }
            self.fill();
            thread::park_timeout(LOOK);
        }
    }
}

/// Behind the game, but not behind everything else on a phone. A new thread has the rank of the one that made it.
#[cfg(target_os = "android")]
fn step_back() {
    // SAFETY: only numbers go in, and a refusal changes nothing.
    unsafe { libc::setpriority(libc::PRIO_PROCESS, libc::gettid() as libc::id_t, 4) };
}

#[cfg(not(target_os = "android"))]
fn step_back() {}

fn gather(files: Vec<Bytes>) -> Option<(Arc<Band>, Filler)> {
    let (mut parts, mut wide, mut all) = (Vec::new(), 0, Vec::new());
    for bytes in files {
        let head = open(&bytes)?.ident_hdr;
        if head.audio_sample_rate != RATE {
            return None;
        }
        let stereo = head.audio_channels > 1;
        parts.push(Part { slot: wide, stereo, from: AtomicU64::new(NEVER), ..Default::default() });
        wide += if stereo { 2 } else { 1 };
        all.push((bytes.clone(), length(&bytes)?));
    }
    let ring = (0..ROOM as usize * wide).map(|_| AtomicU32::new(0)).collect();
    let band = Arc::new(Band {
        parts,
        wide,
        ring,
        played: AtomicU64::new(0),
        ready: AtomicU64::new(0),
        gaps: AtomicU32::new(0),
        resting: AtomicBool::new(false),
    });
    let open = all.iter().map(|_| None).collect();
    Some((band.clone(), Filler { band, files: all, open }))
}

/// Starts the thread for these files. `None` when one of them cannot be played.
pub fn start(files: Vec<Bytes>) -> Option<(Arc<Band>, Thread)> {
    let (band, filler) = gather(files)?;
    let work = move || {
        step_back();
        filler.run();
    };
    let thread = thread::Builder::new().name("music".into()).spawn(work).ok()?;
    Some((band, thread.thread().clone()))
}

/// Adds up what is ready, in the sound thread.
pub struct Player {
    band: Arc<Band>,
    moment: u64,
    ready: u64,
    gains: Vec<f32>,
    /// The other half of a moment.
    right: Option<f32>,
    dry: bool,
}

impl Player {
    pub fn new(band: Arc<Band>) -> Self {
        let (moment, gains) = (band.played.load(Acquire), vec![0.0; band.parts.len()]);
        Self { band, moment, ready: 0, gains, right: None, dry: true }
    }

    fn moment(&mut self) -> [f32; 2] {
        let band = &*self.band;
        if self.moment >= self.ready {
            self.ready = band.ready.load(Acquire);
            if self.moment >= self.ready {
                // Before the first moment nothing is missing.
                if !self.dry {
                    band.gaps.fetch_add(1, Relaxed);
                }
                self.dry = true;
                return [0.0; 2];
            }
        }
        self.dry = false;
        if self.moment.is_multiple_of(LATCH) {
            for (gain, part) in self.gains.iter_mut().zip(&band.parts) {
                let there = part.from.load(Acquire) <= self.moment;
                *gain = if there { f32::from_bits(part.gain.load(Relaxed)) } else { 0.0 };
            }
        }
        let mut sum = [0.0; 2];
        for (gain, part) in self.gains.iter().zip(&band.parts).filter(|(g, _)| **g > 0.0) {
            let ready = |slot| f32::from_bits(band.at(self.moment, slot).load(Relaxed)) * gain;
            let left = ready(part.slot);
            sum[0] += left;
            sum[1] += if part.stereo { ready(part.slot + 1) } else { left };
        }
        self.moment += 1;
        if self.moment.is_multiple_of(64) {
            band.played.store(self.moment, Release);
        }
        sum
    }
}

impl Iterator for Player {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(right) = self.right.take() {
            return Some(right);
        }
        if self.band.resting.load(Relaxed) {
            self.right = Some(0.0);
            return Some(0.0);
        }
        let [left, right] = self.moment();
        self.right = Some(right);
        Some(left)
    }
}

impl Source for Player {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> NonZeroU16 {
        const { NonZeroU16::new(2).unwrap() }
    }

    fn sample_rate(&self) -> NonZeroU32 {
        const { NonZeroU32::new(RATE).unwrap() }
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::tests::{files, loudness};
    use bevy::audio::{AudioSource, Decodable};

    fn old(bytes: &Bytes) -> (usize, Vec<f32>) {
        let source = AudioSource { bytes: bytes.clone() };
        let all = source.decoder();
        (usize::from(all.channels().get()), all.collect())
    }

    /// The colour of a long play: two layers come in late, one goes and comes back, and everything goes round.
    fn share(t: f32) -> f32 {
        let points = [(0.0, 0.0), (6.0, 0.15), (20.0, 0.35), (40.0, 0.70), (52.0, 0.70), (55.0, 0.20), (75.0, 0.72)];
        let points = [&points[..], &[(76.0, 0.95), (110.0, 1.0), (140.0, 1.0)]].concat();
        let at = points.partition_point(|p| p.0 <= t).min(points.len() - 1).max(1);
        let ((a, x), (b, y)) = (points[at - 1], points[at]);
        x + (y - x) * ((t - a) / (b - a)).clamp(0.0, 1.0)
    }

    /// 130 s sample by sample against how the engine played it: each layer for itself, round and round, all in step.
    /// The thread gets no processor for 0.3 s again and again.
    #[test]
    fn it_sounds_as_before() {
        let Some(files) = files() else { return };
        let layers: Vec<_> = files.iter().map(old).collect();
        for (n, (channels, all)) in layers.iter().enumerate() {
            assert_eq!(length(&files[n]), Some((all.len() / channels) as u64), "layer {n}");
        }
        let (band, mut filler) = gather(files).unwrap();
        let mut player = Player::new(band.clone());
        let (mut now, mut gains) = ([0.0; 7], [0.0; 7]);
        let (picture, mut heard, mut open) = (RATE as usize / 60, [false; 7], 0);
        for p in 0..130 * 60 {
            let t = p as f32 / 60.0;
            // Somebody speaks for two seconds of each five.
            loudness(&band, &mut now, share(t), share(t + 0.5), t % 5.0 > 3.0, 1.0 / 60.0);
            if p % 6 == 0 && p % 120 >= 18 || p == 0 {
                filler.fill();
            }
            open = open.max(filler.open.iter().flatten().count());
            if t < 5.0 {
                assert!(filler.open.iter().flatten().count() <= 3, "it decodes what nobody hears");
            }
            for m in p * picture..(p + 1) * picture {
                if m % LATCH as usize == 0 {
                    gains = now;
                }
                let mut want = [0.0f32; 2];
                for (n, (channels, all)) in layers.iter().enumerate().filter(|(n, _)| gains[*n] > 0.0) {
                    heard[n] = true;
                    let at = m % (all.len() / channels) * channels;
                    want[0] += all[at] * gains[n];
                    want[1] += all[at + channels - 1] * gains[n];
                }
                let got = [player.next().unwrap(), player.next().unwrap()];
                assert!(
                    (got[0] - want[0]).abs() < 1e-5 && (got[1] - want[1]).abs() < 1e-5,
                    "{t:.3} s: {got:?} {want:?}"
                );
            }
        }
        assert_eq!((band.gaps(), heard, open), (0, [true; 7], 7));
    }

    #[test]
    fn a_jump_lands_on_the_sample() {
        let Some(files) = files() else { return };
        for bytes in &files {
            let (channels, all) = old(bytes);
            let long = (all.len() / channels) as u64;
            for start in [0, 1, 70_000, long / 3, long / 2 + 77, long - 60_000, long - 1] {
                let mut s = Stream::new(bytes, start).unwrap();
                for m in start..start + 3_000 {
                    let at = (m % long) as usize * channels;
                    assert_eq!(s.next(), [all[at], all[at + channels - 1]], "{m} after a jump to {start} of {long}");
                }
            }
        }
    }

    #[test]
    fn a_thread_that_comes_too_late_is_counted_and_the_place_kept() {
        let Some(files) = files() else { return };
        let (band, mut filler) = gather(files).unwrap();
        band.set(0, 0.5, true);
        let mut player = Player::new(band.clone());
        assert_eq!((player.next(), band.gaps()), (Some(0.0), 0), "it has not begun yet");
        player.next();
        filler.fill();
        (0..2 * AHEAD).for_each(|_| _ = player.next());
        assert_eq!((player.moment, band.gaps()), (AHEAD, 0));
        (0..5_000).for_each(|_| assert_eq!(player.next(), Some(0.0)));
        assert_eq!((player.moment, band.gaps()), (AHEAD, 1), "one gap, however long");
        band.rest(true);
        filler.fill();
        assert_eq!((player.next(), player.next(), player.moment), (Some(0.0), Some(0.0), AHEAD));
        band.rest(false);
        player.next();
        assert_eq!(player.moment, AHEAD + 1);
    }
}
