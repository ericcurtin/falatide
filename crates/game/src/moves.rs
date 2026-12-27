// SPDX-License-Identifier: Apache-2.0
//! The ways of what drives, sails and flies once it is won. All of them begin where the thing stands, so that nothing
//! jumps when it wakes up.

use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// Round and round: an oval that begins ahead, and back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oval {
    /// Where the front of the model is, turned from +Z.
    pub front: f32,
    /// Metres to each side ahead and back, and half as wide across.
    pub long: f32,
    pub wide: f32,
    /// How much higher the far side is.
    pub rise: f32,
    /// Seconds for a round, less than nothing for one to the right.
    pub seconds: f32,
    /// How much it leans into the curve.
    pub lean: f32,
}

impl Oval {
    /// The way from home, and how it is turned, so many seconds after the start.
    pub fn at(&self, since: f32) -> (Vec3, Quat) {
        let (a, side) = (since * TAU / self.seconds.abs(), self.seconds.signum());
        let ahead = Vec3::new(self.front.sin(), 0.0, self.front.cos());
        let left = Vec3::new(self.front.cos(), 0.0, -self.front.sin());
        let up = Vec3::Y * self.rise * (1.0 - a.cos()) / 2.0;
        let way = ahead * self.long * a.sin() + left * self.wide * side * (1.0 - a.cos()) + up;
        let turn = Quat::from_rotation_y(side * f32::atan2(self.wide * a.sin(), self.long * a.cos()));
        // It leans while it flies, and not at once.
        let lean = self.lean * side * (since / 2.0).min(1.0);
        (way, turn * Quat::from_axis_angle(ahead, -lean))
    }
}

/// Rocks where it lies, around a line on the ground. All that lies in it has the same line and moves with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rocking {
    /// A point of the line, and how it is turned from +Z.
    pub at: Vec3,
    pub turn: f32,
    /// How far it leans, and how many seconds it needs to both sides.
    pub tilt: f32,
    pub seconds: f32,
}

/// The boat on the beach of the island. Its keel is the line.
pub const ASHORE: Rocking = Rocking { at: Vec3::new(2.85, 0.46, 1.05), turn: 0.62, tilt: 0.045, seconds: 5.0 };

impl Rocking {
    /// Where something is that stood at `home`, so many seconds after the start and with this much of its strength.
    pub fn of(&self, home: &Transform, since: f32, much: f32) -> Transform {
        let line = Vec3::new(self.turn.sin(), 0.0, self.turn.cos());
        let lean = Quat::from_axis_angle(line, (since * TAU / self.seconds).sin() * self.tilt * much);
        Transform {
            translation: self.at + lean * (home.translation - self.at),
            rotation: lean * home.rotation,
            scale: home.scale,
        }
    }
}

/// From 0 to 1 and back within a time that repeats: when it begins, how long it takes to come and to go, how long it stays.
fn now_and_then(since: f32, every: f32, begins: f32, comes: f32, stays: f32) -> f32 {
    let t = since.rem_euclid(every) - begins;
    let soft = |k: f32| 0.5 - 0.5 * (k.clamp(0.0, 1.0) * PI).cos();
    soft(t / comes).min(soft((2.0 * comes + stays - t) / comes))
}

/// How far a bird is bent down to the ground: two quick pecks, and then it only stands there.
pub fn pecks(since: f32) -> f32 {
    0.6 * now_and_then(since, 6.5, 2.0, 0.22, 0.05).max(now_and_then(since, 6.5, 2.75, 0.22, 0.05))
}

/// How far a head that grazes is lifted: it looks round for a while and goes on eating.
pub fn looks_up(since: f32) -> f32 {
    0.75 * now_and_then(since, 19.0, 4.0, 1.3, 4.0)
}

/// How much something that sleeps grows with its breath.
pub fn breath(since: f32) -> f32 {
    0.085 * (0.5 - 0.5 * (since * TAU / 4.2).cos())
}

/// Seconds that something on rails needs for the whole way, and waits at each end.
const RIDE: f32 = 7.0;
const STOP: f32 = 4.0;

/// Where something on rails is, and which way the rails go there: up and down, softly, and never turned round. It begins
/// at the end that is nearer to its home.
pub fn on_rails(path: &[Vec3], home: Vec3, since: f32) -> Option<(Vec3, Vec3)> {
    let (first, last) = (path.first()?, path.last()?);
    let from_end = home.distance(*last) < home.distance(*first);
    let t = since.rem_euclid(2.0 * (RIDE + STOP));
    let back = t >= RIDE + STOP;
    // A short stop comes first.
    let k = ((t - if back { RIDE + STOP } else { 0.0 } - STOP / 2.0) / RIDE).clamp(0.0, 1.0);
    let k = 0.5 - 0.5 * (k * PI).cos();
    let k = if back { 1.0 - k } else { k };
    along(path, if from_end { 1.0 - k } else { k })
}

/// Whether something on rails has just set off, so many seconds after its first start.
pub fn sets_off(since: f32, dt: f32) -> bool {
    let count = |t: f32| ((t - STOP / 2.0) / (RIDE + STOP)).floor();
    since >= STOP / 2.0 && count(since) > count(since - dt)
}

