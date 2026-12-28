// SPDX-License-Identifier: Apache-2.0
//! A talk with somebody of the town. They say a line, with voice, face and hands, and the player chooses what to
//! say to it. Nothing is wrong, but everything leads somewhere else, and at the end there is a picture of it.

use crate::{
    args::Args,
    book::Book,
    camera::{self, Eye, Gaze, Shot, on_screen},
    faults::Covers,
    focus::Item,
    frame::{Asked, Came, Exercise, Give, Helped, Only, Roles, Running, Scene},
    hands::Press,
    how::{self, How},
    insets::Insets,
    labels,
    manner::{Manner, gives, manner},
    person::{Mood, Person, tall},
    photo::TakePicture,
    shows,
    stage::Here,
    things::{Flies, Toys},
    ui::{self, Fonts, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, label, paper, press},
    voice::{Effect, Say, Speech, heard, hears},
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    content::{self, Talk, Who},
    play::{Answer, Moment, Play, TalkAsk, endings},
};
use std::f32::consts::FRAC_PI_4;

/// What is going on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Beat {
    #[default]
    Rest,
    /// Whoever speaks next comes.
    Comes,
    /// They say their line.
    Line,
    /// The player chooses.
    Choose,
    /// The player says what was chosen.
    Reply,
}

#[derive(Resource, Default)]
struct Chat {
    beat: Beat,
    /// Seconds in this beat.
    t: f32,
    /// Letters to read in it.
    letters: usize,
    /// There is a recording, and it has begun.
    voiced: bool,
    heard: bool,
    /// Lines of the player so far.
    said: usize,
    /// The player has been in this talk before, and reads without help at first.
    knows: bool,
    /// Wants to see what everything means.
    help: bool,
    /// Choices that were listened to, so that their meaning may be seen.
    asked: Vec<usize>,
    chosen: Option<usize>,
    /// Handed something over with the last line.
    gave: bool,
    /// Things that the line names, and how far into it, until they are shown.
    names: Vec<(&'static str, f32)>,
    /// How many of them there are already.
    shown: usize,
    /// Where the head is while there is a line over the bubble, about what there is to do, and how much further away.
    crown: Option<(f32, f32)>,
    /// Seconds to read that line.
    more: f32,
    /// The letters are smaller, for else there is no room for that line.
    small: bool,
}

impl Chat {
    /// Looks at who speaks. On an upright screen the piece that is being won turns the eye, but the head stays between the
    /// bubble and the choices.
    fn aim(&self, gaze: &mut Gaze, here: &Here, running: &Running, near: f32) {
        let (crown, away) = self.crown.unwrap_or((CROWN, 1.0));
        let (shot, head, spot, deep) = posed(here, running.roles, running.shape, crown);
        let deep = deep * near * away;
        if running.shape > 1.2 {
            gaze.want = [shot.put(head, spot, deep, running.shape); 2];
        } else {
            gaze.hold(shot, head, spot, deep, running.shape);
        }
    }
}

/// The line of the one who speaks, at a spot.
#[derive(Component)]
pub struct Spoken {
    second: bool,
}

/// Points from the bubble to the head.
#[derive(Component)]
struct Tail;

/// All that the player can say.
#[derive(Component)]
struct Offers;

/// One of them.
#[derive(Component)]
struct Offer(usize);

/// Plays it before it is chosen.
#[derive(Component)]
struct Hear(usize);

/// What a line means: that of the other one, or one of the player.
#[derive(Component)]
struct Meaning(Option<usize>);

/// Letters of a choice, and the bars beside them. They change their colour when it is said.
#[derive(Component)]
struct Ink(usize);

#[derive(Component)]
struct Bar(usize);

/// More comes in this bubble: its meaning.
#[derive(Component)]
struct Dots(usize);

/// A thing that somebody talks about, and how it is turned to the player.
#[derive(Component)]
pub struct Named(f32);

/// Goes in this many seconds.
#[derive(Component)]
struct Passing(f32);

pub struct TalkPlugin;

impl Plugin for TalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chat>()
            .add_observer(asked)
            .add_observer(came)
            .add_observer(helped)
            .add_systems(
                Update,
                ((by_itself, choose, beat, show).chain(), mouths, meanings, said_aloud, makes_room)
                    .run_if(in_state(Exercise::Talk)),
            )
            .add_systems(Update, (sway, passing, follow.run_if(any_with_component::<Spoken>)))
            .add_systems(OnExit(Exercise::Talk), |mut chat: ResMut<Chat>| *chat = Chat::default());
    }
}

/// The part of the course that is played.
fn part(play: &Play) -> Option<(&'static str, &'static Talk)> {
    play.round().talk
}

fn step_of(running: &Running) -> Option<TalkAsk> {
    match running.play.as_ref()?.now() {
        Moment::Talk(ask) => Some(ask),
        _ => None,
    }
}

/// Near enough to see every feeling, with room for a bubble above the head and for the choices below.
pub fn view(here: &Here, roles: Roles, shape: f32, near: f32) -> Shot {
    seen(here, roles, shape, near, CROWN)
}

/// Where the top of a head is on an upright screen, from -1 to 1.
const CROWN: f32 = 0.43;

/// How far away one person is there, and two.
const DEEP: [f32; 2] = [3.0, 3.95];

/// The same with the head somewhere else on an upright screen.
fn seen(here: &Here, roles: Roles, shape: f32, near: f32, crown: f32) -> Shot {
    let (shot, head, spot, deep) = posed(here, roles, shape, crown);
    shot.put(head, spot, deep * near, shape)
}

/// From where the one who speaks is seen, their head, its spot on the screen, and how far away it is.
fn posed(here: &Here, roles: Roles, shape: f32, crown: f32) -> (Shot, Vec3, Vec2, f32) {
    let wide = shape > 1.2;
    let (second, who) = roles.taker();
    let head = here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
    let apart = here.spot(second).translation.x - here.spot(!second).translation.x;
    let shot = here.shot("talk")[usize::from(wide)];
    if wide {
        // Behind a counter there is less of them to see, so the eye comes nearer.
        // There is room beside them as far as the next pillar, so they stand nearly in the middle.
        let (deep, left) = if is_behind(here, second) { (3.3, -0.18) } else { (4.1, -0.36) };
        let aside = if roles.second.is_some() { 0.12 * apart.signum() } else { 0.0 };
        return (shot, head, Vec2::new(left + aside, 0.40), deep);
    }
    let shot = clear(here, second, who, shot);
    if roles.second.is_none() {
        return (shot, head, Vec2::new(0.0, crown), DEEP[0]);
    }
    // Two stand side by side, and both have their faces in the picture.
    (shot, head, Vec2::new(aside(here, roles, shot, DEEP[1], shape), crown), DEEP[1])
}

