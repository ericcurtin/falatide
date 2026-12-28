// SPDX-License-Identifier: Apache-2.0
//! The band plays from one stream. A thread of its own decodes the layers that somebody hears, some time ahead and
//! only once, and the sound thread adds up what is there: no decoding, no memory asked for and nothing to wait for.

use bevy::audio::Source;
use lewton::{inside_ogg::OggStreamReader, samples::InterleavedSamples};
use std::{
    io::Cursor,
    num::{NonZeroU16, NonZeroU32},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*},
    },
    thread::{self, Thread},
    time::{Duration, Instant},
};

/// Moments a second. All layers have this rate.
pub const RATE: u32 = 44_100;
/// How many moments are ready before they are played. The thread may be kept waiting for 0.7 s.
const AHEAD: u64 = RATE as u64 * 8 / 10;
const LOOK: Duration = Duration::from_millis(100);
/// The moments of a piece, which is decoded in one go and then kept.
const PIECE: u64 = 4096;
/// The loudness is looked at every 5 ms, and so many moments are added up together.
const LATCH: usize = RATE as usize / 200;

type Bytes = Arc<[u8]>;

/// A layer: what the game says about it, and as much of it as somebody has heard.
struct Part {
    channels: usize,
    /// In moments. After the last one comes the first again.
    long: u64,
    pieces: Vec<OnceLock<Box<[i16]>>>,
    /// The bits of a `f32`.
    gain: AtomicU32,
    /// Somebody hears it, or will soon.
    wanted: AtomicBool,
}

impl Part {
    /// The piece with a moment, and where in it that is.
    fn find(&self, moment: u64) -> (usize, usize) {
        let at = moment % self.long;
        ((at / PIECE) as usize, (at % PIECE) as usize)
    }

    /// The samples from a moment on to the end of its piece.
    fn from(&self, moment: u64) -> Option<&[i16]> {
        let (piece, at) = self.find(moment);
        self.pieces[piece].get().map(|p| &p[at * self.channels..])
    }

    /// Whether the next moments are there. No piece is so short that a third one could be among them.
    fn is_there(&self, moment: u64) -> bool {
        self.from(moment).is_some() && self.from(moment + LATCH as u64 - 1).is_some()
    }

    /// Adds the next moments to a sum.
    fn add(&self, mut moment: u64, gain: f32, sum: &mut [[f32; 2]]) {
        let (gain, mut sum) = (gain / 32768.0, sum);
        while let (false, Some(from)) = (sum.is_empty(), self.from(moment)) {
            let (now, rest) = sum.split_at_mut(sum.len().min(from.len() / self.channels));
            if self.channels > 1 {
                for (s, both) in now.iter_mut().zip(from.chunks_exact(self.channels)) {
                    s[0] += f32::from(both[0]) * gain;
                    s[1] += f32::from(both[1]) * gain;
                }
            } else {
                for (s, one) in now.iter_mut().zip(from) {
                    let v = f32::from(*one) * gain;
                    s[0] += v;
                    s[1] += v;
                }
            }
            moment += now.len() as u64;
            sum = rest;
        }
    }
}

/// What the game, the thread and the sound thread share.
pub struct Band {
    parts: Vec<Part>,
    /// The moment that is played next.
    played: AtomicU64,
    /// How often something was not there in time.
    gaps: AtomicU32,
    resting: AtomicBool,
    /// Microseconds of decoding, and the moments that came out of it.
    worked: [AtomicU64; 2],
}

impl Band {
    /// Tells how loud a layer is, and whether it has to be ready.
    pub fn set(&self, layer: usize, gain: f32, wanted: bool) {
        let part = &self.parts[layer];
        part.gain.store(gain.to_bits(), Relaxed);
        part.wanted.store(wanted, Release);
    }

    /// Bytes of all that is decoded and kept.
    pub fn held(&self) -> usize {
        self.parts.iter().flat_map(|p| &p.pieces).filter_map(|p| p.get()).map(|p| p.len() * 2).sum()
    }

    /// Milliseconds of work for each second of a layer.
    pub fn cost(&self) -> f32 {
        let [spent, made] = [0, 1].map(|i| self.worked[i].load(Relaxed) as f32);
        if made > 0.0 { spent / 1000.0 / (made / RATE as f32) } else { 0.0 }
    }