fn along(path: &[Vec3], share: f32) -> Option<(Vec3, Vec3)> {
    let whole: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = whole * share;
    let last = path.len().checked_sub(2)?;
    for (n, w) in path.windows(2).enumerate() {
        let long = w[0].distance(w[1]);
        if left <= long || n == last {
            // The slope changes a little at a time.
            let slope = |n: usize| (path[n + 1] - path[n]).normalize_or_zero();
            let k = (left / long.max(1e-6)).min(1.0);
            let next = if k > 0.5 { slope((n + 1).min(last)) } else { slope(n.saturating_sub(1)) };
            let ahead = slope(n).lerp(next, (k - 0.5).abs()).normalize_or_zero();
            return Some((w[0].lerp(w[1], k), ahead));
        }
        left -= long;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pieces,
        stage::{Here, PLACES, oval},
    };

    #[test]
    fn whatever_flies_or_sails_begins_at_home_and_looks_where_it_goes() {
        for name in ["gull-1", "gull-2", "sail"] {
            let o = oval(name).unwrap();
            let (way, turn) = o.at(0.0);
            assert!(way.length() < 1e-5 && turn.angle_between(Quat::IDENTITY) < 1e-4, "{name} jumps when it is won");
            let front = Vec3::new(o.front.sin(), 0.0, o.front.cos());
            for i in 0..2000 {
                let t = i as f32 * 0.05;
                let ((a, turn), (b, next)) = (o.at(t), o.at(t + 0.05));
                let step = Vec3::new(b.x - a.x, 0.0, b.z - a.z);
                assert!(a.distance(b) < 0.1 && turn.angle_between(next) < 0.06, "{name} jumps at {t}");
                let looks = turn * front;
                let looks = Vec3::new(looks.x, 0.0, looks.z).normalize();
                assert!(step.normalize().dot(looks) > 0.97, "{name} flies sideways at {t}");
            }
        }
    }

    #[test]
    fn what_is_alive_begins_at_rest_and_never_jumps() {
        for (name, of, most) in
            [("a bird", pecks as fn(f32) -> f32, 0.6), ("a sheep", looks_up, 0.75), ("a cat", breath, 0.085)]
        {
            let all: Vec<f32> = (0..6000).map(|i| of(i as f32 / 60.0)).collect();
            assert_eq!(all[0], 0.0, "{name}");
            assert!(all.iter().all(|v| (0.0..=most + 1e-4).contains(v)), "{name}");
            assert!(all.iter().any(|v| *v > most * 0.95), "{name} does something");
            assert!(all.windows(2).all(|w| (w[1] - w[0]).abs() < 0.08), "{name} jumps");
        }
        let rests = |of: fn(f32) -> f32| (0..5700).filter(|i| of(*i as f32 / 60.0) < 0.01).count();
        assert!(rests(pecks) > 4500 && rests(looks_up) > 3300, "most of the time nothing calls the eye");
    }

    #[test]
    fn the_sheep_sits_still_in_the_rocking_boat() {
        let (boat, sheep) = (Transform::from_xyz(2.85, 0.58, 1.05), Transform::from_xyz(2.8, 0.68, 1.0));
        assert_eq!(ASHORE.of(&boat, 0.0, 1.0), boat, "it begins where it stands");
        assert!(pieces::of("island").iter().any(|p| p.begins == ["boat", "sheep-8"]), "and both begin together");
        let seat = |b: &Transform, s: &Transform| b.to_matrix().inverse().transform_point3(s.translation);
        let mut most = 0.0_f32;
        for i in 0..600 {
            let [b, s] = [boat, sheep].map(|home| ASHORE.of(&home, i as f32 * 0.05, 1.0));
            assert!(seat(&b, &s).distance(seat(&boat, &sheep)) < 1e-5);
            assert!(b.translation.distance(boat.translation) < 0.01, "it stays on its keel");
            most = most.max(b.rotation.angle_between(Quat::IDENTITY));
        }
        assert!((0.03..0.06).contains(&most), "{most}");
    }

    #[test]
    fn the_tram_stays_on_its_rails_and_away_from_people() {
        let path = pieces::of("harbour").iter().find(|p| p.begins.contains(&"tram")).unwrap().path;
        let home = *path.last().unwrap();
        let here = Here::at("harbour");
        // Its nose is so far before its middle.
        const NOSE: f32 = 1.37;
        let (mut near, mut far) = (f32::MAX, f32::MIN);
        assert!(on_rails(path, home, 0.0).unwrap().0.distance(home) < 1e-4, "it begins at home");
        for i in 0..2000 {
            let t = i as f32 * 0.05;
            let ((a, slope), (b, next)) = (on_rails(path, home, t).unwrap(), on_rails(path, home, t + 0.05).unwrap());
            assert!(a.distance(b) < 0.06 && slope.angle_between(next) < 0.03, "it jumps at {t}");
            for second in [false, true] {
                let person = here.spot(second).translation;
                assert!(person.z - (a.z + NOSE) > 1.0, "it is too near to somebody at {t}");
            }
            (near, far) = (near.min(a.z), far.max(a.z));
        }
        assert!(far - near > 2.0, "one sees it drive");
    }

    #[test]
    fn it_sets_off_when_it_begins_to_move() {
        let path = [Vec3::ZERO, Vec3::X, Vec3::X * 3.0];
        let mut count = 0;
        for i in 1..2000 {
            let (t, dt) = (i as f32 * 0.05, 0.05);
            let at = |t| on_rails(&path, Vec3::ZERO, t).unwrap().0;
            if sets_off(t, dt) {
                count += 1;
                assert!(at(t).distance(at(t - 0.5)) < 0.02 && at(t).distance(at(t + 1.0)) > 0.05, "at {t}");
            }
        }
        assert_eq!(count, 9, "each way once");
    }

    #[test]
    fn everything_with_a_way_belongs_to_a_piece() {
        let all: Vec<_> = PLACES.iter().flat_map(|p| pieces::of(p)).flat_map(|p| p.begins).collect();
        for name in ["gull-1", "gull-2", "sail", "tram", "spray"] {
            assert!(all.iter().any(|n| **n == name), "{name}");
        }
    }
}
