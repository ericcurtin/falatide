// SPDX-License-Identifier: Apache-2.0
//! Things in the world that can be touched, by finger, mouse or keys, and the names that hang on them.

use crate::{
    camera::{Eye, on_screen},
    frame::{OfTask, Running, Scene},
    insets::Insets,
    labels,
    things::{Bounce, Flies},
    ui::{Fonts, Tap, label, press},
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};

/// A thing with a number that can be touched while the player may act.
#[derive(Component, Clone, Copy, Debug)]
pub struct Touchable {
    pub n: usize,
    /// Half its width and height, and how far its middle is above its origin.
    pub half: Vec2,
    pub up: f32,
    /// The scale that these are measured at.
    pub scale: f32,
    /// Keys go from thing to thing in this order: row, then across.
    pub row: usize,
}

impl Touchable {
    /// Something that stands on its origin.
    pub fn new(n: usize, half: f32) -> Self {
        Touchable { n, half: Vec2::splat(half), up: half, scale: 1.0, row: 0 }
    }
}

impl Touchable {
    /// What it covers at this moment, on the way or in somebody's hands too.
    pub fn covers(
        &self,
        at: &GlobalTransform,
        eye: (&Camera, &GlobalTransform),
        screen: Vec2,
        unit: f32,
    ) -> Option<Rect> {
        let k = at.scale().x / self.scale;
        covers(at.translation() + Vec3::Y * self.up * k, self.half * k, eye, screen, unit)
    }
}

/// A thing was touched.
#[derive(Event, Clone, Copy, Debug)]
pub struct Touched {
    pub n: usize,
    pub thing: Entity,
    pub at: Vec3,
}

/// Where a name is on its thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hangs {
    Over,
    /// Written on it.
    Inside,
    /// At its feet.
    Below,
    /// Small, on its lower corner, such as a number.
    Corner,
}

/// A name that belongs to a thing.
#[derive(Component, Clone, Copy, Debug)]
pub struct Nametag {
    pub on: Entity,
    half: Vec2,
    up: f32,
    hangs: Hangs,
}

impl Nametag {
    pub fn on(on: Entity, touch: &Touchable, hangs: Hangs) -> Self {
        Nametag { on, half: touch.half, up: touch.up, hangs }
    }
}

/// The one that Space would touch.
#[derive(Resource, Default)]
struct Chosen(Option<usize>);

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chosen>()
            .add_systems(Update, touch.run_if(in_state(Scene::Round)))
            .add_systems(PostUpdate, hang.after(TransformSystems::Propagate).before(bevy::ui::UiSystems::Prepare));
    }
}

/// What a thing covers of the screen, in pixels of the interface.
pub fn covers(at: Vec3, half: Vec2, eye: (&Camera, &GlobalTransform), screen: Vec2, unit: f32) -> Option<Rect> {
    let middle = on_screen(at, eye, screen)?;
    let meter = (on_screen(at + eye.1.right().as_vec3() * 0.1, eye, screen)? - middle).length() * 10.0;
    Some(Rect::from_center_half_size(middle / unit, half * meter / unit))
}

/// The thing that a finger means: the one it is on, or the nearest within reach.
fn meant(all: &[(usize, Rect)], p: Vec2, reach: f32) -> Option<usize> {
    let far = |r: &Rect| ((p - r.center()).abs() / (r.half_size() + reach)).max_element();
    let near = all.iter().map(|(i, r)| (far(r), *i)).min_by(|a, b| a.0.total_cmp(&b.0))?;
    (near.0 <= 1.0).then_some(near.1)
}