/// How high a text gets in lines of this width.
fn rows(text: &str, size: f32, wide: f32) -> f32 {
    (text.chars().count() as f32 * size * 0.55 / wide).ceil().max(1.0) * size * 1.2
}

/// How large the letters of a line and of a choice are.
type Sizes = [[(usize, f32); 3]; 2];

/// How high the bubble of a line and its meaning is, with the name on it.
fn bubble(line: &str, meaning: &str, wide: f32, sizes: [(usize, f32); 3]) -> f32 {
    let inner = wide - 38.0;
    12.0 + 33.0 + rows(line, letters(line, sizes), inner) + rows(meaning, 15.0, inner)
}

/// How high the bubbles of all choices are, with their meanings.
fn choices(all: &[(&str, &str)], wide: f32, sizes: [(usize, f32); 3]) -> f32 {
    let inner = wide - 82.0;
    all.iter().map(|(t, m)| 30.0 + rows(t, letters(t, sizes), inner) + rows(m, 15.0, inner)).sum()
}

/// What the bubbles of a step need: that of who speaks, and those of the player, if they may be so wide.
fn needs(ask: &TalkAsk, book: &Book, wide: [f32; 2], sizes: Sizes) -> (f32, f32) {
    let (to, from) = (book.to(), book.from());
    let text = ask.step.text();
    let all: Vec<_> = ask.choices.iter().map(|c| c.choice.text()).collect();
    let all: Vec<(&str, &str)> = all.iter().map(|t| (t.get(to), t.get(from))).collect();
    (bubble(text.get(to), text.get(from), wide[0], sizes[0]), choices(&all, wide[1], sizes[1]))
}

/// Held sideways a phone has a line about what there is to do between the bubble and the choices: how much is free there.
fn between(ask: &TalkAsk, book: &Book, screen: Vec2, free: Insets, sizes: Sizes) -> f32 {
    let across = screen.x - free.left - free.right;
    // Beside the head, and beside the buttons.
    let wide = [(across - 292.0).clamp(300.0, BROAD), (across - 342.0).min(400.0)];
    let (bubble, choices) = needs(ask, book, wide, sizes);
    screen.y - free.bottom - 12.0 - choices - (free.top + 8.0 + bubble)
}

/// Where the head goes so that a line about what there is to do has room over the bubble, and does not lie on
/// somebody's coat: as low as that needs, but never behind the choices. And how much further away the eye is where a
/// face has too little room between both.
fn lower(screen: Vec2, free: Insets, two: bool, (bubble, choices): (f32, f32)) -> (f32, f32) {
    /// What is free around a note.
    const AROUND: f32 = 14.0;
    /// From the crown of a head to its chin, in metres.
    const FACE: f32 = 0.55;
    let metre = screen.y / 2.0 / ((camera::angle(screen.x / screen.y) / 2.0).tan() * DEEP[usize::from(two)]);
    let usual = (1.0 - CROWN) / 2.0 * screen.y;
    let want = free.inside(screen, how::EDGE).min.y + how::high(screen) + AROUND + bubble + 14.0;
    let most = |away: f32| screen.y - free.bottom - UNDER - choices - FACE * metre / away;
    let away = AWAY.into_iter().find(|a| most(*a) >= want).unwrap_or(AWAY[AWAY.len() - 1]);
    (1.0 - 2.0 * usual.max(want.min(most(away))) / screen.y, away)
}

const AWAY: [f32; 9] = [1.0, 1.1, 1.2, 1.35, 1.5, 1.7, 1.95, 2.2, 2.6];

/// Below the choices on an upright screen.
const UNDER: f32 = 96.0;

/// Where on an upright screen the one who speaks stands, from -1 to 1, so that the middle is between two people.
pub fn aside(here: &Here, roles: Roles, shot: Shot, deep: f32, shape: f32) -> f32 {
    if roles.second.is_none() {
        return 0.0;
    }
    let (second, who) = roles.taker();
    let head = here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
    let apart = here.spot(second).translation.x - here.spot(!second).translation.x;
    let half = shot.put(head, Vec2::ZERO, deep, shape).place(Vec2::X, deep, shape).distance(head).max(0.1);
    (apart / half / 2.0).clamp(-0.6, 0.6)
}

/// Whether somebody stands at the other side of the table, as at a counter.
fn is_behind(here: &Here, second: bool) -> bool {
    let (table, feet) = (here.tray(), here.spot(second).translation);
    !here.has_water() && table.z > feet.z + 0.3 && (table.x - feet.x).abs() < 0.75
}

/// Turns a view until no corner of the table stands between the eye and somebody beside it.
fn clear(here: &Here, second: bool, who: Who, shot: Shot) -> Shot {
    if here.has_water() || is_behind(here, second) {
        return shot;
    }
    let feet = here.stand(second, who).translation;
    let all: Vec<Vec3> = (0..8).map(|i| here.slot(i)).chain([here.tray()]).collect();
    let low = all.iter().copied().fold(Vec3::MAX, Vec3::min) - Vec3::new(0.34, 0.0, 0.30);
    let high = all.iter().copied().fold(Vec3::MIN, Vec3::max) + Vec3::new(0.34, 0.03, 0.34);
    let hidden = |shot: Shot| {
        let eye = shot.put(feet + Vec3::Y * tall(who), Vec2::new(0.0, 0.43), 3.0, 0.46).eye();
        let side = shot.turn() * Vec3::X * 0.24;
        let parts = [-1.0, 0.0, 1.0].into_iter().flat_map(|x| [0.35, 0.5].map(|y| (x, y)));
        parts
            .map(|(x, y)| feet + side * x + Vec3::Y * tall(who) * y)
            .filter(|p| {
                (0..60)
                    .map(|i| p.lerp(eye, i as f32 / 60.0))
                    .any(|q| q.y < high.y && q.x > low.x && q.x < high.x && q.z > low.z && q.z < high.z)
            })
            .count()
    };
    let turns = (0..=9).flat_map(|i| [i as f32 * 0.06, i as f32 * -0.06]);
    let views = turns.map(|turn| Shot { yaw: shot.yaw + turn, ..shot });
    views.min_by_key(|v| hidden(*v)).unwrap_or(shot)
}

