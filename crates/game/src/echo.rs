// SPDX-License-Identifier: Apache-2.0
//! Somebody says a line, the shell horn goes up, and the player says it too. Then it is heard once more, and
//! the player judges. Nothing is recorded, and nothing counts against anybody.

use crate::{
    args::Args,
    book::Book,
    camera::{Eye, Gaze, on_screen},
    faults::Covers,
    focus::Item,
    frame::{Asked, Came, Exercise, Give, OfTask, Running, Step, paper_button, tr},
    hands::{self, Press},
    keyboard::lang_name,
    person::{Mood, Person, joy},
    stage::Here,
    talk::{self, Spoken},
    things::{Flies, Toys},
    ui::{self, Fonts, Free, INK, Moves, PAPER, SEA, SUN, Tap, label, paper},
    voice::{Effect, Say, Speech, heard},
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    content::{Line, Who},
    play::{Answer, Said},
    round::Task,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Beat {
    #[default]
    Rest,
    /// They say it.
    Hear,
    /// The player reads what to say, and nobody has said it.
    First,
    /// The player says it into the horn.
    You,
    /// It is heard once more.
    Again,
    Judge,
}

#[derive(Resource, Default)]
struct Echo {
    beat: Beat,
    t: f32,
    /// How long the line is when it is said.
    long: f32,
    heard: bool,
    said: bool,
}

/// The shell that is held to the mouth.
#[derive(Component)]
struct Horn(Transform);

/// What is asked of the player right now: to say it, and then to judge.
#[derive(Component)]
struct Panel;

/// A ring around the horn while the player speaks, and how wide the widest is.
#[derive(Component)]
struct Ring(f32);

const ROUND: f32 = 170.0;

#[derive(Component, Clone, Copy)]
struct Verdict(Said);

/// Ends the player's turn before its time is up.
#[derive(Component)]
struct Ready;

pub struct EchoPlugin;

impl Plugin for EchoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Echo>()
            .add_observer(asked)
            .add_observer(came)
            .add_systems(Update, ((by_itself, judge, beat).chain(), horn, rings).run_if(in_state(Exercise::Echo)))
            .add_systems(OnExit(Exercise::Echo), |mut echo: ResMut<Echo>| *echo = Echo::default());
    }
}

fn line(running: &Running) -> Option<&'static Line> {
    match running.task()? {
        Task::Say { line } => Some(line),
        _ => None,
    }
}

/// Seconds to read or say a text.
fn takes(text: &str) -> f32 {
    0.7 + text.chars().count() as f32 * 0.055
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut echo: ResMut<Echo>,
    mut running: ResMut<Running>,
    here: Res<Here>,
    book: Res<Book>,
    toys: Toys,
    mut gaze: ResMut<Gaze>,
) {
    let (Exercise::Echo, Some(line)) = (on.0, line(&running)) else { return };
    let text = line.text().get(book.to()).to_string();
    // In the exam the player speaks first, from what it means, and hears it afterwards.
    let alone = running.question.as_ref().is_some_and(|q| q.model.is_some());
    let long = takes(&text) * if alone { 2.0 } else { 1.0 };
    *echo = Echo { beat: if alone { Beat::First } else { Beat::Hear }, long, ..default() };
    // The line is said here, and the turn of the player comes after more than that.
    (running.comes, running.own_ask) = (f32::MAX, true);
    let shot = talk::view(&here, running.roles, running.shape, 1.0);
    gaze.want = [shot; 2];
    // The horn lies in front, and goes up when it is the player's turn.
    let wide = running.shape > 1.2;
    let spot = if wide { Vec2::new(0.0, -0.74) } else { Vec2::new(0.0, -0.40) };
    let to = Transform::from_translation(shot.place(spot, shot.away * 0.62, running.shape))
        .with_rotation(Quat::from_rotation_y(shot.yaw - 0.9))
        .with_scale(Vec3::splat(if wide { 0.8 } else { 0.72 }));
    let from = to.with_translation(to.translation - Vec3::Y * 1.2).with_scale(Vec3::splat(0.2));
    toys.piece(&mut commands, "shell-horn", from).insert((
        OfTask,
        Horn(to),
        Flies { wait: 30.0, ..Flies::new(from, to) },
    ));
}

