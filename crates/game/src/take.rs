// SPDX-License-Identifier: Apache-2.0
//! Four things lie on the table, and the player takes the one that is named. Words that nobody can put on a
//! table are painted on boards. It is what bottles are at the harbour.

use crate::{
    args::Args,
    boards::{self, Boards},
    book::Book,
    camera::Gaze,
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Running},
    hands,
    person::Person,
    stage::Here,
    table::{self, Prop},
    things::{Bounce, Flies, Toys},
    touch::{Hangs, Nametag, Touchable, Touched, name},
    ui::{self, CORAL, Fonts, PAPER, SEA},
};
use bevy::prelude::*;
use falatide_core::{
    content::Word,
    play::{Answer, Mark, Note},
    round::Task,
};

#[derive(Component)]
struct Choice(usize);

pub struct TakePlugin;

impl Plugin for TakePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Boards>()
            .add_observer(asked)
            .add_observer(touched)
            .add_observer(came)
            .add_observer(helped)
            .add_systems(Update, by_itself.run_if(in_state(Exercise::Take)));
    }
}

/// The options, which is right, and whether they are words of the language learned.
fn pick(running: &Running) -> Option<(&'static Word, &[&'static Word], usize, bool)> {
    match running.task()? {
        Task::Pick { word, options, right, target, .. } => Some((word, options, *right, *target)),
        _ => None,
    }
}

