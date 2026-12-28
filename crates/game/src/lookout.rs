// SPDX-License-Identifier: Apache-2.0
//! Things stand all over the place. Somebody names one, and the player finds it where it stands.

use crate::{
    args::Args,
    book::Book,
    camera::{self, Gaze, Shot, angle},
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Running},
    hands,
    insets::Insets,
    labels,
    person::{Person, tall},
    stage::Here,
    table::{Prop, eight},
    things::{Bounce, Flies, Toys},
    touch::{Hangs, Nametag, Touchable, Touched, name, tick},
    ui::{CORAL, Fonts, INK},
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
/// In a low picture a house of three floors is so far away that its things are too small. There the ground floor and the
/// table are enough, up to this height, with so many things.
const GROUND: f32 = 1.5;
/// From so near the wall beside the kitchen hides what stands further back.
const BACK: f32 = -2.5;
const FEW: usize = 6;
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

/// Whether only the ground floor of a place is seen.
fn is_ground(here: &Here, screen: Vec2) -> bool {
    here.place == "house" && labels::aside(screen).is_some() && screen.y < 700.0
}

/// How many things are there at most.
fn most(here: &Here, screen: Vec2) -> usize {
    if is_ground(here, screen) { FEW } else { MOST[usize::from(screen.x > screen.y * 1.2)] }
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

/// Nipper sits on the wall and is as red as the crab that is looked for, so that one is on the raft.
fn to_the_raft(order: &mut [usize], crab: usize, finds: &[(Vec3, f32)]) {
    let is_there = |spot: &usize| finds[*spot].0.z > 1.0;
    if let Some(other) = order.iter().position(is_there).filter(|_| !is_there(&order[crab])) {
        order.swap(crab, other);
    }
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
    bodies: &[Vec3],
    kept: &[Vec3],
    count: usize,
    (screen, free): (Vec2, Insets),
) -> (Shot, Vec<(Vec3, f32)>) {
    let shape = screen.x / screen.y;
    let mut room = camera::free(shape, free.top);
    if labels::aside(screen).is_none() {
        // The buttons stand over the bar of a phone, and take more of a short screen.
        let top = labels::buttons(screen, free).three.min.y - 8.0;
        room.min.y = room.min.y.max(1.0 - 2.0 * top / screen.y);
    }
    let sized = |all: &[(Vec3, f32)]| {
        let mut out = (shot, all.to_vec());
        // Larger things need a view from further away, which makes them smaller again: it settles at once.
        for _ in 0..3 {
            let edges = out.1.iter().flat_map(|(at, size)| {
                let aside = shot.turn() * Vec3::X * 0.17 * *size;
                [*at - aside, *at + aside, *at + Vec3::Y * 0.36 * *size]
            });
            let heads = faces.iter().map(|f| *f + Vec3::Y * 0.36);
            let near = shot.fit_in(&edges.chain(heads).collect::<Vec<_>>(), shape, room);
            out = (near, all.iter().map(|(at, own)| (*at, size(&near, *at, *own, shape))).collect());
        }
        out
    };
    // On a wide screen the picture may have to move for the buttons, and what counts is how it is seen then.
    let shown = |all: &[(Vec3, f32)]| {
        let (shot, all) = sized(all);
        (in_the_picture(shot, &all, faces, screen, free), all)
    };
    let buttons = labels::buttons(screen, free).all();
    let up = (angle(shape) / 2.0).tan();
    let cost = |all: &[(Vec3, f32)]| {
        let (shot, all) = shown(all);
        let (back, eye) = (shot.turn().inverse(), shot.eye());
        // Where it is seen, in halves of the height, and how many metres such a half is there.
        let seen = |p: Vec3| {
            let own = back * (p - eye);
            let half = (-own.z).max(0.2) * up;
            (if own.z < -0.2 { own.xy() / half } else { Vec2::splat(9.0) }, half)
        };
        let of = |all: &[Vec3]| all.iter().map(|p| seen(*p).0).collect::<Vec<_>>();
        let (heads, bodies, kept) = (of(faces), of(bodies), of(kept));
        let things: Vec<_> = all.iter().map(|p| (seen(p.0 + Vec3::Y * 0.15 * p.1), p.1)).collect();
        let line = heads.iter().map(|s| s.y).fold(f32::MAX, f32::min);
        let hidden = things.iter().enumerate().map(|(i, &((at, deep), size))| {
            // In metres at the depth of this one.
            let apart = |other: &Vec2| (at - *other).abs().max_element() * deep;
            let half = 0.15 * size;
            let faces = heads.iter().chain(&kept).filter(|f| apart(f) < half + 0.24).count();
            // How much of it is before or behind somebody's clothes. A little does not matter.
            let clear = bodies.iter().map(apart).fold(f32::MAX, f32::min);
            let clothes = ((half + 0.21 - clear) / (2.0 * half)).clamp(0.0, 1.0);
            // How much of it is behind another one, or beside it in a row that has too little room.
            let nearer = things.iter().enumerate().filter(|(k, o)| *k != i && o.0.1 < deep + 0.02);
            let behind = nearer.map(|(_, o)| {
                let both = half + 0.14 * o.1 * deep / o.0.1;
                let over = (Vec2::splat(both) - (at - o.0.0).abs() * deep).max(Vec2::ZERO);
                (over.min(Vec2::splat(2.0 * half)) / (2.0 * half)).element_product()
            });
            let behind = behind.fold(0.0, f32::max);
            // On an upright screen the bubble is as wide as all the room above the heads.
            let high = shape < 1.2 && at.y > line;
            let own = Rect::from_center_half_size(
                Vec2::new(at.x / shape + 1.0, 1.0 - at.y) / 2.0 * screen,
                Vec2::splat(half / deep / 2.0 * screen.y),
            );
            let out = own.min.min_element() < -1.0 || (own.max - screen).max_element() > 1.0;
            let lost = out || buttons.iter().any(|b| b.intersect(own).size().min_element() > 4.0);
            // It may be the one that is asked for, so nothing makes up for this.
            let lost = if lost { 20.0 } else { 0.0 };
            let behind = if behind > 0.1 { 1.0 + 2.0 * behind } else { 0.0 };
            let clothes = if clothes > 0.15 { clothes } else { 0.0 };
            2.0 * faces as f32 + f32::from(u8::from(high)) + lost + behind + clothes
        });
        // A little before some clothes is better than two metres further away, where people are small.
        hidden.sum::<f32>() * 100.0 + 14.0 * shot.away
    };
    let mut all = finds.to_vec();
    while all.len() > count {
        let without = |i: usize| all.iter().enumerate().filter(|(k, _)| *k != i).map(|p| *p.1).collect::<Vec<_>>();
        let best = (0..all.len()).map(without).min_by(|a, b| cost(a).total_cmp(&cost(b)));
        all = best.unwrap_or_default();
    }
    // One that was left out early may suit better now.
    let mut least = cost(&all);
    for i in 0..all.len() {
        for other in finds {
            if all.contains(other) {
                continue;
            }
            let own = std::mem::replace(&mut all[i], *other);
            let now = cost(&all);
            if now < least {
                least = now;
            } else {
                all[i] = own;
            }
        }
    }
    shown(&all)
}

/// Where so many things stand in a place, how large, and from where all of them and the people are seen.
fn look(
    here: &Here,
    people: &[(bool, Who)],
    taker: (bool, Who),
    count: usize,
    (screen, free): (Vec2, Insets),
) -> (Shot, Vec<(Vec3, f32)>) {
    let face = |(second, who): (bool, Who)| here.stand(second, who).translation + Vec3::Y * (tall(who) - 0.34);
    let faces: Vec<Vec3> = people.iter().copied().map(face).collect();
    // Before somebody's clothes a small thing is only found by its outline.
    let body = |(second, who): (bool, Who)| {
        let feet = here.stand(second, who).translation;
        (0..=4).map(move |i| feet + Vec3::Y * (0.2 + (tall(who) - 0.96) * i as f32 / 4.0))
    };
    // Nipper sits on the wall of the harbour, as wide as two.
    let nipper = here.mark("nipper").filter(|_| here.place == "harbour").map(|m| m.translation);
    let nipper = nipper.into_iter().flat_map(|at| [-0.22, 0.22].map(|x| at + Vec3::new(x, 0.2, 0.0)));
    let bodies: Vec<Vec3> = people.iter().copied().flat_map(body).chain(nipper).collect();
    // The table is one more place for things, so that the eye can come nearer.
    let finds = here.finds().into_iter().chain(eight(here).map(|p| (p, 1.0)));
    let ground = is_ground(here, screen);
    let finds = finds.filter(|p| !ground || p.0.y < GROUND && p.0.z > BACK).collect::<Vec<_>>();
    let own = here.shot("wide")[usize::from(screen.x > screen.y * 1.2)];
    // From a little higher, so that what is further away does not hide behind what is near.
    let shot = Shot { pitch: own.pitch.max(here.steepest().unwrap_or(HIGH).min(HIGH)), ..own };
    // Over the head of the one who speaks is the bubble.
    let head = face(taker);
    let kept = [head + Vec3::Y * 0.72, head + Vec3::new(0.45, 0.72, 0.0)];
    frame(shot, &finds, &faces, &bodies, &kept, count, (screen, free))
}

/// On a wide screen nothing stands behind the buttons or over the edge. The eye goes to the side for it, and further away
/// as long as there is no room for all.
fn in_the_picture(shot: Shot, all: &[(Vec3, f32)], faces: &[Vec3], screen: Vec2, free: Insets) -> Shot {
    const AIR: f32 = 4.0;
    if labels::aside(screen).is_none() {
        return shot;
    }
    let shape = screen.x / screen.y;
    let keep = labels::buttons(screen, free).all();
    let things = all.iter().map(|(at, size)| (*at + Vec3::Y * 0.15 * *size, 0.15 * *size, true));
    let whole: Vec<_> = things.chain(faces.iter().map(|f| (*f, 0.26, false))).collect();
    let right = shot.turn() * Vec3::X;
    // How many metres it may go to the left, at least and at most.
    let room = |shot: &Shot| {
        whole.iter().fold((f32::MIN, f32::MAX), |(least, most), (at, half, thing)| {
            let Some(seen) = shot.sees(*at, shape) else { return (least, most) };
            let middle = Vec2::new(seen.x + 1.0, 1.0 - seen.y) / 2.0 * screen;
            let metre = screen.min_element() / shot.across(*at, shape);
            let own = Rect::from_center_half_size(middle, Vec2::splat(half * metre));
            let level = |k: &&Rect| *thing && own.max.y.min(k.max.y) - own.min.y.max(k.min.y) > AIR;
            let from = keep.iter().filter(level).map(|k| k.max.x).fold(free.left, f32::max);
            let to = screen.x - free.right - AIR;
            (least.max((from + AIR - own.min.x) / metre), most.min((to - own.max.x) / metre))
        })
    };
    let further = (0..40).map(|i| Shot { away: shot.away * 1.04f32.powi(i), ..shot });
    let aside = further.map(|s| (s, room(&s))).find(|(_, (least, most))| least <= most);
    aside.map_or(shot, |(s, (least, most))| Shot { at: s.at - right * least.max(0.0).min(most), ..s })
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
    let shown = shown(among, word, most(&here, running.screen()));
    let count = shown.len();
    let view = || look(&here, &running.roles.all(), running.roles.taker(), count, (running.screen(), running.free));
    // It takes a while to work out, and is the same for a whole round.
    let key = (here.place, count, running.roles.all().len(), shape.to_bits());
    if last.as_ref().is_none_or(|l| l.0 != key) {
        *last = Some((key, view()));
    }
    let Some((_, (shot, finds))) = last.clone() else { return };
    // The piece that is won does not move the eye here, or some of the things would be behind the buttons.
    gaze.want = gaze.lean.map(|l| l.before(shot));
    let mut order = spots(count, finds.len(), running.at);
    if let Some(crab) = shown.iter().position(|n| here.place == "harbour" && among[*n].id == "crab") {
        to_the_raft(&mut order, crab, &finds);
    }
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
                // The bubble says how it is called.
                tick(&mut commands, e, touch);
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
    use crate::names::tests as names;

    #[test]
    fn the_eye_comes_nearer_but_keeps_all_in_view() {
        let here = Here::at("harbour");
        for shape in [0.44, 0.46, 1.6] {
            let shot = here.shot("wide")[usize::from(shape > 1.2)];
            let (near, seen) =
                frame(shot, &here.finds(), &[Vec3::Y], &[], &[], 8, (Vec2::new(shape, 1.0) * 700.0, Insets::default()));
            assert_eq!(seen.len(), 8);
            assert!(seen.iter().all(|p| near.sees(p.0, shape).is_some_and(|s| s.x.abs() < 0.9)), "{shape}: {near:?}");
            // At 390 points across, a finger needs about 44.
            let least = seen.iter().map(|p| 0.30 * p.1 / near.across(p.0, shape) * 390.0).fold(f32::MAX, f32::min);
            assert!(least > 44.0, "{shape}: {least}");
        }
    }

    #[test]
    fn things_stand_on_the_table() {
        for place in crate::stage::PLACES {
            let here = Here::at(place);
            assert!(eight(&here).iter().all(|at| (at.y - here.slot(0).y).abs() < 0.001), "{place}");
        }
    }

    #[test]
    fn nothing_stands_before_somebodys_clothes() {
        let body: Vec<Vec3> = (0..5).map(|i| Vec3::Y * (0.2 + 0.15 * i as f32)).collect();
        let before = [Vec3::new(0.0, 0.1, 0.4), Vec3::new(0.1, 0.5, 0.4)];
        let aside = [(0.8, 0.1), (0.8, 0.6), (1.4, 0.1), (1.4, 0.6)].map(|(x, y)| Vec3::new(x, y, 0.4));
        let finds: Vec<(Vec3, f32)> = before.into_iter().chain(aside).map(|p| (p, 1.0)).collect();
        for shape in [0.46, 1.6] {
            let shot = Shot::new(Vec3::Y * 0.8, 6.0, 0.0, 0.3);
            let (_, seen) = frame(
                shot,
                &finds,
                &[Vec3::Y * 1.1],
                &body,
                &[],
                4,
                (Vec2::new(shape, 1.0) * 700.0, Insets::default()),
            );
            assert!(seen.iter().all(|p| p.0.x > 0.5), "{shape}: {seen:?}");
        }
    }

    #[test]
    fn whatever_is_asked_for_is_whole_in_the_picture() {
        // As the game counts them: a window of 921 by 588 has 611 by 390.
        let more = [(768.0, 1024.0), (800.0, 1180.0), (921.0, 638.0), (1024.0, 768.0), (1458.0, 820.0)];
        let more = more.map(|(x, y)| (Vec2::new(x, y), Insets::default()));
        let mut bad = Vec::new();
        for (screen, free) in names::SCREENS.into_iter().chain(more) {
            let keep = labels::buttons(screen, free).all();
            let mut check = |what: &str, (shot, finds): (Shot, Vec<(Vec3, f32)>)| {
                let shape = screen.x / screen.y;
                let on = |p: Vec3| shot.sees(p, shape).map(|s| Vec2::new(s.x + 1.0, 1.0 - s.y) / 2.0 * screen);
                for (at, size) in finds {
                    let middle = at + Vec3::Y * 0.15 * size;
                    let own = on(middle).unwrap();
                    let half = (on(middle + shot.turn() * Vec3::X).unwrap().x - own.x) * 0.15 * size;
                    let r = Rect::from_center_half_size(own, Vec2::splat(half));
                    let out = r.min.min_element() < -1.0 || (r.max - screen).max_element() > 1.0;
                    if out || keep.iter().any(|k| k.intersect(r).size().min_element() > 4.0) {
                        bad.push(format!("{screen} {what} {at}: {r:?}"));
                    }
                }
            };
            let people = [(false, Who::Bruno), (true, Who::Lia)];
            for place in crate::stage::PLACES {
                let here = Here::at(place);
                // Without its file a place has only the table, and there must be a choice.
                let count = if here.finds().is_empty() { 4 } else { MOST[usize::from(screen.x > screen.y * 1.2)] };
                check(place, look(&here, &people, people[0], count, (screen, free)));
            }
            // And wherever they stand, even if there is no choice at all.
            let mut rng = Rng::new(7);
            let mut from = |a: f32, b: f32| a + (b - a) * rng.below(1000) as f32 / 1000.0;
            let faces = [Vec3::new(0.0, 1.2, 0.0), Vec3::new(0.7, 1.4, -0.2)];
            for n in 0..4 {
                let finds = [(); 8].map(|_| (Vec3::new(from(-2.6, 2.6), from(0.0, 2.5), from(-6.0, 3.0)), 1.1));
                let shot = Shot::new(Vec3::Y, 8.0, 0.0, HIGH);
                check(&format!("anywhere {n}"), frame(shot, &finds, &faces, &[], &[], 8, (screen, free)));
            }
        }
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad[..bad.len().min(24)].join("\n"));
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

    /// Whichever is taken, wherever the right one stands, on every screen and in every direction.
    #[test]
    fn no_name_lies_on_the_bubble_or_on_anything_else() {
        let (mut found, all) = (names::Found::default(), names::words());
        for (screen, holes) in names::SCREENS {
            let wide = screen.x > screen.y * 1.2;
            for place in crate::stage::PLACES {
                let here = Here::at(place);
                let people = [(false, Who::Bruno), (true, Who::Lia)];
                // Without its file a place has only the table, and there must be a choice.
                let count = if here.finds().is_empty() { 4 } else { MOST[usize::from(wide)] };
                let (shot, finds) = look(&here, &people, people[0], count, (screen, holes));
                let scene = names::Scene::new(&here, &people, shot, screen, holes);
                let things: Vec<_> = finds.iter().map(|(at, size)| (*at, 0.15 * size)).collect();
                for (to, words) in &all {
                    for (n, wrong) in (0..things.len()).flat_map(|n| words.iter().map(move |w| (n, w))) {
                        let right = (n + 1) % things.len();
                        for (answer, meaning) in [&words[0], &words[2]] {
                            let bubble = scene.bubble(answer, meaning, people[0]);
                            let both = format!("{}\n{}", wrong.0, wrong.1);
                            let named = [(n, both, Hangs::Over), (right, String::new(), Hangs::Tick)];
                            let what = format!("{screen} {place} {to:?} {n}");
                            found.look(&scene, &things, &named, bubble, &what);
                        }
                    }
                }
            }
        }
        found.none();
    }

    #[test]
    fn the_crab_is_not_beside_nipper() {
        let here = Here::at("harbour");
        let finds =
            look(&here, &[(false, Who::Lia)], (false, Who::Lia), 6, (Vec2::new(390.0, 845.0), Insets::default())).1;
        for (seed, crab) in (0..20).flat_map(|seed| (0..6).map(move |crab| (seed, crab))) {
            let mut order = spots(6, finds.len(), seed);
            to_the_raft(&mut order, crab, &finds);
            assert!(finds[order[crab]].0.z > 1.0, "{seed} {crab}: {finds:?}");
            order.sort_unstable();
            assert_eq!(order, [0, 1, 2, 3, 4, 5]);
        }
    }

    /// With the marks of the house: held sideways and in low windows its things are large, and names have a place.
    #[test]
    fn the_things_of_the_house_are_large_in_a_low_picture() {
        let (here, all) = (Here::house(), names::words());
        let people = [(false, Who::Rosa), (true, Who::Lia)];
        let mut found = names::Found::default();
        for (screen, holes) in names::SCREENS.into_iter().filter(|s| is_ground(&here, s.0)) {
            let (shot, finds) = look(&here, &people, people[1], most(&here, screen), (screen, holes));
            assert!(finds.len() == FEW && finds.iter().all(|p| p.0.y < GROUND && p.0.z > BACK), "{screen}: {finds:?}");
            for (at, size) in &finds {
                let wide = 0.30 * size / shot.across(*at, screen.x / screen.y) * screen.y;
                assert!(wide > 50.0, "{screen} {at}: {wide}");
            }
            let scene = names::Scene::new(&here, &people, shot, screen, holes);
            let things: Vec<_> = finds.iter().map(|(at, size)| (*at, 0.15 * size)).collect();
            for (to, words) in &all {
                for (n, wrong) in (0..FEW).flat_map(|n| words.iter().map(move |w| (n, w))) {
                    for right in [(n + 1) % FEW, (n + 3) % FEW] {
                        for (answer, meaning) in [&words[0], &words[2]] {
                            let bubble = scene.bubble(answer, meaning, people[1]);
                            let both = format!("{}\n{}", wrong.0, wrong.1);
                            let named = [(n, both, Hangs::Over), (right, String::new(), Hangs::Tick)];
                            found.look(&scene, &things, &named, bubble, &format!("{screen} {to:?} {n}"));
                        }
                    }
                }
            }
        }
        found.none();
        // Upright, and where there is more height, all floors are seen.
        for screen in [Vec2::new(390.0, 845.0), Vec2::new(1280.0, 800.0)] {
            assert!(!is_ground(&here, screen) && !is_ground(&Here::at("cafe"), Vec2::new(693.0, 390.0)), "{screen}");
        }
    }
}
