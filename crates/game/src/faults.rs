// SPDX-License-Identifier: Apache-2.0
//! Looks at every picture like a strict reader: does anything cover a face, a word, a thing that can be taken
//! or a button? With `--long` rounds use the longest words, and what is wrong is counted and kept as a picture.

use crate::{
    args::Args,
    camera::Eye,
    focus::Passed,
    frame::{Bubble, OfTask, Running, Scene, Step},
    how::How,
    insets::Insets,
    labels,
    person::{Person, tall},
    things::Flies,
    touch::{FILLS, Nametag, Touchable, covers},
    ui::{FINGER, Moves, Tap},
};
use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    ui::UiScale,
    window::PrimaryWindow,
};

pub struct FaultsPlugin;

impl Plugin for FaultsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, ((look, crossed).run_if(in_state(Scene::Round)), reach));
    }
}

/// Something of the interface that covers what is behind it, by its kind.
#[derive(Component)]
pub struct Covers(pub &'static str);

/// Something on the screen, and the thing it belongs to.
#[derive(Clone, Debug)]
pub struct Part {
    pub what: &'static str,
    pub of: Option<Entity>,
    pub at: Rect,
}

/// Which kinds may not cover each other.
fn clash(a: &str, b: &str) -> bool {
    matches!(
        (a, b),
        ("name", "name" | "face" | "bubble" | "buttons" | "thing")
            | ("thing", "face" | "bubble" | "buttons")
            | ("bubble", "face" | "buttons" | "sheet")
            | ("choice" | "done" | "word", "button")
            | ("choice", "choice" | "face" | "bubble" | "word")
            | ("done", "face" | "bubble" | "word")
            | ("word", "word" | "face" | "bubble" | "buttons")
            | ("how", "face" | "name" | "thing" | "bubble" | "word" | "choice" | "done" | "sheet" | "keys" | "buttons")
            | ("sheet", "face" | "keys" | "buttons")
    )
}

fn faults(all: &[Part], free: Rect) -> Vec<String> {
    let mut out = Vec::new();
    for a in all {
        for b in all.iter().filter(|b| clash(a.what, b.what)) {
            let same = std::ptr::eq(a, b) || a.of.is_some() && a.of == b.of;
            // Each pair of names once.
            let twice = a.what == b.what && std::ptr::from_ref(a) > std::ptr::from_ref(b);
            let both = a.at.intersect(b.at);
            if !same && !twice && both.size().min_element() > 2.0 {
                out.push(format!("{} on {} by {:.0}x{:.0}", a.what, b.what, both.width(), both.height()));
            }
        }
        let edge = free.inflate(3.0);
        if !["face", "rings", "thing", "buttons", "way", "keys"].contains(&a.what)
            && (!edge.contains(a.at.min) || !edge.contains(a.at.max))
        {
            out.push(format!("{} leaves the screen", a.what));
        }
    }
    out
}

/// Everything on the screen that has to be seen or touched.
#[derive(SystemParam)]
pub struct Parts<'w, 's> {
    ui: Res<'w, UiScale>,
    insets: Res<'w, Insets>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    eye: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Eye>>,
    people: Query<'w, 's, (&'static Person, &'static GlobalTransform)>,
    things: Query<'w, 's, (Entity, &'static Touchable, &'static GlobalTransform), (With<OfTask>, Without<Flies>)>,
    names: Query<
        'w,
        's,
        (&'static Nametag, &'static ComputedNode, &'static UiTransform, &'static Visibility),
        Without<How>,
    >,
    bubbles: Query<'w, 's, (&'static UiTransform, &'static ComputedNode), With<Bubble>>,
    more: Query<
        'w,
        's,
        (Entity, &'static Covers, &'static ComputedNode, &'static UiGlobalTransform, &'static InheritedVisibility),
    >,
}

impl Parts<'_, '_> {
    /// Where something may stand on this screen, so far from its edges and off holes and bars.
    pub fn inside(&self, screen: Vec2, edge: f32) -> Rect {
        let free = self.windows.single().map_or_else(|_| Insets::default(), |w| self.insets.units(w, self.ui.0));
        free.inside(screen, edge)
    }

    /// All of it, and how large the screen is, in units of the interface.
    pub fn all(&self) -> Option<(Vec<Part>, Vec2)> {
        let (w, eye) = (self.windows.single().ok()?, self.eye.single().ok()?);
        let unit = self.ui.0;
        let screen = w.size() / unit;
        let mut all = Vec::new();
        let mut add = |what, of, at: Rect| all.push(Part { what, of, at });
        for (p, at) in &self.people {
            let face = at.translation() + Vec3::Y * (tall(p.who) - 0.36);
            covers(face, Vec2::new(0.19, 0.20), eye, w.size(), unit).into_iter().for_each(|r| add("face", None, r));
        }
        for (e, t, at) in &self.things {
            Touchable { half: t.half * FILLS, ..*t }
                .covers(at, eye, w.size(), unit)
                .into_iter()
                .for_each(|r| add("thing", Some(e), r));
        }
        for (n, size, at, shown) in self.names.iter().filter(|n| *n.3 != Visibility::Hidden) {
            let size = size.size() * size.inverse_scale_factor();
            let (Val::Px(x), Val::Px(y)) = (at.translation.x, at.translation.y) else { continue };
            if size.x > 1.0 && *shown != Visibility::Hidden {
                let own = Rect::from_corners(Vec2::new(x, y), Vec2::new(x, y) + size);
                add("name", Some(n.on), Rect::from_center_size(own.center(), size * at.scale));
            }
        }
        for (n, size) in &self.bubbles {
            if let (Val::Px(x), Val::Px(y)) = (n.translation.x, n.translation.y) {
                let size = size.size() * size.inverse_scale_factor();
                add("bubble", None, Rect::from_corners(Vec2::new(x, y), Vec2::new(x, y) + size));
            }
        }
        for (e, what, size, at, _) in self.more.iter().filter(|m| m.4.get()) {
            let size = at.transform_vector2(size.size());
            // What grows or goes is not there to be read.
            if size.min_element() > 20.0 {
                let unit = w.scale_factor() * unit;
                add(what.0, Some(e), Rect::from_center_size(at.translation / unit, size / unit));
            }
        }
        let keep = labels::buttons(screen, self.insets.units(w, unit));
        add("buttons", None, keep.three);
        if keep.dots != keep.three {
            add("buttons", None, keep.dots);
        }
        Some((all, screen))
    }
}

fn look(
    mut commands: Commands,
    args: Res<Args>,
    running: Res<Running>,
    parts: Parts,
    mut seen: Local<(usize, usize, usize)>,
    mut last: Local<Vec<String>>,
    mut bad: Local<usize>,
    (time, mut held): (Res<Time>, Local<(Vec<String>, f32)>),
) {
    let settled =
        (running.is_open() || matches!(running.step, Step::Told | Step::Tip | Step::Pause)) && running.t > 0.9;
    let coming = running.step == Step::Coming;
    // Who plays by itself keeps a picture of each grammar card.
    let looks = args.long || args.auto && args.out.is_some() && matches!(running.step, Step::Tip | Step::Pause);
    if !looks || !settled && !coming {
        return;
    }
    let Some((all, screen)) = parts.all() else { return };
    let mut now = faults(&all, parts.inside(screen, 0.0));
    // Much moves while a task comes, but the buttons are there already.
    now.retain(|f| !coming || f.contains(" on button by "));
    // What passes something on its way is no fault, only what stays there. People breathe, so sizes do not count.
    let kinds: Vec<String> = now.iter().map(|f| f.split(" by ").next().unwrap_or(f).to_string()).collect();
    held.1 = if held.0 == kinds { held.1 + time.delta_secs() } else { 0.0 };
    held.0 = kinds;
    let found = if held.1 > if coming { 0.15 } else { 0.6 } { now } else { vec![] };
    seen.0 += 1;
    seen.1 += usize::from(!found.is_empty());
    let key = running.at * 2
        + usize::from(running.step == Step::Told)
        + 1
        + if matches!(running.step, Step::Tip | Step::Pause) { 500 } else { 0 };
    // The first picture of each task and of each outcome, and the first one with a fault.
    let news = !found.is_empty() && *bad != key;
    if !found.is_empty() && *last != found {
        info!("faults: {:?} {key} {found:?}", running.exercise);
        last.clone_from(&found);
    }
    if seen.2 != key || news {
        seen.2 = key;
        if news {
            *bad = key;
        }
        let dir = args.out.as_deref().unwrap_or("shots");
        let mark = if found.is_empty() { "ok" } else { "bad" };
        let out = format!("{dir}/see-{key:03}-{mark}.png");
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(out));
        info!("faults: {} of {} pictures; {:?} {key} {found:?}", seen.1, seen.0, running.exercise);
    }
}

