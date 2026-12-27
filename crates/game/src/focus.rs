// SPDX-License-Identifier: Apache-2.0
//! The whole game without a pointer. Tab goes from one thing that can be pressed to the next, and back with Shift. In a
//! round the arrows go through what belongs to the task. Enter or Space presses it. A ring shows where one is.

use crate::{
    camera::Eye,
    frame::Running,
    things::Flies,
    touch::Touchable,
    touch::Touched,
    ui::{INK, Moves, PAPER, Pressed, Tap},
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};

/// Where the keys are.
#[derive(Resource, Default)]
pub struct Focus {
    pub on: Option<Entity>,
    /// Where that was, in units of the interface. A page that is laid out anew keeps the place.
    at: Option<Rect>,
}

impl Focus {
    fn clear(&mut self) {
        (self.on, self.at) = (None, None);
    }
}

/// An answer or a part of one. The arrows go through these.
#[derive(Component)]
pub struct Item;

/// Has a key of its own on every keyboard, so nobody has to come by.
#[derive(Component)]
pub struct Passed;

#[derive(Component)]
struct Ring;

pub struct FocusPlugin;

impl Plugin for FocusPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Focus>()
            .add_systems(Startup, ring)
            .add_systems(PreUpdate, steer.after(Pressed).run_if(resource_exists::<Running>));
    }
}

fn ring(mut commands: Commands) {
    commands.spawn((
        Ring,
        Pickable::IGNORE,
        GlobalZIndex(45),
        Visibility::Hidden,
        BorderColor::all(INK),
        Outline::new(px(2), px(0), PAPER),
        Node {
            position_type: PositionType::Absolute,
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(16)),
            ..default()
        },
    ));
}

/// Something that can be pressed: what, where, and whether it belongs to the task.
#[derive(Clone, Copy, Debug)]
struct Spot {
    e: Entity,
    at: Rect,
    item: bool,
}

/// As one reads: row by row, and each from left to right.
fn in_order(mut all: Vec<Spot>) -> Vec<Spot> {
    all.sort_by(|a, b| a.at.center().y.total_cmp(&b.at.center().y));
    let mut rows: Vec<Vec<Spot>> = Vec::new();
    for s in all {
        match rows.last_mut() {
            Some(row) if s.at.center().y - row[0].at.center().y < 22.0 => row.push(s),
            _ => rows.push(vec![s]),
        }
    }
    rows.iter_mut().for_each(|r| r.sort_by(|a, b| a.at.center().x.total_cmp(&b.at.center().x)));
    rows.concat()
}

/// The next one from where the keys are, or from the nearest to where they were.
fn next(all: &[Spot], focus: &Focus, step: i32) -> Option<Spot> {
    if all.is_empty() {
        return None;
    }
    let count = all.len() as i32;
    let from = focus.on.and_then(|e| all.iter().position(|s| s.e == e));
    let far = |s: &Spot, r: Rect| s.at.center().distance_squared(r.center());
    let n = match (from, focus.at) {
        (Some(n), _) => (n as i32 + step).rem_euclid(count) as usize,
        (None, Some(r)) => (0..all.len()).min_by(|a, b| far(&all[*a], r).total_cmp(&far(&all[*b], r)))?,
        (None, None) => {
            if step > 0 {
                0
            } else {
                all.len() - 1
            }
        }
    };
    Some(all[n])
}

