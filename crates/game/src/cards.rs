// SPDX-License-Identifier: Apache-2.0
//! Four cards with words stand on the table. The player takes the one that fits what is heard or read. It is
//! what bottles are at the harbour.

use crate::{
    args::Args,
    book::Book,
    camera::Gaze,
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Running},
    person::Person,
    stage::Here,
    table::{self, Prop},
    things::{Bounce, Flies, Toys},
    touch::{Nametag, Touchable, Touched, name},
    ui::{CORAL, Fonts, INK, PAPER, SEA},
};
use bevy::prelude::*;
use falatide_core::{
    content::Word,
    play::{Answer, Mark, Note},
    round::Task,
};

#[derive(Component)]
struct Card(usize);

pub struct CardsPlugin;

impl Plugin for CardsPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(asked)
            .add_observer(touched)
            .add_observer(came)
            .add_observer(helped)
            .add_systems(Update, by_itself.run_if(in_state(Exercise::Cards)));
    }
}

fn pick(running: &Running) -> Option<(&[&'static Word], usize, bool)> {
    match running.task()? {
        Task::Pick { options, right, target, .. } => Some((options, *right, *target)),
        _ => None,
    }
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    running: Res<Running>,
    here: Res<Here>,
    book: Res<Book>,
    toys: Toys,
    fonts: Res<Fonts>,
    mut gaze: ResMut<Gaze>,
) {
    if on.0 != Exercise::Cards {
        return;
    }
    gaze.want = table::shot(&here, running.speaker, running.shape);
    let Some((options, _, target)) = pick(&running) else { return };
    let lang = if target { book.to() } else { book.from() };
    let spots = table::four(&here);
    for (n, word) in options.iter().enumerate() {
        let to = table::card(spots[n]);
        let touch = Touchable { up: 0.0, row: n / 2, ..Touchable::new(n, 0.13 * table::CARD) };
        let e = toys
            .piece(&mut commands, "card", to)
            .insert((
                OfTask,
                Prop,
                Card(n),
                touch,
                Flies::down(to, 0.1 + n as f32 * 0.09),
            ))
            .id();
        name(&mut commands, &fonts, Nametag::over(e, &touch).inside(), word.text().get(lang), PAPER, INK);
    }
}

fn touched(on: On<Touched>, running: Res<Running>, mut commands: Commands, mut people: Query<&mut Person>) {
    if running.exercise == Exercise::Cards {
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
    cards: Query<(Entity, &Card, &Transform, &Touchable)>,
    tags: Query<(Entity, &Nametag)>,
) {
    if running.exercise != Exercise::Cards {
        return;
    }
    let Some((options, right, target)) = pick(&running) else { return };
    let chosen = if let Answer::Choose(n) = on.answer { n } else { usize::MAX };
    for (e, c, at, touch) in &cards {
        let tag = Nametag::over(e, touch).inside();
        let again = |commands: &mut Commands, text: &str, colour: Color| {
            tags.iter().filter(|t| t.1.on == e).for_each(|t| commands.entity(t.0).despawn());
            name(commands, &fonts, tag, text, PAPER, colour);
        };
        let text = options[c.0].text();
        let lang = if target { book.to() } else { book.from() };
        if c.0 == right {
            if on.outcome.mark == Mark::Wrong {
                again(&mut commands, text.get(lang), SEA);
                commands.entity(e).insert(Bounce::new(at.scale, -0.35));
            } else {
                tags.iter().filter(|t| t.1.on == e).for_each(|t| commands.entity(t.0).despawn());
                let hands = here.spot(false);
                let to = Transform::from_translation(hands.translation + hands.rotation * Vec3::new(0.0, 0.62, 0.38))
                    .with_scale(Vec3::splat(1.0));
                commands.entity(e).insert(Flies { long: 0.6, high: 0.6, turns: 1.0, ..Flies::new(*at, to) });
            }
        } else if c.0 == chosen {
            again(&mut commands, &format!("{}\n{}", text.get(book.to()), text.get(book.from())), CORAL);
            commands.entity(e).insert(Bounce::new(at.scale, 0.35));
        } else {
            // The others fall on their faces.
            tags.iter().filter(|t| t.1.on == e).for_each(|t| commands.entity(t.0).despawn());
            let to = at.with_rotation(Quat::IDENTITY);
            commands.entity(e).insert(Flies { long: 0.25, high: 0.03, ..Flies::new(*at, to) });
        }
    }
}

/// One that is wrong falls over.
fn helped(
    on: On<Helped>,
    mut commands: Commands,
    running: Res<Running>,
    cards: Query<(Entity, &Card, &Transform)>,
    tags: Query<(Entity, &Nametag)>,
) {
    let (Exercise::Cards, Note::Not(n)) = (running.exercise, &on.0) else { return };
    if let Some((e, _, at)) = cards.iter().find(|t| t.1.0 == *n) {
        tags.iter().filter(|t| t.1.on == e).for_each(|t| commands.entity(t.0).despawn());
        let to = at.with_rotation(Quat::IDENTITY);
        commands.entity(e).remove::<Touchable>().insert(Flies { long: 0.25, high: 0.03, ..Flies::new(*at, to) });
    }
}

fn by_itself(
    args: Res<Args>,
    running: Res<Running>,
    cards: Query<(Entity, &Card, &GlobalTransform)>,
    mut commands: Commands,
) {
    let Some((options, right, _)) = pick(&running) else { return };
    if !args.auto || !running.is_open() || running.t < 1.1 {
        return;
    }
    let n = if running.errs() { (right + 1) % options.len() } else { right };
    if let Some((thing, _, at)) = cards.iter().find(|t| t.1.0 == n) {
        commands.trigger(Touched { n, thing, at: at.translation() });
    }
}