fn touch(
    mut commands: Commands,
    running: Res<Running>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    all: Query<(Entity, &Touchable, &GlobalTransform, &Transform), Without<Flies>>,
    ui: Res<UiScale>,
    insets: Res<Insets>,
    taps: Query<&Tap>,
    mut chosen: ResMut<Chosen>,
) {
    if !running.is_open() || all.is_empty() {
        chosen.0 = None;
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let mut order: Vec<_> = all.iter().collect();
    order.sort_by(|a, b| a.1.row.cmp(&b.1.row).then(a.2.translation().x.total_cmp(&b.2.translation().x)));
    let mut hit = None;
    let screen = w.size() / ui.0;
    let keep = labels::buttons(screen, insets.bottom / w.scale_factor() / ui.0);
    if let Some(p) = press(w, &mouse, &touches).map(|p| p / ui.0)
        && !keep.contains(p)
        && !taps.iter().any(|t| t.hit)
    {
        let places: Vec<_> = order
            .iter()
            .enumerate()
            .filter_map(|(i, (_, t, at, _))| Some((i, t.covers(at, eye, w.size(), ui.0)?)))
            .collect();
        hit = meant(&places, p, 16.0);
    }
    const NUMBERS: [KeyCode; 8] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
    ];
    hit = hit.or_else(|| NUMBERS.iter().position(|k| keys.just_pressed(*k)).filter(|n| *n < order.len()));
    let count = order.len();
    let step = i32::from(keys.just_pressed(KeyCode::ArrowRight)) - i32::from(keys.just_pressed(KeyCode::ArrowLeft));
    if step != 0 {
        let now = chosen.0.map_or(if step > 0 { count - 1 } else { 0 }, |c| c.min(count - 1));
        let new = (now as i32 + step).rem_euclid(count as i32) as usize;
        chosen.0 = Some(new);
        commands.entity(order[new].0).insert(Bounce::new(order[new].3.scale, -0.35));
    }
    if keys.just_pressed(KeyCode::Space) {
        hit = hit.or(chosen.0);
    }
    if let Some((e, t, at, _)) = hit.and_then(|i| order.get(i)) {
        commands.trigger(Touched { n: t.n, thing: *e, at: at.translation() });
    }
}

/// Letters for a name beside its thing: long ones are small, so that they stay on one line and off their neighbours.
fn small(text: &str) -> f32 {
    let long = text.lines().map(|l| l.chars().count()).max().unwrap_or(0);
    if long > 10 { 15.0 } else { 18.0 }
}

/// Hangs a name on a thing until the next task.
pub fn name(commands: &mut Commands, fonts: &Fonts, tag: Nametag, text: &str, back: Color, ink: Color) -> Entity {
    let inside = tag.hangs == Hangs::Inside;
    let size = if inside { labels::letters(text) } else { small(text) };
    let mut e = commands.spawn((
        OfTask,
        tag,
        Pickable::IGNORE,
        UiTransform::default(),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            max_width: px(if inside { labels::WIDEST } else { labels::WIDEST - 14.0 }),
            padding: if inside { UiRect::ZERO } else { UiRect::axes(px(12), px(6)) },
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        Visibility::Hidden,
    ));
    if !inside {
        e.insert(crate::ui::paper(back));
    }
    e.with_child((label(text, &fonts.bold, size, ink), TextLayout::justify(Justify::Center)));
    e.id()
}