fn beat(
    mut commands: Commands,
    time: Res<Time>,
    mut echo: ResMut<Echo>,
    mut running: ResMut<Running>,
    (book, fonts, speech): (Res<Book>, Res<Fonts>, Res<Speech>),
    mut horns: Query<&mut Flies, With<Horn>>,
    places: Query<(Entity, &Transform), With<Horn>>,
    mut people: Query<&mut Person>,
    panels: Query<Entity, With<Panel>>,
    ready: Query<&Tap, With<Ready>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut say: MessageWriter<Say>,
) {
    let Some(own) = line(&running) else { return };
    let e = &mut *echo;
    e.t += time.delta_secs();
    e.heard |= speech.busy() && speech.since <= e.t;
    let text = own.text();
    let (words, meaning) = (text.get(book.to()), text.get(book.from()));
    let clip = |slow| Say { lang: book.to(), id: own.id.clone(), slow };
    let voiced = book.save.settings.voices && heard(book.to(), &own.id);
    let over = match (voiced, e.heard) {
        (true, true) => !speech.busy(),
        (true, false) => e.t > takes(words) + 2.0,
        _ => e.t > takes(words),
    };
    let next = |e: &mut Echo, beat| (e.beat, e.t, e.heard) = (beat, 0.0, false);
    match e.beat {
        Beat::First if e.t > 0.7 => {
            next(e, Beat::You);
            horns.iter_mut().for_each(|mut h| (h.wait, h.t) = (0.0, 0.0));
            people.iter_mut().for_each(|mut p| (p.act, p.mood, p.look) = (Some("listen"), Mood::Glad, None));
            let shown = running.question.as_ref().and_then(|q| Some((q.read.clone()?, q.aloud)));
            yours(&mut commands, &fonts, &book, shown, (running.shape > 1.2, running.low.is_some()));
        }
        Beat::Hear => {
            const FIRST: f32 = 0.7;
            if e.t >= FIRST && !e.said {
                e.said = true;
                let who = running.roles.voice;
                let second = running.roles.taker().0;
                let speaker = (who.unwrap_or(Who::You), second);
                talk::speak(&mut commands, &fonts, &book, speaker, (words, meaning), true, talk::LINE);
                say.write(clip(book.save.settings.slow));
                for mut p in &mut people {
                    (p.speaks, p.mood, p.look) = (Some(p.who) == who, Mood::Glad, None);
                }
            }
            if e.said && e.t > FIRST + 0.8 && over {
                if e.heard {
                    e.long = speech.length().max(1.0);
                }
                next(e, Beat::You);
                horns.iter_mut().for_each(|mut h| (h.wait, h.t) = (0.0, 0.0));
                people.iter_mut().for_each(|mut p| (p.speaks, p.act) = (false, Some("listen")));
                yours(&mut commands, &fonts, &book, None, (running.shape > 1.2, running.low.is_some()));
            }
        }
        // Nobody hurries: twice as long as it took them, and a breath.
        Beat::You => {
            let done = ready.iter().any(|t| t.hit) || keys.any_just_pressed([KeyCode::Space, KeyCode::Enter]);
            if done && e.t > 0.4 || e.t > e.long * 2.0 + 2.0 {
                next(e, Beat::Again);
                panels.iter().for_each(|p| commands.entity(p).despawn());
                say.write(clip(false));
                let who = running.roles.voice;
                if running.question.as_ref().is_some_and(|q| q.model.is_some()) {
                    let speaker = (who.unwrap_or(Who::You), running.roles.taker().0);
                    talk::speak(&mut commands, &fonts, &book, speaker, (words, meaning), true, talk::LINE);
                }
                people.iter_mut().for_each(|mut p| p.speaks = Some(p.who) == who);
            }
        }
        Beat::Again if e.t > 0.5 && over => {
            next(e, Beat::Judge);
            running.comes = 0.0;
            verdicts(&mut commands, &fonts, &book, (running.shape > 1.2, running.low.is_some()));
            // The horn has done its work.
            for (h, at) in &places {
                let to = Transform { scale: Vec3::splat(0.001), ..*at };
                commands.entity(h).insert(Flies { gone: true, long: 0.3, high: 0.1, ..Flies::new(*at, to) });
            }
        }
        _ => {}
    }
}

