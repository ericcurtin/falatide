// SPDX-License-Identifier: Apache-2.0
//! Bottles drift through the harbour, each with a word on its tag. Take out the one you hear, and
//! its word gives the town some of its colour back.

use crate::{
    args::Args,
    book::Book,
    camera::{Eye, Gaze, Lean, Shot, on_screen},
    faults::Covers,
    focus::Item,
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Question, Running, Step},
    hands::Press,
    insets::Insets,
    labels,
    paint::Colour,
    person::Person,
    stage::{Here, spring},
    table,
    things::Toys,
    ui::{CORAL, Fonts, INK, PAPER, SEA, SUN, Tap, label, paper, press},
    verdict::ByColour,
    voice::Effect,
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    ui::UiScale,
    window::PrimaryWindow,
};
use falatide_core::{
    content::Word,
    play::{Answer, Mark, Note},
    round::Task,
};
use std::f32::consts::PI;

/// What happened to the bottles of the present task.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
enum Fate {
    #[default]
    Float,
    /// One was taken: which, and whether it was right.
    Taken(usize, bool),
    /// Nobody took one in time.
    Gone,
}

#[derive(Component)]
struct Bottle {
    lane: usize,
    /// A turn of its own.
    own: f32,
    taken_from: Option<Vec3>,
    /// The player asked for help, and this one is wrong. Seconds since then.
    sinks: Option<f32>,
}

/// The tag of a bottle, above everything in the world.
#[derive(Component)]
struct Tag {
    lane: usize,
    /// Where it is now.
    spot: Rect,
}

/// The view of a wide screen.
const WIDE: Shot = Shot::new(Vec3::new(0.0, 0.74, 0.75), 7.6, 0.0, 0.37);
const DRIFT: f32 = 11.0;
/// The paper of a label on both sides of its words.
const AROUND: f32 = 28.0;
/// Where bottles come up: across and towards the viewer.
// Two columns of two. With these places and the view of a round every label finds room, also the longest
// ones on the narrowest phone; `--long` checks it.
const LANES: [Vec2; 4] =
    [Vec2::new(-0.569, -1.467), Vec2::new(0.569, -1.514), Vec2::new(-0.522, 0.629), Vec2::new(0.502, 0.564)];
/// The same on a phone held sideways: the two rows are so far apart that a label of two lines has room between them.
const LOW: [Vec2; 4] =
    [Vec2::new(-0.569, -1.35), Vec2::new(0.569, -1.39), Vec2::new(-0.522, 1.0), Vec2::new(0.502, 0.95)];
/// How large a bottle is beside its model.
const BOTTLE: f32 = 1.2;
const POOL: Vec3 = Vec3::new(0.0, 0.0, 1.75);

pub struct CatchPlugin;

impl Plugin for CatchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fate>()
            .add_observer(asked)
            .add_observer(came)
            .add_observer(helped)
            .add_systems(Update, (taps, by_itself, bottles, tags).chain().run_if(in_state(Exercise::Catch)));
    }
}

