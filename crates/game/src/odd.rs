// SPDX-License-Identifier: Apache-2.0
//! The crab carries four things to the table, and one of them does not belong with the others.

use crate::{
    args::Args,
    boards::{self, Boards},
    book::Book,
    camera::Gaze,
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Running, Step, hop},
    hands,
    paint::{Paint, Paints},
    person::Person,
    stage::{Here, Nipper, Rest, Sways},
    table::{self, Prop},
    things::{Bounce, Flies, Toys},
    touch::{Hangs, Nametag, Touchable, Touched, name},
    ui::{CORAL, Fonts, INK, PAPER, SEA},
};
use bevy::prelude::*;
use falatide_core::{
    content::Word,
    play::{Answer, Mark, Note},
    round::Task,
};
use std::f32::consts::PI;

#[derive(Component)]
struct Thing(usize);

/// Where the crab is at home while she is at the table.
#[derive(Component)]
struct Away {
    home: Transform,
    /// Nobody needs her here outside of this exercise.
    guest: bool,
}

/// Seconds until she reaches the first thing, and for the way to the next one.
const COMES: f32 = 0.55;
const EACH: f32 = 0.42;
/// Where she stands beside what she puts down.
const ASIDE: Vec3 = Vec3::new(0.0, 0.0, 0.26);

pub struct OddPlugin;

impl Plugin for OddPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(asked)
            .add_observer(touched)
            .add_observer(came)
            .add_observer(helped)
            .add_systems(Update, (crab, by_itself).run_if(in_state(Exercise::Odd)))
            .add_systems(PostUpdate, paint)
            .add_systems(OnExit(Exercise::Odd), go_home);
    }
}