/// How wide the two answers are together on a phone held sideways.
const ROW: f32 = 290.0;

/// The place for everything that is asked, above the buttons of the round.
fn panel(p: &mut Commands, (wide, low): (bool, bool), inside: impl FnOnce(&mut ChildSpawnerCommands)) {
    let whole = Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: if wide { AlignItems::End } else { AlignItems::Center },
        justify_content: JustifyContent::End,
        ..default()
    };
    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(if low { 8 } else { 12 }),
        // On a wide screen at the side, off the cheek of whoever stands there.
        width: match () {
            () if low => px(ROW),
            () if wide => percent(34),
            () => Val::Auto,
        },
        // Held sideways a phone has them at its lower edge, for the line is above them.
        margin: UiRect::bottom(match () {
            () if low => px(8),
            () if wide => percent(18),
            () => px(132),
        }),
        ..default()
    };
    p.spawn((OfTask, Panel, Free, whole, GlobalZIndex(3), Pickable::IGNORE)).with_children(|p| {
        p.spawn((column, Pickable::IGNORE)).with_children(inside);
    });
}

fn button(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    text: &str,
    what: impl Bundle,
    (size, colour): (f32, Color),
    wait: f32,
) {
    p.spawn((
        (what, Covers("choice"), Item),
        Tap::default(),
        Moves::up(wait),
        ui::unseen(),
        paper_button(colour),
        Node {
            min_height: px(size * 3.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(size * 1.15), px(6)),
            border_radius: BorderRadius::all(px(size * 1.5)),
            ..default()
        },
    ))
    .with_child((
        label(text, &fonts.bold, size, if colour == SEA { PAPER } else { INK }),
        TextLayout::justify(Justify::Center),
    ));
}

