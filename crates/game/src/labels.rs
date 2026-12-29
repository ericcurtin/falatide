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
pub fn middle(screen: Vec2, keep: Keep) -> f32 {
    let half = screen.x / 2.0;
    if aside(screen).is_some() { half.max(keep.three.max.x + EDGE + widest(screen, keep) + GAP) } else { half }
}

/// The most a label is wide on this screen: two have room beside the buttons of a very narrow low one.
pub fn widest(screen: Vec2, keep: Keep) -> f32 {
    // With a little more, so that one can move aside for a bottle.
    let two = screen.x - keep.right() - 2.0 * EDGE - 2.0 * GAP - 16.0;
    if is_low(screen) { (two / 2.0).min(WIDEST) } else { WIDEST }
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

/// What stays free at the bottom of a round: the three buttons, and the row of dots below them, which is wider on a wide
/// screen.
#[derive(Clone, Copy, Debug)]
pub struct Keep {
    pub three: Rect,
    pub dots: Rect,
}

impl Keep {
    pub fn all(&self) -> [Rect; 2] {
        [self.three, self.dots]
    }

    pub fn contains(&self, at: Vec2) -> bool {
        self.all().iter().any(|k| k.contains(at))
    }

    pub fn hits(&self, own: Rect) -> bool {
        self.all().iter().any(|k| !k.intersect(own).is_empty())
    }

    /// How far to the right something has to go to be off them.
    pub fn past(&self, own: Rect) -> f32 {
        let hit = self.all().into_iter().filter(|k| !k.intersect(own).is_empty());
        hit.map(|k| k.max.x - own.min.x).fold(0.0, f32::max)
    }

    pub fn right(&self) -> f32 {
        self.three.max.x.max(self.dots.max.x)
    }
}

/// The buttons at the bottom of a round, which stay free.
pub fn buttons(screen: Vec2, free: Insets) -> Keep {
    let below = screen.y - free.bottom;
    if let Some(left) = aside(screen).map(|l| l + free.left) {
        let right = if is_low(screen) { free.left + crate::frame::LOW_END } else { left + crate::frame::DOTS };
        return Keep {
            three: Rect::new(left, below - 122.0, left + THREE + 4.0, below),
            dots: Rect::new(left, below - 50.0, right, below),
        };
    }
    let half = Vec2::new(104.0, 61.0);
    let all = Rect::from_center_half_size(Vec2::new(screen.x / 2.0, below - 61.0), half);
    Keep { three: all, dots: all }
}

/// Puts each label above its bottle. One that would reach into something above it goes below its bottle instead.
/// `bottles` and `sizes` belong together; the result has the same order. On a narrow screen each half is a column.
///
/// `last` is which of its places each label had before: it keeps it while there is room, for a bottle never lies still.
pub fn above(
    bottles: &[Rect],
    sizes: &[Vec2],
    keep: Keep,
    screen: Vec2,
    free: Insets,
    last: &mut [Option<usize>],
) -> Vec<Rect> {
    let edge = free.inside(screen, EDGE);
    let wide = aside(screen).is_some();
    let mut out: Vec<Rect> = Vec::new();
    // On a wide screen the columns are where the eye sees them, for a piece may turn it: each row has its own.
    let seen = screen.x >= 2.6 * WIDEST && !is_low(screen);
    let middle = |i: usize| match bottles.get(i ^ 1) {
        Some(o) if seen && o.center().x.is_finite() => (o.center().x + bottles[i].center().x) / 2.0,
        _ => middle(screen, keep),
    };
    let across = |i: usize, size: Vec2| {
        let (b, middle) = (&bottles[i], middle(i));
        let half = size.x / 2.0;
        let left = b.center().x < middle;
        let (from, to) = if left { (edge.min.x, middle - GAP) } else { (middle + GAP, edge.max.x) };
        b.center().x.clamp(from + half, (to - half).max(from + half)) - half
    };
    // From the back to the front: what is there already stays.
    let mut order: Vec<usize> = (0..bottles.len()).collect();
    order.sort_by(|a, b| bottles[*a].min.y.total_cmp(&bottles[*b].min.y));
    out.resize(bottles.len(), Rect::EMPTY);
    for (n, &i) in order.iter().enumerate() {
        let (b, size) = (&bottles[i], sizes[i]);
        let at = |top: f32| Rect::from_corners(Vec2::new(across(i, size), top), Vec2::new(across(i, size), top) + size);
        let free = |r: &Rect| {
            let hits = |o: &Rect| !r.inflate(1.0).intersect(*o).is_empty();
            !(keep.hits(r.inflate(1.0))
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
        // A wide screen has less height to spare, but water beside the bottle.
        let left = b.center().x < middle(i);
        let next = if left { b.min.x - GAP - size.x } else { b.max.x + GAP };
        let beside = [0.0, 16.0, 32.0, 48.0, 64.0].map(|up| {
            let next = Vec2::new(next, b.center().y - size.y / 2.0 - up);
            wide.then(|| Rect::from_corners(next, next + size))
        });
        let seen = |r: &Rect| edge.contains(r.min) && edge.contains(r.max);
        let others = beside.into_iter().chain([Some(down)]).map(|r| r.filter(seen));
        let all: Vec<Option<Rect>> = aside.into_iter().chain(others).map(|r| r.filter(free)).collect();
        let own = last[i].filter(|k| all[*k].is_some()).or_else(|| all.iter().position(Option::is_some));
        last[i] = own;
        out[i] = own.and_then(|k| all[k]).unwrap_or(up);
    }
    out
}

/// What is wrong with a picture: labels on bottles, on each other or beyond the edge, and anything on the buttons.
pub fn faults(bottles: &[Rect], labels: &[Rect], keep: Keep, screen: Vec2) -> Vec<String> {
    let mut out = Vec::new();
    let hits = |a: &Rect, b: &Rect| {
        let both = a.intersect(*b);
        !both.is_empty() && both.size().min_element() > 0.5
    };
    out.extend(
        bottles
            .iter()
            .enumerate()
            .filter(|(_, b)| keep.all().iter().any(|k| hits(b, k)))
            .map(|(k, _)| format!("bottle {k} on the buttons")),
    );
    for (i, l) in labels.iter().enumerate() {
        if keep.all().iter().any(|k| hits(l, k)) {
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

/// How wide a text is in one row of bold letters, rather a little too much.
pub fn long(text: &str, size: f32) -> f32 {
    /// Of a to z, in hundredths of the size.
    const WIDE: [u8; 26] =
        [59, 64, 57, 64, 58, 40, 60, 63, 28, 28, 60, 28, 95, 63, 61, 64, 64, 44, 54, 40, 62, 58, 87, 58, 60, 53];
    let one = |c: char| match c {
        'a'..='z' => WIDE[(c as u8 - b'a') as usize],
        'á' | 'à' | 'â' | 'ã' => WIDE[0],
        'ç' => WIDE[2],
        'é' | 'ê' => WIDE[4],
        'í' => 34,
        'ñ' => WIDE[13],
        'ó' | 'ô' | 'õ' => WIDE[14],
        'ú' | 'ü' => WIDE[20],
        ' ' => 22,
        '.' | ',' | '!' | '¡' | ':' | ';' | '\'' | '’' | '|' => 32,
        '-' | '(' | ')' => 46,
        'I' | 'J' => 60,
        'M' | 'W' => 99,
        _ => 74,
    };
    text.chars().map(|c| f32::from(one(c))).sum::<f32>() * size / 100.0 + 1.0
}

/// The rows of a label with so much room, and the size of its letters: each line in one row where it can be, with smaller
/// letters if need be, or else in two that are about as long. So the paper is never wider than its words.
pub fn rows(text: &str, room: f32) -> (String, f32) {
    let usual = letters(text);
    let fits = |text: &str, size: f32| text.lines().all(|l| long(l, size) <= room);
    let two = |size: f32| {
        let two = |l: &str| if long(l, size) > room { crate::arrival::halves(l) } else { l.to_string() };
        text.lines().map(two).collect::<Vec<_>>().join("\n")
    };
    let one = || text.to_string();
    let small = usual.min(18.0);
    let all = [(one(), usual), (one(), small), (two(usual), usual), (two(small), small), (one(), 15.0)];
    all.into_iter().find(|(rows, size)| fits(rows, *size)).unwrap_or_else(|| (two(15.0), 15.0))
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

    fn keep() -> Keep {
        buttons(SCREEN, Insets::default())
    }

    fn bottle(x: f32, y: f32) -> Rect {
        Rect::from_center_size(Vec2::new(x, y), Vec2::new(110.0, 60.0))
    }

    #[test]
    fn labels_stay_off_every_bottle() {
        let bottles = [bottle(100.0, 480.0), bottle(290.0, 540.0), bottle(100.0, 620.0), bottle(290.0, 690.0)];
        for size in [Vec2::new(60.0, 44.0), Vec2::new(WIDEST, 44.0), Vec2::new(WIDEST, 70.0)] {
            let labels = above(&bottles, &[size; 4], keep(), SCREEN, Insets::default(), &mut [None; 4]);
            assert_eq!(faults(&bottles, &labels, keep(), SCREEN), Vec::<String>::new());
            assert!(labels.iter().zip(&bottles).all(|(l, b)| l.max.y < b.min.y), "all above");
        }
    }

    #[test]
    fn a_label_without_room_above_goes_below() {
        let bottles = [bottle(100.0, 480.0), bottle(110.0, 560.0)];
        let labels = above(&bottles, &[Vec2::new(120.0, 44.0); 2], keep(), SCREEN, Insets::default(), &mut [None; 4]);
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
                    let labels = above(
                        &bottles,
                        &[size; 4],
                        buttons(screen, Insets::default()),
                        screen,
                        Insets::default(),
                        &mut [None; 4],
                    );
                    assert!(labels.iter().all(|r| r.min.min_element() >= 0.0 && r.max.y <= screen.y), "{labels:?}");
                }
            }
        }
    }

    #[test]
    fn on_a_wide_screen_the_middle_is_free() {
        let r = buttons(Vec2::new(1440.0, 900.0), Insets::default());
        assert!(r.right() < 1440.0 * 0.30 && r.three.max.y == 900.0, "{r:?}");
        assert_eq!(keep().three.center().x, SCREEN.x / 2.0);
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

    /// Measured with the font: words, how wide they are with 21, and in how many rows they stand on a low window and on
    /// a phone.
    #[test]
    fn a_label_is_no_wider_than_its_words() {
        for (text, wide) in [
            ("good morning", 142.8),
            ("good afternoon", 158.7),
            ("good night", 109.3),
            ("nice to meet you", 169.5),
            ("muito prazer", 131.9),
            ("buenas tardes", 147.6),
            ("see you later", 131.7),
        ] {
            let own = long(text, 21.0);
            assert!((wide..wide * 1.06).contains(&own), "{text}: {own}");
        }
        assert_eq!(rows("good morning", 136.0), ("good morning".into(), 18.0));
        assert_eq!(rows("good night", 136.0), ("good night".into(), 21.0));
        assert_eq!(rows("good morning", 148.0), ("good morning".into(), 21.0));
        assert_eq!(rows("nice to meet you", 136.0), ("nice to\nmeet you".into(), 21.0));
        assert_eq!(rows("good morning\nbom dia", 136.0), ("good morning\nbom dia".into(), 18.0));
        // Every word of the course, in each language, on the narrowest window and on a phone.
        for room in [136.0, WIDEST - 28.0] {
            for word in falatide_core::content::a1().words() {
                for lang in falatide_core::Lang::ALL {
                    let (all, size) = rows(word.text().get(lang), room);
                    assert!(all.lines().count() <= 2, "{all:?}");
                    assert!(all.lines().all(|l| long(l, size) <= room), "{all:?} {size} {room}");
                }
            }
        }
    }
}
