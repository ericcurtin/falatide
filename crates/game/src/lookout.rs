// SPDX-License-Identifier: Apache-2.0
//! Things stand all over the place. Somebody names one, and the player finds it where it stands.

use crate::{
    args::Args,
    book::Book,
    camera::{Gaze, Shot},
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Running},
    person::{Person, tall},
    stage::Here,
    table::{Prop, places},
    things::{Bounce, Flies, Toys},
    touch::{Hangs, Nametag, Touchable, Touched, name},
    ui::{CORAL, Fonts, PAPER, SEA},
};
use bevy::prelude::*;
use falatide_core::{
    content::{Who, Word},
    play::{Answer, Mark, Note},
    rng::Rng,
    round::Task,
};

/// One of the things, by its place in the task.
#[derive(Component)]
struct Thing(usize);

/// Beside what fits the place, so that a finger finds them.
const LARGE: f32 = 1.3;

pub struct LookoutPlugin;

impl Plugin for LookoutPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(asked)
            .add_observer(touched)
            .add_observer(came)
            .add_observer(helped)
            .add_systems(Update, by_itself.run_if(in_state(Exercise::Lookout)));
    }
}

fn find(running: &Running) -> Option<(&'static Word, &[&'static Word])> {
    match running.task()? {
        Task::Find { word, among } => Some((word, among)),
        _ => None,
    }
}

/// Which spot each thing gets. Another task mixes them anew.
fn spots(count: usize, all: usize, seed: usize) -> Vec<usize> {
    let mut out: Vec<usize> = (0..all).collect();
    Rng::new(seed as u64 * 31 + 5).shuffle(&mut out);
    out.truncate(count);
    out
}

/// The spots that are nearest to each other, as many as are needed, and how they are seen from as near as possible.
/// Nothing may stand before a face or behind another thing.
fn frame(shot: Shot, finds: &[(Vec3, f32)], faces: &[Vec3], count: usize, shape: f32) -> (Shot, Vec<(Vec3, f32)>) {
    let fit = |all: &[(Vec3, f32)]| {
        let aside = shot.turn() * Vec3::X * 0.24;
        let edges = all.iter().flat_map(|p| [p.0 - aside, p.0 + aside, p.0 + Vec3::Y * 0.45]);
        shot.fit(&edges.chain(faces.iter().map(|f| *f + Vec3::Y * 0.36)).collect::<Vec<_>>(), shape)
    };
    let cost = |all: &[(Vec3, f32)]| {
        let shot = fit(all);
        let seen = |p: Vec3| shot.sees(p, shape).unwrap_or(Vec2::splat(9.0)) * Vec2::new(shape, 1.0);
        let near = |a: Vec3, b: Vec3, room: f32| ((seen(a) - seen(b)).abs() * shot.away * 0.45).max_element() < room;
        let middle = |p: &(Vec3, f32)| p.0 + Vec3::Y * 0.2;
        let hidden = all.iter().enumerate().map(|(i, p)| {
            let faces = faces.iter().filter(|f| near(middle(p), **f, 0.42)).count();
            faces + all[..i].iter().filter(|o| near(middle(p), middle(o), 0.34)).count()
        });
        hidden.sum::<usize>() as f32 * 100.0 + shot.away
    };
    let mut all = finds.to_vec();
    while all.len() > count {
        let without = |i: usize| all.iter().enumerate().filter(|(k, _)| *k != i).map(|p| *p.1).collect::<Vec<_>>();
        let best = (0..all.len()).map(without).min_by(|a, b| cost(a).total_cmp(&cost(b)));
        all = best.unwrap_or_default();
    }
    (fit(&all), all)
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    here: Res<Here>,
    toys: Toys,
    mut gaze: ResMut<Gaze>,
) {
    if on.0 != Exercise::Lookout {
        return;
    }
    let Some((_, among)) = find(&running) else { return };
    let mut finds = here.finds();
    if finds.len() < among.len() {
        finds.extend(places(&here, 8).into_iter().map(|p| (p, 1.0)));
    }
    let shape = running.shape;
    let face = |(second, who): (bool, Who)| here.stand(second, who).translation + Vec3::Y * (tall(who) - 0.34);
    let faces: Vec<Vec3> = running.roles.all().into_iter().map(face).collect();
    let (shot, finds) = frame(here.shot("wide")[usize::from(shape > 1.2)], &finds, &faces, among.len(), shape);
    gaze.want = [shot; 2];
    let eye = shot.eye();
    let near = finds.iter().map(|p| p.0.distance(eye)).fold(f32::MAX, f32::min);
    let order = spots(among.len(), finds.len(), running.at);
    let count = order.len();
    for (n, (word, spot)) in among.iter().zip(order).enumerate() {
        let (at, own) = finds[spot];
        // Further away they are larger, so that each can be told.
        let size = LARGE * if own > 0.0 { own } else { 1.12 * (at.distance(eye) / near).clamp(1.0, 1.9) };
        let to = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y((n as f32 * 2.4).sin() * 0.35))
            .with_scale(Vec3::splat(size));
        toys.word(&mut commands, &word.id, to).with_child(toys.shadow()).insert((
            OfTask,
            Prop,
            Thing(n),
            Touchable { row: usize::from(at.z > 0.0), scale: size, ..Touchable::new(n, 0.15 * size) },
            Flies::down(to, 0.1 + n as f32 * 0.09),
        ));
    }
    running.comes = 1.1 + count as f32 * 0.09;
}