/// The player's turn. In the exam it says what to say, and whether that is to be read as it stands there.
fn yours(commands: &mut Commands, fonts: &Fonts, book: &Book, shown: Option<(String, bool)>, wide: (bool, bool)) {
    // The horn is open for the player: rings go into it from all around.
    for i in 0..3 {
        commands.spawn((
            OfTask,
            Panel,
            (Ring(i as f32 / 3.0), Covers("rings")),
            UiTransform::from_scale(Vec2::ZERO),
            BorderColor::all(PAPER),
            Node {
                position_type: PositionType::Absolute,
                width: px(ROUND),
                height: px(ROUND),
                border: UiRect::all(px(4)),
                border_radius: BorderRadius::all(px(ROUND / 2.0)),
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
    // Who was told what to say needs no call, but a button for when it is said.
    let done = if shown.is_some() { "say.done" } else { "say.now" };
    panel(commands, wide, |p| {
        if let Some((text, aloud)) = shown {
            let card = Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6),
                max_width: px(if wide.1 { ROW } else { 340.0 }),
                padding: UiRect::axes(px(20), px(12)),
                border_radius: BorderRadius::all(px(24)),
                ..default()
            };
            p.spawn((Moves::up(0.0), ui::unseen(), Covers("choice"), paper(PAPER), card)).with_children(|p| {
                let ask = tr(book, if aloud { "line.read" } else { "line.say" }).replace("{lang}", lang_name(book));
                p.spawn(label(ask, &fonts.bold, 15.0, SEA));
                let size = if wide.1 || text.chars().count() > 60 { 18.0 } else { 21.0 };
                p.spawn((label(text, &fonts.bold, size, INK), TextLayout::justify(Justify::Center)));
            });
        }
        button(p, fonts, tr(book, done), Ready, (21.0, SEA), 0.25);
    });
}

fn verdicts(commands: &mut Commands, fonts: &Fonts, book: &Book, wide: (bool, bool)) {
    let size = if wide.1 { 18.0 } else { 21.0 };
    panel(commands, wide, |p| {
        let pill = Node { padding: UiRect::axes(px(20), px(9)), border_radius: BorderRadius::all(px(22)), ..default() };
        p.spawn((Moves::up(0.0), ui::unseen(), paper(PAPER), pill)).with_child(label(
            tr(book, "say.how"),
            &fonts.bold,
            18.0,
            INK,
        ));
        let row = Node { column_gap: px(11), align_items: AlignItems::Center, ..default() };
        p.spawn((row, Pickable::IGNORE)).with_children(|p| {
            button(p, fonts, tr(book, "say.close"), Verdict(Said::Close), (size, PAPER), 0.1);
            button(p, fonts, tr(book, "say.good"), Verdict(Said::Good), (size, SUN), 0.2);
        });
        button(p, fonts, tr(book, "say.skip"), Verdict(Said::Skipped), (15.0, PAPER), 0.35);
    });
}

fn judge(
    mut commands: Commands,
    echo: Res<Echo>,
    running: Res<Running>,
    keys: Res<ButtonInput<KeyCode>>,
    pressed: Query<(&Verdict, &Tap)>,
) {
    if echo.beat != Beat::Judge || !running.is_open() {
        return;
    }
    let by_key = [(KeyCode::Digit1, Said::Close), (KeyCode::Digit2, Said::Good), (KeyCode::Digit3, Said::Skipped)];
    let by_key = by_key.iter().find(|k| keys.just_pressed(k.0)).map(|k| k.1);
    if let Some(said) = pressed.iter().find(|p| p.1.hit).map(|p| p.0.0).or(by_key) {
        commands.trigger(Give(Answer::Said(said)));
    }
}

fn came(
    on: On<Came>,
    mut commands: Commands,
    mut echo: ResMut<Echo>,
    mut running: ResMut<Running>,
    panels: Query<Entity, With<Panel>>,
    mut lines: Query<&mut Moves, With<Spoken>>,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
) {
    let (Exercise::Echo, Answer::Said(said)) = (running.exercise, &on.answer) else { return };
    echo.beat = Beat::Rest;
    panels.iter().for_each(|p| commands.entity(p).despawn());
    lines.iter_mut().for_each(|mut m| (m.leaving, m.t) = (true, 0.0));
    let two = people.iter().count() > 1;
    for mut p in &mut people {
        (p.act, p.mood) = match said {
            Said::Good => (Some(joy(p.second, two)), Mood::Glad),
            Said::Close => (Some("nod"), Mood::Glad),
            Said::Skipped => (Some("nod"), Mood::Calm),
        };
    }
    running.stays = if *said == Said::Skipped { 0.7 } else { 1.7 };
    if *said == Said::Good {
        effects.write(Effect::Bloom);
    }
}

/// The horn lives while somebody speaks into it.
fn horn(time: Res<Time>, echo: Res<Echo>, mut all: Query<(&Horn, &mut Transform), Without<Flies>>) {
    let t = time.elapsed_secs();
    for (h, mut place) in &mut all {
        let strong = if echo.beat == Beat::You { 1.0 } else { 0.25 };
        place.translation = h.0.translation + Vec3::Y * (t * 2.1).sin() * 0.012;
        place.rotation = h.0.rotation * Quat::from_rotation_z((t * 7.0).sin() * 0.05 * strong - 0.12);
        place.scale = h.0.scale * (1.0 + (t * 9.0).sin() * 0.025 * strong);
    }
}

/// They stay around the horn, wherever that is on the screen.
fn rings(
    time: Res<Time>,
    ui: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    horns: Query<&GlobalTransform, With<Horn>>,
    mut all: Query<(&mut Ring, &mut Node, &mut UiTransform, &mut BorderColor)>,
) {
    let (Ok(w), Ok(eye), Some(horn)) = (windows.single(), eye.single(), horns.iter().next()) else { return };
    // The model stands on its origin.
    let Some(at) = on_screen(horn.transform_point(Vec3::Y * 0.14), eye, w.size()).map(|p| p / ui.0) else { return };
    for (mut r, mut node, mut shape, mut colour) in &mut all {
        r.0 = (r.0 + time.delta_secs() * 0.55).fract();
        (node.left, node.top) = (px(at.x - ROUND / 2.0), px(at.y - ROUND / 2.0));
        shape.scale = Vec2::splat(1.60 - r.0 * 1.15);
        *colour = BorderColor::all(PAPER.with_alpha(r.0.powi(2) * (1.0 - r.0) * 4.0));
    }
}

fn by_itself(
    args: Res<Args>,
    echo: Res<Echo>,
    running: Res<Running>,
    ready: Query<Entity, With<Ready>>,
    verdicts: Query<(Entity, &Verdict)>,
    mut commands: Commands,
) {
    if !args.auto || echo.t < 1.6 {
        return;
    }
    if echo.beat == Beat::You && args.hands.is_some() {
        ready.iter().for_each(|e| commands.trigger(Press::node(e)));
    }
    if echo.beat == Beat::Judge && running.step == Step::Open {
        // Nobody sounds perfect every time.
        let said = if running.errs() { Said::Close } else { Said::Good };
        let on = verdicts.iter().find(|v| v.1.0 == said).map(|v| Press::node(v.0));
        hands::answer(&mut commands, &args, on, Answer::Said(said));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The button that says one has spoken, and those with which one judges oneself, hear a finger where they are drawn.
    #[test]
    fn a_finger_ends_the_turn_and_judges() {
        let mut count = 0;
        for (screen, wide) in [
            (Vec2::new(390.0, 845.0), (false, false)),
            (Vec2::new(845.0, 390.0), (true, true)),
            (Vec2::new(1280.0, 720.0), (true, false)),
        ] {
            for direction in falatide_core::Direction::all() {
                let (book, tasks) = crate::laid::exam(direction);
                // The exam between the two kinds of Portuguese has none.
                let Some(task) = tasks.into_iter().find(|t| matches!(t, Task::Say { .. })) else { continue };
                count += 1;
                let mut app = crate::laid::app(screen, crate::insets::Insets::default());
                crate::laid::with_fingers(&mut app);
                let there = |mut all: Query<&mut Moves>| all.iter_mut().for_each(|mut m| (m.t, m.wait) = (1.0, 0.0));
                app.add_systems(Update, (there, judge, beat).chain()).add_message::<Say>().init_resource::<Speech>();
                app.insert_resource(crate::laid::asks(&task, Exercise::Echo));
                app.insert_resource(Echo { beat: Beat::You, t: 1.0, long: 60.0, ..default() });
                let fonts = Fonts { bold: default(), text: default() };
                let mut commands = app.world_mut().commands();
                yours(&mut commands, &fonts, &book, Some(("Bom dia!".into(), true)), wide);
                app.insert_resource(Fonts { bold: default(), text: default() }).insert_resource(book);
                (0..3).for_each(|_| app.update());
                let world = app.world_mut();
                let ready = world.query_filtered::<Entity, With<Ready>>().single(world).unwrap();
                let at = crate::laid::rect(&app, ready).center();
                assert_eq!(crate::laid::finger(&mut app, at), []);
                assert!(app.world().resource::<Echo>().beat == Beat::Again, "{screen} {}", direction.key());
                crate::laid::clear(&mut app);
                for said in [Said::Close, Said::Good, Said::Skipped] {
                    app.insert_resource(Echo { beat: Beat::Judge, ..default() });
                    let (book, _) = crate::laid::exam(direction);
                    verdicts(&mut app.world_mut().commands(), &fonts, &book, wide);
                    (0..3).for_each(|_| app.update());
                    let world = app.world_mut();
                    let one = world.query::<(Entity, &Verdict)>().iter(world).find(|v| v.1.0 == said).unwrap().0;
                    let at = crate::laid::rect(&app, one).center();
                    assert_eq!(crate::laid::finger(&mut app, at), [Answer::Said(said)], "{screen} {}", direction.key());
                    crate::laid::clear(&mut app);
                }
            }
        }
        assert!(count > 24, "{count}");
    }
}
