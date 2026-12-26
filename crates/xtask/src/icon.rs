// SPDX-License-Identifier: Apache-2.0
//! The app icon as code: a lighthouse whose beam opens into a speech bubble, over the tide. The mark
//! in the bubble is both a wave and a tilde. Everything comes from distances, so every size is sharp.

type P = (f32, f32);

fn segment(p: P, a: P, b: P) -> f32 {
    let (pa, ba) = ((p.0 - a.0, p.1 - a.1), (b.0 - a.0, b.1 - a.1));
    let h = ((pa.0 * ba.0 + pa.1 * ba.1) / (ba.0 * ba.0 + ba.1 * ba.1)).clamp(0.0, 1.0);
    (pa.0 - ba.0 * h).hypot(pa.1 - ba.1 * h)
}

/// Signed distance to a closed polygon.
fn polygon(p: P, points: &[P]) -> f32 {
    let (mut near, mut inside) = (f32::MAX, false);
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        near = near.min(segment(p, a, b));
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
    }
    if inside {
        -near
    } else {
        near
    }
}

fn rounded_box(p: P, centre: P, half: P, radius: f32) -> f32 {
    let q = ((p.0 - centre.0).abs() - half.0 + radius, (p.1 - centre.1).abs() - half.1 + radius);
    q.0.max(0.0).hypot(q.1.max(0.0)) + q.0.max(q.1).min(0.0) - radius
}

/// A union whose inner corners are filled.
fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

const NIGHT: [f32; 3] = [27.0, 35.0, 80.0];
const DUSK: [f32; 3] = [50.0, 62.0, 124.0];
const CORAL: [f32; 3] = [255.0, 107.0, 74.0];
const SUN: [f32; 3] = [255.0, 194.0, 71.0];
const SEA: [f32; 3] = [31.0, 166.0, 160.0];
const DEEP: [f32; 3] = [20.0, 122.0, 126.0];
const SAND: [f32; 3] = [251.0, 244.0, 230.0];

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    /// A rounded square on a clear background.
    Rounded,
    /// A full square, for iOS, which rounds it.
    Full,
    /// A full square whose art fits inside Android's round mask.
    Masked,
}

/// RGBA pixels.
pub fn draw(size: u32, shape: Shape) -> Vec<u8> {
    let px = 1.0 / size as f32;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    let zoom = match shape {
        Shape::Rounded => 1.0,
        Shape::Full => 1.02,
        Shape::Masked => 1.48,
    };
    // Below this size thin parts turn to mush, so they are left out and the rest grows.
    let small = size < 40;
    for y in 0..size {
        for x in 0..size {
            let p = ((x as f32 + 0.5) * px, (y as f32 + 0.5) * px);
            let cover = |d: f32| (0.5 - d / px).clamp(0.0, 1.0);
            let half = if small { 0.5 } else { 0.47 };
            let alpha = match shape {
                Shape::Rounded => cover(rounded_box(p, (0.5, 0.5), (half, half), 0.22)),
                _ => 1.0,
            };
            let a = ((p.0 - 0.5) * zoom + 0.5, (p.1 - 0.5) * zoom + 0.5);
            let c = art(a, px * zoom, small);
            out.extend(c.map(|v| v.round() as u8));
            out.push((alpha * 255.0).round() as u8);
        }
    }
    out
}

fn art(a: P, px: f32, small: bool) -> [f32; 3] {
    let cover = |d: f32| (0.5 - d / px).clamp(0.0, 1.0);
    let mut c = mix(NIGHT, DUSK, (a.1 - 0.1) / 0.8);

    // Lamp, beam and bubble are one shape of light.
    let lamp = (0.275, 0.365);
    let grow = if small { 0.02 } else { 0.0 };
    let bubble = rounded_box(a, (0.67, 0.32), (0.205, 0.165 + grow), 0.105);
    let beam = polygon(a, &[(lamp.0, lamp.1 - 0.01), (0.5, 0.29), (0.5, 0.385), (lamp.0, lamp.1 + 0.01)]);
    let light = blend(bubble, beam, 0.008);
    c = mix(c, SUN, cover(light));
    let (half, bold, high) = if small { (0.125, 0.034, 0.05) } else { (0.115, 0.025, 0.036) };
    let wave = (0..24)
        .map(|i| {
            let at = |i: i32| {
                let t = i as f32 / 24.0;
                (0.672 - half + 2.0 * half * t, 0.32 - high * (t * std::f32::consts::TAU).sin())
            };
            segment(a, at(i), at(i + 1))
        })
        .fold(1.0, f32::min);
    c = mix(c, NIGHT, cover(wave - bold));

    let wide = if small { 0.018 } else { 0.0 };
    let edge = |y: f32| 0.062 + wide + (y - 0.44) * 0.13;
    let tower = polygon(
        a,
        &[
            (lamp.0 - edge(0.44), 0.44),
            (lamp.0 + edge(0.44), 0.44),
            (lamp.0 + edge(0.95), 0.95),
            (lamp.0 - edge(0.95), 0.95),
        ],
    );
    c = mix(c, SAND, cover(tower));
    for (top, bottom) in if small { [(0.55, 0.68), (2.0, 2.1)] } else { [(0.515, 0.595), (0.675, 0.755)] } {
        // Slightly slanted bands make the tower look round.
        let tilt = (a.0 - lamp.0) * 0.25;
        let band = (top - a.1 - tilt).max(a.1 + tilt - bottom).max(tower);
        c = mix(c, CORAL, cover(band));
    }
    let room = rounded_box(a, (lamp.0, 0.375), (0.047 + wide, 0.06), 0.01);
    c = mix(c, SUN, cover(room));
    let gallery = rounded_box(a, (lamp.0, 0.438), (0.085 + wide, 0.017), 0.017);
    c = mix(c, SAND, cover(gallery));
    let roof = polygon(a, &[(lamp.0 - 0.072 - wide, 0.315), (lamp.0, 0.225), (lamp.0 + 0.072 + wide, 0.315)]) - 0.012;
    c = mix(c, CORAL, cover(roof));

    let tide = |level: f32, height: f32, shift: f32| level - height * ((a.0 + shift) * 15.0).sin() - a.1;
    if !small {
        c = mix(c, SAND, cover(tide(0.765, 0.018, 0.0)));
    }
    c = mix(c, SEA, cover(tide(if small { 0.78 } else { 0.787 }, 0.018, 0.0)));
    if !small {
        c = mix(c, DEEP, cover(tide(0.872, 0.014, 0.17)));
    }
    c
}
