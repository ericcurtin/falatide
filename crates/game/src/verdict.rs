// SPDX-License-Identifier: Apache-2.0
//! Right and wrong have a sign too, for those who cannot tell green from red: a tick or a cross at the corner.

use crate::ui::{CORAL, INK, PAPER, SEA};
use bevy::prelude::*;

/// What became of it: right, wrong, or nothing yet.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Judged(pub Option<bool>);

/// Its colour tells what became of it.
#[derive(Component)]
#[require(Judged)]
pub struct ByColour;

/// How far the sign reaches over the corner that it hangs at.
pub const REACH: f32 = 9.0;

#[derive(Component)]
struct Sign;

pub struct VerdictPlugin;

impl Plugin for VerdictPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (read, show).chain().before(bevy::ui::UiSystems::Prepare));
    }
}

fn read(mut all: Query<(&BackgroundColor, &mut Judged), (With<ByColour>, Changed<BackgroundColor>)>) {
    for (back, mut judged) in &mut all {
        judged.set_if_neq(Judged(match back.0 {
            c if c == SEA => Some(true),
            c if c == CORAL => Some(false),
            _ => None,
        }));
    }
}

fn show(
    mut commands: Commands,
    all: Query<(Entity, &Judged, Option<&Children>), Changed<Judged>>,
    signs: Query<(), With<Sign>>,
) {
    for (e, judged, children) in &all {
        for old in children.into_iter().flatten().filter(|c| signs.contains(**c)) {
            commands.entity(*old).try_despawn();
        }
        if let Some(right) = judged.0 {
            commands.entity(e).with_children(|p| sign(p, right));
        }
    }
}

/// A tick or a cross, at the upper corner on the right.
pub fn sign(p: &mut ChildSpawnerCommands, right: bool) {
    let round = Node {
        position_type: PositionType::Absolute,
        top: px(-8),
        right: px(-8),
        width: px(21),
        height: px(21),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(10.5)),
        ..default()
    };
    p.spawn((Sign, BackgroundColor(PAPER), BorderColor::all(INK), round, ZIndex(2), Pickable::IGNORE))
        .with_children(|p| strokes(p, right));
}

/// A small tick in the corner of what is won, for those who cannot tell its ground from a grey one.
pub fn won(p: &mut ChildSpawnerCommands) {
    let corner = Node { position_type: PositionType::Absolute, top: px(4), right: px(4), width: px(17), ..default() };
    p.spawn((corner, ZIndex(1), Pickable::IGNORE)).with_children(|p| strokes(p, true));
}

/// A tick in the middle of a round sign, for what was meant.
pub fn tick(p: &mut ChildSpawnerCommands) {
    let middle =
        Node { position_type: PositionType::Absolute, top: px(2.5), left: px(2.5), width: px(17), ..default() };
    p.spawn((middle, UiTransform::from_scale(Vec2::splat(1.15)), Pickable::IGNORE)).with_children(|p| strokes(p, true));
}

fn strokes(p: &mut ChildSpawnerCommands, right: bool) {
    const WIDE: f32 = 2.6;
    // The middle of each stroke, how long it is and how it is turned.
    let all: [(f32, f32, f32, f32); 2] = if right {
        [(5.6, 10.0, 5.5, 45.0), (10.2, 8.2, 10.5, -50.0)]
    } else {
        [(8.5, 8.5, 11.0, 45.0), (8.5, 8.5, 11.0, -45.0)]
    };
    for (x, y, long, turn) in all {
        p.spawn((
            BackgroundColor(INK),
            UiTransform::from_rotation(Rot2::degrees(turn)),
            Node {
                position_type: PositionType::Absolute,
                left: px(x - long / 2.0),
                top: px(y - WIDE / 2.0),
                width: px(long),
                height: px(WIDE),
                border_radius: BorderRadius::all(px(1.3)),
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_judged_has_a_sign() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(PostUpdate, (read, show).chain());
        let e = app.world_mut().spawn((ByColour, BackgroundColor(PAPER))).id();
        let signs = |app: &mut App| app.world_mut().query_filtered::<(), With<Sign>>().iter(app.world()).count();
        app.update();
        assert_eq!(signs(&mut app), 0);
        for (colour, want) in [(CORAL, Some(false)), (SEA, Some(true)), (PAPER, None)] {
            app.world_mut().get_mut::<BackgroundColor>(e).unwrap().0 = colour;
            app.update();
            assert_eq!((app.world().get::<Judged>(e).unwrap().0, signs(&mut app)), (want, usize::from(want.is_some())));
        }
    }
}
