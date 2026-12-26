// SPDX-License-Identifier: Apache-2.0
//! The crab carries four things to the table, and one of them does not belong with the others.

use crate::{
    args::Args,
    book::Book,
    camera::Gaze,
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Running, Step, hop},
    person::Person,
    stage::{Here, Nipper, Rest, Sways},
    table::{self, Prop, places},
    things::{Bounce, Flies, Toys},
    touch::{Nametag, Touchable, Touched, name, named},
    ui::{CORAL, Fonts, INK, PAPER, SEA, SUN},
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
            .add_systems(OnExit(Exercise::Odd), go_home);
    }
}

fn odd(running: &Running) -> Option<(&[&'static Word], usize)> {
    match running.task()? {
        Task::Odd { options, right } => Some((options, *right)),
        _ => None,
    }
}

/// Where the crab puts down one after the other. Things stand in one row, with their names over them. Cards need
/// room to be read: two behind, and back along the two in front.
fn way(here: &Here, all: &[&'static Word]) -> ([Vec3; 4], [usize; 4], bool) {
    if all.iter().all(|w| w.drawn) {
        let row = places(here, 4);
        return ([row[0], row[1], row[2], row[3]], [0, 1, 2, 3], true);
    }
    (table::four(here), [0, 1, 3, 2], false)
}

const LARGE: f32 = 1.2;

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    here: Res<Here>,
    toys: Toys,
    book: Res<Book>,
    fonts: Res<Fonts>,
    mut gaze: ResMut<Gaze>,
    crabs: Query<(Entity, &Rest, Has<Away>), With<Nipper>>,
) {
    if on.0 != Exercise::Odd {
        return;
    }
    gaze.want = table::shot(&here, running.speaker, running.shape);
    let Some((options, _)) = odd(&running) else { return };
    let (spots, way, drawn) = way(&here, options);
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
    for (turn, n) in way.into_iter().enumerate().filter(|(_, n)| *n < options.len()) {
        let (word, spot) = (options[n], spots[n]);
        let to = if drawn {
            Transform::from_translation(spot).with_scale(Vec3::splat(LARGE))
        } else {
            table::card(spot)
        };
        let from = Transform::from_translation(spot + ASIDE + Vec3::Y * 0.26).with_scale(Vec3::splat(0.5));
        let flight = Flies { wait: COMES + turn as f32 * EACH, long: 0.30, high: 0.22, ..Flies::new(from, to) };
        let touch = Touchable { row: if drawn { 0 } else { n / 2 }, ..Touchable::new(n, 0.15 * LARGE) };
        let touch = if drawn { touch } else { Touchable { half: 0.13 * table::CARD, up: 0.0, ..touch } };
        let mut e = if drawn {
            toys.word(&mut commands, &word.id, to)
        } else {
            toys.piece(&mut commands, "card", to)
        };
        if drawn {
            e.with_child(toys.shadow());
        }
        let e = e.insert((OfTask, Prop, Thing(n), touch, flight)).id();
        let tag = Nametag { inside: !drawn, ..Nametag::over(e, &touch) };
        named(&mut commands, &fonts, tag, word.text().get(book.to()));
    }
    running.comes = COMES + options.len() as f32 * EACH + 0.35;
}

/// She hurries from place to place, and waits in front.
fn crab(
    time: Res<Time>,
    running: Res<Running>,
    here: Res<Here>,
    mut crabs: Query<(&mut Rest, &mut Transform, &Away), With<Nipper>>,
) {
    let Some((options, _)) = odd(&running) else { return };
    let (spots, way, _) = way(&here, options);
    let turn = ((running.t - COMES * 0.4) / EACH).max(0.0) as usize;
    let goal = match way.get(turn) {
        Some(n) if running.step == Step::Coming => spots[*n] + ASIDE,
        _ => here.tray(),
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
    let drawn = options.iter().all(|w| w.drawn);
    let chosen = if let Answer::Choose(n) = on.answer { n } else { usize::MAX };
    // On a card the letters have the colour, over a thing the paper has it.
    let told = |commands: &mut Commands, tag: Nametag, text: &str, colour: Color| {
        let (back, ink) = if tag.inside { (PAPER, colour) } else { (if colour == INK { SUN } else { colour }, PAPER) };
        let ink = if back == SUN { INK } else { ink };
        name(commands, &fonts, tag, text, back, ink);
    };
    for (e, t, at, touch) in &things {
        let text = options[t.0].text();
        let both = format!("{}\n{}", text.get(book.to()), text.get(book.from()));
        // Now everybody may know what they all mean.
        tags.iter().filter(|x| x.1.on == e).for_each(|x| commands.entity(x.0).despawn());
        let tag = Nametag { inside: !drawn, ..Nametag::over(e, touch) };
        if t.0 == right {
            if on.outcome.mark == Mark::Wrong {
                told(&mut commands, tag, &both, SEA);
            }
            // She takes it back, a little ashamed.
            if let (Mark::Right, Some(crab)) = (on.outcome.mark, crabs.iter().next()) {
                let to = Transform::from_translation(crab.0.translation + Vec3::new(0.0, 0.30, 0.0))
                    .with_scale(at.scale * 0.6)
                    .with_rotation(at.rotation);
                commands.entity(e).insert(Flies { long: 0.6, high: 0.5, turns: 1.0, ..Flies::new(*at, to) });
            } else {
                commands.entity(e).insert(Bounce::new(at.scale, -0.5));
            }
        } else {
            let wrong = t.0 == chosen;
            told(&mut commands, tag, &both, if wrong { CORAL } else { INK });
            commands.entity(e).insert(Bounce::new(at.scale, if wrong { 0.4 } else { -0.2 }));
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
        commands.trigger(Touched { n, thing, at: at.translation() });
    }
}