fn asked(
    on: On<Asked>,
    mut chat: ResMut<Chat>,
    mut running: ResMut<Running>,
    book: Res<Book>,
    here: Res<Here>,
    (ui, windows): (Res<UiScale>, Query<&Window, With<PrimaryWindow>>),
    mut gaze: ResMut<Gaze>,
) {
    if on.0 != Exercise::Talk {
        return;
    }
    let first = chat.said == 0;
    let knows = match running.play.as_ref().and_then(part) {
        Some((unit, talk)) if first => {
            book.save.journey().is_some_and(|j| endings(unit, talk, j).iter().any(|(.., seen)| *seen))
        }
        _ => chat.knows,
    };
    let why = how::unheard(&book, &running).is_some();
    // Once the heads are lower they stay there to the end of the talk.
    let tells = why || how::is_new(&book.save, Exercise::Talk) || chat.crown.is_some();
    let tells = tells && running.shape <= 1.2;
    let screen = windows.single().ok().map(|w| w.size() / ui.0).filter(|_| tells);
    let crown = screen.zip(step_of(&running)).map(|(s, ask)| room(&running, &book, &ask, s));
    let more = if why { READS } else { 0.0 };
    let (help, said, gave) = (chat.help, chat.said, chat.gave);
    let small = step_of(&running)
        .is_some_and(|ask| running.low.is_some() && between(&ask, &book, running.screen(), running.free, USUAL) < 46.0);
    *chat = Chat { beat: Beat::Comes, knows, help, said, gave, crown, more, small, ..default() };
    running.comes = f32::MAX;
    chat.aim(&mut gaze, &here, &running, 1.0);
}

/// Seconds to read a line about what there is to do, beside what somebody says.
const READS: f32 = 2.5;

fn room(running: &Running, book: &Book, ask: &TalkAsk, screen: Vec2) -> (f32, f32) {
    lower(screen, running.free, running.roles.second.is_some(), needs(ask, book, [WIDE, 352.0], USUAL))
}

/// Who asks what there is to do gets it over the bubble too.
fn makes_room(
    mut chat: ResMut<Chat>,
    running: Res<Running>,
    book: Res<Book>,
    here: Res<Here>,
    (ui, windows): (Res<UiScale>, Query<&Window, With<PrimaryWindow>>),
    asked: Query<(), Added<How>>,
    mut gaze: ResMut<Gaze>,
) {
    if asked.is_empty() || chat.crown.is_some() || running.shape > 1.2 {
        return;
    }
    let (Some(ask), Ok(w)) = (step_of(&running), windows.single()) else { return };
    chat.crown = Some(room(&running, &book, &ask, w.size() / ui.0));
    chat.aim(&mut gaze, &here, &running, 1.0);
}

/// Whether what is said in this beat is over, by ear or by eye.
fn is_over(chat: &Chat, speech: &Speech) -> bool {
    let read = 0.7 + chat.letters as f32 * 0.045 + chat.more;
    match (chat.voiced, chat.heard) {
        (true, true) => !speech.busy() && chat.t > 0.8,
        // It never came.
        (true, false) => chat.t > read + 1.2,
        _ => chat.t > read,
    }
}

fn beat(
    mut commands: Commands,
    time: Res<Time>,
    (mut chat, mut running, book): (ResMut<Chat>, ResMut<Running>, Res<Book>),
    (here, fonts, speech): (Res<Here>, Res<Fonts>, Res<Speech>),
    (ui, insets, mouse, touches): (Res<UiScale>, Res<Insets>, Res<ButtonInput<MouseButton>>, Res<Touches>),
    windows: Query<&Window, With<PrimaryWindow>>,
    mut people: Query<&mut Person>,
    mut say: MessageWriter<Say>,
    mut gaze: ResMut<Gaze>,
) {
    let c = &mut *chat;
    c.t += time.delta_secs();
    c.heard |= c.voiced && speech.busy() && speech.since <= c.t;
    let Some(ask) = step_of(&running) else { return };
    let Ok(w) = windows.single() else { return };
    let voices = book.save.settings.voices;
    match c.beat {
        Beat::Comes => {
            let there = people.iter().any(|p| p.who == ask.step.who && p.is_there());
            if c.t < if c.said == 0 { 0.5 } else { 0.1 } || !there && c.t < 3.5 {
                return;
            }
            let text = ask.step.text();
            let (line, meaning) = (text.get(book.to()), text.get(book.from()));
            c.voiced = voices && heard(book.to(), &ask.clip);
            (c.beat, c.t, c.letters, c.heard) = (Beat::Line, 0.0, line.chars().count(), false);
            say.write(Say { lang: book.to(), id: ask.clip.clone(), slow: book.save.settings.slow });
            (running.clip, running.next) = (Some(ask.clip.clone()), false);
            let second = running.roles.taker().0;
            let sizes = if c.small { SMALL } else { USUAL };
            speak(&mut commands, &fonts, &book, (ask.step.who, second), (line, meaning), false, sizes[0]);
            let how = manner(ask.step, c.said == 0, c.gave);
            acts(&mut people, &here, running.roles, how);
            c.names = shows::named(&ask.step.en);
            if how.mood == Mood::Wow || ask.step.ending.is_some() {
                c.aim(&mut gaze, &here, &running, 0.9);
            }
        }
        Beat::Line => {
            // Whoever has read it need not wait.
            let keep = labels::buttons(w.size() / ui.0, insets.units(w, ui.0));
            let pressed = press(w, &mouse, &touches).is_some_and(|p| !keep.contains(p / ui.0));
            if !(is_over(c, &speech) || pressed && c.t > 0.5 && ask.step.ending.is_none()) {
                return;
            }
            // Nobody keeps a surprised face for long.
            for mut p in people.iter_mut().filter(|p| p.mood == Mood::Wow) {
                p.mood = Mood::Glad;
            }
            if let Some(ending) = ask.step.ending {
                if c.t > 1.4 {
                    c.beat = Beat::Rest;
                    running.clip = None;
                    running.pictured = true;
                    commands.trigger(TakePicture(ending));
                }
                return;
            }
            (c.beat, c.t) = (Beat::Choose, 0.0);
            running.comes = 0.0;
            let (second, who) = running.roles.taker();
            let shot = view(&here, running.roles, running.shape, 1.0);
            let shoulder =
                here.stand(second, who).translation + shot.turn() * Vec3::X * 0.60 + Vec3::Y * tall(who) * 0.7;
            let beside = shot.sees(shoulder, running.shape).map_or(0.0, |s| (s.x + 1.0) / 2.0 * w.width() / ui.0);
            offer(&mut commands, &fonts, &book, &running, &ask, c, beside, w.size() / ui.0);
        }
        Beat::Reply if is_over(c, &speech) => {
            c.beat = Beat::Rest;
            running.stays = running.t + 0.2;
        }
        _ => {}
    }
}