fn touched(on: On<Touched>, running: Res<Running>, mut commands: Commands, mut people: Query<&mut Person>) {
    if running.exercise == Exercise::Lookout {
        people.iter_mut().for_each(|mut p| p.look = Some(on.at));
        commands.trigger(Give(Answer::Choose(on.n)));
    }
}

fn came(
    on: On<Came>,
    mut commands: Commands,
    running: Res<Running>,
    here: Res<Here>,
    book: Res<Book>,
    fonts: Res<Fonts>,
    things: Query<(Entity, &Thing, &Transform, &Touchable)>,
) {
    let Some((word, among)) = find(&running) else { return };
    let chosen = if let Answer::Choose(n) = on.answer { Some(n) } else { None };
    for (e, t, at, touch) in &things {
        let w = among[t.0];
        let tag = Nametag::on(e, touch, Hangs::Over);
        let both = format!("{}\n{}", w.text().get(book.to()), w.text().get(book.from()));
        if w.id == word.id {
            if on.outcome.mark == Mark::Wrong {
                name(&mut commands, &fonts, tag, w.text().get(book.to()), SEA, PAPER);
                commands.entity(e).insert(Bounce::new(at.scale, -0.45));
            } else {
                // Into the hands of whoever asked for it.
                let (second, who) = running.roles.taker();
                let to = Transform::from_translation(here.hands(second, who));
                commands.entity(e).insert(Flies { long: 0.7, high: 0.75, turns: 1.0, ..Flies::new(*at, to) });
            }
        } else if chosen == Some(t.0) {
            name(&mut commands, &fonts, tag, &both, CORAL, PAPER);
            commands.entity(e).insert(Bounce::new(at.scale, 0.35));
        }
    }
}

/// One that is wrong hops away.
fn helped(on: On<Helped>, mut commands: Commands, running: Res<Running>, things: Query<(Entity, &Thing, &Transform)>) {
    let (Exercise::Lookout, Note::Not(n)) = (running.exercise, &on.0) else { return };
    if let Some((e, _, at)) = things.iter().find(|t| t.1.0 == *n) {
        let to = Transform { scale: Vec3::splat(0.001), ..*at };
        commands.entity(e).insert(Flies { gone: true, ..Flies::new(*at, to) });
    }
}

fn by_itself(
    args: Res<Args>,
    running: Res<Running>,
    things: Query<(Entity, &Thing, &GlobalTransform)>,
    mut commands: Commands,
) {
    if !args.auto || !running.is_open() || running.t < 1.0 {
        return;
    }
    let Some((word, among)) = find(&running) else { return };
    let right = among.iter().position(|w| w.id == word.id).unwrap_or(0);
    let n = if running.errs() { (right + 1) % among.len() } else { right };
    if let Some((thing, _, at)) = things.iter().find(|t| t.1.0 == n) {
        commands.trigger(Touched { n, thing, at: at.translation() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eye_comes_nearer_but_keeps_all_in_view() {
        let here = Here::at("harbour");
        for shape in [0.44, 0.46, 1.6] {
            let shot = here.shot("wide")[usize::from(shape > 1.2)];
            let (near, seen) = frame(shot, &here.finds(), &[Vec3::Y], 8, shape);
            assert_eq!(seen.len(), 8);
            assert!(seen.iter().all(|p| near.sees(p.0, shape).is_some_and(|s| s.x.abs() < 0.9)), "{shape}: {near:?}");
        }
    }

    #[test]
    fn every_thing_has_its_own_spot() {
        for seed in 0..20 {
            let mut all = spots(8, 10, seed);
            all.sort_unstable();
            all.dedup();
            assert!(all.len() == 8 && all[7] < 10);
        }
        assert_ne!(spots(8, 10, 1), spots(8, 10, 2));
        assert_eq!(spots(8, 5, 1).len(), 5);
    }
}
