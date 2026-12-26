// SPDX-License-Identifier: Apache-2.0
//! How high a clip is spoken, measured from its sound.

use falatide_core::voice::RATE;

/// Samples a second after thinning out: two of three.
const SLOW: usize = RATE as usize / 3 * 2;

/// The median pitch in Hz over the loud parts of a clip, or `None` when nothing in it is clearly voiced.
pub fn median(pcm: &[i16]) -> Option<f32> {
    let two = |[a, b, c]: &[i16; 3]| [f32::from(*a), (f32::from(*b) + f32::from(*c)) / 2.0];
    let x: Vec<f32> = pcm.as_chunks::<3>().0.iter().flat_map(two).collect();
    let (long, step) = (SLOW / 10, SLOW / 40);
    let frames: Vec<&[f32]> = x.windows(long).step_by(step).collect();
    let top = frames.iter().map(|f| level(f)).fold(0.0, f32::max);
    let found = frames.into_iter().filter(|f| level(f) >= 0.2 * top).filter_map(|f| Some(lower(f, steady(f)?)));
    middle(found.collect())
}

pub fn middle(mut all: Vec<f32>) -> Option<f32> {
    all.sort_unstable_by(f32::total_cmp);
    let n = all.len();
    (n > 0).then(|| (all[(n - 1) / 2] + all[n / 2]) / 2.0)
}

fn level(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// The pitch by autocorrelation: the median over short windows, most of which must repeat clearly.
fn steady(frame: &[f32]) -> Option<f32> {
    // Six windows, of which five must do.
    let windows: Vec<&[f32]> = frame.windows(SLOW / 25).step_by(SLOW / 100).take(6).collect();
    let top = windows.iter().map(|w| level(w)).fold(0.0, f32::max);
    let found: Vec<f32> = windows.into_iter().filter(|w| level(w) >= 0.12 * top).filter_map(period).collect();
    if found.len() > 4 {
        middle(found)
    } else {
        None
    }
}

fn period(x: &[f32]) -> Option<f32> {
    let n = x.len();
    let mean = x.iter().sum::<f32>() / n as f32;
    let x: Vec<f32> = x.iter().map(|v| v - mean).collect();
    let all = x.iter().map(|v| v * v).sum::<f32>().max(1e-9);
    // A longer lag leaves fewer samples to compare, which is made up for.
    let like =
        |lag: usize| x.iter().zip(&x[lag..]).map(|(a, b)| a * b).sum::<f32>() / all * n as f32 / (n - lag) as f32;
    let (short, long) = (SLOW / 500, SLOW / 70);
    let r: Vec<f32> = (short - 1..=long + 1).map(like).collect();
    let best = r[1..r.len() - 1].iter().copied().fold(0.0, f32::max);
    if best < 0.6 {
        return None;
    }
    // The first of nearly equal peaks: later ones are the same period twice.
    let i = (1..r.len() - 1).find(|&i| r[i] >= 0.9 * best && r[i] >= r[i - 1] && r[i] >= r[i + 1])?;
    let bend = r[i - 1] - 2.0 * r[i] + r[i + 1];
    let shift = if bend < 0.0 { 0.5 * (r[i - 1] - r[i + 1]) / bend } else { 0.0 };
    Some(SLOW as f32 / ((short - 1 + i) as f32 + shift))
}

/// Halves a pitch that is an octave too high: then there are partials between those that belong to it.
fn lower(frame: &[f32], hz: f32) -> f32 {
    if hz <= 140.0 {
        return hz;
    }
    let n = frame.len() as f32;
    let bell = |i: usize| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n).cos();
    let frame: Vec<f32> = frame.iter().enumerate().map(|(i, v)| v * bell(i)).collect();
    let loudest = |times: &[f32]| times.iter().map(|t| partial(&frame, hz * t)).fold(0.0, f32::max);
    let (whole, half) = (loudest(&[1.0, 2.0, 3.0]), loudest(&[0.5, 1.5, 2.5]));
    let gaps = middle([0.75, 1.25, 1.75, 2.25].map(|t| partial(&frame, hz * t)).to_vec()).unwrap_or_default();
    if half > 0.12 * whole && half > 3.0 * gaps {
        hz / 2.0
    } else {
        hz
    }
}

/// How strong a frequency is, give or take 4 Hz, by Goertzel's method.
fn partial(x: &[f32], hz: f32) -> f32 {
    let strength = |d: f32| {
        let c = 2.0 * (std::f64::consts::TAU * f64::from(hz + d) / SLOW as f64).cos();
        let (a, b) = x.iter().fold((0.0, 0.0), |(a, b), v| (f64::from(*v) + c * a - b, a));
        (a * a + b * b - c * a * b).max(0.0).sqrt() as f32
    };
    [-4.0, -2.0, 0.0, 2.0, 4.0].map(strength).into_iter().fold(0.0, f32::max)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A second of a voice-like sound: partials that fade, as loud as `partials` says.
    pub fn hum(hz: f32, partials: &[f32]) -> Vec<i16> {
        (0..RATE)
            .map(|i| {
                let t = i as f32 / RATE as f32 * std::f32::consts::TAU * hz;
                let sum: f32 = partials.iter().enumerate().map(|(k, a)| a * (t * (k + 1) as f32).sin()).sum();
                (sum * 6000.0) as i16
            })
            .collect()
    }

    #[test]
    fn a_hum_has_its_pitch() {
        for hz in [90.0, 131.0, 168.0, 212.0, 300.0] {
            let got = median(&hum(hz, &[1.0, 0.6, 0.4, 0.2])).unwrap();
            assert!((got / hz - 1.0).abs() < 0.02, "{hz} Hz measured as {got}");
        }
    }

    #[test]
    fn a_loud_second_partial_is_not_taken_for_the_pitch() {
        let got = median(&hum(110.0, &[0.25, 1.0, 0.25, 0.7])).unwrap();
        assert!((got / 110.0 - 1.0).abs() < 0.02, "110 Hz measured as {got}");
    }

    #[test]
    fn silence_has_none() {
        assert_eq!(median(&vec![0; RATE as usize]), None);
        assert_eq!(median(&[]), None);
    }
}
