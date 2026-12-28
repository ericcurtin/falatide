// SPDX-License-Identifier: Apache-2.0
//! A table for things: the counter, stall or desk of a place, and at the harbour a raft.

use crate::{
    camera::Shot,
    frame::{Exercise, OfTask, Running, Scene, Step},
    insets::Insets,
    labels,
    person::tall,
    stage::{Here, RAFT, Rest, Sways},
    things::{Flies, Toys},
};
use bevy::prelude::*;
use falatide_core::content::Who;

/// The raft of the harbour, there for as long as a round.
#[derive(Component)]
struct Raft;

/// Leaves with a hop when the task is over.
#[derive(Component)]
pub struct Prop;

pub struct TablePlugin;

impl Plugin for TablePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(Scene::Round), |mut commands: Commands, all: Query<Entity, With<Raft>>| {
            all.iter().for_each(|e| commands.entity(e).try_despawn());
        })
        .add_systems(Update, (lay, clear).run_if(in_state(Scene::Round)));
    }
}

/// How high the raft swims.
const UP: f32 = RAFT - 0.055;

/// Lays the raft when an exercise first needs a table and there is none.
/// It dives while bottles or stones need the water.
fn lay(
    mut commands: Commands,
    time: Res<Time>,
    at: Res<State<Exercise>>,
    here: Res<Here>,
    toys: Toys,
    mut meshes: ResMut<Assets<Mesh>>,
    mut there: Query<(&mut Rest, &mut Visibility), With<Raft>>,
    mut up: Local<bool>,
) {
    let needed = matches!(at.get(), Exercise::Take | Exercise::Counter | Exercise::Odd | Exercise::Lookout);
    for (mut raft, mut seen) in &mut there {
        // Between tasks it stays where it is.
        *up = needed || *up && *at.get() == Exercise::None;
        let want = if *up { UP } else { -0.6 };
        let left = want - raft.0.translation.y;
        if left.abs() > 0.001 {
            raft.0.translation.y += left * (time.delta_secs() * 7.0).min(1.0);
        }
        // Nobody sees it down there.
        let deep = !*up && left.abs() < 0.05;
        seen.set_if_neq(if deep { Visibility::Hidden } else { Visibility::Inherited });
    }
    if !needed || !here.has_water() || !there.is_empty() {
        return;
    }
    let middle = Transform::from_xyz(0.0, UP, 1.56);
    // It rocks a little less than what a thing can bear.
    let raft = (Raft, Name::new("raft"), Visibility::default(), middle, Rest(middle), Sways::Float(0.004, 0.006, 0.9));
    let planks = (0..18).map(|i| {
        let (row, across) = (i / 3, i % 3);
        let own = (i as f32 * 2.3).sin();
        let shift = if row % 2 == 0 { 0.06 } else { -0.06 };
        Transform::from_xyz((across as f32 - 1.0) * 0.63 + shift, own * 0.004, (row as f32 - 2.5) * 0.245)
            .with_rotation(Quat::from_rotation_y(own * 0.012))
            .with_scale(Vec3::new(1.0, 1.3, 1.18))
    });
    if let Some(whole) = toys.joined(&meshes, "plank", planks) {
        commands.spawn((raft, Mesh3d(meshes.add(whole)), MeshMaterial3d(toys.paint())));
    }
}

/// Where up to eight things lie, in rows of three or four, each row in the middle.
pub fn places(here: &Here, count: usize) -> Vec<Vec3> {
    let row = |back: bool, n: usize| {
        let (a, b) = if back { (here.slot(0), here.slot(3)) } else { (here.slot(4), here.slot(7)) };
        let step = (b - a) / 3.0;
        let first = a + step * (4 - n) as f32 / 2.0;
        (0..n).map(move |i| first + step * i as f32).collect::<Vec<_>>()
    };
    let count = count.min(8);
    match count {
        0..=4 => row(false, count),
        _ => {
            let behind = row(true, count / 2).into_iter().map(|p| p + Vec3::Y * STEP);
            behind.chain(row(false, count - count / 2)).collect()
        }
    }
}