    pub fn gaps(&self) -> u32 {
        self.gaps.load(Relaxed)
    }

    /// Nothing is decoded in the meantime.
    pub fn rest(&self, on: bool) {
        self.resting.store(on, Release);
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
        let at = match s.jump(start).filter(|at| *at <= start) {
            Some(at) => at,
            None => {
                s.file = open(bytes)?;
                0
            }
        };
        // Now it goes on sample by sample.
        for _ in at..start {
            s.next();
        }
        Some(s)
    }

    /// Goes to a page before a place and tells where it is, which is known from the end of that page on.
    fn jump(&mut self, start: u64) -> Option<u64> {
        let early = start.saturating_sub(2 * u64::from(RATE));
        if early == 0 || self.file.seek_absgp_pg(early).is_err() {
            return None;
        }
        loop {
            let packet = self.file.read_dec_packet_generic::<InterleavedSamples<f32>>();
            match (packet, self.file.get_last_absgp()) {
                (Ok(Some(_)), Some(at)) => return Some(at),
                (Ok(Some(_)), None) => {}
                _ => return None,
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

/// Decodes what will be heard and is not there.
struct Filler {
    band: Arc<Band>,
    /// The files that are not decoded to their end.
    files: Vec<Option<Bytes>>,
    /// A file in use, and the piece that it comes to next.
    open: Vec<Option<(Stream, usize)>>,
}

impl Filler {
    fn decode(&mut self, layer: usize, piece: usize) {
        let part = &self.band.parts[layer];
        let Some(bytes) = &self.files[layer] else { return };
        let (start, began) = (piece as u64 * PIECE, Instant::now());
        if self.open[layer].as_ref().is_none_or(|(_, next)| *next != piece) {
            self.open[layer] = Stream::new(bytes, start).map(|s| (s, piece));
        }
        let Some((stream, next)) = &mut self.open[layer] else { return };
        let moments = (part.long - start).min(PIECE) as usize;
        let mut all = Vec::with_capacity(moments * part.channels);
        for _ in 0..moments {
            let both = stream.next().map(|v| (v * 32768.0).round() as i16);
            all.extend(&both[..part.channels.min(2)]);
        }
        let _ = part.pieces[piece].set(all.into());
        self.band.worked[0].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        self.band.worked[1].fetch_add(moments as u64, Relaxed);
        *next = (piece + 1) % part.pieces.len();
        if part.pieces.iter().all(|p| p.get().is_some()) {
            // It is all there now, and the file is not needed any more.
            (self.open[layer], self.files[layer]) = (None, None);
        }
    }

    fn fill(&mut self) {
        let band = self.band.clone();
        let now = band.played.load(Acquire);
        // What is heard first comes first. No piece is shorter than these steps.
        for moment in (now..now + AHEAD).step_by(PIECE as usize / 4) {
            for (layer, part) in band.parts.iter().enumerate().filter(|(_, p)| p.wanted.load(Acquire)) {
                let (piece, _) = part.find(moment);
                if part.pieces[piece].get().is_none() {
                    self.decode(layer, piece);
                }
            }
        }
        for (open, _) in self.open.iter_mut().zip(&band.parts).filter(|(_, p)| !p.wanted.load(Acquire)) {
            *open = None;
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
    let mut parts = Vec::new();
    for bytes in &files {
        let (head, long) = (open(bytes)?.ident_hdr, length(bytes)?);
        if head.audio_sample_rate != RATE || !matches!(head.audio_channels, 1 | 2) {
            return None;
        }
        parts.push(Part {
            channels: head.audio_channels.into(),
            long,
            pieces: (0..long.div_ceil(PIECE)).map(|_| OnceLock::new()).collect(),
            gain: AtomicU32::new(0),
            wanted: AtomicBool::new(false),
        });
    }
    let band = Arc::new(Band {
        parts,
        played: AtomicU64::new(0),
        gaps: AtomicU32::new(0),
        resting: AtomicBool::new(false),
        worked: Default::default(),
    });
    let open = files.iter().map(|_| None).collect();
    Some((band.clone(), Filler { band, files: files.into_iter().map(Some).collect(), open }))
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

/// Adds up what is there, in the sound thread.
pub struct Player {
    band: Arc<Band>,
    moment: u64,
    /// The sum of a few moments, and how many samples of it are used.
    sum: [[f32; 2]; LATCH],
    used: usize,
    /// The layers that were heard just now.
    heard: Vec<bool>,
    dry: bool,
}

impl Player {
    pub fn new(band: Arc<Band>) -> Self {
        let (moment, heard) = (band.played.load(Acquire), vec![false; band.parts.len()]);
        Self { band, moment, sum: [[0.0; 2]; LATCH], used: 2 * LATCH, heard, dry: false }
    }

    /// Adds up the next moments, or stays where it is when something is missing.
    fn go_on(&mut self) {
        let band = &*self.band;
        (self.sum, self.used) = ([[0.0; 2]; LATCH], 0);
        let mut dry = false;
        for (part, heard) in band.parts.iter().zip(&mut self.heard) {
            let gain = f32::from_bits(part.gain.load(Relaxed));
            let there = gain > 0.0 && part.is_there(self.moment);
            // Who has not come in yet comes in when it is ready.
            dry |= *heard && gain > 0.0 && !there;
            if there {
                part.add(self.moment, gain, &mut self.sum);
            }
            *heard = there || *heard && gain > 0.0;
        }
        if dry {
            self.sum = [[0.0; 2]; LATCH];
            if !self.dry {
                band.gaps.fetch_add(1, Relaxed);
            }
        } else {
            self.moment += LATCH as u64;
            band.played.store(self.moment, Release);
        }
        self.dry = dry;
    }
}

impl Iterator for Player {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.used >= 2 * LATCH {
            self.go_on();
        }
        self.used += 1;
        Some(self.sum[(self.used - 1) / 2][(self.used - 1) % 2])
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
        let (picture, mut heard) = (RATE as usize / 60, [false; 7]);
        let kept = |n: usize| band.parts[n].pieces.iter().filter(|p| p.get().is_some()).count();
        for p in 0..130 * 60 {
            let t = p as f32 / 60.0;
            // Somebody speaks for two seconds of each five.
            loudness(&band, &mut now, share(t), share(t + 0.5), t % 5.0 > 3.0, 1.0 / 60.0);
            if p % 6 == 0 && p % 120 >= 18 || p == 0 {
                filler.fill();
            }
            // The colour of the first stage, before the second tune is near.
            if t < 2.0 {
                assert!((0..7).filter(|n| kept(*n) > 0).count() <= 3, "it decodes what nobody hears");
            }
            for m in p * picture..(p + 1) * picture {
                if m % LATCH == 0 {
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
                // Half a step of 16 bit for each layer, as loud as it is, and what a sum of `f32` rounds.
                let near = gains.iter().sum::<f32>() * 0.5 / 32768.0 + 2e-7;
                assert!((0..2).all(|c| (got[c] - want[c]).abs() < near), "{t:.3} s: {got:?} {want:?} {near}");
            }
        }
        assert_eq!((band.gaps(), heard), (0, [true; 7]));
        // The two that nobody left are complete after two rounds, and nothing is decoded again.
        assert!([0, 1, 2].iter().all(|n| kept(*n) == band.parts[*n].pieces.len() && filler.files[*n].is_none()));
        assert_eq!(filler.open.iter().flatten().count(), filler.files.iter().flatten().count());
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
        let mut player = Player::new(band.clone());
        let mut play = |chunks: usize| {
            let loud = (0..chunks * 2 * LATCH).filter(|_| player.next().unwrap() != 0.0).count();
            (loud > 0, player.moment, band.gaps())
        };
        band.set(0, 0.5, true);
        assert_eq!(play(10), (false, 2200, 0), "it comes in when it is ready");
        filler.fill();
        let end = (2200 + AHEAD).next_multiple_of(PIECE) / LATCH as u64 * LATCH as u64;
        assert_eq!(play((end as usize - 2200) / LATCH), (true, end, 0));
        assert_eq!(play(50), (false, end, 1), "one gap, however long");
        filler.fill();
        assert_eq!(play(3), (true, end + 3 * LATCH as u64, 1), "it goes on where it was");
    }
}