/// Names follow their things. Neighbours in a row do not cover each other.
fn hang(
    mut commands: Commands,
    ui: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    things: Query<&GlobalTransform>,
    flights: Query<&Flies>,
    mut tags: Query<(Entity, &Nametag, &ComputedNode, &mut UiTransform, &mut Visibility)>,
) {
    if tags.is_empty() {
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let screen = w.size() / ui.0;
    // How large a thing will be once it is there.
    let scale = |e: Entity| flights.get(e).map_or(0.2, |f| f.to.scale.x.max(f.from.scale.x));
    let mut there: Vec<(Entity, Rect, Hangs)> = Vec::new();
    for (e, tag, size, mut place, mut seen) in &mut tags {
        let Ok(at) = things.get(tag.on) else {
            commands.entity(e).despawn();
            continue;
        };
        let size = size.size() * size.inverse_scale_factor();
        let Some(r) = covers(at.translation() + Vec3::Y * tag.up, tag.half, eye, w.size(), ui.0) else { continue };
        if tag.hangs == Hangs::Inside && size.x > 1.0 {
            // What is written on a board stays on it.
            let k = (r.size() * Vec2::new(0.90, 0.84) / size).min_element().min(1.0);
            place.scale = Vec2::splat(k);
        }
        let middle = match tag.hangs {
            Hangs::Inside => r.center(),
            Hangs::Over => Vec2::new(r.center().x, r.min.y - 3.0 - size.y / 2.0),
            Hangs::Corner => r.max - size / 2.0,
            Hangs::Below => Vec2::new(r.center().x, r.max.y + 1.0 + size.y / 2.0),
        };
        let edge = size / 2.0 + 6.0;
        let middle = middle.clamp(edge, (screen - edge).max(edge));
        there.push((e, Rect::from_center_size(middle, size), tag.hangs));
        // Nothing is known about its size in the first frame, and what is still on its way has no name.
        // A board shows its word once it stands, or words would lie over each other.
        let stands = tag.hangs != Hangs::Inside || !flights.contains(tag.on);
        let there = size.x > 1.0 && at.scale().x > 0.7 * scale(tag.on) && stands;
        seen.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
    }
    apart(&mut there);
    for (e, r, _) in there {
        if let Ok((_, _, _, mut place, _)) = tags.get_mut(e) {
            place.translation = Val2::px(r.min.x, r.min.y);
        }
    }
}

/// Moves names over their things up where they would cover each other, the ones further away first, and names below
/// their things to the sides.
fn apart(all: &mut [(Entity, Rect, Hangs)]) {
    all.sort_by(|a, b| b.1.max.y.total_cmp(&a.1.max.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    for i in 1..all.len() {
        for k in 0..i {
            let both = all[i].1.inflate(1.0).intersect(all[k].1);
            if all[i].2 == Hangs::Below && all[k].2 == Hangs::Below && !both.is_empty() && both.width() < 24.0 {
                let aside = Vec2::X * (both.width() / 2.0) * (all[i].1.center().x - all[k].1.center().x).signum();
                for (n, way) in [(i, aside), (k, -aside)] {
                    all[n].1.min += way;
                    all[n].1.max += way;
                }
            }
        }
        if all[i].2 != Hangs::Over {
            continue;
        }
        for k in 0..i {
            let hit = all[i].1.inflate(1.5).intersect(all[k].1);
            if !hit.is_empty() && all[k].2 != Hangs::Inside {
                let up = all[i].1.max.y - all[k].1.min.y + 3.0;
                all[i].1.min.y -= up;
                all[i].1.max.y -= up;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_means_the_nearest_thing() {
        let at = |x: f32| Rect::from_center_half_size(Vec2::new(x, 100.0), Vec2::splat(25.0));
        let all = [(0, at(50.0)), (1, at(110.0)), (2, at(200.0))];
        assert_eq!(meant(&all, Vec2::new(82.0, 100.0), 16.0), Some(1));
        assert_eq!(meant(&all, Vec2::new(155.0, 100.0), 16.0), None);
        assert_eq!(meant(&all, Vec2::new(200.0, 138.0), 16.0), Some(2));
        assert_eq!(meant(&[], Vec2::ZERO, 16.0), None);
    }

    #[test]
    fn names_below_move_to_the_sides() {
        let mut world = World::new();
        let mut at = |x: f32| {
            (
                world.spawn_empty().id(),
                Rect::from_center_size(Vec2::new(x, 300.0), Vec2::new(150.0, 30.0)),
                Hangs::Below,
            )
        };
        let mut all = [at(100.0), at(240.0)];
        apart(&mut all);
        assert!(all[0].1.intersect(all[1].1).is_empty(), "{all:?}");
        assert_eq!((all[0].1.center().x + all[1].1.center().x) / 2.0, 170.0);
    }

    #[test]
    fn names_side_by_side_do_not_cover_each_other() {
        let mut world = World::new();
        let mut at = |x: f32, wide: f32| {
            (world.spawn_empty().id(), Rect::from_center_size(Vec2::new(x, 300.0), Vec2::new(wide, 32.0)), Hangs::Over)
        };
        let mut all = [at(60.0, 110.0), at(150.0, 120.0), at(240.0, 90.0), at(330.0, 100.0)];
        apart(&mut all);
        for i in 0..4 {
            for k in 0..i {
                assert!(all[i].1.intersect(all[k].1).is_empty(), "{i} {k} {all:?}");
            }
        }
    }
}