/// How steeply the player looks down on the table, so that it fills the middle of an upright screen.
pub const STEEP: [f32; 2] = [0.70, 0.52];

/// The same when Nuno is there: from far above, his cap hides his eyes.
pub const NUNO: f32 = 0.46;

/// The table with what lies on it, and the faces behind it, as large as the screen allows. Each of the spots
/// needs room to both sides and up.
pub fn shot(here: &Here, running: &Running, spots: &[Vec3], size: Vec2) -> [Shot; 2] {
    let screen = running.screen();
    let all = flatter(here, &running.roles.all(), (running.shape, running.free.top), spots, size, f32::MAX);
    if labels::aside(screen).is_none() {
        return all;
    }
    [past_buttons(all[1], screen, running.free, spots, size); 2]
}

/// On a wide screen the front of the table stands beside the buttons and the dots, and not behind them.
pub fn past_buttons(shot: Shot, screen: Vec2, free: Insets, spots: &[Vec3], size: Vec2) -> Shot {
    let shape = screen.x / screen.y;
    let keep = labels::buttons(screen, free);
    let on = |p: Vec3| shot.sees(p, shape).map(|s| Vec2::new(s.x + 1.0, 1.0 - s.y) / 2.0 * screen);
    let side = |k: f32| spots.iter().filter_map(move |s| on(*s + Vec3::X * size.x * k));
    // What stands there reaches a little lower than its place.
    let own = |p: Vec2| Rect::new(p.x, p.y - 4.0, screen.x, p.y + 12.0);
    let least = side(-1.0).map(|p| keep.past(own(p)) + 4.0).fold(0.0, f32::max);
    let most = side(1.0).map(|p| p.x).fold(0.0, f32::max);
    let need = if least > 4.0 { least.min(screen.x - free.right - 8.0 - most) } else { 0.0 };
    // Across the picture, whatever turns it. What is far away needs more of it.
    let right = shot.turn() * Vec3::X;
    let unit = spots.iter().filter_map(|s| Some(on(*s + right)?.x - on(*s)?.x)).min_by(f32::total_cmp);
    match unit {
        Some(unit) if need > 0.0 => Shot { at: shot.at - right * need / unit, ..shot },
        _ => shot,
    }
}

/// The same, but looking down no more steeply than `most`.
pub fn flatter(
    here: &Here,
    people: &[(bool, Who)],
    (shape, top): (f32, f32),
    spots: &[Vec3],
    size: Vec2,
    most: f32,
) -> [Shot; 2] {
    let wide = usize::from(shape > 1.2);
    let mut all: Vec<Vec3> = spots
        .iter()
        .flat_map(|s| // To the sides, up, and to the front, where its name is.
            [Vec3::X * -size.x, Vec3::X * size.x, Vec3::Y * size.y, Vec3::Z * 0.24].map(|aside| *s + aside))
        .collect();
    for (second, who) in people {
        let head = here.stand(*second, *who).translation + Vec3::Y * (tall(*who) + 0.04);
        all.extend([head - Vec3::X * 0.30, head + Vec3::X * 0.30]);
    }
    let own = here.shot("table")[wide];
    let steep = here.steepest().map_or(own.pitch.max(STEEP[wide]), |most| most.min(STEEP[wide]));
    let steep = if people.iter().any(|p| p.1 == Who::Nuno) { steep.min(NUNO) } else { steep };
    // The raft is far before the quay. Seen flatly on a wide screen they are closer together, and all of it is larger.
    let steep = if here.has_water() && wide == 1 { steep.min(0.38) } else { steep };
    [Shot { pitch: steep.min(most), yaw: 0.0, ..own }.fit(&all, shape, top); 2]
}

/// How large things are when there are only four.
pub const LARGE: f32 = 1.45;