/// Whether the things themselves lie there. Where the word is asked for, only words can answer.
fn are_things(options: &[&'static Word], target: bool) -> bool {
    !target && options.iter().all(|w| w.drawn)
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    here: Res<Here>,
    book: Res<Book>,
    toys: Toys,
    boards: Res<Boards>,
    fonts: Res<Fonts>,
    mut gaze: ResMut<Gaze>,
) {
    if on.0 != Exercise::Take {
        return;
    }
    let Some((word, options, _, target)) = pick(&running) else { return };
    let options = options.to_vec();
    let things = are_things(&options, target);
    let lang = if target { book.to() } else { book.from() };
    let spots = if things { table::four(&here) } else { boards::spots(&here) };
    let size = if things { Vec2::new(0.26, 0.42) } else { boards::REACH };
    gaze.want = table::shot(&here, &running.roles.all(), running.shape, &spots, size);
    if things {
        table::step(&mut commands, &toys, &here);
    }
    for (n, option) in options.iter().enumerate() {
        let wait = 0.1 + n as f32 * 0.1;
        if things {
            let to = Transform::from_translation(spots[n])
                .with_rotation(Quat::from_rotation_y((n as f32 * 2.1).sin() * 0.3))
                .with_scale(Vec3::splat(table::LARGE));
            let touch = Touchable { row: n / 2, scale: table::LARGE, ..Touchable::new(n, 0.15 * table::LARGE) };
            let flight = Flies::down(to, wait);
            toys.word(&mut commands, &option.id, to).with_child(toys.shadow()).insert((
                OfTask,
                Prop,
                Choice(n),
                touch,
                flight,
            ));
        } else {
            let flight = boards::grows(spots[n], wait);
            boards.put(&mut commands, &toys, &fonts, n, spots[n], flight, option.text().get(lang)).insert(Choice(n));
        }
    }
    // What is asked for is shown where its name is wanted.
    if target && word.drawn {
        let (second, who) = running.roles.taker();
        let to = Transform::from_translation(here.hands(second, who) + Vec3::Y * 0.05);
        let from = to.with_scale(Vec3::splat(0.01));
        toys.word(&mut commands, &word.id, from).insert((OfTask, Prop, Flies { wait: 0.3, ..Flies::new(from, to) }));
    }
    running.comes = 1.2;
}

fn touched(on: On<Touched>, running: Res<Running>, mut commands: Commands, mut people: Query<&mut Person>) {
    if running.exercise == Exercise::Take {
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
    all: Query<(Entity, &Choice, &Transform, &Touchable)>,
    tags: Query<(Entity, &Nametag)>,
) {
    if running.exercise != Exercise::Take {
        return;
    }
    let Some((_, options, right, target)) = pick(&running) else { return };
    let things = are_things(options, target);
    let chosen = if let Answer::Choose(n) = on.answer { n } else { usize::MAX };
    let (second, who) = running.roles.taker();
    for (e, o, at, touch) in &all {
        let text = options[o.0].text();
        let own = text.get(book.to());
        // A thing gets its name, and a board turns round and shows the other language.
        let other = if things || !target { own } else { text.get(book.from()) };
        let tag = Nametag::on(e, touch, if things { Hangs::Below } else { Hangs::Inside });
        let clear = |commands: &mut Commands| {
            tags.iter().filter(|t| t.1.on == e).for_each(|t| commands.entity(t.0).despawn());
        };
        if o.0 == right && on.outcome.mark != Mark::Wrong {
            // Into the hands of the one who asked.
            clear(&mut commands);
            let scale = if things { 1.0 } else { 0.45 };
            let to = Transform::from_translation(here.hands(second, who)).with_scale(Vec3::splat(scale));
            commands.entity(e).insert(Flies { long: 0.6, high: 0.6, turns: 1.0, ..Flies::new(*at, to) });
        } else if o.0 == right && things {
            // To the front, where there is room for its name.
            let front = (table::four(&here)[2] + table::four(&here)[3]) / 2.0;
            let to = Transform { translation: front, ..*at };
            name(&mut commands, &fonts, tag, other, SEA, PAPER);
            commands.entity(e).insert(Flies { long: 0.45, high: 0.5, turns: 1.0, ..Flies::new(*at, to) });
        } else if o.0 == right {
            // The bubble says what it means.
            commands.entity(e).insert(Bounce::new(at.scale, -0.35));
        } else if o.0 == chosen {
            clear(&mut commands);
            let (back, ink) = if things { (CORAL, ui::on(CORAL)) } else { (PAPER, boards::ink(o.0)) };
            name(&mut commands, &fonts, tag, other, back, ink);
            if things {
                commands.entity(e).insert(Bounce::new(at.scale, 0.4));
            } else {
                commands.entity(e).insert(boards::turns_round(*at));
            }
        } else if things {
            // The others make room.
            let to = Transform { scale: Vec3::splat(0.001), ..*at };
            commands.entity(e).insert(Flies { long: 0.3, high: 0.2, gone: true, ..Flies::new(*at, to) });
        } else {
            clear(&mut commands);
            commands.entity(e).insert(boards::falls(*at));
        }
    }
}

/// One that is wrong goes.
fn helped(
    on: On<Helped>,
    mut commands: Commands,
    running: Res<Running>,
    all: Query<(Entity, &Choice, &Transform)>,
    tags: Query<(Entity, &Nametag)>,
) {
    let (Exercise::Take, Note::Not(n)) = (running.exercise, &on.0) else { return };
    let Some((e, _, at)) = all.iter().find(|t| t.1.0 == *n) else { return };
    tags.iter().filter(|t| t.1.on == e).for_each(|t| commands.entity(t.0).despawn());
    let to = Transform { scale: Vec3::splat(0.001), ..*at };
    commands.entity(e).remove::<Touchable>().insert(Flies { gone: true, ..Flies::new(*at, to) });
}

fn by_itself(
    args: Res<Args>,
    running: Res<Running>,
    all: Query<(Entity, &Choice, &GlobalTransform)>,
    mut commands: Commands,
) {
    let Some((_, options, right, _)) = pick(&running) else { return };
    if !args.auto || !running.is_open() || running.t < 1.1 {
        return;
    }
    let n = if running.errs() { (right + 1) % options.len() } else { right };
    if let Some((thing, _, at)) = all.iter().find(|t| t.1.0 == n) {
        hands::take(&mut commands, &args, Touched { n, thing, at: at.translation() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::content::a1;

    #[test]
    fn things_answer_what_is_heard_and_boards_what_is_asked() {
        let all = |ids: [&str; 2]| ids.map(|id| a1().word(id).unwrap()).to_vec();
        assert!(are_things(&all(["apple", "bread"]), false));
        assert!(!are_things(&all(["apple", "bread"]), true));
        assert!(!are_things(&all(["apple", "please"]), false));
    }
}