/// Where things stand while they are talked about: at the side of the one who speaks, away from the choices.
const BESIDE: [[Vec2; 2]; 2] =
    [[Vec2::new(-0.70, -0.14), Vec2::new(-0.70, 0.12)], [Vec2::new(-0.80, -0.20), Vec2::new(-0.80, 0.10)]];

/// Where a thing stands so that it is seen at this spot.
fn beside(shot: &Shot, spot: Vec2, shape: f32) -> Vec3 {
    shot.place(spot, shot.away * 0.88, shape) - Vec3::Y * 0.13
}

/// A thing comes as its name is said, out of the hands of who gives it.
fn show(
    mut commands: Commands,
    mut chat: ResMut<Chat>,
    running: Res<Running>,
    here: Res<Here>,
    speech: Res<Speech>,
    gaze: Res<Gaze>,
    toys: Toys,
) {
    let c = &mut *chat;
    if c.beat != Beat::Line || c.names.is_empty() {
        return;
    }
    let long = if c.heard { speech.length() } else { 0.7 + c.letters as f32 * 0.045 };
    let (id, at) = c.names[0];
    if c.voiced && !c.heard && c.t < 2.0 || c.t < 0.2 + at * long {
        return;
    }
    c.names.remove(0);
    let wide = usize::from(running.shape > 1.2);
    let Some(spot) = BESIDE[wide].get(c.shown) else { return };
    c.shown += 1;
    // On an upright screen there is little room beside a head. On a wide one the counter of the café has a machine there.
    let shot = if wide == 1 { gaze.want[1] } else { gaze.goal() };
    let to = Transform::from_translation(beside(&shot, *spot, running.shape))
        .with_rotation(Quat::from_rotation_y(shot.yaw))
        .with_scale(Vec3::splat(0.82));
    let (second, who) = running.roles.taker();
    let from = Transform { translation: here.hands(second, who), scale: Vec3::splat(0.05), ..to };
    let flight = Flies { long: 0.5, high: 0.16, ..Flies::new(from, to) };
    toys.word(&mut commands, id, from).insert((Only(Scene::Round), Named(shot.yaw), flight));
}

/// Only the one whose line is heard moves the mouth, also when it is heard again.
fn mouths(mut news: MessageReader<Say>, running: Res<Running>, mut people: Query<&mut Person>) {
    for s in news.read() {
        let own = running.clip.as_deref() == Some(s.id.as_str());
        people.iter_mut().for_each(|mut p| p.speaks = own && running.roles.voice == Some(p.who));
    }
}

/// They turn a little to both sides, to be seen from more than one, but never show their backs.
fn sway(time: Res<Time>, mut all: Query<(&Named, &mut Transform), Without<Flies>>) {
    let turn = (time.elapsed_secs() * 1.1).sin() * 0.55;
    all.iter_mut().for_each(|(n, mut t)| t.rotation = Quat::from_rotation_y(n.0 + turn));
}

/// One says something with their whole body, and the other one listens to them.
fn acts(people: &mut Query<&mut Person>, here: &Here, roles: Roles, how: Manner) {
    let (second, who) = roles.taker();
    let face = here.stand(second, who).translation + Vec3::Y * tall(who) * 0.75;
    for mut p in people.iter_mut() {
        p.speaks = p.who == who;
        if p.speaks {
            (p.look, p.mood, p.act) = (None, how.mood, how.act.or(p.act));
        } else {
            (p.look, p.act) = (Some(face), Some("listen"));
        }
    }
}

/// How large the letters of a text are. All of them are prepared in `warm.rs`.
/// So large are the letters of a line, and of a choice, up to so many of them.
pub const LINE: [(usize, f32); 3] = [(24, 25.0), (68, 21.0), (0, 18.0)];
const CHOICE: [(usize, f32); 3] = [(44, 21.0), (0, 18.0), (0, 18.0)];
const USUAL: Sizes = [LINE, CHOICE];
/// The same where there is little room.
const SMALL: Sizes = [[(24, 21.0), (0, 18.0), (0, 18.0)], [(0, 18.0); 3]];

fn letters(text: &str, all: [(usize, f32); 3]) -> f32 {
    let count = text.chars().count();
    all.iter().find(|(most, _)| count <= *most).unwrap_or(&all[2]).1
}

/// How wide a bubble may be.
const WIDE: f32 = 346.0;
/// The same beside the heads on a phone held sideways, where it should not be high.
const BROAD: f32 = 480.0;

