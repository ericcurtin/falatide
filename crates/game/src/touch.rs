// SPDX-License-Identifier: Apache-2.0
//! Things in the world that can be touched, by finger, mouse or keys, and the names that hang on them.

use crate::names::{self, Keeps, Named};
use crate::verdict::{self, ByColour, Judged, REACH};
use crate::{
    camera::{Eye, on_screen},
    frame::{Bubble, OfTask, Running, Scene, Step},
    insets::Insets,
    labels,
    person::{Person, tall},
    things::Flies,
    ui::{Fonts, PAPER, SEA, Tap, label, press},
};
use bevy::{platform::collections::HashMap, prelude::*, ui::UiScale, window::PrimaryWindow};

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
    /// Only a tick, at one of its corners.
    Tick,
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

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, touch.run_if(in_state(Scene::Round)))
            .add_systems(PostUpdate, hang.after(TransformSystems::Propagate).before(bevy::ui::UiSystems::Prepare));
    }
}

/// Few things fill the whole of their room.
pub const FILLS: f32 = 0.82;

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

pub fn touch(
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
) {
    if !running.is_open() || all.is_empty() {
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let mut order: Vec<_> = all.iter().collect();
    order.sort_by(|a, b| a.1.row.cmp(&b.1.row).then(a.2.translation().x.total_cmp(&b.2.translation().x)));
    let mut hit = None;
    let screen = w.size() / ui.0;
    let keep = labels::buttons(screen, insets.units(w, ui.0));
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
    let text = &if inside { text.to_string() } else { names::narrow(text) };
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
            padding: if inside { UiRect::ZERO } else { UiRect::axes(px(10), px(4)) },
            border: if inside { UiRect::ZERO } else { UiRect::all(px(2)) },
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        Visibility::Hidden,
    ));
    if !inside {
        // The light edge keeps it apart from a cloth or a thing of the same colour.
        e.insert((crate::ui::paper(back), BorderColor::all(PAPER), ByColour));
    }
    e.with_child((label(text, &fonts.bold, size, ink), TextLayout::justify(Justify::Center)));
    e.id()
}

/// A tick on a thing whose name is read elsewhere.
pub fn tick(commands: &mut Commands, on: Entity, touch: &Touchable) {
    let round = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: px(30),
        height: px(30),
        border: UiRect::all(px(4)),
        border_radius: BorderRadius::all(px(15)),
        ..default()
    };
    let look = (BackgroundColor(PAPER), BorderColor::all(SEA), UiTransform::default(), Visibility::Hidden);
    commands
        .spawn((OfTask, Nametag::on(on, touch, Hangs::Tick), round, look, Pickable::IGNORE))
        .with_children(verdict::tick);
}

/// How much more room a name needs for the tick or the cross at its corner.
fn reach(judged: Option<&Judged>) -> f32 {
    if judged.is_some_and(|j| j.0.is_some()) { REACH } else { 0.0 }
}

