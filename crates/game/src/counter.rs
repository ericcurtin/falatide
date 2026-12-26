// SPDX-License-Identifier: Apache-2.0
//! Somebody wants something. The player puts it on the tray, more of one by taking it again, and rings the bell.

use crate::{
    args::Args,
    book::Book,
    camera::Gaze,
    frame::{Asked, Came, Exercise, Give, OfTask, Running},
    hands,
    person::Person,
    stage::{Bell, Here},
    table::{self, Prop, places},
    things::{Bounce, Flies, Toys},
    touch::{Hangs, Nametag, Touchable, Touched, name},
    ui::{CORAL, Fonts, INK, SUN},
    voice::Effect,
};
use bevy::prelude::*;
use falatide_core::{
    content::{Order, Word},
    play::{Answer, Mark, Note, Slip},
    round::Task,
};

/// A thing on the shelf, by its place.
#[derive(Component)]
struct Offered(usize);

/// One that is on the tray: which, and the how manieth thing there.
#[derive(Component, Clone, Copy)]
struct Taken {
    kind: usize,
    place: usize,
}

#[derive(Component)]
struct Tray;

/// How many of a thing are on the tray.
#[derive(Component)]
struct Count(usize);

/// Numbers of what can be touched beside the things.
const TRAY: usize = 100;
const BELL: usize = 101;
/// How large things are on the tray.
const SMALL: f32 = 0.66;
/// And how large on the shelf.
const LARGE: f32 = 1.2;
/// The most of one thing on the tray, as in the rules.
const LAYER: usize = 10;

pub struct CounterPlugin;

impl Plugin for CounterPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(asked)
            .add_observer(touched)
            .add_observer(came)
            .add_systems(Update, (keys, by_itself, counts).run_if(in_state(Exercise::Counter)))
            .add_systems(OnExit(Exercise::Counter), |mut commands: Commands, all: Query<Entity, With<Bell>>| {
                all.iter().for_each(|e| _ = commands.entity(e).remove::<Touchable>());
            });
    }
}

fn serve(running: &Running) -> Option<(&'static Order, &[&'static Word])> {
    match running.task()? {
        Task::Serve { order, shelf } => Some((order, shelf)),
        _ => None,
    }
}

/// Where the things on the tray lie: rows of five, two deep, and then a layer on top.
fn on_tray(tray: Vec3, n: usize) -> Transform {
    let (layer, n) = (n / LAYER, n % LAYER);
    let x = (n % 5) as f32 * 0.135 - 0.27 + if layer % 2 == 1 { 0.05 } else { 0.0 };
    let z = (n / 5) as f32 * 0.19 - 0.09;
    Transform::from_translation(tray + Vec3::new(x, 0.035 + layer as f32 * 0.13, z))
        .with_rotation(Quat::from_rotation_y((n as f32 * 1.7).sin() * 0.4))
        .with_scale(Vec3::splat(SMALL))
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    here: Res<Here>,
    toys: Toys,
    mut gaze: ResMut<Gaze>,
    fonts: Res<Fonts>,
    bells: Query<Entity, With<Bell>>,
) {
    if on.0 != Exercise::Counter {
        return;
    }
    running.comes = 1.5;
    let Some((_, shelf)) = serve(&running) else { return };
    let spots = places(&here, shelf.len());
    let edge = [here.tray() + Vec3::new(0.40, 0.0, 0.22), here.tray() + Vec3::new(-0.20, 0.0, 0.22)];
    let all: Vec<Vec3> = spots.iter().chain(&edge).copied().collect();
    gaze.want = table::shot(&here, &running.roles.all(), running.shape, &all, Vec2::new(0.24, 0.40));
    if shelf.len() > 4 {
        table::step(&mut commands, &toys, &here);
    }
    for (n, (word, at)) in shelf.iter().zip(&spots).enumerate() {
        let to = Transform::from_translation(*at)
            .with_rotation(Quat::from_rotation_y((n as f32 * 2.4).sin() * 0.3))
            .with_scale(Vec3::splat(LARGE));
        let touch =
            Touchable { row: usize::from(n >= shelf.len() / 2), scale: LARGE, ..Touchable::new(n, 0.15 * LARGE) };
        let e = toys
            .word(&mut commands, &word.id, to)
            .with_child(toys.shadow())
            .insert((OfTask, Prop, Offered(n), touch, Flies::down(to, 0.25 + n as f32 * 0.08)))
            .id();
        let count = name(&mut commands, &fonts, Nametag::on(e, &touch, Hangs::Corner), "", SUN, INK);
        commands.entity(count).insert(Count(n));
    }
    let tray = Transform::from_translation(here.tray());
    toys.piece(&mut commands, "tray", tray).insert((
        OfTask,
        Prop,
        Tray,
        Touchable { row: 2, ..Touchable::new(TRAY, 0.12) },
        Flies::down(tray, 0.05),
    ));
    let touch = Touchable { row: 2, ..Touchable::new(BELL, 0.09) };
    if let Some(bell) = bells.iter().next() {
        commands.entity(bell).insert(touch);
        return;
    }
    let bell = Transform::from_translation(here.tray() + Vec3::new(0.56, 0.0, 0.02));
    toys.piece(&mut commands, "bell", bell).with_child(toys.shadow()).insert((
        OfTask,
        Prop,
        touch,
        Flies::down(bell, 0.15),
    ));
}

