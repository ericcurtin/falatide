// SPDX-License-Identifier: Apache-2.0
//! Measured on the models: where a lamp, a roof or somebody stands before a new piece, the eye goes a little around it.

use crate::{
    camera::{Shot, angle},
    stage::PLACES,
};
use bevy::prelude::*;

/// The number of the piece, 0 for an upright and 1 for a wide screen, and how the eye turns, looks down and goes back.
type Turn = (usize, usize, [f32; 3]);

const TURNS: [&[Turn]; PLACES.len()] = [
    // harbour
    &[
        (2, 0, [0.0, 0.1, 0.75]),
        (2, 1, [0.0, 0.1, 0.75]),
        (3, 1, [-0.4, 0.0, 1.0]),
        (5, 0, [0.0, 0.15, 1.0]),
        (5, 1, [0.0, 0.3, 1.0]),
        (14, 0, [0.4, 0.15, 1.0]),
        (14, 1, [0.4, 0.15, 1.0]),
        (17, 1, [0.4, 0.0, 1.0]),
        (18, 0, [-0.4, 0.0, 1.0]),
        (20, 0, [0.2, 0.0, 1.0]),
        (23, 0, [0.2, 0.15, 1.0]),
        (23, 1, [0.0, 0.1, 0.75]),
    ],
    // cafe
    &[
        (3, 0, [0.0, 0.3, 1.0]),
        (3, 1, [0.0, 0.15, 1.0]),
        (7, 0, [0.4, 0.0, 1.0]),
        (7, 1, [0.4, 0.0, 1.0]),
        (12, 0, [0.65, 0.1, 1.0]),
        (12, 1, [0.4, 0.0, 1.0]),
        (18, 0, [0.0, 0.1, 0.75]),
        (18, 1, [0.0, 0.1, 0.75]),
        (19, 1, [0.0, 0.15, 1.0]),
    ],
    // market
    &[
        (1, 0, [0.0, 0.15, 1.3]),
        (3, 1, [0.0, 0.1, 0.75]),
        (9, 0, [0.2, 0.15, 1.0]),
        (9, 1, [0.2, 0.15, 1.0]),
        (12, 0, [0.65, 0.1, 1.0]),
        (12, 1, [0.65, 0.1, 1.0]),
        (13, 0, [0.0, 0.3, 1.0]),
        (13, 1, [0.0, 0.3, 1.0]),
        (15, 0, [-0.65, 0.1, 1.0]),
        (20, 0, [-0.2, 0.0, 1.0]),
        (20, 1, [-0.4, 0.0, 1.0]),
        (21, 1, [-0.2, 0.0, 1.0]),
    ],
    // house
    &[
        (1, 1, [-0.2, 0.0, 1.0]),
        (3, 0, [0.0, 0.3, 1.0]),
        (4, 0, [0.0, 0.3, 1.0]),
        (4, 1, [0.0, 0.1, 0.75]),
        (6, 0, [0.0, 0.0, 0.75]),
        (6, 1, [-0.2, 0.0, 1.0]),
        (10, 0, [0.2, 0.15, 1.0]),
    ],
    // station
    &[
        (1, 0, [0.0, 0.15, 1.3]),
        (2, 0, [-0.2, 0.15, 1.0]),
        (3, 0, [0.0, 0.3, 1.0]),
        (3, 1, [0.0, 0.3, 1.0]),
        (5, 0, [0.2, 0.0, 1.0]),
        (6, 1, [0.0, 0.15, 1.0]),
        (8, 0, [-0.2, 0.0, 1.0]),
        (8, 1, [-0.2, 0.0, 1.0]),
        (9, 1, [0.2, 0.0, 1.0]),
        (12, 0, [0.0, 0.15, 1.0]),
        (12, 1, [0.0, 0.3, 1.0]),
        (14, 0, [0.0, 0.3, 1.0]),
        (14, 1, [0.0, 0.15, 1.0]),
        (15, 0, [0.65, 0.1, 1.0]),
        (15, 1, [0.4, 0.15, 1.0]),
        (17, 1, [0.0, 0.15, 1.0]),
        (19, 0, [-0.2, 0.0, 1.0]),
        (19, 1, [-0.2, 0.0, 1.0]),
        (21, 0, [0.0, 0.3, 1.0]),
        (23, 1, [0.0, 0.15, 1.0]),
    ],
    // school
    &[
        (1, 0, [0.0, 0.15, 1.3]),
        (3, 0, [0.0, 0.15, 1.0]),
        (3, 1, [0.2, 0.0, 1.0]),
        (4, 0, [-0.65, 0.1, 1.0]),
        (4, 1, [-0.65, 0.1, 1.0]),
        (6, 0, [-0.4, 0.15, 1.0]),
        (7, 0, [-0.2, 0.0, 1.0]),
        (9, 0, [-0.4, 0.0, 1.0]),
        (9, 1, [-0.4, 0.0, 1.0]),
        (10, 1, [-0.4, 0.0, 1.0]),
        (12, 0, [0.0, 0.3, 1.0]),
        (12, 1, [0.65, 0.1, 1.0]),
        (15, 0, [-0.2, 0.0, 1.0]),
        (21, 0, [0.2, 0.0, 1.0]),
        (21, 1, [0.0, 0.3, 1.0]),
    ],
    // townhall
    &[(4, 0, [0.0, 0.1, 0.75]), (7, 0, [-0.4, 0.0, 1.0]), (7, 1, [0.2, 0.0, 1.0])],
    // island
    &[
        (1, 0, [0.0, 0.15, 1.3]),
        (3, 0, [0.4, 0.0, 1.0]),
        (3, 1, [-0.65, 0.1, 1.0]),
        (4, 0, [0.65, 0.1, 1.0]),
        (4, 1, [0.65, 0.1, 1.0]),
        (6, 0, [0.0, 0.15, 1.0]),
        (6, 1, [0.0, 0.15, 1.0]),
        (8, 0, [0.65, 0.1, 1.0]),
        (8, 1, [-0.65, 0.1, 1.0]),
        (9, 1, [0.2, 0.15, 1.0]),
        (11, 0, [-0.4, 0.0, 1.0]),
        (11, 1, [-0.4, 0.0, 1.0]),
        (12, 0, [-0.2, 0.0, 1.0]),
        (12, 1, [-0.4, 0.0, 1.0]),
        (13, 1, [0.0, 0.1, 0.75]),
        (21, 0, [0.3, 0.1, 0.75]),
    ],
];

