// SPDX-License-Identifier: Apache-2.0
//! Things in the world that can be touched, by finger, mouse or keys, and the names that hang on them.

use crate::{
    camera::{Eye, on_screen},
    frame::{OfTask, Running, Scene},
    insets::Insets,
    labels,
    things::{Bounce, Flies},
    ui::{Fonts, INK, PAPER, Tap, label, press},
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};

/// A thing with a number that can be touched while the player may act.
#[derive(Component, Clone, Copy, Debug)]
pub struct Touchable {
    pub n: usize,
    /// Half its height, and how far its middle is above its origin.
    pub half: f32,
    pub up: f32,
    /// Keys go from thing to thing in this order: row, then across.
    pub row: usize,
}

impl Touchable {
    /// Something that stands on its origin.
    pub fn new(n: usize, half: f32) -> Self {
        Touchable { n, half, up: half, row: 0 }
    }
}

/// A thing was touched.
#[derive(Event, Clone, Copy, Debug)]
pub struct Touched {
    pub n: usize,
    pub thing: Entity,
    pub at: Vec3,
}

/// A name that hangs over a thing, or is written on it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Nametag {
    pub on: Entity,
    pub half: f32,
    pub up: f32,
    /// In the middle of the thing and not above it.
    pub inside: bool,
}

impl Nametag {
    pub fn over(on: Entity, touch: &Touchable) -> Self {
        Nametag { on, half: touch.half, up: touch.up, inside: false }
    }

    /// Written on it.
    pub fn inside(self) -> Self {
        Nametag { inside: true, ..self }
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
fn covers(at: Vec3, half: f32, eye: (&Camera, &GlobalTransform), screen: Vec2, unit: f32) -> Option<Rect> {
    let middle = on_screen(at, eye, screen)?;
    let r = (on_screen(at + eye.1.right().as_vec3() * half, eye, screen)? - middle).length();
    Some(Rect::from_center_half_size(middle / unit, Vec2::splat(r / unit)))
}

/// The thing that a finger means: the one it is on, or the nearest within reach.
fn meant(all: &[(usize, Rect)], p: Vec2, reach: f32) -> Option<usize> {
    let far = |r: &Rect| (p - r.center()).length() / (r.half_size().x + reach);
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
            .filter_map(|(i, (_, t, at, _))| {
                Some((i, covers(at.translation() + Vec3::Y * t.up, t.half, eye, w.size(), ui.0)?))
            })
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

/// Hangs a name on a thing until the next task.
pub fn name(commands: &mut Commands, fonts: &Fonts, tag: Nametag, text: &str, back: Color, ink: Color) -> Entity {
    let size = if tag.inside { labels::letters(text) } else { labels::letters(text).min(18.0) };
    let mut e = commands.spawn((
        OfTask,
        tag,
        Pickable::IGNORE,
        UiTransform::default(),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            max_width: px(labels::WIDEST),
            padding: if tag.inside { UiRect::ZERO } else { UiRect::axes(px(12), px(6)) },
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        Visibility::Hidden,
    ));
    if !tag.inside {
        e.insert(crate::ui::paper(back));
    }
    e.with_child((label(text, &fonts.bold, size, ink), TextLayout::justify(Justify::Center)));
    e.id()
}

/// A plain name in ink on paper.
pub fn named(commands: &mut Commands, fonts: &Fonts, tag: Nametag, text: &str) -> Entity {
    name(commands, fonts, tag, text, PAPER, INK)
}

/// Names follow their things. Neighbours in a row do not cover each other.
fn hang(
    mut commands: Commands,
    ui: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    things: Query<&GlobalTransform>,
    mut tags: Query<(Entity, &Nametag, &ComputedNode, &mut UiTransform, &mut Visibility)>,
) {
    if tags.is_empty() {
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let screen = w.size() / ui.0;
    let mut there: Vec<(Entity, Rect, bool)> = Vec::new();
    for (e, tag, size, mut place, mut seen) in &mut tags {
        let Ok(at) = things.get(tag.on) else {
            commands.entity(e).despawn();
            continue;
        };
        let size = size.size() * size.inverse_scale_factor();
        let Some(r) = covers(at.translation() + Vec3::Y * tag.up, tag.half, eye, w.size(), ui.0) else { continue };
        if tag.inside && size.x > 1.0 {
            // What is written on a card stays on it.
            place.scale = Vec2::splat((r.width() * 1.1 / size.x).min(1.0));
        }
        let middle = if tag.inside { r.center() } else { Vec2::new(r.center().x, r.min.y - 3.0 - size.y / 2.0) };
        let edge = size / 2.0 + 6.0;
        let middle = middle.clamp(edge, (screen - edge).max(edge));
        there.push((e, Rect::from_center_size(middle, size), tag.inside));
        // Nothing is known about its size in the first frame.
        seen.set_if_neq(if size.x > 1.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
    apart(&mut there);
    for (e, r, _) in there {
        if let Ok((_, _, _, mut place, _)) = tags.get_mut(e) {
            place.translation = Val2::px(r.min.x, r.min.y);
        }
    }
}

/// Moves names that would cover each other up, the ones further away first.
fn apart(all: &mut [(Entity, Rect, bool)]) {
    all.sort_by(|a, b| b.1.max.y.total_cmp(&a.1.max.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    for i in 1..all.len() {
        if all[i].2 {
            continue;
        }
        for k in 0..i {
            let hit = all[i].1.inflate(1.5).intersect(all[k].1);
            if !hit.is_empty() && !all[k].2 {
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
    fn names_side_by_side_do_not_cover_each_other() {
        let mut world = World::new();
        let mut at = |x: f32, wide: f32| {
            (world.spawn_empty().id(), Rect::from_center_size(Vec2::new(x, 300.0), Vec2::new(wide, 32.0)), false)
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