fn steer(
    mut commands: Commands,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    (mouse, touches): (Res<ButtonInput<MouseButton>>, Res<Touches>),
    (windows, ui): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>),
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    running: Res<Running>,
    mut focus: ResMut<Focus>,
    mut taps: Query<
        (Entity, &mut Tap, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, Option<&Moves>, Has<Item>),
        Without<Passed>,
    >,
    things: Query<(Entity, &Touchable, &GlobalTransform), Without<Flies>>,
    mut rings: Query<(&mut Node, &mut Visibility), With<Ring>>,
) {
    let (Ok(w), Ok((mut node, mut seen))) = (windows.single(), rings.single_mut()) else { return };
    let used = keys.get_just_pressed().next().is_some();
    if mouse.get_just_pressed().next().is_some() || touches.iter_just_pressed().next().is_some() {
        focus.clear();
    }
    if !used && focus.at.is_none() {
        seen.set_if_neq(Visibility::Hidden);
        return;
    }
    let unit = w.scale_factor() * ui.0;
    let mut all: Vec<Spot> = Vec::new();
    for (e, _, size, at, shown, moves, item) in &taps {
        let there = moves.is_none_or(|m| m.wait <= 0.0 && !m.leaving && m.t > 0.3);
        let own = at.transform_vector2(size.size()).abs();
        if there && shown.get() && own.min_element() > 12.0 {
            all.push(Spot { e, at: Rect::from_center_size(at.translation / unit, own / unit), item });
        }
    }
    if let (true, Ok(eye)) = (running.is_open(), eye.single()) {
        for (e, t, at) in &things {
            all.extend(t.covers(at, eye, w.size(), ui.0).map(|r| Spot { e, at: r, item: true }));
        }
    }
    let all = in_order(all);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let tab = i32::from(keys.just_pressed(KeyCode::Tab)) * if shift { -1 } else { 1 };
    let ahead = keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::ArrowDown]);
    let back = keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::ArrowUp]);
    let arrow = i32::from(ahead) - i32::from(back);
    // A page that was laid out anew has the same thing at the same place.
    if let (None, Some(was)) = (focus.on.filter(|e| all.iter().any(|s| s.e == *e)), focus.at) {
        focus.on = all.iter().find(|s| s.at.center().distance(was.center()) < 10.0).map(|s| s.e);
    }
    let go = match () {
        () if tab != 0 => next(&all, &focus, tab),
        () if arrow != 0 => next(&all.iter().copied().filter(|s| s.item).collect::<Vec<_>>(), &focus, arrow),
        () => None,
    };
    if let Some(s) = go {
        (focus.on, focus.at) = (Some(s.e), Some(s.at));
    }
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]);
    let shifts = [KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::Tab];
    let other = keys.get_just_pressed().any(|k| !shifts.contains(k));
    let on = focus.on.and_then(|e| all.iter().find(|s| s.e == e)).copied();
    match on {
        Some(s) if enter => {
            // Nothing else takes this key for the large button.
            for k in [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space] {
                keys.clear_just_pressed(k);
            }
            if let Ok((_, mut tap, ..)) = taps.get_mut(s.e) {
                tap.press();
            } else if let Ok((thing, t, at)) = things.get(s.e) {
                commands.trigger(Touched { n: t.n, thing, at: at.translation() });
            }
        }
        // Whoever types or takes a number is somewhere else.
        _ if other && arrow == 0 => focus.clear(),
        _ => {}
    }
    let Some(s) = on.filter(|_| focus.at.is_some()) else {
        seen.set_if_neq(Visibility::Hidden);
        return;
    };
    focus.at = Some(s.at);
    let r = s.at.inflate(3.0);
    let round = (r.height() / 2.0).min(28.0);
    let want = Node {
        left: px(r.min.x),
        top: px(r.min.y),
        width: px(r.width()),
        height: px(r.height()),
        border_radius: BorderRadius::all(px(round)),
        ..node.clone()
    };
    if *node != want {
        *node = want;
    }
    seen.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(n: u32, x: f32, y: f32, item: bool) -> Spot {
        let e = Entity::from_raw_u32(n).unwrap();
        Spot { e, at: Rect::from_center_size(Vec2::new(x, y), Vec2::splat(40.0)), item }
    }

    #[test]
    fn the_keys_go_as_one_reads() {
        let all = in_order(vec![
            spot(3, 50.0, 200.0, true),
            spot(2, 300.0, 12.0, false),
            spot(1, 50.0, 20.0, false),
            spot(4, 160.0, 206.0, true),
        ]);
        let names: Vec<u32> = all.iter().map(|s| s.e.index_u32()).collect();
        assert_eq!(names, [1, 2, 3, 4]);
        let mut focus = Focus::default();
        let mut way = vec![];
        for _ in 0..5 {
            let s = next(&all, &focus, 1).unwrap();
            (focus.on, focus.at) = (Some(s.e), Some(s.at));
            way.push(s.e.index_u32());
        }
        assert_eq!(way, [1, 2, 3, 4, 1]);
        assert_eq!(next(&all, &focus, -1).unwrap().e.index_u32(), 4);
        // The one that had the keys is gone: on from the nearest.
        focus.on = Some(Entity::from_raw_u32(9).unwrap());
        focus.at = Some(all[2].at);
        assert_eq!(next(&all, &focus, 1).unwrap().e.index_u32(), 3);
        assert!(next(&[], &focus, 1).is_none());
    }
}