/// The bubble of the one who speaks, with their name on it.
pub fn speak(
    commands: &mut Commands,
    fonts: &Fonts,
    book: &Book,
    (who, second): (content::Who, bool),
    (text, meaning): (&str, &str),
    seen: bool,
    sizes: [(usize, f32); 3],
) {
    let key = format!("who.{who:?}").to_lowercase();
    let name = content::interface(&key, book.from()).unwrap_or_default().split(',').next().unwrap_or_default();
    let place = Node { position_type: PositionType::Absolute, max_width: px(WIDE), ..default() };
    commands
        .spawn((
            Only(Scene::Round),
            (Spoken { second }, Covers("bubble")),
            Moves::up(0.0),
            ui::unseen(),
            place,
            GlobalZIndex(3),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            // What the player says points at nobody, and has the colour of the player.
            let own = who == Who::You;
            let (back, ink, below) = if own { (SEA, PAPER, PAPER) } else { (PAPER, INK, QUIET) };
            p.spawn((
                Tail,
                if own { Visibility::Hidden } else { Visibility::Inherited },
                BackgroundColor(back),
                UiTransform::from_rotation(Rot2::radians(FRAC_PI_4)),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(-8),
                    width: px(24),
                    height: px(24),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            p.spawn((
                paper(back),
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::new(px(19), px(19), px(17), px(12)),
                    row_gap: px(4),
                    border_radius: BorderRadius::all(px(24)),
                    ..default()
                },
            ))
            .with_children(|p| {
                let size = letters(text, sizes);
                p.spawn(label(ui::whole(text), &fonts.bold, size, ink));
                p.spawn((
                    Meaning(None),
                    label(ui::whole(meaning), &fonts.text, 15.0, below.with_alpha(if seen { 1.0 } else { 0.0 })),
                ));
            });
            for i in 0..3 {
                p.spawn((
                    Dots(i),
                    BackgroundColor(Color::NONE),
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: px(17),
                        left: px(20.0 + i as f32 * 11.0),
                        width: px(6),
                        height: px(6),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
            p.spawn((
                Covers("tag"),
                BackgroundColor(SUN),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(-12),
                    left: px(18),
                    padding: UiRect::axes(px(11), px(3)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(label(name, &fonts.bold, 15.0, INK));
        });
}

/// What the player can say: bubbles on the player's side of the screen.
fn offer(
    commands: &mut Commands,
    fonts: &Fonts,
    book: &Book,
    running: &Running,
    ask: &TalkAsk,
    chat: &Chat,
    beside: f32,
    screen: Vec2,
) {
    let (wide, low) = (running.shape > 1.2, labels::is_low(screen));
    let sizes = if chat.small { SMALL } else { USUAL }[1];
    // Beside the buttons, and with all of it in the picture.
    let free = running.free;
    let edge = screen.x - free.right;
    let beside =
        if low { beside.max(free.left + 330.0).min(edge - 372.0) } else { beside.min(edge - 412.0) }.max(free.left);
    let new = |i: usize| {
        let play = running.play.as_ref();
        chat.knows && book.save.journey().zip(play).is_some_and(|(j, p)| p.is_unseen(i, j))
    };
    let whole = Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: if wide { AlignItems::Start } else { AlignItems::End },
        justify_content: JustifyContent::End,
        ..default()
    };
    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: if wide { AlignItems::Start } else { AlignItems::End },
        row_gap: px(11),
        width: px(match wide {
            _ if low => (edge - beside - 12.0).min(400.0),
            true => 400.0,
            false => 352.0,
        }),
        margin: if low {
            // Down to the edge.
            UiRect::new(px(beside - free.left), px(0), px(0), px(12))
        } else if wide {
            // Beside the shoulder of the one who speaks.
            UiRect::new(px(beside - free.left), px(0), px(0), if screen.y < 700.0 { px(20) } else { percent(19) })
        } else {
            UiRect::new(px(0), px(12), px(0), px(UNDER))
        },
        ..default()
    };
    commands.spawn((Only(Scene::Round), Offers, ui::Free, whole, GlobalZIndex(3), Pickable::IGNORE)).with_children(
        |p| {
            p.spawn((column, Pickable::IGNORE)).with_children(|p| {
                for (i, c) in ask.choices.iter().enumerate() {
                    let text = c.choice.text();
                    let hears = hears(&book.save, &c.clip);
                    one(p, fonts, i, (text.get(book.to()), text.get(book.from())), hears, new(i), sizes);
                }
            });
        },
    );
}

fn one(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    i: usize,
    (text, meaning): (&str, &str),
    hears: bool,
    new: bool,
    sizes: [(usize, f32); 3],
) {
    p.spawn((
        (Offer(i), Covers("choice"), Item),
        Tap::default(),
        Moves { from: Vec2::new(60.0, 10.0), ..Moves::up(0.05 + i as f32 * 0.11) },
        ui::unseen(),
        paper(PAPER),
        Node {
            align_items: AlignItems::Center,
            min_height: px(60),
            max_width: percent(100),
            column_gap: px(11),
            padding: UiRect::new(px(if hears { 9 } else { 19 }), px(19), px(9), px(10)),
            border_radius: BorderRadius { bottom_right: px(5).into(), ..BorderRadius::all(px(24)) },
            ..default()
        },
    ))
    .with_children(|p| {
        // The sign for listening is only where there is something to hear.
        if hears {
            p.spawn((
                Hear(i),
                Tap::default(),
                UiTransform::default(),
                BackgroundColor(SEA.with_alpha(0.13)),
                Node {
                    width: px(44),
                    height: px(44),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(2.5),
                    border_radius: BorderRadius::all(px(22)),
                    ..default()
                },
            ))
            .with_children(|p| {
                for h in [7.0, 15.0, 21.0, 13.0, 7.0] {
                    let bar =
                        Node { width: px(3), height: px(h), border_radius: BorderRadius::all(px(2)), ..default() };
                    p.spawn((Bar(i), BackgroundColor(SEA), bar, Pickable::IGNORE));
                }
            });
        }
        let texts = Node { flex_direction: FlexDirection::Column, flex_shrink: 1.0, row_gap: px(1), ..default() };
        p.spawn((texts, Pickable::IGNORE)).with_children(|p| {
            p.spawn((Ink(i), label(ui::whole(text), &fonts.bold, letters(text, sizes), INK)));
            p.spawn((
                Ink(i),
                Meaning(Some(i)),
                Node { display: Display::None, ..default() },
                label(ui::whole(meaning), &fonts.text, 15.0, QUIET),
            ));
        });
        if new {
            // Leads to an ending that nobody has seen yet.
            p.spawn((
                BackgroundColor(SUN),
                BorderColor::all(PAPER),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(-6),
                    right: px(10),
                    width: px(20),
                    height: px(20),
                    border: UiRect::all(px(4)),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
    });
}

/// A finger, the mouse or keys: listen to a choice, or say it.
fn choose(
    mut commands: Commands,
    mut chat: ResMut<Chat>,
    running: Res<Running>,
    book: Res<Book>,
    keys: Res<ButtonInput<KeyCode>>,
    offers: Query<(&Offer, &Tap)>,
    ears: Query<(&Hear, &Tap)>,
    mut say: MessageWriter<Say>,
) {
    if chat.beat != Beat::Choose || !running.is_open() {
        return;
    }
    let Some(ask) = step_of(&running) else { return };
    let count = ask.choices.len();
    if let Some((h, _)) = ears.iter().find(|e| e.1.hit) {
        if let Some(c) = ask.choices.get(h.0) {
            say.write(Say { lang: book.to(), id: c.clip.clone(), slow: book.save.settings.slow });
            chat.asked.push(h.0);
        }
        return;
    }
    let numbers = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];
    let by_number = numbers.iter().position(|k| keys.just_pressed(*k)).filter(|n| *n < count);
    let by_hand = offers.iter().find(|o| o.1.hit).map(|o| o.0.0);
    if let Some(i) = by_hand.or(by_number) {
        commands.trigger(Give(Answer::Choose(i)));
    }
}

fn came(
    on: On<Came>,
    mut commands: Commands,
    toys: Toys,
    named: Query<(Entity, &Transform), With<Named>>,
    mut chat: ResMut<Chat>,
    running: Res<Running>,
    book: Res<Book>,
    here: Res<Here>,
    mut gaze: ResMut<Gaze>,
    mut people: Query<&mut Person>,
    mut lines: Query<&mut Moves, With<Spoken>>,
    mut say: MessageWriter<Say>,
    mut effects: MessageWriter<Effect>,
) {
    let (Exercise::Talk, Answer::Choose(i)) = (running.exercise, &on.answer) else { return };
    let c = &mut *chat;
    effects.write(Effect::Right(c.said as u32));
    c.said += 1;
    let text = on.outcome.answer.as_ref().map_or("", |a| a.text.as_str());
    let clip = on.outcome.say.clone().unwrap_or_default();
    c.voiced = book.save.settings.voices && heard(book.to(), &clip);
    (c.beat, c.t, c.letters, c.heard, c.chosen) = (Beat::Reply, 0.0, text.chars().count(), false, Some(*i));
    let said = |o: &&content::Choice| o.text().get(book.to()) == text;
    let talk = running.play.as_ref().and_then(part).map(|p| p.1);
    let choice = talk.into_iter().flat_map(|t| &t.steps).flat_map(|s| &s.choices).find(said);
    c.gave = choice.is_some_and(|o| gives(&o.en));
    // What was talked about goes, and what the player gives flies into their hands.
    for (e, at) in &named {
        let to = Transform { scale: Vec3::splat(0.001), ..*at };
        commands.entity(e).remove::<Named>().insert(Flies { gone: true, long: 0.3, high: 0.1, ..Flies::new(*at, to) });
    }
    if let Some((id, _)) = choice.filter(|_| c.gave).and_then(|o| shows::named(&o.en).first().copied()) {
        let wide = usize::from(running.shape > 1.2);
        let from = gaze.want[wide].place(Vec2::new(0.35, -0.55), 1.7, running.shape);
        let (second, who) = running.roles.taker();
        let to = Transform::from_translation(here.hands(second, who) + Vec3::Y * 0.02).with_scale(Vec3::splat(0.8));
        let from = Transform::from_translation(from).with_scale(Vec3::splat(0.05));
        let flight = Flies { wait: 0.5, long: 0.7, high: 0.3, turns: 1.0, ..Flies::new(from, to) };
        toys.word(&mut commands, id, from).insert((Only(Scene::Round), Named(0.0), flight));
    }
    say.write(Say { lang: book.to(), id: clip, slow: false });
    for mut m in &mut lines {
        (m.leaving, m.t) = (true, 0.0);
    }
    for mut p in &mut people {
        (p.speaks, p.look, p.mood, p.act) = (false, None, Mood::Calm, Some("listen"));
    }
    c.aim(&mut gaze, &here, &running, 1.0);
}

/// The one that is said takes the colour of the player, and the others fade away.
fn said_aloud(
    mut commands: Commands,
    chat: Res<Chat>,
    mut offers: Query<(&Offer, &Moves, &mut UiTransform, &mut BackgroundColor, &mut Visibility), Without<Bar>>,
    mut inks: Query<(&Ink, &mut TextColor)>,
    mut bars: Query<(&Bar, &mut BackgroundColor)>,
    all: Query<Entity, (With<Offers>, Without<Passing>)>,
) {
    if chat.beat == Beat::Choose {
        return;
    }
    let Some(chosen) = chat.chosen else {
        // The next line begins.
        all.iter().for_each(|e| _ = commands.entity(e).insert(Passing(0.18)));
        return;
    };
    let k = (chat.t * 5.0).min(1.0);
    for (o, _, mut shape, mut back, mut seen) in &mut offers {
        if o.0 == chosen {
            back.0 = SEA;
            shape.scale = Vec2::splat(1.0 + 0.06 * (k * std::f32::consts::PI).sin());
        } else {
            shape.scale = Vec2::splat(1.0 - k * k);
            seen.set_if_neq(if k < 1.0 { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    inks.iter_mut().filter(|i| i.0.0 == chosen).for_each(|mut i| i.1.0 = PAPER);
    bars.iter_mut().filter(|b| b.0.0 == chosen).for_each(|mut b| b.1.0 = PAPER);
}

fn passing(
    mut commands: Commands,
    time: Res<Time>,
    mut all: Query<(Entity, &mut Passing)>,
    mut offers: Query<(&Offer, &mut UiTransform)>,
) {
    for (e, mut p) in &mut all {
        p.0 -= time.delta_secs();
        for (_, mut shape) in &mut offers {
            shape.scale = shape.scale.min(Vec2::splat((p.0 / 0.18).clamp(0.0, 1.0)));
        }
        if p.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

fn helped(_: On<Helped>, running: Res<Running>, mut chat: ResMut<Chat>) {
    if running.exercise == Exercise::Talk {
        chat.help = !chat.help;
        chat.asked.clear();
    }
}

/// What things mean comes after the line has been heard, and at a second visit only when it is asked for.
fn meanings(
    time: Res<Time>,
    chat: Res<Chat>,
    mut all: Query<(&Meaning, &mut Node, &mut TextColor)>,
    mut dots: Query<(&Dots, &mut BackgroundColor)>,
) {
    let show = chat.knows == chat.help;
    for (d, mut colour) in &mut dots {
        let up = (chat.t * 5.0 - d.0 as f32 * 0.8).sin().max(0.0);
        colour.0 = if show && chat.beat == Beat::Line { QUIET.with_alpha(0.25 + 0.4 * up) } else { Color::NONE };
    }
    for (m, mut node, mut colour) in &mut all {
        let (there, seen) = match m.0 {
            None => (show, chat.beat != Beat::Line),
            Some(i) => (show || chat.asked.contains(&i), true),
        };
        let display = if there { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        if m.0.is_none() {
            let (now, want) = (colour.0.alpha(), if seen { 1.0 } else { 0.0 });
            if now != want {
                colour.0.set_alpha((now + (time.delta_secs() * 4.0) * f32::signum(want - now)).clamp(0.0, 1.0));
            }
        }
    }
}

/// Where a bubble begins that stands to the right of all heads, which end where `ends` says, and how wide it may be.
/// None if there is too little room.
fn past_heads(ends: &[(bool, f32)], edge: f32) -> Option<(f32, f32)> {
    // Two behind a counter leave about 244 on the narrowest phone, and the eye never stands quite still.
    const LEAST: f32 = 220.0;
    let left = ends.iter().map(|e| e.1).fold(0.0, f32::max) + 14.0;
    let wide = (edge - 10.0 - left).min(BROAD);
    (wide >= LEAST).then_some((left, wide))
}

/// The bubble stays above the head of the one who speaks.
fn follow(
    ui: Res<UiScale>,
    insets: Res<Insets>,
    here: Res<Here>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    people: Query<&Person>,
    mut all: Query<(&Spoken, &mut Node, &ComputedNode, &Children), Without<Tail>>,
    mut tails: Query<&mut Node, With<Tail>>,
) {
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    for (s, mut node, size, children) in &mut all {
        let tallest = people.iter().filter(|p| p.second == s.second).max_by(|a, b| tall(a.who).total_cmp(&tall(b.who)));
        let who = tallest.map_or(Who::Lia, |p| p.who);
        let head = here.stand(s.second, who).translation + Vec3::Y * (tall(who) + 0.04);
        let Some(head) = on_screen(head, eye, w.size()).map(|p| p / ui.0) else { continue };
        let size = size.size() * size.inverse_scale_factor();
        let screen = w.size() / ui.0;
        let free = insets.units(w, ui.0);
        let (top, edge) = (free.top + 20.0, free.inside(screen, 10.0));
        // Held sideways a phone has no room above a head, but beside it. A short line is there too, for the longer one
        // that follows would jump.
        if labels::is_low(screen) {
            let side = eye.1.right().as_vec3() * 0.30;
            let ends = people.iter().filter_map(|p| {
                let head = here.stand(p.second, p.who).translation + Vec3::Y * (tall(p.who) - 0.26);
                Some((p.second, on_screen(head + side, eye, w.size())?.x / ui.0))
            });
            let ends: Vec<(bool, f32)> = ends.collect();
            if let Some((left, wide)) = past_heads(&ends, screen.x - free.right) {
                (node.left, node.top) = (px(left), px(top));
                // The eye sways a little, and no word may hop to another line for that.
                if !matches!(node.max_width, Val::Px(now) if (now - wide).abs() < 9.0) {
                    node.max_width = px(wide);
                }
                // It points at who speaks, unless somebody else stands between.
                let last = ends.iter().max_by(|a, b| a.1.total_cmp(&b.1)).is_some_and(|e| e.0 == s.second);
                for c in children {
                    if let Ok(mut tail) = tails.get_mut(*c) {
                        (tail.left, tail.top, tail.bottom) = match last {
                            true => (px(-8), px((head.y + 40.0 - top).clamp(24.0, (size.y - 48.0).max(24.0))), auto()),
                            false => (px(26), auto(), px(-8)),
                        };
                    }
                }
                continue;
            }
        }
        let left = (head.x - size.x * 0.5).clamp(edge.min.x, (edge.max.x - size.x).max(edge.min.x));
        (node.left, node.top) = (px(left), px((head.y - size.y - 14.0).max(top)));
        for c in children {
            if let Ok(mut tail) = tails.get_mut(*c) {
                tail.left = px((head.x - left - 10.0).clamp(26.0, (size.x - 46.0).max(26.0)));
            }
        }
    }
}

/// The choice on the shortest way to an ending.
fn towards(talk: &Talk, from: &str, to: &str) -> usize {
    let far = |id: &str| {
        let (mut at, mut seen, mut n) = (vec![id.to_string()], vec![id.to_string()], 0);
        while !at.is_empty() && !at.iter().any(|s| s == to) {
            let next = at.iter().filter_map(|s| talk.step(s)).flat_map(|s| &s.choices).map(|c| c.go.clone());
            at = next.filter(|s| !seen.contains(s)).collect();
            seen.extend(at.clone());
            n += 1;
        }
        if at.is_empty() { usize::MAX } else { n }
    };
    let all = talk.step(from).map_or(&[][..], |s| s.choices.as_slice());
    (0..all.len()).min_by_key(|i| far(&all[*i].go)).unwrap_or(0)
}

fn by_itself(
    args: Res<Args>,
    chat: Res<Chat>,
    running: Res<Running>,
    offers: Query<(Entity, &Offer)>,
    mut commands: Commands,
) {
    if !args.auto || chat.beat != Beat::Choose || !running.is_open() || chat.t < 1.9 {
        return;
    }
    let (Some(ask), Some((_, talk))) = (step_of(&running), running.play.as_ref().and_then(part)) else { return };
    let ends: Vec<&str> = talk.steps.iter().filter(|s| s.ending.is_some()).map(|s| s.id.as_str()).collect();
    let end = ends[(args.end.unwrap_or(1).max(1) - 1) % ends.len()];
    let n = towards(talk, &ask.step.id, end);
    match offers.iter().find(|o| o.1.0 == n) {
        Some((e, _)) if args.hands.is_some() => commands.trigger(Press::node(e)),
        _ => commands.trigger(Give(Answer::Choose(n))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faults::Part;
    use falatide_core::{content::a1, play::TalkChoice};

    #[test]
    fn a_show_reaches_every_ending() {
        for u in &a1().units {
            for end in u.talk.steps.iter().filter(|s| s.ending.is_some()) {
                let mut at = &u.talk.steps[0];
                for _ in 0..9 {
                    if at.ending.is_none() {
                        at = u.talk.step(&at.choices[towards(&u.talk, &at.id, &end.id)].go).unwrap();
                    }
                }
                assert_eq!(at.id, end.id, "{}", u.id);
            }
        }
    }

    #[test]
    fn a_phone_held_sideways_has_room_beside_all_heads() {
        let hole = Insets::new([59.0, 0.0, 59.0, 21.0]);
        for (wide, free) in [(693.0, Insets::default()), (867.0, Insets::default()), (844.0, hole)] {
            for place in ["harbour", "market"] {
                let here = Here::at(place);
                for (first, second) in [(Who::Marta, None), (Who::Marta, Some(Who::Teo)), (Who::Teo, Some(Who::Lia))] {
                    for voice in [Some(first), second].into_iter().flatten() {
                        let roles = Roles { first, second, voice: Some(voice) };
                        let shot = view(&here, roles, wide / 390.0, 1.0);
                        let end = |(second, who)| {
                            let head = here.stand(second, who).translation + Vec3::Y * (tall(who) - 0.26);
                            let seen = shot.sees(head + shot.turn() * Vec3::X * 0.30, wide / 390.0).unwrap();
                            (second, (seen.x + 1.0) / 2.0 * wide)
                        };
                        let ends: Vec<_> = roles.all().into_iter().map(end).collect();
                        let found = past_heads(&ends, wide - free.right);
                        assert!(found.is_some(), "{wide} {place} {first:?} {second:?} {voice:?}: {ends:?}");
                    }
                }
            }
        }
    }

    /// Whatever turns the eye for the piece that is won in a talk.
    #[test]
    fn things_that_are_talked_about_stand_beside_the_head() {
        for place in crate::stage::PLACES {
            let here = Here::at(place);
            for (n, piece) in crate::pieces::of(place).iter().enumerate().filter(|(n, _)| n % 8 == 4) {
                for shape in [390.0 / 845.0, 390.0 / 693.0] {
                    let roles = Roles { first: crate::stage::host(place), second: None, voice: None };
                    let mut gaze = Gaze { lean: piece.leans, ..default() };
                    let (shot, head, spot, deep) = posed(&here, roles, shape, CROWN);
                    gaze.hold(shot, head, spot, deep, shape);
                    let eye = gaze.goal();
                    let crown = eye.sees(head, shape).unwrap();
                    assert!(crown.distance(spot) < 0.01, "{place} {}: {crown}", n + 1);
                    for spot in BESIDE[0] {
                        let at = eye.sees(beside(&eye, spot, shape), shape).unwrap();
                        assert!((at.x - spot.x).abs() < 0.05 && at.y < spot.y, "{place} {}: {at}", n + 1);
                    }
                }
            }
        }
    }

    /// On upright phones, for every step of every talk and in every direction.
    #[test]
    fn what_there_is_to_do_stands_over_the_bubble_and_on_nobody() {
        let phones =
            [(845.0, 59.0, 34.0), (845.0, 43.0, 26.0), (845.0, 0.0, 0.0), (693.0, 26.0, 26.0), (693.0, 0.0, 0.0)];
        let here = Here::at("market");
        let mut count = vec![[0; 3]; phones.len()];
        let mut known = std::collections::HashSet::new();
        for direction in falatide_core::Direction::all() {
            let mut book = Book::open(&Args { auto: true, ..default() });
            (book.save.settings.from, book.save.settings.to) = (direction.from(), direction.to());
            for step in a1().units.iter().flat_map(|u| &u.talk.steps) {
                let choices = step.choices.iter().map(|choice| TalkChoice { choice, clip: String::new() }).collect();
                let ask = TalkAsk { step, clip: String::new(), choices };
                let needs = needs(&ask, &book, [WIDE, 352.0], USUAL);
                // Many are as high as others.
                if !known.insert((needs.0 as i32, needs.1 as i32)) {
                    continue;
                }
                for (n, (high, over, under)) in phones.into_iter().enumerate() {
                    let (screen, free) = (Vec2::new(390.0, high), Insets::new([0.0, over, 0.0, under]));
                    let shape = screen.x / screen.y;
                    for second in [None, Some(Who::Lia)] {
                        let roles = Roles { first: Who::Teo, second, voice: Some(Who::Teo) };
                        let (crown, away) = lower(screen, free, second.is_some(), needs);
                        let shot = seen(&here, roles, shape, away, crown);
                        let on = |p: Vec3| {
                            shot.sees(p, shape).map(|s| Vec2::new(s.x + 1.0, 1.0 - s.y) / 2.0 * screen).unwrap()
                        };
                        let part = |what, at| Part { what, of: None, at };
                        let mut all: Vec<Part> = roles
                            .all()
                            .into_iter()
                            .map(|(second, who)| {
                                let at = here.stand(second, who).translation + Vec3::Y * (tall(who) - 0.36);
                                let metre = on(at + shot.turn() * Vec3::X).x - on(at).x;
                                let half = Vec2::new(0.19, 0.20) * metre;
                                how::with_hat(part("face", Rect::from_center_half_size(on(at), half)))
                            })
                            .collect();
                        let faces = all.clone();
                        let head = on(here.stand(false, Who::Teo).translation + Vec3::Y * (tall(Who::Teo) + 0.04));
                        let top = (head.y - 14.0 - needs.0 + 12.0).max(over + 20.0);
                        all.push(part("bubble", Rect::new(22.0, top - 12.0, 368.0, top - 12.0 + needs.0)));
                        let low = screen.y - under - UNDER;
                        if needs.1 > 0.0 {
                            all.push(part("choice", Rect::new(26.0, low - needs.1, 378.0, low)));
                        }
                        all.push(part("buttons", labels::buttons(screen, free).three));
                        let size = Vec2::new(300.0, how::high(screen));
                        let at = how::best(&all, size, free.inside(screen, how::EDGE), how::LONG);
                        let own = Rect::from_corners(at, at + size);
                        let coat = |p: &Part| how::below(p.at, how::LONG).intersect(own).size().min_element() > 0.0;
                        count[n][0] += 1;
                        count[n][1] += usize::from(how::cost(&all, own) > 0.0);
                        count[n][2] += usize::from(faces.iter().any(coat));
                    }
                }
            }
        }
        for (n, [all, over, coats]) in count.into_iter().enumerate() {
            assert!(over + coats == 0, "{:?}: {over} {coats} of {all}", phones[n]);
        }
    }

    #[test]
    fn heads_leave_room_for_lines_and_choices() {
        let here = Here::at("harbour");
        for (first, second) in [(Who::Lia, None), (Who::Marta, None), (Who::Marta, Some(Who::Teo))] {
            let roles = Roles { first, second, voice: Some(second.unwrap_or(first)) };
            for shape in [0.44, 0.46, 1.6] {
                let (at, who) = roles.taker();
                let at = here.spot(at).translation;
                let shot = view(&here, roles, shape, 1.0);
                let head = shot.sees(at + Vec3::Y * tall(who), shape).unwrap();
                let chin = shot.sees(at + Vec3::Y * (tall(who) - 0.45), shape).unwrap();
                assert!(head.y < 0.45 && chin.y > -0.1, "{who:?} {shape}: {head} {chin}");
                // Nobody in the picture is cut by its edge, hair and hat included.
                for (second, who) in roles.all() {
                    let middle = here.spot(second).translation + Vec3::Y * (tall(who) - 0.25);
                    for side in [-0.27, 0.27] {
                        let seen = shot.sees(middle + shot.turn() * Vec3::X * side, shape).unwrap();
                        assert!(seen.x.abs() < 1.0, "{who:?} {shape}: {seen}");
                    }
                }
            }
        }
    }
}