fn touched(
    on: On<Touched>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    here: Res<Here>,
    toys: Toys,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
    shelf: Query<(&Offered, &Transform)>,
    taken: Query<(Entity, &Taken, &Transform)>,
) {
    if running.exercise != Exercise::Counter {
        return;
    }
    let Some(word) = serve(&running).map(|(_, all)| all.get(on.n).copied()) else { return };
    people.iter_mut().for_each(|mut p| p.look = Some(on.at));
    let size = if on.n < TRAY { LARGE } else { 1.0 };
    commands.entity(on.thing).insert(Bounce::new(Vec3::splat(size), 0.35));
    let Some(play) = running.play.as_mut() else { return };
    match on.n {
        BELL => {
            effects.write(Effect::Bell);
            commands.trigger(Give(Answer::Ready));
        }
        TRAY => {
            // The last one goes back to where it came from.
            let Some((e, t, at)) = taken.iter().max_by_key(|t| t.1.place) else { return };
            if play.take(t.kind) {
                let home = shelf.iter().find(|s| s.0.0 == t.kind).map_or(*at, |s| *s.1);
                effects.write(Effect::Pop);
                commands.entity(e).remove::<Taken>().insert(Flies { gone: true, long: 0.35, ..Flies::new(*at, home) });
            }
        }
        kind => {
            let Some(word) = word else { return };
            if !play.put(kind) {
                return;
            }
            let place = taken.iter().map(|t| t.1.place + 1).max().unwrap_or(0);
            let from = shelf.iter().find(|s| s.0.0 == kind).map_or(Transform::from_translation(on.at), |s| *s.1);
            let to = on_tray(here.tray(), place);
            toys.word(&mut commands, &word.id, from).insert((
                OfTask,
                Prop,
                Taken { kind, place },
                Flies { long: 0.38, high: 0.38, ..Flies::new(from, to) },
            ));
        }
    }
}

/// Numbers over the things that are on the tray.
fn counts(running: Res<Running>, mut tags: Query<(&Count, &mut Node, &Children)>, mut texts: Query<&mut Text>) {
    let Some(play) = &running.play else { return };
    for (c, mut node, children) in &mut tags {
        let n = play.tray().get(&c.0).copied().unwrap_or(0);
        let show = if n > 0 { Display::Flex } else { Display::None };
        if node.display != show {
            node.display = show;
        }
        for child in children {
            if let Ok(mut t) = texts.get_mut(*child) {
                let new = n.to_string();
                if t.0 != new {
                    t.0 = new;
                }
            }
        }
    }
}

