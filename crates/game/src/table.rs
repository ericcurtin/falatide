// SPDX-License-Identifier: Apache-2.0
//! A table for things: the counter, stall or desk of a place, and at the harbour a raft.

use crate::{
    camera::Shot,
    frame::{Exercise, OfTask, Running, Scene, Step},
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

/// Lays the raft when an exercise first needs a table and there is none.
fn lay(mut commands: Commands, at: Res<State<Exercise>>, here: Res<Here>, toys: Toys, there: Query<(), With<Raft>>) {
    let needed = matches!(at.get(), Exercise::Take | Exercise::Counter | Exercise::Odd | Exercise::Lookout);
    if !needed || !here.has_water() || !there.is_empty() {
        return;
    }
    let middle = Transform::from_xyz(0.0, RAFT - 0.055, 1.56);
    // It rocks a little less than what a thing can bear.
    let raft = (Raft, Visibility::default(), middle, Rest(middle), Sways::Float(0.004, 0.006, 0.9));
    let raft = commands.spawn(raft).id();
    for i in 0..18 {
        let (row, across) = (i / 3, i % 3);
        let own = (i as f32 * 2.3).sin();
        let shift = if row % 2 == 0 { 0.06 } else { -0.06 };
        let at = Transform::from_xyz((across as f32 - 1.0) * 0.63 + shift, own * 0.004, (row as f32 - 2.5) * 0.245)
            .with_rotation(Quat::from_rotation_y(own * 0.012))
            .with_scale(Vec3::new(1.0, 1.3, 1.18));
        let plank = toys.piece(&mut commands, "plank", at).id();
        commands.entity(raft).add_child(plank);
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
        _ => [row(true, count / 2), row(false, count - count / 2)].concat(),
    }
}

/// How steeply the player looks down on the table, so that it fills the middle of an upright screen.
const STEEP: [f32; 2] = [0.70, 0.52];

/// The table with what lies on it, and the faces behind it, as large as the screen allows. Each of the spots
/// needs room to both sides and up.
pub fn shot(here: &Here, people: &[(bool, Who)], shape: f32, spots: &[Vec3], size: Vec2) -> [Shot; 2] {
    let wide = usize::from(shape > 1.2);
    let mut all: Vec<Vec3> = spots
        .iter()
        .flat_map(|s| [Vec3::X * -size.x, Vec3::X * size.x, Vec3::Y * size.y].map(|aside| *s + aside))
        .collect();
    for (second, who) in people {
        let head = here.spot(*second).translation + Vec3::Y * (tall(*who) + 0.04);
        all.extend([head - Vec3::X * 0.30, head + Vec3::X * 0.30]);
    }
    let own = here.shot("table")[wide];
    // Under a roof only the place itself knows from how high the faces can be seen.
    let steep = if here.is_roofed() { own.pitch } else { own.pitch.max(STEEP[wide]) };
    [Shot { pitch: steep, yaw: 0.0, ..own }.fit(&all, shape); 2]
}

/// How large things are when there are only four.
pub const LARGE: f32 = 1.45;

/// Four larger places in two rows of two.
pub fn four(here: &Here) -> [Vec3; 4] {
    [(0, 3, 0.18, -0.10), (0, 3, 0.82, -0.10), (4, 7, 0.18, 0.22), (4, 7, 0.82, 0.22)]
        .map(|(a, b, k, deep)| here.slot(a).lerp(here.slot(b), k) + Vec3::Z * deep)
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
            let shot = shot(&here, &[(false, Who::Marta)], shape, &spots, Vec2::new(0.2, 0.3))[0];
            for i in 0..8 {
                let seen = shot.sees(here.slot(i), shape).unwrap();
                assert!(seen.x.abs() < 0.9 && seen.y > -0.7, "{shape} {i}: {seen}");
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
