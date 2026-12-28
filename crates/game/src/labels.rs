// SPDX-License-Identifier: Apache-2.0
//! Where the labels of the bottles go: above their bottle, never on it, and never on another one.

use crate::{camera::on_screen, insets::Insets};
use bevy::prelude::*;

/// The most a label is wide, so that two fit side by side on a narrow phone.
pub const WIDEST: f32 = 176.0;
const GAP: f32 = 4.0;
pub const EDGE: f32 = 8.0;

/// Balls that fill the model of the bottle, from its base to its cork: where on the axis, and how big.
const BALLS: [(f32, f32); 4] = [(-0.18, 0.125), (0.0, 0.13), (0.17, 0.09), (0.35, 0.05)];
const AXIS: Vec3 = Vec3::new(0.512, 0.199, 0.836);

/// What a bottle covers of the screen, in pixels of the interface.
pub fn covers(place: &Transform, eye: (&Camera, &GlobalTransform), screen: Vec2, unit: f32) -> Option<Rect> {
    seen(place, eye.1.right().as_vec3(), |at| Some(on_screen(at, eye, screen)? / unit))
}

/// The same for any eye that has `side` at its right and sees a place where `on` says.
pub fn seen(place: &Transform, side: Vec3, on: impl Fn(Vec3) -> Option<Vec2>) -> Option<Rect> {
    let mut all: Option<Rect> = None;
    for (along, big) in BALLS {
        let at = place.transform_point(AXIS * along);
        let middle = on(at)?;
        let r = (on(at + side * big * place.scale.x)? - middle).length();
        let ball = Rect::from_center_half_size(middle, Vec2::splat(r));
        all = Some(all.map_or(ball, |a| a.union(ball)));
    }
    all
}

/// Where the two columns of labels meet: in the middle of a screen, or so far from the buttons of a phone held
/// sideways that the widest label has room beside them.
pub fn middle(screen: Vec2, keep: Rect) -> f32 {
    let half = screen.x / 2.0;
    if is_low(screen) { half.max(keep.max.x + EDGE + WIDEST + GAP) } else { half }
}

/// Whether this is a phone held sideways, or as low a window: it has no height to spare. In units of the interface.
pub fn is_low(screen: Vec2) -> bool {
    screen.y < 560.0 && screen.x > screen.y * 1.2
}

/// The left edge of the controls on a wide screen.
pub const LEFT: f32 = 24.0;

/// How far from the left edge the controls are on a wide screen. On an upright one they are in the middle.
pub fn aside(screen: Vec2) -> Option<f32> {
    (screen.x > screen.y * 1.2).then_some(LEFT)
}

/// How wide the three buttons are that stand over the dots.
pub const THREE: f32 = 208.0;

/// The buttons at the bottom of a round, which stay free.
pub fn buttons(screen: Vec2, free: Insets) -> Rect {
    let below = free.bottom;
    if let Some(left) = aside(screen).map(|l| l + free.left) {
        // As wide as the row of dots.
        let right = if is_low(screen) { free.left + crate::frame::LOW_END } else { left + 290.0 };
        return Rect::new(left, screen.y - below - 122.0, right, screen.y - below);
    }
    let half = Vec2::new(104.0, 61.0);
    Rect::from_center_half_size(Vec2::new(screen.x / 2.0, screen.y - below - 61.0), half)
}

/// Puts each label above its bottle. One that would reach into something above it goes below its bottle instead.
/// `bottles` and `sizes` belong together; the result has the same order. On a narrow screen each half is a column.
pub fn above(bottles: &[Rect], sizes: &[Vec2], keep: Rect, screen: Vec2, free: Insets) -> Vec<Rect> {
    let edge = free.inside(screen, EDGE);
    let mut out: Vec<Rect> = Vec::new();
    let middle = middle(screen, keep);
    let across = |b: &Rect, size: Vec2| {
        let half = size.x / 2.0;
        let (from, to) = match (screen.x < 2.6 * WIDEST || is_low(screen), b.center().x < middle) {
            (true, true) => (edge.min.x, middle - GAP),
            (true, false) => (middle + GAP, edge.max.x),
            _ => (edge.min.x, edge.max.x),
        };
        b.center().x.clamp(from + half, (to - half).max(from + half)) - half
    };
    // From the back to the front: what is there already stays.
    let mut order: Vec<usize> = (0..bottles.len()).collect();
    order.sort_by(|a, b| bottles[*a].min.y.total_cmp(&bottles[*b].min.y));
    out.resize(bottles.len(), Rect::EMPTY);
    for (n, &i) in order.iter().enumerate() {
        let (b, size) = (&bottles[i], sizes[i]);
        let at = |top: f32| Rect::from_corners(Vec2::new(across(b, size), top), Vec2::new(across(b, size), top) + size);
        let free = |r: &Rect| {
            let hits = |o: &Rect| !r.inflate(1.0).intersect(*o).is_empty();
            !(hits(&keep)
                || bottles.iter().enumerate().any(|(k, o)| k != i && hits(o))
                || order[..n].iter().any(|k| hits(&out[*k])))
        };
        let up = at((b.min.y - GAP - size.y).max(edge.min.y));
        let down = at(b.max.y + GAP);
        // A little to the side is better than below, where it could belong to the next bottle.
        let aside = [0.0, 12.0, -12.0, 26.0, -26.0, 40.0, -40.0].map(|x| {
            let r = Rect::from_corners(up.min + Vec2::X * x, up.max + Vec2::X * x);
            (r.min.x >= edge.min.x && r.max.x <= edge.max.x).then_some(r)
        });
        // Held sideways a phone has no height to spare, but water beside the bottle.
        let left = b.center().x < middle;
        let next = if left { b.min.x - GAP - size.x } else { b.max.x + GAP };
        let next = Vec2::new(next, b.center().y - size.y / 2.0);
        let beside = is_low(screen).then(|| Rect::from_corners(next, next + size));
        let seen = |r: &Rect| edge.contains(r.min) && edge.contains(r.max);
        let best = aside.into_iter().flatten().chain(beside.into_iter().chain([down]).filter(seen)).find(free);
        out[i] = best.unwrap_or(up);
    }
    out
}

