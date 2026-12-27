// SPDX-License-Identifier: Apache-2.0
//! Painted boards on pegs, for words that nobody can put on a table. They are as large on the screen as the
//! longest word of the course needs.

use crate::{
    frame::OfTask,
    stage::{Here, Local},
    table::Prop,
    things::{Flies, Toys},
    touch::{Hangs, Nametag, Touchable, name},
    ui::{CORAL, Fonts, INK, PAPER},
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Width and height of a board, and how far it is from the foot of its peg to its middle: the ones behind
/// stand on longer pegs.
pub const SIZE: Vec2 = Vec2::new(0.72, 0.27);
pub const HIGH: [f32; 2] = [0.52, 0.21];
/// How far a board reaches from its spot to the side, and the highest one up.
pub const REACH: Vec2 = Vec2::new(0.38, 0.68);

/// The colours of the town: coral, teal, plum and blue. In the sun they are lighter than this.
pub const PAINT: [Color; 4] =
    [CORAL, Color::srgb(0.110, 0.640, 0.590), Color::srgb(0.48, 0.24, 0.43), Color::srgb(0.150, 0.300, 0.600)];

/// The colour of the letters on a board.
pub fn ink(n: usize) -> Color {
    if n % 4 < 2 { INK } else { PAPER }
}

/// Four boards in the colours of the town, each with a short and a long peg.
#[derive(Resource)]
pub struct Boards([[Handle<Mesh>; 2]; 4]);

impl FromWorld for Boards {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        Boards(PAINT.map(|c| HIGH.map(|h| meshes.add(board(c, h)))))
    }
}

impl Boards {
    pub fn mesh(&self, n: usize) -> Handle<Mesh> {
        self.0[n % 4][usize::from(n >= 2)].clone()
    }
}

/// Corners, colours and kinds of surface of a mesh as it grows.
#[derive(Default)]
struct Shape {
    at: Vec<[f32; 3]>,
    out: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
    faces: Vec<u32>,
}

impl Shape {
    fn add(&mut self, at: Vec3, out: Vec3, colour: LinearRgba, light: f32, open: f32) -> u32 {
        self.at.push(at.into());
        self.out.push(out.normalize_or_zero().into());
        self.colour.push([colour.red * light, colour.green * light, colour.blue * light, open]);
        self.at.len() as u32 - 1
    }

    /// Joins two rings of as many corners.
    fn ring(&mut self, a: u32, b: u32, n: u32) {
        for i in 0..n {
            let k = (i + 1) % n;
            self.faces.extend([a + i, a + k, b + i, a + k, b + k, b + i]);
        }
    }

    fn mesh(self) -> Mesh {
        // Painted wood.
        let kind = vec![[0.25, 0.0]; self.at.len()];
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.out)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, kind)
            .with_inserted_indices(Indices::U32(self.faces))
    }
}

/// A rounded outline, from the right counterclockwise.
fn outline(half: Vec2, round: f32) -> Vec<(Vec2, Vec2)> {
    const EACH: usize = 6;
    let corners = [Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0)];
    let mut out = Vec::new();
    for (n, c) in corners.into_iter().enumerate() {
        for i in 0..EACH {
            let turn = (n as f32 + i as f32 / (EACH - 1) as f32) * FRAC_PI_2;
            let way = Vec2::from_angle(turn);
            out.push((c * (half - round) + way * round, way));
        }
    }
    out
}