/// Names follow their things, and cover nothing that somebody has to see, read or touch.
fn hang(
    mut commands: Commands,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    places: Query<&GlobalTransform>,
    flights: Query<&Flies>,
    things: Query<(Entity, &Touchable, &GlobalTransform, Option<&Flies>), With<OfTask>>,
    people: Query<(&Person, &GlobalTransform)>,
    bubbles: Query<(&UiTransform, &ComputedNode), (With<Bubble>, Without<Nametag>)>,
    running: Res<Running>,
    mut tags: Query<(Entity, &Nametag, &ComputedNode, &mut UiTransform, &mut Visibility, Option<&Judged>)>,
    mut last: Local<HashMap<Entity, usize>>,
) {
    if tags.is_empty() {
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let screen = w.size() / ui.0;
    let holes = insets.units(w, ui.0);
    // How large a thing will be once it is there.
    let scale = |e: Entity| flights.get(e).map_or(0.2, |f| f.to.scale.x.max(f.from.scale.x));
    let (mut free, mut keeps): (Vec<Named>, Vec<Keeps>) = default();
    let mut there: Vec<(Entity, Rect)> = Vec::new();
    for (e, tag, size, mut place, mut seen, judged) in &mut tags {
        let Ok(at) = places.get(tag.on) else {
            commands.entity(e).despawn();
            continue;
        };
        let size = size.size() * size.inverse_scale_factor();
        let Some(own) = covers(at.translation() + Vec3::Y * tag.up, tag.half, eye, w.size(), ui.0) else { continue };
        if tag.hangs == Hangs::Inside && size.x > 1.0 {
            // What is written on a board stays on it.
            let k = (own.size() * Vec2::new(0.90, 0.84) / size).min_element().min(1.0);
            place.scale = Vec2::splat(k);
        }
        // Its sign belongs to it, and needs its place too.
        let size = size + reach(judged);
        match names::fixed(tag.hangs, own, size) {
            Some(middle) => {
                // What is written on a board stays there. Its place is off holes and bars already.
                let edge = if tag.hangs == Hangs::Inside { Insets::default() } else { holes }.inside(screen, 6.0);
                let least = edge.min + size / 2.0;
                let r = Rect::from_center_size(middle.clamp(least, (edge.max - size / 2.0).max(least)), size);
                there.push((e, r));
                keeps.push(Keeps { at: r, weight: names::NAME, of: Some(tag.on) });
            }
            None => free.push(Named { tag: e, on: tag.on, own, size, hangs: tag.hangs }),
        }
        // Nothing is known about its size in the first frame, and what is still on its way has no name.
        // A board shows its word once it stands, or words would lie over each other.
        let stands = tag.hangs != Hangs::Inside || !flights.contains(tag.on);
        let there = size.x > 1.0 && at.scale().x > 0.7 * scale(tag.on) && stands;
        seen.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
    }
    if !free.is_empty() {
        let faces = people.iter().filter_map(|(p, at)| {
            let head = at.translation() + Vec3::Y * (tall(p.who) - 0.33);
            covers(head, Vec2::new(0.21, 0.24), eye, w.size(), ui.0)
        });
        keeps.extend(faces.map(|at| Keeps { at, weight: names::FACE, of: None }));
        // What is still on its way counts where it will be.
        let things = things.iter().filter(|t| !t.3.is_some_and(|f| f.gone)).filter_map(|(e, t, at, flight)| {
            let at = flight.map_or(*at, |f| GlobalTransform::from(f.to));
            Some((e, Touchable { half: t.half * FILLS, ..*t }.covers(&at, eye, w.size(), ui.0)?))
        });
        let meant = |e: Entity| free.iter().any(|n| n.on == e && n.hangs == Hangs::Tick);
        let usual = if matches!(running.step, Step::Told | Step::Tip) { names::TOLD } else { names::THING };
        let weight = |e: Entity| if meant(e) { names::MEANT } else { usual };
        keeps.extend(things.map(|(e, at)| Keeps { at, weight: weight(e), of: Some(e) }));
        keeps.extend(bubbles.iter().filter_map(|(at, size)| {
            let (Val::Px(x), Val::Px(y)) = (at.translation.x, at.translation.y) else { return None };
            let size = size.size() * size.inverse_scale_factor();
            let at = Rect::from_corners(Vec2::new(x, y), Vec2::new(x, y) + size);
            (size.x > 1.0).then_some(Keeps { at, weight: names::BUBBLE, of: None })
        }));
        let buttons = labels::buttons(screen, holes).all();
        keeps.extend(buttons.map(|at| Keeps { at, weight: names::BUTTONS, of: None }));
        let spots = names::spread(&free, &keeps, holes.inside(screen, 6.0), &mut last);
        there.extend(free.iter().map(|n| n.tag).zip(spots));
    }
    for (e, r) in there {
        if let Ok((_, _, _, mut place, _, judged)) = tags.get_mut(e) {
            place.translation = Val2::px(r.min.x, r.min.y + reach(judged));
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
}