/// Four larger places in two rows of two.
pub fn four(here: &Here) -> [Vec3; 4] {
    [(0, 3, 0.18, STEP, -0.02), (0, 3, 0.82, STEP, -0.02), (4, 7, 0.18, 0.0, 0.18), (4, 7, 0.82, 0.0, 0.18)]
        .map(|(a, b, k, up, deep)| here.slot(a).lerp(here.slot(b), k) + Vec3::new(0.0, up, deep))
}

/// All the places of the table on its top, for somebody who takes only those that suit.
pub fn eight(here: &Here) -> [Vec3; 8] {
    std::array::from_fn(|i| here.slot(i) + Vec3::Z * if i < 4 { -0.02 } else { 0.18 })
}

/// How much higher the row behind stands, as high as the piece `step`.
const STEP: f32 = 0.32;

/// A step for the row behind, so that nothing hides behind something else.
pub fn step(commands: &mut Commands, toys: &Toys, here: &Here) {
    let to = Transform::from_translation((here.slot(0) + here.slot(3)) / 2.0);
    toys.piece(commands, "step", to).insert((OfTask, Prop, Flies::down(to, 0.0)));
}

/// Once the outcome has been seen the things go, before the next ones come.
fn clear(
    mut commands: Commands,
    running: Res<Running>,
    all: Query<(Entity, &Transform), (With<OfTask>, With<Prop>, Without<Flies>)>,
) {
    const LEAVING: f32 = 0.3;
    if running.step != Step::Told || running.t < running.stays - LEAVING {
        return;
    }
    for (e, at) in &all {
        let to = Transform { scale: Vec3::splat(0.001), ..*at };
        commands.entity(e).insert(Flies { long: LEAVING * 0.8, high: 0.18, gone: true, ..Flies::new(*at, to) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_table_is_seen() {
        let here = Here::at("harbour");
        for shape in [0.44, 0.46, 1.6] {
            let spots: Vec<Vec3> = (0..8).map(|i| here.slot(i)).collect();
            let shot = flatter(&here, &[(false, Who::Marta)], (shape, 0.0), &spots, Vec2::new(0.2, 0.3), f32::MAX)[0];
            for i in 0..8 {
                let seen = shot.sees(here.slot(i), shape).unwrap();
                assert!(seen.x.abs() < 0.9 && seen.y > if shape > 1.2 { -0.9 } else { -0.7 }, "{shape} {i}: {seen}");
            }
        }
    }

    #[test]
    fn boards_stand_beside_the_buttons_of_a_phone_held_sideways() {
        let here = Here::at("market");
        let hole = Insets::new([59.0, 0.0, 59.0, 21.0]);
        for (wide, free) in [(693.0, Insets::default()), (867.0, Insets::default()), (844.0, hole)] {
            let (screen, spots) = (Vec2::new(wide, 390.0), crate::boards::spots(&here));
            let size = crate::boards::REACH;
            let people = [(false, Who::Teo), (true, Who::Lia)];
            let shot = flatter(&here, &people, (wide / 390.0, 0.0), &spots, size, f32::MAX)[1];
            let shot = past_buttons(shot, screen, free, &spots, size);
            for s in spots {
                let at = |x: f32| shot.sees(s + Vec3::X * x, wide / 390.0).map(|p| (p + 1.0) / 2.0 * screen).unwrap();
                let own = Vec2::new(at(-0.36).x, at(0.36).x);
                let low = 390.0 - at(0.0).y > 268.0;
                assert!(!low || own.x >= free.left + 24.0 + labels::THREE, "{wide}: {own}");
                assert!(own.y <= wide - free.right, "{wide}: {own}");
            }
        }
    }

    #[test]
    fn things_lie_apart_and_in_the_middle() {
        let here = Here::at("harbour");
        for n in 1..=8 {
            let all = places(&here, n);
            assert_eq!(all.len(), n);
            let middle = all.iter().sum::<Vec3>() / n as f32;
            assert!(middle.x.abs() < 0.12, "{n}: {middle}");
            for i in 0..n {
                assert!((0..i).all(|k| all[i].distance(all[k]) > 0.4), "{n}");
            }
        }
    }
}