/// A painted board with worn, rounded edges, looking along Z, on a peg that stands on a round foot.
fn board(colour: Color, high: f32) -> Mesh {
    const DEEP: f32 = 0.020;
    const EDGE: f32 = 0.012;
    let paint = colour.to_linear();
    let wood = Color::srgb(0.72, 0.52, 0.33).to_linear();
    let mut s = Shape::default();
    let half = SIZE / 2.0;
    let line = outline(half, 0.075);
    let n = line.len() as u32;
    let up = Vec3::Y * high;
    // From the middle of the front over the edge to the back.
    let rings = [
        (0.024, DEEP, Vec3::Z, 0.0, paint, 1.0),
        (EDGE, DEEP, Vec3::Z, 0.15, paint, 0.92),
        (EDGE * 0.3, DEEP - EDGE * 0.3, Vec3::Z, 1.0, wood, 1.12),
        (0.0, DEEP - EDGE, Vec3::ZERO, 1.0, wood, 1.0),
        (0.0, -DEEP, Vec3::ZERO, 1.0, wood, 0.75),
    ];
    let first = rings.map(|(inside, z, ahead, side, c, light)| {
        let mut start = 0;
        for (i, (at, way)) in line.iter().enumerate() {
            let p = (*at - *way * inside).extend(z) + up;
            // Nobody paints evenly.
            let hand = 1.0 + (i as f32 * 1.9).sin() * 0.035;
            let k = s.add(p, ahead + way.extend(0.0) * side, c, light * hand, 1.0);
            if i == 0 {
                start = k;
            }
        }
        start
    });
    let middle = s.add(up + Vec3::Z * DEEP, Vec3::Z, paint, 1.05, 1.0);
    for i in 0..n {
        s.faces.extend([middle, first[0] + i, first[0] + (i + 1) % n]);
    }
    first.windows(2).for_each(|w| s.ring(w[1], w[0], n));
    // Peg and foot, turned on a lathe.
    let below = high - half.y + 0.03;
    let turned =
        [(0.105, 0.0, 0.7), (0.105, 0.018, 1.0), (0.075, 0.034, 1.1), (0.022, 0.040, 0.8), (0.018, below, 1.0)];
    const ROUND: u32 = 12;
    let mut last = None;
    for (wide, y, light) in turned {
        let mut start = 0;
        for i in 0..ROUND {
            let way = Vec2::from_angle(-(i as f32) / ROUND as f32 * TAU);
            let out = Vec3::new(way.x, if wide > 0.03 && y > 0.02 { 1.4 } else { 0.1 }, way.y);
            let k = s.add(
                Vec3::new(way.x * wide, y, way.y * wide - 0.004),
                out,
                wood,
                light,
                if y < 0.01 { 0.5 } else { 0.9 },
            );
            if i == 0 {
                start = k;
            }
        }
        if let Some(last) = last {
            s.ring(last, start, ROUND);
        }
        last = Some(start);
    }
    s.mesh()
}

/// Where four boards stand: two behind on longer pegs, and two in front.
pub fn spots(here: &Here) -> [Vec3; 4] {
    let middle = |a: usize| (here.slot(a) + here.slot(a + 3)) / 2.0;
    let (behind, front) = (middle(0), middle(4));
    let aside = Vec3::X * (SIZE.x / 2.0 + 0.03);
    [behind - aside, behind + aside, front - aside, front + aside]
}

/// Lies on the table and folds up where it stands, so that it never passes before a face.
pub fn grows(spot: Vec3, wait: f32) -> Flies {
    let to = Transform::from_translation(spot);
    let from = to.with_rotation(Quat::from_rotation_x(-1.5)).with_scale(Vec3::splat(0.7));
    Flies { wait, long: 0.32, high: 0.02, ..Flies::new(from, to) }
}

/// Turns once round where it stands.
pub fn turns_round(at: Transform) -> Flies {
    Flies { long: 0.45, high: 0.10, turns: 1.0, ..Flies::new(at, at) }
}

/// Falls on its back, foot first.
pub fn falls(at: Transform) -> Flies {
    let to = at.with_rotation(Quat::from_rotation_x(-1.45));
    Flies { long: 0.32, high: 0.02, ..Flies::new(at, to) }
}

impl Boards {
    /// Puts board `n` of four with a word on it to a spot, after a while.
    pub fn put<'a>(
        &self,
        commands: &'a mut Commands,
        toys: &Toys,
        fonts: &Fonts,
        n: usize,
        spot: Vec3,
        flight: Flies,
        text: &str,
    ) -> EntityCommands<'a> {
        let touch = Touchable { row: n / 2, half: SIZE / 2.0, up: HIGH[usize::from(n >= 2)], ..Touchable::new(n, 0.1) };
        let e = commands
            .spawn((
                (Local, OfTask, Prop, touch, flight),
                (Mesh3d(self.mesh(n)), MeshMaterial3d(toys.paint())),
                Transform::from_translation(spot),
                Visibility::default(),
            ))
            .with_child(toys.shadow())
            .id();
        name(commands, fonts, Nametag::on(e, &touch, Hangs::Inside), text, PAPER, ink(n));
        commands.entity(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_is_whole_and_looks_ahead() {
        let mesh = board(CORAL, HIGH[0]);
        let count = mesh.count_vertices();
        let Some(Indices::U32(faces)) = mesh.indices() else { panic!() };
        assert!(faces.len() / 3 < 450 && faces.iter().all(|i| (*i as usize) < count));
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        // The front is wound so that it is seen from the front.
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(at[faces[i] as usize]));
        assert!((b - a).cross(c - a).z > 0.0);
    }
}