/// With `--long`: does something fly across a face on its way?
fn crossed(
    args: Res<Args>,
    time: Res<Time>,
    running: Res<Running>,
    ui: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    people: Query<(&Person, &GlobalTransform)>,
    things: Query<(Entity, &GlobalTransform), (With<OfTask>, Without<Node>)>,
    mut were: Local<std::collections::HashMap<Entity, (Vec3, f32)>>,
) {
    let (true, Ok(w), Ok(eye)) = (args.long, windows.single(), eye.single()) else { return };
    let from = eye.1.translation();
    let dt = time.delta_secs().max(1e-3);
    were.retain(|e, _| things.contains(*e));
    for (e, at) in &things {
        let at = at.translation();
        let (was, long) = were.get(&e).copied().unwrap_or((at, 0.0));
        let half = Vec2::splat(0.09);
        let own = covers(at, half, eye, w.size(), ui.0).filter(|_| was.distance(at) / dt > 0.3);
        let over = own.is_some_and(|own| {
            people.iter().any(|(p, stands)| {
                let face = stands.translation() + Vec3::Y * (tall(p.who) - 0.36);
                from.distance(at) < from.distance(face)
                    && covers(face, Vec2::new(0.15, 0.17), eye, w.size(), ui.0)
                        .is_some_and(|f| f.intersect(own).size().min_element() > 4.0)
            })
        });
        let now = if over { long + dt } else { long };
        if long == 0.0 && over {
            info!("flight: {:?} {:?} {:.1}: something crosses a face", running.exercise, running.step, running.t);
        }
        were.insert(e, (at, now));
    }
}

