// SPDX-License-Identifier: Apache-2.0
//! Things stand all over the place. Somebody names one, and the player finds it where it stands.

use crate::{
    args::Args,
    book::Book,
    camera::{Gaze, Shot},
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Running},
    hands,
    person::{Person, tall},
    stage::Here,
    table::{self, Prop, four},
    things::{Bounce, Flies, Toys},
    touch::{Hangs, Nametag, Touchable, Touched, name},
    ui::{CORAL, Fonts, INK, PAPER, SEA},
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

/// How steeply the eye looks down.
const HIGH: f32 = 0.30;
/// So many things are there at most on an upright and on a wide screen. Fewer can be larger.
const MOST: [usize; 2] = [6, 8];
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

/// Which of the things are shown: the right one, and as many of the others as there is room for.
fn shown(among: &[&'static Word], word: &Word, most: usize) -> Vec<usize> {
    let right = among.iter().position(|w| w.id == word.id).unwrap_or(0);
    let others = (0..among.len()).filter(|n| *n != right).take(most - 1);
    let mut out: Vec<usize> = others.chain([right]).collect();
    out.sort_unstable();
    out
}

/// Which spot each thing gets. Another task mixes them anew.
fn spots(count: usize, all: usize, seed: usize) -> Vec<usize> {
    let mut out: Vec<usize> = (0..all).collect();
    Rng::new(seed as u64 * 31 + 5).shuffle(&mut out);
    out.truncate(count);
    out
}

/// How large a thing is at a spot: as the place wants it, but never too small for a finger and an eye.
fn size(shot: &Shot, at: Vec3, own: f32, shape: f32) -> f32 {
    /// Of the shorter side of the screen.
    const LEAST: f32 = 0.15;
    /// Things in the files are this large.
    const MODEL: f32 = 0.30;
    (LARGE * own.max(1.1)).max(LEAST * shot.across(at, shape) / MODEL).min(3.2)
}

/// The spots that are nearest to each other, as many as are needed, with the size of what stands there, and how they
/// are seen from as near as possible. Nothing may stand before a face or behind another thing.
fn frame(
    shot: Shot,
    finds: &[(Vec3, f32)],
    faces: &[Vec3],
    kept: &[Vec3],
    count: usize,
    (shape, top): (f32, f32),
) -> (Shot, Vec<(Vec3, f32)>) {
    let sized = |all: &[(Vec3, f32)]| {
        let mut out = (shot, all.to_vec());
        // Larger things need a view from further away, which makes them smaller again: it settles at once.
        for _ in 0..3 {
            let edges = out.1.iter().flat_map(|(at, size)| {
                let aside = shot.turn() * Vec3::X * 0.17 * *size;
                [*at - aside, *at + aside, *at + Vec3::Y * 0.36 * *size]
            });
            let heads = faces.iter().map(|f| *f + Vec3::Y * 0.36);
            let near = shot.fit(&edges.chain(heads).collect::<Vec<_>>(), shape, top);
            out = (near, all.iter().map(|(at, own)| (*at, size(&near, *at, *own, shape))).collect());
        }
        out
    };
    let cost = |all: &[(Vec3, f32)]| {
        let (shot, all) = sized(all);
        // In metres at the depth of the first one.
        let apart = |a: Vec3, b: Vec3| {
            let seen = |p: Vec3| shot.sees(p, shape).unwrap_or(Vec2::splat(9.0)) * Vec2::new(shape, 1.0);
            (seen(a) - seen(b)).abs().max_element() * shot.across(a, shape) / (2.0 * shape.min(1.0))
        };
        let middle = |p: &(Vec3, f32)| p.0 + Vec3::Y * 0.15 * p.1;
        let seen = faces.iter().filter_map(|f| shot.sees(*f, shape)).map(|s| s.y);
        let heads = (shape < 1.2).then(|| seen.fold(f32::MAX, f32::min));
        let hidden = all.iter().enumerate().map(|(i, p)| {
            let half = 0.15 * p.1;
            let faces = faces.iter().chain(kept).filter(|f| apart(middle(p), **f) < half + 0.24).count();
            let near = |o: &(Vec3, f32)| {
                let k = shot.across(p.0, shape) / shot.across(o.0, shape);
                apart(middle(p), middle(o)) < half + 0.13 * o.1 * k
            };
            // On an upright screen the bubble is as wide as all the room above the heads.
            let line = heads.map(|y| shot.sees(middle(p), shape).is_none_or(|s| s.y > y));
            faces + all[..i].iter().filter(|o| near(o)).count() + usize::from(line == Some(true))
        });
        hidden.sum::<usize>() as f32 * 100.0 + shot.away
    };
    let mut all = finds.to_vec();
    while all.len() > count {
        let without = |i: usize| all.iter().enumerate().filter(|(k, _)| *k != i).map(|p| *p.1).collect::<Vec<_>>();
        let best = (0..all.len()).map(without).min_by(|a, b| cost(a).total_cmp(&cost(b)));
        all = best.unwrap_or_default();
    }
    sized(&all)
}

/// Whether something stands in the row behind of the table, which is as high as the step.
fn on_step(here: &Here, finds: &[(Vec3, f32)]) -> bool {
    finds.iter().any(|f| four(here)[..2].contains(&f.0))
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    here: Res<Here>,
    toys: Toys,
    mut gaze: ResMut<Gaze>,
    mut last: Local<Option<((&'static str, usize, usize, u32), (Shot, Vec<(Vec3, f32)>))>>,
) {
    if on.0 != Exercise::Lookout {
        return;
    }
    let Some((word, among)) = find(&running) else { return };
    let shape = running.shape;
    let shown = shown(among, word, MOST[usize::from(shape > 1.2)]);
    let count = shown.len();
    let face = |(second, who): (bool, Who)| here.stand(second, who).translation + Vec3::Y * (tall(who) - 0.34);
    let faces: Vec<Vec3> = running.roles.all().into_iter().map(face).collect();
    // The table is one more place for things, so that the eye can come nearer.
    let view = || {
        let finds = here.finds().into_iter().chain(four(&here).map(|p| (p, 1.0))).collect::<Vec<_>>();
        let own = here.shot("wide")[usize::from(shape > 1.2)];
        // From a little higher, so that what is further away does not hide behind what is near.
        let shot = Shot { pitch: own.pitch.max(here.steepest().unwrap_or(HIGH).min(HIGH)), ..own };
        // Over the head of the one who speaks is the bubble.
        let (second, who) = running.roles.taker();
        let head = face((second, who));
        let kept = [head + Vec3::Y * 0.72, head + Vec3::new(0.45, 0.72, 0.0)];
        frame(shot, &finds, &faces, &kept, count, (shape, running.free.top))
    };
    // It takes a while to work out, and is the same for a whole round.
    let key = (here.place, count, faces.len(), shape.to_bits());
    if last.as_ref().is_none_or(|l| l.0 != key) {
        *last = Some((key, view()));
    }
    let Some((_, (shot, finds))) = last.clone() else { return };
    gaze.want = [shot; 2];
    if on_step(&here, &finds) {
        table::step(&mut commands, &toys, &here);
    }
    let order = spots(count, finds.len(), running.at);
    for (n, spot) in shown.into_iter().zip(order) {
        let word = among[n];
        let (at, size) = finds[spot];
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
                commands.entity(e).insert(Flies { long: 0.6, high: 0.25, turns: 1.0, ..Flies::new(*at, to) });
            }
        } else if chosen == Some(t.0) {
            name(&mut commands, &fonts, tag, &both, CORAL, INK);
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
    // Not all of them are shown.
    let other = || things.iter().map(|t| t.1.0).find(|n| *n != right).unwrap_or(right);
    let n = if running.errs() { other() } else { right };
    if let Some((thing, _, at)) = things.iter().find(|t| t.1.0 == n) {
        hands::take(&mut commands, &args, Touched { n, thing, at: at.translation() });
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
            let (near, seen) = frame(shot, &here.finds(), &[Vec3::Y], &[], 8, (shape, 0.0));
            assert_eq!(seen.len(), 8);
            assert!(seen.iter().all(|p| near.sees(p.0, shape).is_some_and(|s| s.x.abs() < 0.9)), "{shape}: {near:?}");
            // At 390 points across, a finger needs about 44.
            let least = seen.iter().map(|p| 0.30 * p.1 / near.across(p.0, shape) * 390.0).fold(f32::MAX, f32::min);
            assert!(least > 44.0, "{shape}: {least}");
        }
    }

    #[test]
    fn things_stand_on_the_table_or_on_its_step() {
        for place in crate::stage::PLACES {
            let here = Here::at(place);
            for at in four(&here) {
                let under = here.slot(0).y + if on_step(&here, &[(at, 1.0)]) { table::STEP } else { 0.0 };
                assert!((at.y - under).abs() < 0.001, "{place}: {at} over {under}");
            }
            assert!(!on_step(&here, &here.finds()), "{place}");
        }
    }

    #[test]
    fn the_right_one_is_always_there() {
        let all: Vec<&'static Word> = falatide_core::content::a1().words().take(8).collect();
        for word in &all {
            let some = shown(&all, word, 6);
            assert!(some.len() == 6 && some.iter().any(|n| all[*n].id == word.id), "{some:?}");
        }
        assert_eq!(shown(&all[..3], all[1], 6), [0, 1, 2]);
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