/// Nothing for most of them: no turn, and as far away as ever.
pub fn turn(place: &str, piece: usize, wide: usize) -> [f32; 3] {
    let all = PLACES.iter().position(|p| *p == place).map_or(&[][..], |p| TURNS[p]);
    all.iter().find(|t| (t.0, t.1) == (piece, wide)).map_or([0.0, 0.0, 1.0], |t| t.2)
}

/// A stretch of ground or water: how high it lies, and from where to where it goes to the side and towards the eye.
type Ground = (f32, [f32; 2], [f32; 2]);

/// As in the models, and a hand's breadth less, because the eye is never quite still. There is only air beyond.
const GROUNDS: [&[Ground]; PLACES.len()] = [
    // harbour
    &[(0.0, [-60.0, 60.0], [-100.0, 6.5])],
    // cafe
    &[(0.0, [-14.0, 14.0], [-13.7, 8.7])],
    // market
    &[(0.5, [-16.0, 4.4], [-7.1, 6.3]), (0.5, [0.6, 6.5], [-5.6, 6.3]), (0.0, [0.95, 60.0], [-100.0, 11.7])],
    // house
    &[(0.0, [-14.0, 14.0], [-12.0, 8.7])],
    // station
    &[(0.5, [-11.0, 11.0], [-9.3, 2.2]), (0.0, [-60.0, 60.0], [1.8, 13.7])],
    // school
    &[(0.5, [-16.0, 16.0], [-10.5, 6.5])],
    // townhall
    &[(0.0, [-14.0, 14.0], [-12.0, 8.7])],
    // island
    &[(0.0, [-107.0, 106.0], [-117.0, 103.0])],
];

/// The narrowest and the widest screens that see a shot for upright ones or one for wide ones.
const SCREENS: [[f32; 3]; 2] = [[0.40, 0.46, 0.76], [1.25, 1.6, 2.3]];

/// Whether somewhere at the edge of the screen the ground is over, before the eye or beside it.
pub fn shows_the_end(place: &str, shot: &Shot, wide: usize) -> bool {
    let Some(grounds) = PLACES.iter().position(|p| *p == place).map(|p| GROUNDS[p]) else { return false };
    let eye = shot.eye();
    let empty = |spot: Vec2, shape: f32| {
        let up = (angle(shape) / 2.0).tan();
        let line = shot.turn() * Vec3::new(spot.x * up * shape, spot.y * up, -1.0);
        // What lies behind the place is hidden by hills and houses, and above them is the sky.
        let hits = |g: &Ground| {
            let long = (g.0 - eye.y) / line.y;
            (line.y < 0.0 && long > 0.0).then(|| eye + line * long)
        };
        let near = grounds.iter().filter_map(|g| hits(g).map(|at| (g, at)));
        let mut over = false;
        for ((_, side, deep), at) in near {
            if at.z < deep[0] || (side[0]..=side[1]).contains(&at.x) && at.z <= deep[1] {
                return false;
            }
            over |= at.z > deep[1] || at.z > 0.0;
        }
        over
    };
    let edge =
        (0..=8).map(|n| n as f32 / 4.0 - 1.0).flat_map(|k| [Vec2::new(k, -1.0), Vec2::new(-1.0, k), Vec2::new(1.0, k)]);
    let edge: Vec<Vec2> = edge.collect();
    SCREENS[wide].iter().any(|shape| edge.iter().any(|spot| empty(*spot, *shape)))
}

/// How else the eye may look so that the world does not end in the picture: a little to the side, nearer, and flatter,
/// from what changes least to what changes most.
pub fn ways() -> impl Iterator<Item = [f32; 3]> {
    let sides = [0.0, 0.2, -0.2, 0.4, -0.4, 0.6, -0.6, 0.8, -0.8, 1.0, -1.0, 1.2, -1.2];
    sides.into_iter().flat_map(|side| {
        [1.0, 0.9, 0.8, 0.7, 0.6].into_iter().flat_map(move |near| (0..9).map(move |n| [side, near, n as f32 * 0.05]))
    })
}

/// No change at all.
pub const STILL: [f32; 3] = [0.0, 1.0, 0.0];

/// The lowest that an eye may be, in metres.
const LOW: f32 = 0.9;

/// Whether a shot changed in this way stays in the world: above the ground, and with ground wherever one looks down.
pub fn is_inside(place: &str, way: [f32; 3], shot: &Shot, wide: usize) -> bool {
    (way == STILL || shot.eye().y > LOW) && !shows_the_end(place, shot, wide)
}

/// The same shot, or the one most like it that stays in the world.
pub fn inside(place: &str, shot: Shot, wide: usize) -> Shot {
    let other = |[side, near, flat]: [f32; 3]| Shot {
        yaw: shot.yaw + side,
        pitch: shot.pitch - flat,
        away: shot.away * near,
        ..shot
    };
    ways().map(|w| (w, other(w))).find(|(w, s)| is_inside(place, *w, s, wide)).map_or(shot, |s| s.1)
}