/// What is wrong with a picture: labels on bottles, on each other or beyond the edge, and anything on the buttons.
pub fn faults(bottles: &[Rect], labels: &[Rect], keep: Rect, screen: Vec2) -> Vec<String> {
    let mut out = Vec::new();
    let hits = |a: &Rect, b: &Rect| {
        let both = a.intersect(*b);
        !both.is_empty() && both.size().min_element() > 0.5
    };
    out.extend(
        bottles.iter().enumerate().filter(|(_, b)| hits(b, &keep)).map(|(k, _)| format!("bottle {k} on the buttons")),
    );
    for (i, l) in labels.iter().enumerate() {
        if hits(l, &keep) {
            out.push(format!("label {i} on the buttons"));
        }
        out.extend(
            bottles.iter().enumerate().filter(|(_, b)| hits(l, b)).map(|(k, _)| format!("label {i} on bottle {k}")),
        );
        out.extend(
            labels[..i].iter().enumerate().filter(|(_, o)| hits(l, o)).map(|(k, _)| format!("label {i} on label {k}")),
        );
        if l.min.min_element() < 0.0 || l.max.x > screen.x || l.max.y > screen.y {
            out.push(format!("label {i} leaves the screen"));
        }
    }
    out
}

/// The size of letters at which the longest word of a text fits into a label.
pub fn letters(text: &str) -> f32 {
    let longest = text.split_whitespace().map(|w| w.chars().count()).max().unwrap_or(0);
    // Few sizes, see `warm.rs`.
    match longest {
        0..=13 => 21.0,
        14..=15 => 18.0,
        _ => 15.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Vec2 = Vec2::new(390.0, 845.0);

    fn keep() -> Rect {
        buttons(SCREEN, Insets::default())
    }

    fn bottle(x: f32, y: f32) -> Rect {
        Rect::from_center_size(Vec2::new(x, y), Vec2::new(110.0, 60.0))
    }

    #[test]
    fn labels_stay_off_every_bottle() {
        let bottles = [bottle(100.0, 480.0), bottle(290.0, 540.0), bottle(100.0, 620.0), bottle(290.0, 690.0)];
        for size in [Vec2::new(60.0, 44.0), Vec2::new(WIDEST, 44.0), Vec2::new(WIDEST, 70.0)] {
            let labels = above(&bottles, &[size; 4], keep(), SCREEN, Insets::default());
            assert_eq!(faults(&bottles, &labels, keep(), SCREEN), Vec::<String>::new());
            assert!(labels.iter().zip(&bottles).all(|(l, b)| l.max.y < b.min.y), "all above");
        }
    }

    #[test]
    fn a_label_without_room_above_goes_below() {
        let bottles = [bottle(100.0, 480.0), bottle(110.0, 560.0)];
        let labels = above(&bottles, &[Vec2::new(120.0, 44.0); 2], keep(), SCREEN, Insets::default());
        assert!(labels[1].min.y > bottles[1].max.y);
        assert!(faults(&bottles, &labels, keep(), SCREEN).is_empty());
    }

    #[test]
    fn a_label_never_hangs_over_the_edge_of_a_phone_held_sideways() {
        for screen in [Vec2::new(693.0, 390.0), Vec2::new(867.0, 390.0)] {
            let half = screen.x / 2.0;
            let small = |x: f32, y: f32| Rect::from_center_size(Vec2::new(half + x, y), Vec2::new(80.0, 30.0));
            for low in [320.0, 340.0, 355.0] {
                let bottles = [small(-50.0, 232.0), small(50.0, 232.0), small(-50.0, low - 6.0), small(50.0, low)];
                for size in [Vec2::new(100.0, 44.0), Vec2::new(WIDEST, 66.0)] {
                    let labels =
                        above(&bottles, &[size; 4], buttons(screen, Insets::default()), screen, Insets::default());
                    assert!(labels.iter().all(|r| r.min.min_element() >= 0.0 && r.max.y <= screen.y), "{labels:?}");
                }
            }
        }
    }

    #[test]
    fn on_a_wide_screen_the_middle_is_free() {
        let r = buttons(Vec2::new(1440.0, 900.0), Insets::default());
        assert!(r.max.x < 1440.0 * 0.25 && r.max.y == 900.0, "{r:?}");
        assert_eq!(keep().center().x, SCREEN.x / 2.0);
    }

    #[test]
    fn faults_are_found() {
        let b = [bottle(100.0, 400.0)];
        assert_eq!(faults(&b, &b, keep(), SCREEN).len(), 1);
        assert_eq!(faults(&[], &[Rect::new(-9.0, 0.0, 50.0, 20.0)], keep(), SCREEN).len(), 1);
    }

    #[test]
    fn long_words_get_smaller_letters() {
        assert_eq!(letters("la oficina de correos"), 21.0);
        assert!(letters("congratulations") < 19.0);
    }
}