fn came(
    on: On<Came>,
    mut commands: Commands,
    running: Res<Running>,
    here: Res<Here>,
    book: Res<Book>,
    fonts: Res<Fonts>,
    toys: Toys,
    shelf: Query<(Entity, &Offered, &Touchable)>,
    taken: Query<(Entity, &Taken, &Transform)>,
    tray: Query<(Entity, &Transform), With<Tray>>,
) {
    let Some((order, all)) = serve(&running) else { return };
    let out = &on.outcome;
    // What is wrong shows itself, on the tray or on the shelf.
    if let Some(Note::Tray(slips)) = &out.note {
        for slip in slips.iter().filter(|s| !matches!(s, Slip::Missing { .. })) {
            let kind = all.iter().position(|w| w.id == slip.word());
            for (e, _, at) in taken.iter().filter(|t| Some(t.1.kind) == kind) {
                commands.entity(e).insert(Bounce::new(at.scale, -0.6));
            }
            if let (Slip::Wrong { word }, Some((e, _, touch))) = (slip, shelf.iter().find(|s| Some(s.1.0) == kind)) {
                let text = all
                    .iter()
                    .find(|w| w.id == *word)
                    .map_or(String::new(), |w| format!("{}\n{}", w.text().get(book.to()), w.text().get(book.from())));
                if out.mark == Mark::Wrong {
                    name(&mut commands, &fonts, Nametag::on(e, touch, Hangs::Below), &text, CORAL, INK);
                }
            }
        }
    }
    let (second, who) = running.roles.taker();
    let hands = here.hands(second, who);
    match out.mark {
        Mark::Right | Mark::Noted => {
            // Tray and all go to the one who asked.
            let whole = taken.iter().map(|t| (t.0, *t.2)).chain(tray.iter().map(|t| (t.0, *t.1)));
            for (e, at) in whole {
                let to = at.with_translation(hands + (at.translation - here.tray()) * 0.8).with_scale(at.scale * 0.8);
                commands.entity(e).insert(Flies { wait: 0.0, long: 0.8, high: 0.35, ..Flies::new(at, to) });
            }
        }
        Mark::Wrong => {
            // The tray as it should have been.
            for (e, _, at) in &taken {
                let to = Transform { scale: Vec3::splat(0.001), ..*at };
                commands.entity(e).insert(Flies { gone: true, long: 0.3, ..Flies::new(*at, to) });
            }
            let right = order.items.iter().flat_map(|i| std::iter::repeat_n(&i.word, usize::from(i.count)));
            for (n, id) in right.enumerate() {
                let to = on_tray(here.tray(), n);
                let flight = Flies::down(to, 0.45 + n as f32 * 0.07);
                toys.word(&mut commands, id, to).insert((OfTask, Prop, flight));
            }
        }
        _ => {}
    }
}

/// Enter rings the bell, and Backspace takes back.
fn keys(
    mut commands: Commands,
    running: Res<Running>,
    keys: Res<ButtonInput<KeyCode>>,
    things: Query<(Entity, &Touchable, &GlobalTransform)>,
) {
    let n = match () {
        () if !running.is_open() => return,
        () if keys.just_pressed(KeyCode::Enter) => BELL,
        () if keys.just_pressed(KeyCode::Backspace) => TRAY,
        () => return,
    };
    if let Some((thing, _, at)) = things.iter().find(|t| t.1.n == n) {
        commands.trigger(Touched { n, thing, at: at.translation() });
    }
}

/// What a player who knows everything would do next.
fn wanted(order: &Order, all: &[&'static Word], tray: impl Fn(usize) -> u8, errs: bool) -> usize {
    let more = order.items.iter().find_map(|i| {
        let kind = all.iter().position(|w| w.id == i.word)?;
        (tray(kind) < i.count).then_some((kind, tray(kind) + 1 == i.count))
    });
    match more {
        // One too few of the last thing.
        Some((kind, last)) if errs && last && order.items.last().is_some_and(|i| all[kind].id == i.word) => BELL,
        Some((kind, _)) => kind,
        None => BELL,
    }
}

fn by_itself(
    args: Res<Args>,
    time: Res<Time>,
    running: Res<Running>,
    things: Query<(Entity, &Touchable, &GlobalTransform)>,
    mut commands: Commands,
    mut wait: Local<f32>,
) {
    if !args.auto || !running.is_open() || running.t < 1.2 {
        *wait = 0.0;
        return;
    }
    *wait -= time.delta_secs();
    let (Some((order, all)), Some(play)) = (serve(&running), &running.play) else { return };
    if *wait > 0.0 {
        return;
    }
    *wait = 0.55;
    let n = wanted(order, all, |k| play.tray().get(&k).copied().unwrap_or(0), running.errs());
    if let Some((thing, _, at)) = things.iter().find(|t| t.1.n == n) {
        hands::take(&mut commands, &args, Touched { n, thing, at: at.translation() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::content::a1;

    #[test]
    fn everything_has_room_on_the_tray() {
        let all: Vec<Vec3> = (0..17).map(|n| on_tray(Vec3::ZERO, n).translation).collect();
        assert!(all.iter().all(|p| p.x.abs() < 0.33 && p.z.abs() < 0.2 && p.y < 0.25));
        for i in 0..all.len() {
            assert!((0..i).all(|k| all[i].distance(all[k]) > 0.12), "{i}");
        }
    }

    #[test]
    fn the_show_fills_the_tray_and_makes_one_mistake() {
        let order = &a1().unit("u05").unwrap().orders[2];
        let all: Vec<&'static Word> = ["egg", "beer", "salad", "lemon"].map(|id| a1().word(id).unwrap()).to_vec();
        for errs in [false, true] {
            let mut tray = [0u8; 4];
            loop {
                let n = wanted(order, &all, |k| tray[k], errs);
                if n == BELL {
                    break;
                }
                tray[n] += 1;
            }
            assert_eq!(tray, [2, 0, 1, if errs { 0 } else { 1 }]);
        }
    }
}