fn odd(running: &Running) -> Option<(&[&'static Word], usize)> {
    match running.task()? {
        Task::Odd { options, right } => Some((options, *right)),
        _ => None,
    }
}

/// How large the things are: small enough that those in front leave the names of the others free, also where the eye
/// cannot look down on them.
fn large(here: &Here) -> f32 {
    if here.steepest().is_some_and(|most| most < 0.35) { 1.0 } else { 1.15 }
}

/// Where the crab puts down one after the other: two behind, and back along the two in front.
const WAY: [usize; 4] = [0, 1, 3, 2];

/// Whether the things themselves lie there, or boards with their names.
fn are_things(options: &[&'static Word]) -> bool {
    options.iter().all(|w| w.drawn)
}

/// Where the crab waits: before everything, clear of the names of the things.
fn wait(here: &Here) -> Vec3 {
    here.tray() + Vec3::Z * 0.24
}

fn spots(here: &Here, things: bool) -> [Vec3; 4] {
    if things { table::four(here) } else { boards::spots(here) }
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    here: Res<Here>,
    toys: Toys,
    boards: Res<Boards>,
    book: Res<Book>,
    fonts: Res<Fonts>,
    mut gaze: ResMut<Gaze>,
    crabs: Query<(Entity, &Rest, Has<Away>), With<Nipper>>,
) {
    if on.0 != Exercise::Odd {
        return;
    }
    let Some((options, _)) = odd(&running) else { return };
    let options = options.to_vec();
    let things = are_things(&options);
    let spots = spots(&here, things);
    let size = if things { Vec2::new(0.26, 0.36) } else { boards::REACH };
    // The crab waits in front.
    let all: Vec<Vec3> = spots.iter().copied().chain([wait(&here)]).collect();
    gaze.want = table::shot(&here, &running.roles.all(), running.shape, &all, size);
    match crabs.iter().next() {
        Some((e, rest, false)) => _ = commands.entity(e).insert(Away { home: rest.0, guest: false }),
        Some(_) => {}
        None => {
            let from = spots[0] + Vec3::new(-1.6, 0.0, -0.36);
            let at = Transform::from_translation(from).with_scale(Vec3::splat(0.8));
            toys.piece(&mut commands, "crab", at).with_child(toys.shadow()).insert((
                Nipper,
                Rest(at),
                Sways::Float(0.006, 0.05, 2.2),
                Away { home: at, guest: true },
            ));
        }
    }
    if things {
        table::step(&mut commands, &toys, &here);
    }
    for (turn, n) in WAY.into_iter().enumerate().filter(|(_, n)| *n < options.len()) {
        let (word, spot) = (options[n], spots[n]);
        let text = word.text();
        let scale = if things { large(&here) } else { 1.0 };
        let to = Transform::from_translation(spot).with_scale(Vec3::splat(scale));
        // Out of her claws.
        let from = Transform::from_translation(spot + ASIDE + Vec3::Y * 0.26).with_scale(Vec3::splat(0.4));
        let flight = Flies { wait: COMES + turn as f32 * EACH, long: 0.30, high: 0.22, ..Flies::new(from, to) };
        if things {
            let touch = Touchable { row: n / 2, scale, ..Touchable::new(n, 0.15 * scale) };
            let mut e = toys.word(&mut commands, &word.id, from);
            let e = e.with_child(toys.shadow()).insert((OfTask, Prop, Thing(n), touch, flight)).id();
            name(&mut commands, &fonts, Nametag::on(e, &touch, Hangs::Below), text.get(book.to()), PAPER, INK);
        } else {
            boards.put(&mut commands, &toys, &fonts, n, spot, flight, text.get(book.to())).insert(Thing(n));
        }
    }
    running.comes = COMES + options.len() as f32 * EACH + 0.35;
}

/// The crab of the harbour is painted in the first stage, before she ever comes to the table. There she stands where
/// the harbour can still be grey, and keeps her colour all the same.
fn paint(
    paints: Option<Res<Paints>>,
    came: Query<Entity, Added<Away>>,
    mut left: RemovedComponents<Away>,
    children: Query<&Children>,
    mut all: Query<&mut MeshMaterial3d<Paint>>,
) {
    let Some(paints) = paints else { return };
    let mut change = |crab: Entity, from: &Handle<Paint>, to: &Handle<Paint>| {
        for e in children.iter_descendants(crab) {
            if let Ok(mut m) = all.get_mut(e)
                && m.0 == *from
            {
                m.0 = to.clone();
            }
        }
    };
    came.iter().for_each(|crab| change(crab, &paints.things, &paints.alive));
    left.read().for_each(|crab| change(crab, &paints.alive, &paints.things));
}

/// She hurries from place to place, and waits in front.
fn crab(
    time: Res<Time>,
    running: Res<Running>,
    here: Res<Here>,
    mut crabs: Query<(&mut Rest, &mut Transform, &Away), With<Nipper>>,
) {
    let Some((options, _)) = odd(&running) else { return };
    let spots = spots(&here, are_things(options));
    let turn = ((running.t - COMES * 0.4) / EACH).max(0.0) as usize;
    let goal = match WAY.get(turn) {
        Some(n) if running.step == Step::Coming => spots[*n] + ASIDE,
        _ => wait(&here),
    };
    let dt = time.delta_secs();
    for (mut rest, mut place, away) in &mut crabs {
        let left = goal - rest.0.translation;
        rest.0.translation += left * (dt * 11.0).min(1.0);
        rest.0.scale = away.home.scale.min(Vec3::splat(0.8));
        // Crabs hop when they are in a hurry.
        let up = hop((time.elapsed_secs() * 6.0).fract()) * 0.06 * (left.length() * 4.0).min(1.0);
        place.translation = rest.0.translation + Vec3::Y * up;
        place.scale = rest.0.scale;
    }
}

fn go_home(mut commands: Commands, mut crabs: Query<(Entity, &mut Rest, &mut Transform, &Away)>) {
    for (e, mut rest, mut place, away) in &mut crabs {
        if away.guest {
            commands.entity(e).try_despawn();
        } else {
            (rest.0, *place) = (away.home, away.home);
            commands.entity(e).remove::<Away>();
        }
    }
}

fn touched(on: On<Touched>, running: Res<Running>, mut commands: Commands, mut people: Query<&mut Person>) {
    if running.exercise == Exercise::Odd {
        people.iter_mut().for_each(|mut p| p.look = Some(on.at));
        commands.trigger(Give(Answer::Choose(on.n)));
    }
}

fn came(
    on: On<Came>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    book: Res<Book>,
    fonts: Res<Fonts>,
    things: Query<(Entity, &Thing, &Transform, &Touchable)>,
    crabs: Query<&Rest, With<Nipper>>,
    tags: Query<(Entity, &Nametag)>,
) {
    let Some((options, right)) = odd(&running) else { return };
    let options = options.to_vec();
    let solid = are_things(&options);
    let chosen = if let Answer::Choose(n) = on.answer { n } else { usize::MAX };
    for (e, t, at, touch) in &things {
        let text = options[t.0].text();
        // A thing is its own meaning. A board turns round and shows what its word means.
        let own = text.get(book.to());
        let other = if solid { own } else { text.get(book.from()) };
        // Now everybody may know what they all mean.
        tags.iter().filter(|x| x.1.on == e).for_each(|x| commands.entity(x.0).despawn());
        let tag = Nametag::on(e, touch, if solid { Hangs::Below } else { Hangs::Inside });
        let (wrong, right) = (t.0 == chosen && t.0 != right, t.0 == right);
        let taken = right && on.outcome.mark == Mark::Right;
        if !taken {
            let (back, ink) = match () {
                () if !solid => (PAPER, boards::ink(t.0)),
                () if right => (SEA, PAPER),
                () if wrong => (CORAL, INK),
                () => (PAPER, INK),
            };
            name(&mut commands, &fonts, tag, other, back, ink);
        }
        if let (true, Some(crab)) = (taken, crabs.iter().next()) {
            // She takes it back, a little ashamed.
            let to = Transform::from_translation(crab.0.translation + Vec3::new(0.0, 0.24, 0.0))
                .with_scale(at.scale * if solid { 0.55 } else { 0.5 });
            commands.entity(e).insert(Flies { long: 0.6, high: 0.5, turns: 1.0, ..Flies::new(*at, to) });
        } else if !solid {
            commands.entity(e).insert(boards::turns_round(*at));
        } else {
            let strength = if right {
                -0.5
            } else if wrong {
                0.4
            } else {
                -0.15
            };
            commands.entity(e).insert(Bounce::new(at.scale, strength));
        }
    }
    // There are four words to read.
    running.stays += 1.2;
}

/// One that belongs there turns its back.
fn helped(on: On<Helped>, mut commands: Commands, running: Res<Running>, things: Query<(Entity, &Thing, &Transform)>) {
    let (Exercise::Odd, Note::Not(n)) = (running.exercise, &on.0) else { return };
    if let Some((e, _, at)) = things.iter().find(|t| t.1.0 == *n) {
        let to = Transform { rotation: at.rotation * Quat::from_rotation_y(PI), scale: at.scale * 0.7, ..*at };
        commands.entity(e).remove::<Touchable>().insert(Flies { high: 0.2, ..Flies::new(*at, to) });
    }
}

fn by_itself(
    args: Res<Args>,
    running: Res<Running>,
    things: Query<(Entity, &Thing, &GlobalTransform)>,
    mut commands: Commands,
) {
    let Some((options, right)) = odd(&running) else { return };
    if !args.auto || !running.is_open() || running.t < 1.6 {
        return;
    }
    let n = if running.errs() { (right + 1) % options.len() } else { right };
    if let Some((thing, _, at)) = things.iter().find(|t| t.1.0 == n) {
        hands::take(&mut commands, &args, Touched { n, thing, at: at.translation() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crab_keeps_her_colour_at_the_table() {
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default()).init_asset::<Paint>().add_systems(PostUpdate, paint);
        let handle = |app: &mut App| app.world_mut().resource_mut::<Assets<Paint>>().reserve_handle();
        let (things, alive, place) = (handle(&mut app), handle(&mut app), handle(&mut app));
        app.insert_resource(Paints {
            place,
            things: things.clone(),
            alive: alive.clone(),
            water: Handle::default(),
            sky: Handle::default(),
            glass: Handle::default(),
        });
        let crab = app.world_mut().spawn(Transform::default()).id();
        let claw = app.world_mut().spawn((MeshMaterial3d(things.clone()), ChildOf(crab))).id();
        let colour = |app: &App| app.world().get::<MeshMaterial3d<Paint>>(claw).unwrap().0.clone();
        app.world_mut().entity_mut(crab).insert(Away { home: Transform::default(), guest: false });
        app.update();
        assert_eq!(colour(&app), alive);
        app.world_mut().entity_mut(crab).remove::<Away>();
        app.update();
        assert_eq!(colour(&app), things, "at home she is a piece of the harbour again");
    }
}
