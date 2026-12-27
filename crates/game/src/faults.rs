// SPDX-License-Identifier: Apache-2.0
//! Looks at every picture like a strict reader: does anything cover a face, a word, a thing that can be taken
//! or a button? With `--long` rounds use the longest words, and what is wrong is counted and kept as a picture.

use crate::{
    args::Args,
    camera::Eye,
    frame::{Bubble, OfTask, Running, Scene, Step},
    how::How,
    insets::Insets,
    labels,
    person::{Person, tall},
    things::Flies,
    touch::{Nametag, Touchable, covers},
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
        app.add_systems(Last, look.run_if(in_state(Scene::Round)));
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

fn faults(all: &[Part], screen: Vec2) -> Vec<String> {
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
        let edge = Rect::from_corners(Vec2::ZERO, screen).inflate(1.0);
        if a.what != "face" && (!edge.contains(a.at.min) || !edge.contains(a.at.max)) {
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
            // Few things fill the whole of their room.
            Touchable { half: t.half * 0.82, ..*t }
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
        add("buttons", None, labels::buttons(screen, self.insets.bottom / w.scale_factor() / unit));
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
    let settled = running.is_open() && running.t > 0.9 || running.step == Step::Told && running.t > 0.9;
    let coming = running.step == Step::Coming;
    if !args.long || !settled && !coming {
        return;
    }
    let Some((all, screen)) = parts.all() else { return };
    let mut now = faults(&all, screen);
    // Much moves while a task comes, but the buttons are there already.
    now.retain(|f| !coming || f.contains(" on button by "));
    // What passes something on its way is no fault, only what stays there. People breathe, so sizes do not count.
    let kinds: Vec<String> = now.iter().map(|f| f.split(" by ").next().unwrap_or(f).to_string()).collect();
    held.1 = if held.0 == kinds { held.1 + time.delta_secs() } else { 0.0 };
    held.0 = kinds;
    let found = if held.1 > if coming { 0.15 } else { 0.6 } { now } else { vec![] };
    seen.0 += 1;
    seen.1 += usize::from(!found.is_empty());
    let key = running.at * 2 + usize::from(running.step == Step::Told) + 1;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_covers_a_face_is_found() {
        let at = |x: f32, y: f32| Rect::from_center_half_size(Vec2::new(x, y), Vec2::splat(20.0));
        let part = |what, of, at| Part { what, of, at };
        let e = World::new().spawn_empty().id();
        let screen = Vec2::new(390.0, 845.0);
        let own = [part("thing", Some(e), at(100.0, 300.0)), part("name", Some(e), at(100.0, 310.0))];
        assert!(faults(&own, screen).is_empty(), "a name may lie on its own thing");
        let bad = [part("thing", None, at(100.0, 300.0)), part("face", None, at(110.0, 290.0))];
        assert_eq!(faults(&bad, screen).len(), 1);
        let names = [part("name", None, at(100.0, 300.0)), part("name", None, at(110.0, 290.0))];
        assert_eq!(faults(&names, screen).len(), 1);
        assert_eq!(faults(&[part("name", None, at(10.0, 300.0))], screen), ["name leaves the screen"]);
    }
}
