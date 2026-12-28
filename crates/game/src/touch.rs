// SPDX-License-Identifier: Apache-2.0
//! Things in the world that can be touched, by finger, mouse or keys, and the names that hang on them.

use crate::verdict::{ByColour, Judged, REACH};
use crate::{
    camera::{Eye, on_screen},
    frame::{OfTask, Running, Scene},
    insets::Insets,
    labels,
    person::{Person, tall},
    things::Flies,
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

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, touch.run_if(in_state(Scene::Round)))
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
        e.insert((crate::ui::paper(back), ByColour));
    }
    e.with_child((label(text, &fonts.bold, size, ink), TextLayout::justify(Justify::Center)));
    e.id()
}

/// How much more room a name needs for the tick or the cross at its corner.
fn reach(judged: Option<&Judged>) -> f32 {
    if judged.is_some_and(|j| j.0.is_some()) { REACH } else { 0.0 }
}

/// Names follow their things. Neighbours in a row do not cover each other.
fn hang(
    mut commands: Commands,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    things: Query<&GlobalTransform>,
    flights: Query<&Flies>,
    people: Query<(&Person, &GlobalTransform)>,
    mut tags: Query<(Entity, &Nametag, &ComputedNode, &mut UiTransform, &mut Visibility, Option<&Judged>)>,
) {
    if tags.is_empty() {
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let screen = w.size() / ui.0;
    let holes = insets.units(w, ui.0);
    let (keep, free) = (labels::buttons(screen, holes), holes.inside(screen, 6.0));
    // How large a thing will be once it is there.
    let scale = |e: Entity| flights.get(e).map_or(0.2, |f| f.to.scale.x.max(f.from.scale.x));
    let mut there: Vec<(Entity, Rect, Hangs)> = Vec::new();
    let mut own: Vec<(Entity, Rect)> = Vec::new();
    for (e, tag, size, mut place, mut seen, judged) in &mut tags {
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
        let middle = hung(tag.hangs, r, size);
        // Its sign belongs to it, and needs its place too.
        let sign = reach(judged);
        let (middle, size) = (middle + Vec2::new(sign, -sign) / 2.0, size + sign);
        // What is written on a board stays there. Its place is off holes and bars already.
        let free = if tag.hangs == Hangs::Inside { Insets::default().inside(screen, 6.0) } else { free };
        let least = free.min + size / 2.0;
        let middle = middle.clamp(least, (free.max - size / 2.0).max(least));
        there.push((e, Rect::from_center_size(middle, size), tag.hangs));
        own.push((e, r));
        // Nothing is known about its size in the first frame, and what is still on its way has no name.
        // A board shows its word once it stands, or words would lie over each other.
        let stands = tag.hangs != Hangs::Inside || !flights.contains(tag.on);
        let there = size.x > 1.0 && at.scale().x > 0.7 * scale(tag.on) && stands;
        seen.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
    }
    apart(&mut there);
    level(&mut there, keep, free);
    let faces: Vec<Rect> = people
        .iter()
        .filter_map(|(p, at)| {
            let head = at.translation() + Vec3::Y * (tall(p.who) - 0.33);
            covers(head, Vec2::new(0.21, 0.24), eye, w.size(), ui.0)
        })
        .collect();
    off_faces(&mut there, &faces, &own, free);
    off_buttons(&mut there, keep);
    for (e, r, hangs) in there {
        // Those further away were moved up.
        let down = if hangs == Hangs::Inside { 0.0 } else { (free.min.y - r.min.y).max(0.0) };
        if let Ok((_, _, _, mut place, _, judged)) = tags.get_mut(e) {
            place.translation = Val2::px(r.min.x, r.min.y + down + reach(judged));
        }
    }
}

/// The middle of a name of this size at its thing.
fn hung(hangs: Hangs, r: Rect, size: Vec2) -> Vec2 {
    match hangs {
        Hangs::Inside => r.center(),
        Hangs::Over => Vec2::new(r.center().x, r.min.y - 3.0 - size.y / 2.0),
        Hangs::Corner => r.max - size / 2.0,
        Hangs::Below => Vec2::new(r.center().x, r.max.y + 1.0 + size.y / 2.0),
    }
}

/// A name over its thing goes aside where the buttons are.
fn off_buttons(all: &mut [(Entity, Rect, Hangs)], keep: labels::Keep) {
    for (_, r, _) in all.iter_mut().filter(|a| a.2 == Hangs::Over && keep.hits(a.1)) {
        let aside = Vec2::X * (keep.past(*r) + 3.0);
        (r.min, r.max) = (r.min + aside, r.max + aside);
    }
}

/// Names below their things stay beside the buttons and off each other, and all of them on the screen. One that would
/// be too far from its thing lies on it instead.
fn level(all: &mut [(Entity, Rect, Hangs)], keep: labels::Keep, free: Rect) {
    const FAR: f32 = 96.0;
    const ROWS: f32 = 72.0;
    let shift = |r: &mut Rect, by: Vec2| (r.min, r.max) = (r.min + by, r.max + by);
    let below: Vec<usize> = (0..all.len()).filter(|n| all[*n].2 == Hangs::Below).collect();
    let home: Vec<f32> = all.iter().map(|a| a.1.center().x).collect();
    for _ in 0..16 {
        for (n, i) in below.iter().copied().enumerate() {
            let past = keep.past(all[i].1);
            if past > 0.0 {
                if all[i].1.center().x + past - home[i] < FAR {
                    shift(&mut all[i].1, Vec2::X * (past + 3.0));
                } else {
                    let up = all[i].1.max.y - keep.three.min.y + 3.0;
                    shift(&mut all[i].1, Vec2::NEG_Y * up);
                }
            }
            for k in below[..n].iter().copied() {
                let both = all[i].1.inflate(1.5).intersect(all[k].1);
                if both.is_empty() {
                    continue;
                }
                // Names of two rows go aside only where that is a small way, else the one behind goes up.
                let down = all[i].1.center().y - all[k].1.center().y;
                if down.abs() >= 20.0 && both.width() >= ROWS {
                    let behind = if down > 0.0 { k } else { i };
                    shift(&mut all[behind].1, Vec2::NEG_Y * both.height());
                    continue;
                }
                let way = (all[i].1.center().x - all[k].1.center().x).signum() * both.width() / 2.0;
                shift(&mut all[i].1, Vec2::X * way);
                shift(&mut all[k].1, Vec2::X * -way);
            }
        }
        for i in below.iter().copied() {
            let over = (all[i].1.max.x - free.max.x).max(0.0) - (free.min.x - all[i].1.min.x).max(0.0);
            shift(&mut all[i].1, Vec2::X * -over);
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
            if all[i].2 == Hangs::Below && all[k].2 == Hangs::Below && !both.is_empty() && both.width() < 72.0 {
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

/// A name that would cover a face goes below its thing, or to the side of the face, where it is nearest.
fn off_faces(all: &mut [(Entity, Rect, Hangs)], faces: &[Rect], things: &[(Entity, Rect)], edge: Rect) {
    let hits = |r: &Rect, o: &Rect| !r.inflate(1.5).intersect(*o).is_empty();
    for i in 0..all.len() {
        let (e, was, hangs) = all[i];
        if hangs != Hangs::Over || !faces.iter().any(|f| hits(&was, f)) {
            continue;
        }
        let Some(own) = things.iter().find(|t| t.0 == e).map(|t| t.1) else { continue };
        let at = |x: f32, y: f32| Rect::from_center_size(Vec2::new(x, y), was.size());
        let half = was.half_size();
        let below = at(was.center().x, own.max.y + 3.0 + half.y);
        let beside =
            faces.iter().flat_map(|f| [f.min.x - 3.0 - half.x, f.max.x + 3.0 + half.x].map(|x| at(x, was.center().y)));
        let level = [own.max.x + 3.0 + half.x, own.min.x - 3.0 - half.x].map(|x| at(x, own.center().y));
        let free = |r: &Rect| {
            let inside = r.min.x >= edge.min.x && r.max.x <= edge.max.x && r.max.y <= edge.max.y;
            let others = all.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, o)| &o.1);
            inside
                && !faces.iter().chain(others).any(|o| hits(r, o))
                && !things.iter().any(|t| t.0 != e && hits(r, &t.1))
        };
        let far = |r: &Rect| r.center().distance(was.center());
        let near = beside.filter(|r| free(r) && far(r) < 70.0).min_by(|a, b| far(a).total_cmp(&far(b)));
        // Where nothing is free it lies on its own thing, which one still knows by its name.
        let best = near.or_else(|| [below].into_iter().chain(level).find(free)).unwrap_or(below);
        all[i].1 = best;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Phones held sideways and the windows of computers, in units of the interface.
    const WIDE: [Vec2; 9] = [
        Vec2::new(611.0, 390.0),
        Vec2::new(693.0, 390.0),
        Vec2::new(867.0, 390.0),
        Vec2::new(921.0, 638.0),
        Vec2::new(1152.0, 602.0),
        Vec2::new(1229.0, 606.0),
        Vec2::new(1280.0, 700.0),
        Vec2::new(1280.0, 800.0),
        Vec2::new(1458.0, 820.0),
    ];

    /// Four things of the crab, and what lies on a counter: the longest names below them, in one or two rows.
    #[test]
    fn names_below_things_have_room_on_every_wide_screen() {
        use crate::{person, stage::Here, table};
        let e = World::new().spawn_empty().id();
        let mut bad = Vec::new();
        for screen in WIDE {
            let shape = screen.x / screen.y;
            let (keep, free) = (labels::buttons(screen, Insets::default()), Insets::default().inside(screen, 6.0));
            for here in ["harbour", "market"].map(Here::at) {
                let people = [(false, falatide_core::content::Who::Bruno), (true, falatide_core::content::Who::Lia)];
                for (spots, scale, size, named) in [
                    (table::four(&here).to_vec(), table::LARGE, Vec2::new(0.26, 0.36), vec![0, 1, 2, 3]),
                    (table::places(&here, 8), 1.0, Vec2::new(0.24, 0.40), vec![4, 5]),
                    (table::places(&here, 8), 1.0, Vec2::new(0.24, 0.40), vec![4, 7]),
                    (table::places(&here, 8), 1.0, Vec2::new(0.24, 0.40), vec![0, 1]),
                ] {
                    let shot = table::flatter(&here, &people, (shape, 0.0), &spots, size, f32::MAX)[1];
                    let shot = table::past_buttons(shot, screen, Insets::default(), &spots, size);
                    let on = |p: Vec3| shot.sees(p, shape).map(|s| Vec2::new(s.x + 1.0, 1.0 - s.y) / 2.0 * screen);
                    let rect = |at: Vec3, half: Vec2| {
                        let middle = on(at).unwrap();
                        let metre = on(at + shot.turn() * Vec3::X).unwrap().x - middle.x;
                        Rect::from_center_half_size(middle, half * metre)
                    };
                    let faces: Vec<Rect> = people
                        .iter()
                        .map(|(second, who)| {
                            let at = here.stand(*second, *who).translation + Vec3::Y * (person::tall(*who) - 0.33);
                            rect(at, Vec2::new(0.21, 0.24))
                        })
                        .collect();
                    for mix in 0..1 << named.len() {
                        let mut all: Vec<_> = named
                            .iter()
                            .enumerate()
                            .map(|(n, i)| {
                                let half = 0.15 * scale;
                                let r = rect(spots[*i] + Vec3::Y * half, Vec2::splat(half));
                                let size =
                                    Vec2::new(labels::WIDEST - 14.0, if mix >> n & 1 == 1 { 55.0 } else { 33.0 });
                                let least = free.min + size / 2.0;
                                let middle = hung(Hangs::Below, r, size).clamp(least, free.max - size / 2.0);
                                (e, Rect::from_center_size(middle, size), Hangs::Below)
                            })
                            .collect();
                        apart(&mut all);
                        level(&mut all, keep, free);
                        for (n, (_, r, _)) in all.iter().enumerate() {
                            let out = !(free.inflate(1.0).contains(r.min) && free.inflate(1.0).contains(r.max));
                            let on = all[..n].iter().any(|o| o.1.intersect(*r).size().min_element() > 2.0);
                            let face = faces.iter().any(|f| f.intersect(*r).size().min_element() > 2.0);
                            if out || on || face || keep.hits(*r) {
                                let what =
                                    [(out, "out"), (on, "on name"), (face, "on face"), (keep.hits(*r), "on buttons")];
                                let what: Vec<_> = what.iter().filter(|w| w.0).map(|w| w.1).collect();
                                bad.push(format!("{screen} {} {named:?} {mix}: {what:?} {r:?}", here.place));
                            }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad[..bad.len().min(24)].join("\n"));
    }

    #[test]
    fn a_name_over_its_thing_never_lies_on_the_buttons() {
        let e = World::new().spawn_empty().id();
        for screen in WIDE {
            let keep = labels::buttons(screen, Insets::default());
            for x in 0..12 {
                let at = Vec2::new(90.0 + x as f32 * 20.0, screen.y - 60.0);
                let mut all = [(e, Rect::from_center_size(at, Vec2::new(162.0, 67.0)), Hangs::Over)];
                off_buttons(&mut all, keep);
                assert!(!keep.hits(all[0].1) && all[0].1.max.x < screen.x, "{screen} {x}: {:?}", all[0].1);
            }
        }
    }

    #[test]
    fn a_name_never_covers_a_face() {
        let e = World::new().spawn_empty().id();
        let screen = Vec2::new(390.0, 845.0);
        let face = |x: f32| Rect::from_center_half_size(Vec2::new(x, 300.0), Vec2::new(30.0, 34.0));
        for x in [70.0, 120.0, 200.0, 260.0, 330.0] {
            for y in [330.0, 370.0, 420.0] {
                let thing = Rect::from_center_half_size(Vec2::new(x, y), Vec2::splat(24.0));
                for wide in [70.0, 150.0] {
                    let size = Vec2::new(wide, 52.0);
                    let at = Vec2::new(x, thing.min.y - 3.0 - 26.0).clamp(size / 2.0 + 6.0, screen);
                    let mut all = [(e, Rect::from_center_size(at, size), Hangs::Over)];
                    let faces = [face(120.0), face(230.0)];
                    off_faces(&mut all, &faces, &[(e, thing)], Insets::default().inside(screen, 6.0));
                    let own = all[0].1;
                    assert!(faces.iter().all(|f| own.intersect(*f).is_empty()), "{x} {y} {wide}: {own:?}");
                }
            }
        }
    }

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