/// With `--long` on every page: is each button in the picture and large enough for a finger, and does no card leave it?
fn reach(
    args: Res<Args>,
    time: Res<Time>,
    scene: Res<State<Scene>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    taps: Query<
        (Entity, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, Option<&Moves>, Has<Tap>, Has<Passed>),
        Or<(With<Tap>, With<BoxShadow>)>,
    >,
    children: Query<&Children>,
    texts: Query<&Text>,
    mut held: Local<Vec<(String, f32)>>,
) {
    /// What the letters of a keyboard have on every phone.
    const LETTER: f32 = 30.0;
    let (true, Ok(w)) = (args.long, windows.single()) else { return };
    let edge = Rect::from_corners(Vec2::ZERO, w.size()).inflate(1.0);
    let mut now: Vec<String> = Vec::new();
    for (e, size, at, shown, moves, button, letter) in &taps {
        let own = at.transform_vector2(size.size()).abs() / w.scale_factor();
        if !shown.get() || moves.is_some_and(|m| m.t < 1.0 || m.leaving) || own.min_element() < 8.0 {
            continue;
        }
        let r = Rect::from_center_size(at.translation / w.scale_factor(), own);
        let name = children.iter_descendants(e).find_map(|c| texts.get(c).ok()).map_or("", |t| t.0.as_str());
        let name: String = name.chars().take(24).collect();
        let kind = if button { "button" } else { "card" };
        if !edge.contains(r.min) || !edge.contains(r.max) {
            now.push(format!("{:?} {kind} '{name}' leaves the screen: {:.0} to {:.0}", scene.get(), r.min, r.max));
        }
        let least = if letter { Vec2::new(LETTER, FINGER - 4.0) } else { Vec2::splat(FINGER) };
        if button && (own + 0.5).cmplt(least).any() {
            now.push(format!("{:?} button '{name}' is small: {:.0}x{:.0}", scene.get(), own.x, own.y));
        }
    }
    held.retain(|h| now.contains(&h.0));
    for n in now {
        match held.iter_mut().find(|h| h.0 == n) {
            // Once it has stayed for a moment it is told, and only once.
            Some(h) => {
                if h.1 < 0.5 && h.1 + time.delta_secs() >= 0.5 {
                    info!("reach: {n}");
                }
                h.1 += time.delta_secs();
            }
            None => held.push((n, 0.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_covers_a_face_is_found() {
        let at = |x: f32, y: f32| Rect::from_center_half_size(Vec2::new(x, y), Vec2::splat(20.0));
        let part = |what, of, at| Part { what, of, at };
        let e = World::new().spawn_empty().id();
        let screen = Insets::default().inside(Vec2::new(390.0, 845.0), 0.0);
        let own = [part("thing", Some(e), at(100.0, 300.0)), part("name", Some(e), at(100.0, 310.0))];
        assert!(faults(&own, screen).is_empty(), "a name may lie on its own thing");
        let bad = [part("thing", None, at(100.0, 300.0)), part("face", None, at(110.0, 290.0))];
        assert_eq!(faults(&bad, screen).len(), 1);
        let names = [part("name", None, at(100.0, 300.0)), part("name", None, at(110.0, 290.0))];
        assert_eq!(faults(&names, screen).len(), 1);
        assert_eq!(faults(&[part("name", None, at(10.0, 300.0))], screen), ["name leaves the screen"]);
    }
}