/// The words on the tags, which is right, and whether they are in the language learned.
fn pick(q: Option<&Question>) -> Option<(&[&'static Word], usize, bool)> {
    match &q?.task {
        Task::Pick { options, right, target, .. } => Some((options, *right, *target)),
        _ => None,
    }
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    toys: Toys,
    fonts: Res<Fonts>,
    mut gaze: ResMut<Gaze>,
    mut fate: ResMut<Fate>,
    running: Res<Running>,
) {
    if on.0 != Exercise::Catch {
        return;
    }
    *fate = Fate::Float;
    gaze.want = match running.low {
        // Nothing may move the eye there, for the labels need all the room.
        Some(free) => [gaze.lean[1].before(low_shot(running.shape, free)); 2],
        None => [
            Shot::new(Vec3::new(0.0, 0.374, 0.913), 5.587, 0.0, 0.40),
            wide_shot(running.screen(), running.free, gaze.lean[1]),
        ],
    };
    let screen = running.screen();
    let wide = labels::widest(screen, labels::buttons(screen, running.free));
    for lane in 0..LANES.len() {
        toys.piece(&mut commands, "bottle", Transform::from_xyz(0.0, -3.0, 0.0))
            .insert((OfTask, Bottle { lane, own: lane as f32 * 1.7, taken_from: None, sinks: None }));
        commands
            .spawn((
                OfTask,
                (Tag { lane, spot: Rect::EMPTY }, Covers("word"), Item, ByColour, Tap::default()),
                // The light edge keeps the right one apart from the water.
                (paper(PAPER), BorderColor::all(PAPER)),
                UiTransform::default(),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    max_width: px(wide),
                    padding: UiRect::axes(px(AROUND / 2.0 - 2.0), px(6)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(16)),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_child((label("", &fonts.bold, 21.0, INK), TextLayout::justify(Justify::Center)));
    }
}

/// The view of a phone held sideways, with the bottles in the middle of what the buttons leave free.
fn low_shot(shape: f32, free: Insets) -> Shot {
    let screen = Vec2::new(390.0 * shape, 390.0);
    let shot = Shot::new(Vec3::new(0.0, 0.62, 0.75), 8.4, 0.0, 0.60);
    let far = labels::middle(screen, labels::buttons(screen, free)) - screen.x / 2.0;
    let across = |x: f32| shot.sees(POOL + Vec3::X * x, shape).map_or(0.0, |s| s.x) * screen.x / 2.0;
    Shot { at: shot.at - Vec3::X * far / across(1.0).max(1.0), ..shot }
}

/// The view of a wide screen, for a piece that turns the eye like this: as far aside as the bottles need to be off the
/// buttons and the dots.
fn wide_shot(screen: Vec2, free: Insets, lean: Lean) -> Shot {
    const HALF: f32 = 0.46;
    // The lower side of the two in front, where they are at the end.
    let front = [LANES[2], LANES[3]].map(|l| POOL + Vec3::new(l.x, -0.24, l.y + 0.22));
    let shot = lean.of(WIDE);
    // Seen too flatly in a low window, a label of the front row has no room below the back one.
    let shot = Shot { pitch: if screen.y < 700.0 { shot.pitch.max(0.34) } else { shot.pitch }, ..shot };
    lean.before(table::past_buttons(shot, screen, free, &front, Vec2::splat(HALF)))
}

/// How a bottle lies: across, so that each looks like one and leaves room for its label.
fn lies(lane: usize, own: f32, clock: f32) -> Quat {
    let across = 1.02 + if lane % 2 == 0 { 0.0 } else { PI };
    Quat::from_rotation_y(across + (clock * 0.35 + own).sin() * 0.38)
        * Quat::from_rotation_z(0.22 + (clock * 1.2 + own).cos() * 0.10)
}

/// Where a bottle floats at a moment: it comes up, then drifts towards the open sea.
fn floats(lane: usize, own: f32, t: f32, clock: f32, low: bool) -> Vec3 {
    let up = spring((t / 0.9 - lane as f32 * 0.12).clamp(0.0, 1.0));
    let drift = (t / DRIFT).powi(2) * 0.15;
    let l = if low { LOW } else { LANES }[lane];
    let bob = (clock * 1.5 + own).sin() * 0.035;
    POOL + Vec3::new(l.x + (clock * 0.5 + own).sin() * 0.05 + drift * 0.10, -0.7 + up * 0.76 + bob, l.y + drift)
}

fn bottles(
    time: Res<Time>,
    game: Res<Running>,
    fate: Res<Fate>,
    mut colour: ResMut<Colour>,
    here: Res<Here>,
    mut all: Query<(&mut Bottle, &mut Transform)>,
) {
    let clock = time.elapsed_secs();
    // Bottles bob while the question is asked, and drift from then on.
    let t = if game.step == Step::Open { game.t + game.comes } else { game.t };
    let hands = here.hands(false, game.roles.first);
    let right = pick(game.question.as_ref()).map(|p| p.1);
    for (mut b, mut place) in &mut all {
        let tilt = lies(b.lane, b.own, clock);
        if let Some(since) = &mut b.sinks {
            *since += time.delta_secs();
        }
        match *fate {
            Fate::Taken(lane, right) if lane == b.lane => {
                let from = *b.taken_from.get_or_insert(place.translation);
                if right {
                    // Out of the water in an arc, into Lia's hands.
                    let k = (t / 0.75).clamp(0.0, 1.0);
                    let to = hands + Vec3::new(0.18, 0.18, -0.12);
                    place.translation = from.lerp(to, k * k * (3.0 - 2.0 * k)) + Vec3::Y * (k * PI).sin() * 0.45;
                    place.rotation = Quat::from_rotation_z(k * PI * 2.0 + 0.2) * Quat::from_rotation_y(b.own);
                    place.scale = Vec3::splat(BOTTLE - (k - 0.8).max(0.0) * 1.2);
                } else {
                    place.translation = from - Vec3::Y * (t * 0.55).min(1.2);
                    place.rotation = Quat::from_rotation_z(0.2 + t * 0.9) * Quat::from_rotation_y(b.own);
                }
            }
            Fate::Taken(..) | Fate::Gone => {
                let from = *b.taken_from.get_or_insert(place.translation);
                let right = right == Some(b.lane);
                // The others dive. The right one stays a while after a mistake, to be read.
                let wait = if right { 1.6 } else { 0.15 };
                place.translation = from - Vec3::Y * ((t - wait).max(0.0) * 1.3).min(1.2);
            }
            Fate::Float => {
                b.taken_from = None;
                place.scale = Vec3::splat(BOTTLE);
                // Without time limits they stay near.
                let limit = game.question.as_ref().and_then(|q| q.seconds);
                let far = limit.map_or(t.min(DRIFT * 0.4), |l| t * DRIFT / l);
                place.translation = floats(b.lane, b.own, far, clock, game.low.is_some());
                place.rotation = tilt;
                place.translation.y -= b.sinks.map_or(0.0, |s| (s * 0.9).min(1.4));
                // A ring as it breaks the surface.
                let rise = 0.25 + b.lane as f32 * 0.108;
                if t >= rise && t - time.delta_secs() < rise {
                    colour.ring(place.translation, 0.22);
                }
            }
        }
    }
}

/// Labels hang over their bottles, in full view of both.
fn tags(
    game: Res<Running>,
    fate: Res<Fate>,
    book: Res<Book>,
    ui: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    bottles: Query<(&Bottle, &Transform)>,
    mut tags: Query<(&mut Tag, &mut Visibility, &mut BackgroundColor, &ComputedNode, &mut UiTransform, &Children)>,
    mut texts: Query<(&mut Text, &mut TextColor, &mut TextFont)>,
    args: Res<Args>,
    insets: Res<Insets>,
    mut looks: Commands,
    mut looked: Local<(usize, usize)>,
    mut last: Local<[Option<usize>; LANES.len()]>,
) {
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let Some((options, right, target)) = pick(game.question.as_ref()) else { return };
    let screen = w.size() / ui.0;
    let free = insets.units(w, ui.0);
    let (keep, edge) = (labels::buttons(screen, free), free.inside(screen, labels::EDGE));
    let lang = if target { book.to() } else { book.from() };
    let (mut places, mut sizes) = ([Rect::EMPTY; LANES.len()], [Vec2::ZERO; LANES.len()]);
    let mut sunk = [false; LANES.len()];
    for (b, place) in &bottles {
        sunk[b.lane] = b.sinks.is_some();
        if let Some(r) = labels::covers(place, eye, w.size(), ui.0) {
            places[b.lane] = r;
        }
    }
    tags.iter().for_each(|(t, _, _, size, ..)| sizes[t.lane] = size.size() * size.inverse_scale_factor());
    // While they come up nothing is settled.
    if game.t < 1.0 {
        *last = default();
    }
    let spots = labels::above(&places, &sizes, keep, screen, free, &mut *last);
    let room = labels::widest(screen, keep) - AROUND;
    for (mut tag, mut seen, mut back, _, mut move_, children) in &mut tags {
        let answer = tag.lane == right;
        let (show, colour, ink) = match *fate {
            Fate::Float if sunk[tag.lane] => (false, PAPER, INK),
            Fate::Float => (game.is_open() || game.t > 0.45 + tag.lane as f32 * 0.1, PAPER, INK),
            Fate::Taken(lane, true) => (lane == tag.lane && game.t < 0.12, SUN, INK),
            Fate::Taken(lane, false) if lane == tag.lane => (game.t < 2.2, CORAL, INK),
            _ => (answer && game.t < 2.2, SEA, PAPER),
        };
        let want = if show { Visibility::Inherited } else { Visibility::Hidden };
        seen.set_if_neq(want);
        back.set_if_neq(BackgroundColor(colour));
        let mut text = options.get(tag.lane).map_or(String::new(), |o| o.text().get(lang).to_string());
        if *fate == Fate::Taken(tag.lane, false) {
            // What the one taken means.
            let other = if target { book.from() } else { book.to() };
            text += &options.get(tag.lane).map_or(String::new(), |o| format!("\n{}", o.text().get(other)));
        }
        let (text, size) = labels::rows(&text, room);
        for c in children {
            if let Ok((mut t, mut c, mut f)) = texts.get_mut(*c) {
                if t.0 != text {
                    t.0.clone_from(&text);
                    f.font_size = FontSize::Px(size);
                }
                c.set_if_neq(TextColor(ink));
            }
        }
        // Once one is taken the labels stay where they are, to be read, while the bottles dive.
        if *fate == Fate::Float {
            tag.spot = spots[tag.lane];
        }
        // With what it means it is wider, and still has to be read to its end.
        let most = edge.max.x - sizes[tag.lane].x;
        move_.translation = Val2::px(tag.spot.min.x.min(most).max(edge.min.x), tag.spot.min.y);
    }
    // Watched while the game plays by itself.
    if args.long && game.is_open() {
        let faults = labels::faults(&places, &spots, keep, screen);
        looked.0 += 1;
        if !faults.is_empty() || (1.92..2.08).contains(&game.t) {
            let out = format!("{}/long-{:02}-{:04}.png", args.out.as_deref().unwrap_or("shots"), game.at, looked.0);
            looks.spawn(Screenshot::primary_window()).observe(save_to_disk(out));
        }
        looked.1 += usize::from(!faults.is_empty());
        if !faults.is_empty() || looked.0.is_multiple_of(10) || (1.92..2.08).contains(&game.t) {
            let texts: Vec<String> = options.iter().map(|o| o.text().get(lang).to_string()).collect();
            info!("labels: {} of {} pictures with faults; {:.1} s {faults:?} {texts:?}", looked.1, looked.0, game.t);
        }
    }
}

/// A finger or the mouse takes the nearest bottle or tag.
fn taps(
    mut commands: Commands,
    game: Res<Running>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    bottles: Query<(&Bottle, &Transform)>,
    tags: Query<(&Tag, &Tap)>,
    ui: Res<UiScale>,
    insets: Res<Insets>,
) {
    if !game.is_open() {
        return;
    }
    let numbers = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    let by_key = numbers.iter().position(|k| keys.just_pressed(*k));
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let keep = labels::buttons(w.size() / ui.0, insets.units(w, ui.0));
    let point = press(w, &mouse, &touches).filter(|p| !keep.contains(p / ui.0));
    let reach = w.width().min(w.height()) * 0.17;
    let by_point = point.and_then(|p| {
        if let Some(t) = tags.iter().find(|t| t.0.spot.contains(p / ui.0)) {
            return Some(t.0.lane);
        }
        let far = |b: &Bottle, t: &Transform| Some(((on_screen(t.translation, eye, w.size())? - p).length(), b.lane));
        let near = bottles.iter().filter_map(|(b, t)| far(b, t)).min_by(|a, b| a.0.total_cmp(&b.0));
        near.filter(|n| n.0 < reach).map(|n| n.1)
    });
    let by_tag = tags.iter().find(|t| t.1.hit).map(|t| t.0.lane);
    if let Some(lane) = by_key.or(by_point).or(by_tag) {
        commands.trigger(Give(Answer::Choose(lane)));
    }
}

/// Shows the game to somebody who only watches.
fn by_itself(
    args: Res<Args>,
    game: Res<Running>,
    bottles: Query<(&Bottle, &Transform)>,
    tags: Query<(Entity, &Tag)>,
    mut commands: Commands,
) {
    if args.auto && game.is_open() && game.t > if args.long { DRIFT - 1.7 } else { 1.1 } {
        let right = pick(game.question.as_ref()).map_or(0, |p| p.1);
        let n = if game.errs() && !args.long { (right + 1) % 4 } else { right };
        if let (Some("keys"), Some((e, _))) = (args.hands.as_deref(), tags.iter().find(|t| t.1.lane == n)) {
            commands.trigger(Press::node(e));
            return;
        }
        match bottles.iter().find(|b| b.0.lane == n) {
            Some((_, at)) if args.hands.is_some() => commands.trigger(Press::world(at.translation)),
            _ => commands.trigger(Give(Answer::Choose(n))),
        }
    }
}

fn came(
    on: On<Came>,
    game: Res<Running>,
    mut fate: ResMut<Fate>,
    mut colour: ResMut<Colour>,
    mut people: Query<&mut Person>,
    bottles: Query<(&Bottle, &Transform)>,
    mut effects: MessageWriter<Effect>,
) {
    if game.exercise != Exercise::Catch {
        return;
    }
    let Answer::Choose(lane) = on.answer else {
        *fate = Fate::Gone;
        return;
    };
    let right = on.outcome.mark == Mark::Right;
    *fate = Fate::Taken(lane, right);
    let place = bottles.iter().find(|(b, _)| b.lane == lane).map_or(POOL, |(_, t)| t.translation);
    colour.ring(place, 1.0);
    if right {
        effects.write(Effect::Splash);
    } else {
        people.iter_mut().for_each(|mut p| p.look = Some(place));
    }
}

/// One of the wrong bottles goes down.
fn helped(on: On<Helped>, game: Res<Running>, mut bottles: Query<&mut Bottle>) {
    if let (Exercise::Catch, Note::Not(lane)) = (game.exercise, &on.0) {
        bottles.iter_mut().filter(|b| b.lane == *lane).for_each(|mut b| b.sinks = Some(0.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottles_come_up_and_drift_away_from_each_other() {
        for (t, low) in [1.5, 5.0, 9.0].into_iter().flat_map(|t| [(t, false), (t, true)]) {
            let all: Vec<Vec3> = (0..4).map(|l| floats(l, l as f32, t, 0.0, low)).collect();
            for i in 0..4 {
                assert!(all[i].y > -0.05, "{t}: {:?}", all[i]);
                assert!((i + 1..4).all(|k| (all[i] - all[k]).xz().length() > 0.45), "{t}");
            }
        }
        assert!(floats(0, 0.0, 0.0, 0.0, false).y < -0.5, "they start under water");
    }

    /// The longest words in two lines, on every phone held sideways, for as long as bottles float.
    #[test]
    fn every_label_has_room_on_a_phone_held_sideways() {
        let hole = Insets::new([59.0, 0.0, 59.0, 21.0]);
        for (wide, free) in [(693.0, Insets::default()), (867.0, Insets::default()), (844.0, hole)] {
            let (screen, shape) = (Vec2::new(wide, 390.0), wide / 390.0);
            let (shot, keep) = (low_shot(shape, free), labels::buttons(screen, free));
            let on = |at: Vec3| shot.sees(at, shape).map(|s| Vec2::new(s.x + 1.0, 1.0 - s.y) / 2.0 * screen);
            let face = Rect::from_center_half_size(on(Vec3::new(-0.45, 1.39, -0.36)).unwrap(), Vec2::splat(16.0));
            for (t, clock) in (0..20).map(|i| (1.5 + i as f32 * 0.5, i as f32 * 1.3)) {
                let bottles: Vec<Rect> = (0..4)
                    .filter_map(|lane| {
                        let own = lane as f32 * 1.7;
                        let place = Transform::from_translation(floats(lane, own, t, clock, true))
                            .with_rotation(lies(lane, own, clock))
                            .with_scale(Vec3::splat(BOTTLE));
                        labels::seen(&place, Vec3::X, on)
                    })
                    .collect();
                for size in [Vec2::new(120.0, 41.0), Vec2::new(labels::WIDEST, 41.0), Vec2::new(labels::WIDEST, 67.0)] {
                    let spots = labels::above(&bottles, &[size; 4], keep, screen, free, &mut [None; 4]);
                    let faults = labels::faults(&bottles, &spots, keep, screen);
                    assert!(faults.is_empty(), "{wide} {t} {size}: {faults:?} {bottles:?} {spots:?}");
                    assert!(
                        spots.iter().all(|s| s.intersect(face).is_empty()),
                        "{wide} {t} {size}: {face:?} {spots:?}"
                    );
                }
            }
        }
    }

    /// The windows of computers, in units of the interface, whatever piece turns the eye, for as long as bottles float.
    #[test]
    fn every_label_has_room_in_the_window_of_a_computer() {
        use crate::pieces;
        let windows =
            [(921.0, 588.0), (921.0, 638.0), (1152.0, 602.0), (1229.0, 606.0), (1280.0, 700.0), (1280.0, 800.0)];
        let all = [Vec2::new(110.0, 41.0), Vec2::new(labels::WIDEST, 41.0), Vec2::new(labels::WIDEST, 67.0)];
        let pieces = pieces::of("harbour");
        let (mut bad, mut hops, mut count, mut most_moves) = (Vec::new(), 0, 0, 0);
        for (w, h) in windows.into_iter().chain([(1920.0, 1080.0)]) {
            let unit: f32 = if h < 600.0 { h / 390.0 } else { (h / 820.0f32).max(1.0) };
            let (screen, shape) = (Vec2::new(w, h) / unit, w / h);
            let (low, keep) = (labels::is_low(screen), labels::buttons(screen, Insets::default()));
            let most = Vec2::new(labels::widest(screen, keep), 99.0);
            let leans = pieces.iter().map(|p| p.leans[1]).filter(|l| *l != Lean::NONE && !low);
            for lean in leans.chain([Lean::NONE]) {
                let shot = if low {
                    low_shot(shape, Insets::default())
                } else {
                    lean.of(wide_shot(screen, Insets::default(), lean))
                };
                let turn = shot.turn() * Vec3::X;
                let on = |at: Vec3| shot.sees(at, shape).map(|s| Vec2::new(s.x + 1.0, 1.0 - s.y) / 2.0 * screen);
                let times = (0..80).map(|i| (1.0 + i as f32 * (DRIFT - 1.0) / 79.0, i as f32 * (DRIFT - 1.0) / 79.0));
                let floating: Vec<(f32, Vec<Rect>)> = times
                    .map(|(t, clock)| {
                        let seen = (0..4).filter_map(|lane| {
                            let own = lane as f32 * 1.7;
                            let place = Transform::from_translation(floats(lane, own, t, clock, low))
                                .with_rotation(lies(lane, own, clock))
                                .with_scale(Vec3::splat(BOTTLE));
                            labels::seen(&place, turn, on)
                        });
                        (t, seen.collect())
                    })
                    .collect();
                for mix in 0..81 {
                    let sizes = [1, 3, 9, 27].map(|k| all[mix / k % 3].min(most));
                    let (mut last, mut before, mut moves) = ([None; 4], [None; 4], 0);
                    for (t, bottles) in &floating {
                        assert_eq!(bottles.len(), 4, "{screen}");
                        let spots = labels::above(bottles, &sizes, keep, screen, Insets::default(), &mut last);
                        let faults = labels::faults(bottles, &spots, keep, screen);
                        if !faults.is_empty() {
                            bad.push(format!("{w} x {h}, {lean:?}, {t} s, {mix}: {faults:?}"));
                        }
                        moves += (0..4).filter(|i| before[*i].is_some() && before[*i] != last[*i]).count();
                        before = last;
                    }
                    most_moves = most_moves.max(moves);
                    hops += moves;
                    count += 1;
                }
            }
        }
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad[..bad.len().min(12)].join("\n"));
        assert!(most_moves < 6 && hops < count, "the labels move {hops} times in {count} tasks, at most {most_moves}");
    }
}
