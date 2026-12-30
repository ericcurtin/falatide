// SPDX-License-Identifier: Apache-2.0
//! Sound in a third of the room and without any loss, for music that goes round. To unpack it is a tenth of the work of
//! decoding its file again. Each sample is told by how far it is from where the ones before it lead, which is a small
//! number, and a small number takes few bits (a Rice code).

/// So many samples share a number of bits.
const BLOCK: usize = 256;
/// Bits that tell this number, and the way to guess.
const HEAD: u32 = 5;
/// The most ones in a row. What is farther off is told in full.
const FAR: u32 = 24;
const FULL: u32 = 21;

#[derive(Default)]
struct Bits {
    all: Vec<u8>,
    now: u64,
    used: u32,
}

impl Bits {
    /// At most 32 bits.
    fn put(&mut self, value: u32, count: u32) {
        self.now |= u64::from(value) << self.used;
        self.used += count;
        while self.used >= 8 {
            self.all.push(self.now as u8);
            (self.now, self.used) = (self.now >> 8, self.used - 8);
        }
    }

    fn done(mut self) -> Box<[u8]> {
        if self.used > 0 {
            self.all.push(self.now as u8);
        }
        self.all.into()
    }
}

struct Reader<'a> {
    all: &'a [u8],
    at: usize,
    now: u64,
    left: u32,
}

impl Reader<'_> {
    /// At least 56 bits are there afterwards. After the end come zeros.
    fn fill(&mut self) {
        if let Some(eight) = self.all.get(self.at..).and_then(|rest| rest.first_chunk()) {
            // What does not fit in is read again next time, into the same place.
            self.now |= u64::from_le_bytes(*eight) << self.left;
            let whole = (63 - self.left) / 8;
            (self.at, self.left) = (self.at + whole as usize, self.left + whole * 8);
            return;
        }
        while self.left <= 56 {
            self.now |= u64::from(self.all.get(self.at).copied().unwrap_or(0)) << self.left;
            (self.at, self.left) = (self.at + 1, self.left + 8);
        }
    }

    /// Of what `fill` has brought.
    fn take(&mut self, count: u32) -> u32 {
        let value = (self.now & ((1 << count) - 1)) as u32;
        (self.now, self.left) = (self.now >> count, self.left - count);
        value
    }
}

/// Where the last three samples lead: nowhere, to the last one, along a line or along a curve.
fn guess(way: u32, last: [i32; 3]) -> i32 {
    match way {
        0 => 0,
        1 => last[0],
        2 => 2 * last[0] - last[1],
        _ => 3 * last[0] - 3 * last[1] + last[2],
    }
}

/// Small numbers of both signs as small numbers.
fn fold(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}

fn unfold(v: u32) -> i32 {
    (v >> 1) as i32 ^ -((v & 1) as i32)
}

/// How far each sample is from where the ones before it lead, in the way that brings the smallest sum.
fn far(all: &[i32]) -> (u32, Vec<u32>) {
    let mut sums = [0u64; 4];
    let mut last = [0; 3];
    for v in all {
        for (way, sum) in (0..).zip(&mut sums) {
            *sum += u64::from(fold(v - guess(way, last)));
        }
        last = [*v, last[0], last[1]];
    }
    let way = (0..4).min_by_key(|way| sums[*way as usize]).unwrap_or(0);
    let mut last = [0; 3];
    let one = |v: &i32| {
        let off = fold(v - guess(way, last));
        last = [*v, last[0], last[1]];
        off
    };
    (way, all.iter().map(one).collect())
}

/// Packs samples of one or two channels that take turns.
pub fn pack(samples: &[i16], channels: usize) -> Box<[u8]> {
    let mut bits = Bits::default();
    for c in 0..channels {
        // Of two channels the second is told by how it differs from the first.
        let one = |m: &[i16]| if c > 0 { i32::from(m[c]) - i32::from(m[0]) } else { i32::from(m[0]) };
        let all: Vec<i32> = samples.chunks_exact(channels).map(one).collect();
        let (way, off) = far(&all);
        bits.put(way, HEAD);
        for block in off.chunks(BLOCK) {
            let cost = |k: u32| {
                let one = |v: &u32| if v >> k < FAR { u64::from((v >> k) + 1 + k) } else { u64::from(FAR + FULL) };
                block.iter().map(one).sum::<u64>()
            };
            // The best one is near the size of a usual number.
            let usual = block.iter().map(|v| u64::from(*v)).sum::<u64>() / block.len() as u64;
            let near = usual.max(1).ilog2();
            let k = (near.saturating_sub(1)..=(near + 1).min(19)).min_by_key(|k| cost(*k)).unwrap_or(0);
            bits.put(k, HEAD);
            for v in block {
                if v >> k < FAR {
                    // Ones, a zero, and the rest.
                    bits.put((1 << (v >> k)) - 1, (v >> k) + 1);
                    bits.put(v & ((1 << k) - 1), k);
                } else {
                    bits.put((1 << FAR) - 1, FAR);
                    bits.put(*v, FULL);
                }
            }
        }
    }
    bits.done()
}

/// Unpacks as many samples as were packed. It asks for no memory, so that the sound itself can do it.
pub fn unpack(packed: &[u8], channels: usize, samples: &mut [i16]) {
    let mut bits = Reader { all: packed, at: 0, now: 0, left: 0 };
    for c in 0..channels {
        bits.fill();
        let (way, mut last, mut k) = (bits.take(HEAD), [0; 3], 0);
        for (m, both) in samples.chunks_exact_mut(channels).enumerate() {
            bits.fill();
            if m % BLOCK == 0 {
                k = bits.take(HEAD);
            }
            let ones = bits.now.trailing_ones().min(FAR);
            let off = if ones < FAR {
                bits.take(ones + 1);
                ones << k | bits.take(k)
            } else {
                bits.take(FAR);
                bits.take(FULL)
            };
            let v = unfold(off).wrapping_add(guess(way, last));
            last = [v, last[0], last[1]];
            both[c] = if c > 0 { v.wrapping_add(both[0].into()) } else { v } as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn again(samples: &[i16], channels: usize) -> usize {
        let (packed, mut all) = (pack(samples, channels), vec![0; samples.len()]);
        unpack(&packed, channels, &mut all);
        assert!(all == samples, "{} samples of {channels} channels", samples.len());
        packed.len()
    }

    #[test]
    fn nothing_is_lost() {
        let mut seed = 7_u32;
        let mut noise = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as i16
        };
        for channels in [1, 2] {
            for long in [0, 1, 2, 3, 255, 256, 257, 4096] {
                let n = long * channels;
                again(&vec![0; n], channels);
                again(&(0..n).map(|_| noise()).collect::<Vec<_>>(), channels);
                // As far from each other as they can be, in every order.
                for turn in 1..6 {
                    let far = |i: usize| if (i / turn).is_multiple_of(2) { i16::MIN } else { i16::MAX };
                    again(&(0..n).map(far).collect::<Vec<_>>(), channels);
                }
                // Quiet with a single crack.
                again(&(0..n).map(|i| if i == n / 2 { i16::MIN } else { noise() >> 13 }).collect::<Vec<_>>(), channels);
            }
            let tone = |i: usize| ((i / channels) as f32 * 0.03).sin() * 9000.0 + f32::from(noise() >> 11);
            let tone: Vec<i16> = (0..4096 * channels).map(tone).map(|v| v as i16).collect();
            assert!(again(&tone, channels) < tone.len(), "less than half of its room");
        }
    }
}
