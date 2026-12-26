// SPDX-License-Identifier: Apache-2.0
//! Stones with words lie on a raft. The player lays them into the water, one after the other, until they are a
//! sentence and a way: then somebody comes across on it. Meanwhile the tide rises. Where there is no water the
//! same happens with planks on the table.
//!
//! Everything is laid out on the screen first, where words need their room, and then found in the world.

use crate::{
    args::Args,
    book::Book,
    camera::{Eye, Gaze, Shot, on_screen},
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Only, Running, Scene, Step, paper_button, tr},
    insets::Insets,
    paint::Colour,
    person::Person,
    stage::{Here, Rest},
    table,
    things::Toys,
    ui::{self, CORAL, Fonts, INK, SEA, SUN, Tap, label},
    voice::Effect,
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    play::{Answer, Mark, Note, Play},
    round::{Task, pieces},
};
use std::f32::consts::PI;

/// Everything about the way that is being laid.
#[derive(Resource, Default)]
struct Way {
    shot: Shot2,
    /// Width of each word as it is written, and in which size.
    words: Vec<f32>,
    letters: f32,
    /// Where each piece lies when it is not used, on the screen.
    home: Vec<Rect>,
    /// The order in which pieces are shown in the way.
    laid: Vec<usize>,
    /// The wrong one, which sinks a little before it comes back: with those that were laid, and for how long.
    late: Option<(usize, Vec<usize>, f32)>,
    /// Asked for with help.
    hint: Option<usize>,
    /// It is right, and somebody walks on it. Seconds since then.
    walks: Option<f32>,
    step: usize,
    shown: bool,
    /// The piece that the keys are at.
    at: Option<usize>,
    wait: f32,
}

/// The view, once it is settled.
type Shot2 = Option<Shot>;

/// A stone or a plank, and where it comes from.
#[derive(Component)]
struct Piece {
    n: usize,
    from: Vec3,
    to: Vec3,
    /// How it is stretched, before and after.
    size: Vec3,
    t: f32,
    long: f32,
    high: f32,
    wet: bool,
}

/// The word on a piece. It is what a finger touches.
#[derive(Component)]
struct Word(usize);

/// Calls whoever waits on the other side.
#[derive(Component)]
struct Cross;

/// Height of a row and of a piece on the screen, and the gap between two.
const ROW: f32 = 51.0;
const HIGH: f32 = 43.0;
const GAP: f32 = 7.0;
/// Letters, the largest first, and what a piece has beside its word.
const LETTERS: [f32; 3] = [21.0, 18.0, 15.0];
const EDGE: f32 = 26.0;
/// How large the models are.
const STONE: Vec2 = Vec2::new(0.62, 0.42);
const PLANK: Vec2 = Vec2::new(0.62, 0.20);
/// Metres that the tide rises while time goes by.
const TIDE: f32 = 0.13;

pub struct CausewayPlugin;

impl Plugin for CausewayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Way>()
            .add_observer(asked)
            .add_observer(came)
            .add_observer(helped)
            .add_systems(
                Update,
                ((measure, taps, by_itself, move_all, walk).chain(), tide).run_if(in_state(Exercise::Causeway)),
            )
            .add_systems(PostUpdate, words.after(TransformSystems::Propagate).before(bevy::ui::UiSystems::Prepare))
            .add_systems(OnExit(Exercise::Causeway), leave);
    }
}

fn leave(mut way: ResMut<Way>, mut people: Query<&mut Person>, mut water: Query<(&Name, &Rest, &mut Transform)>) {
    *way = Way::default();
    people.iter_mut().for_each(|mut p| p.led = None);
    water.iter_mut().filter(|w| w.0.as_str() == "water").for_each(|mut w| *w.2 = w.1.0);
}

fn build(running: &Running) -> Option<&[String]> {
    match running.task()? {
        Task::Build { pieces, .. } => Some(pieces),
        _ => None,
    }
}

/// Fills rows with pieces of these widths, each row in the middle. The result has the same order.
fn rows(widths: &[f32], most: f32) -> (Vec<(usize, f32)>, usize) {
    let mut lines: Vec<Vec<usize>> = vec![vec![]];
    let mut full = 0.0;
    for (i, w) in widths.iter().enumerate() {
        if full > 0.0 && full + w > most {
            lines.push(vec![]);
            full = 0.0;
        }
        full += w + GAP;
        if let Some(l) = lines.last_mut() {
            l.push(i);
        }
    }
    let mut out = vec![(0, 0.0); widths.len()];
    for (row, line) in lines.iter().enumerate() {
        let all = line.iter().map(|i| widths[*i]).sum::<f32>() + GAP * line.len().saturating_sub(1) as f32;
        let mut x = -all / 2.0;
        for i in line {
            out[*i] = (row, x + widths[*i] / 2.0);
            x += widths[*i] + GAP;
        }
    }
    (out, lines.len())
}

/// Where the way begins and where the raft ends, from the top, and how wide both may be.
#[derive(Clone, Copy, Debug)]
struct Room {
    screen: Vec2,
    top: f32,
    bottom: f32,
}

impl Room {
    fn new(here: &Here, shot: &Shot, screen: Vec2, below: f32) -> Self {
        let shape = screen.x / screen.y;
        // Just below the edge of the quay, or behind on the table.
        let at = if here.has_water() { Vec3::new(0.0, 0.1, 0.30) } else { here.slot(0).lerp(here.slot(3), 0.5) - Vec3::Z * 0.1 };
        let top = shot.sees(at, shape).map_or(0.5, |s| (1.0 - s.y) / 2.0) * screen.y;
        Room { screen, top, bottom: screen.y - below - 104.0 }
    }

    fn wide(&self) -> f32 {
        (self.screen.x - 18.0).min(760.0)
    }

    fn rows(&self) -> usize {
        ((self.bottom - self.top) / ROW) as usize
    }

    fn rect(&self, middle: Vec2, wide: f32) -> Rect {
        Rect::from_center_size(middle, Vec2::new(wide, HIGH))
    }

    /// The pieces that are not used, from the bottom up.
    fn homes(&self, widths: &[f32]) -> Vec<Rect> {
        let (at, count) = rows(widths, self.wide());
        let first = self.bottom - (count as f32 - 0.5) * ROW;
        at.iter()
            .zip(widths)
            .map(|((r, x), w)| self.rect(Vec2::new(self.screen.x / 2.0 + x, first + *r as f32 * ROW), *w))
            .collect()
    }

    /// The way, from the top down.
    fn way(&self, widths: &[f32]) -> Vec<Rect> {
        let (at, _) = rows(widths, self.wide());
        let first = self.top + ROW / 2.0;
        at.iter()
            .zip(widths)
            .map(|((r, x), w)| self.rect(Vec2::new(self.screen.x / 2.0 + x, first + *r as f32 * ROW), *w))
            .collect()
    }

    /// Where a spot of the screen is in the world, at a height, and how many metres a unit is there: across, and
    /// along the ground.
    fn ground(&self, shot: &Shot, at: Vec2, height: f32) -> (Vec3, Vec2) {
        let shape = self.screen.x / self.screen.y;
        let spot = Vec2::new(at.x / self.screen.x * 2.0 - 1.0, 1.0 - at.y / self.screen.y * 2.0);
        let eye = shot.eye();
        let way = shot.place(spot, 1.0, shape) - eye;
        let far = (height - eye.y) / way.y.min(-0.01);
        let unit = 2.0 * far * (shot.place(Vec2::Y, 1.0, shape) - shot.place(Vec2::ZERO, 1.0, shape)).length()
            / self.screen.y;
        let steep = (-way.normalize().y).max(0.1);
        (eye + way * far, Vec2::new(unit, unit / steep))
    }
}

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut way: ResMut<Way>,
    mut running: ResMut<Running>,
    here: Res<Here>,
    fonts: Res<Fonts>,
    book: Res<Book>,
    toys: Toys,
    mut gaze: ResMut<Gaze>,
) {
    if on.0 != Exercise::Causeway {
        return;
    }
    gaze.want = if here.has_water() {
        [
            Shot::new(Vec3::new(0.0, 0.374, 1.05), 5.75, 0.0, 0.42),
            Shot::new(Vec3::new(0.0, 0.74, 0.95), 7.4, 0.0, 0.40),
        ]
    } else {
        table::shot(&here, &running.roles.all(), running.shape)
    };
    let shot = gaze.want[usize::from(running.shape > 1.2)];
    let Some(all) = build(&running) else { return };
    let kind = if here.has_water() { "stone" } else { "plank" };
    for (n, text) in all.iter().enumerate() {
        let far = Vec3::new(0.0, -4.0, 2.0);
        toys.piece(&mut commands, kind, Transform::from_translation(far)).insert((
            OfTask,
            Piece { n, from: far, to: far, size: Vec3::ONE, t: 0.0, long: 0.4, high: 0.0, wet: false },
        ));
        commands
            .spawn((
                OfTask,
                Word(n),
                Tap::default(),
                UiTransform::default(),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_child((label(text.clone(), &fonts.bold, LETTERS[0], INK), TextLayout::no_wrap()));
    }
    let count = all.len();
    *way = Way { shot: Some(shot), letters: LETTERS[0], words: vec![0.0; count], ..default() };
    running.comes = 1.3 + count as f32 * 0.05;
    let place = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::End,
        justify_content: JustifyContent::End,
        ..default()
    };
    commands.spawn((OfTask, Only(Scene::Round), ui::Free, place, Pickable::IGNORE)).with_children(|p| {
        p.spawn((
            Cross,
            Tap::default(),
            UiTransform::from_scale(Vec2::ZERO),
            paper_button(SUN),
            Node {
                height: px(56),
                margin: UiRect::new(px(0), px(14), px(0), px(44)),
                padding: UiRect::horizontal(px(20)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(28)),
                ..default()
            },
        ))
        .with_child(label(tr(&book, "cross"), &fonts.bold, 18.0, INK));
    });
}

/// Once the words are as wide as they are, each piece gets its place. Smaller letters where they do not fit.
fn measure(
    mut way: ResMut<Way>,
    running: Res<Running>,
    here: Res<Here>,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    windows: Query<&Window, With<PrimaryWindow>>,
    all: Query<(&Word, &Children)>,
    mut texts: Query<(&ComputedNode, &mut TextFont)>,
    mut stones: Query<&mut Piece>,
) {
    if !way.home.is_empty() || build(&running).is_none() {
        return;
    }
    let (Ok(w), Some(shot)) = (windows.single(), way.shot) else { return };
    let Some(size) = LETTERS.iter().position(|l| *l == way.letters) else { return };
    let mut widths = vec![0.0; way.words.len()];
    for (word, children) in &all {
        for c in children {
            if let (Ok((node, font)), Some(wide)) = (texts.get(*c), widths.get_mut(word.0))
                && font.font_size == FontSize::Px(way.letters)
            {
                *wide = node.size().x * node.inverse_scale_factor();
            }
        }
    }
    // Nothing is known about them in the first picture, nor in the one after a change.
    if widths.iter().any(|w| *w < 1.0) || widths == way.words {
        return;
    }
    way.words.clone_from(&widths);
    let widths: Vec<f32> = widths.iter().map(|w| (w + EDGE).max(54.0)).collect();
    let room = Room::new(&here, &shot, w.size() / ui.0, insets.bottom / w.scale_factor() / ui.0);
    let count = rows(&widths, room.wide()).1;
    if count * 2 > room.rows() && size + 1 < LETTERS.len() {
        way.letters = LETTERS[size + 1];
        for c in all.iter().flat_map(|a| a.1) {
            if let Ok((_, mut font)) = texts.get_mut(*c) {
                font.font_size = FontSize::Px(way.letters);
            }
        }
        return;
    }
    way.home = room.homes(&widths);
    for mut p in &mut stones {
        // One after the other they fall onto the raft.
        let (to, _) = room.ground(&shot, way.home[p.n].center(), 0.0);
        (p.from, p.t, p.long, p.high) = (to + Vec3::Y * 2.2, -0.1 - p.n as f32 * 0.05, 0.36, 0.0);
    }
}

/// Takes what the player touches: a piece into the way or back, and the call to cross.
fn taps(
    mut commands: Commands,
    mut way: ResMut<Way>,
    mut running: ResMut<Running>,
    keys: Res<ButtonInput<KeyCode>>,
    pressed: Query<(&Word, &Tap)>,
    cross: Query<&Tap, With<Cross>>,
    mut effects: MessageWriter<Effect>,
) {
    if !running.is_open() || way.home.is_empty() {
        return;
    }
    let count = way.home.len();
    if cross.iter().any(|t| t.hit) || keys.just_pressed(KeyCode::Enter) {
        way.wait = 0.0;
        if running.play.as_ref().is_some_and(|p| !p.laid().is_empty()) {
            commands.trigger(Give(Answer::Ready));
        }
        return;
    }
    const NUMBERS: [KeyCode; 9] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    let step = i32::from(keys.just_pressed(KeyCode::ArrowRight)) - i32::from(keys.just_pressed(KeyCode::ArrowLeft));
    if step != 0 {
        let now = way.at.map_or(if step > 0 { count - 1 } else { 0 }, |a| a);
        way.at = Some((now as i32 + step).rem_euclid(count as i32) as usize);
    }
    let by_key = NUMBERS.iter().position(|k| keys.just_pressed(*k)).filter(|n| *n < count);
    let by_key = by_key.or(keys.just_pressed(KeyCode::Space).then_some(way.at).flatten());
    let last = running.play.as_ref().and_then(|p| p.laid().last().copied());
    let by_key = by_key.or(keys.just_pressed(KeyCode::Backspace).then_some(last).flatten());
    let hit = pressed.iter().find(|p| p.1.hit).map(|p| p.0.0).or(by_key);
    if let (Some(n), Some(play)) = (hit, running.play.as_mut()) {
        turn(play, &mut way, n, &mut effects);
    }
}

/// Lays a piece, or takes it back.
fn turn(play: &mut Play, way: &mut Way, n: usize, effects: &mut MessageWriter<Effect>) {
    if play.lay(n) || play.lift(n) {
        effects.write(Effect::Tap);
        way.late = None;
        way.hint = way.hint.filter(|h| *h != n);
    }
}

fn move_all(
    time: Res<Time>,
    mut way: ResMut<Way>,
    running: Res<Running>,
    here: Res<Here>,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    windows: Query<&Window, With<PrimaryWindow>>,
    mut colour: ResMut<Colour>,
    mut stones: Query<(&mut Piece, &mut Transform)>,
    mut effects: MessageWriter<Effect>,
) {
    let (Ok(w), Some(shot)) = (windows.single(), way.shot) else { return };
    if way.home.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let clock = time.elapsed_secs();
    let room = Room::new(&here, &shot, w.size() / ui.0, insets.bottom / w.scale_factor() / ui.0);
    if let Some(late) = &mut way.late {
        late.2 -= dt;
        if late.2 <= 0.0 {
            way.late = None;
        }
    }
    // While it is told how it should be, the way shows that.
    if running.is_open() {
        way.laid = running.play.as_ref().map_or(vec![], |p| p.laid().to_vec());
    }
    let laid = way.late.as_ref().map_or(&way.laid, |l| &l.1);
    let widths: Vec<f32> = laid.iter().map(|n| way.home[*n].width()).collect();
    let spots = room.way(&widths);
    let water = here.has_water();
    let (model, up) = if water { (STONE, [0.0, crate::stage::RAFT]) } else { (PLANK, [here.slot(0).y; 2]) };
    for (mut p, mut place) in &mut stones {
        let at = laid.iter().position(|n| *n == p.n);
        let spot = at.map_or(way.home[p.n], |i| spots[i]);
        let mut height = up[usize::from(at.is_none())];
        if water && at.is_some() {
            // It gives way a little, and the tide does not reach the top.
            height += -0.012 + (clock * 1.3 + p.n as f32 * 1.7).sin() * 0.006;
            if way.late.as_ref().is_some_and(|l| l.0 == p.n) {
                height -= 0.065;
            }
        }
        let (mut to, unit) = room.ground(&shot, spot.center(), height + 0.10);
        to.y = height;
        // Something new to do: it goes there from where it is.
        if (to - p.to).xz().length() > 0.02 {
            if p.t >= p.long {
                let far = (to - p.to).xz().length();
                (p.from, p.t) = (place.translation, 0.0);
                let flies = at.is_some() != p.wet;
                (p.long, p.high) = if flies { (0.42, 0.5) } else { (0.20 + far * 0.05, 0.03) };
            }
            p.wet = at.is_some();
        }
        p.to = to;
        p.size = Vec3::new(spot.width() * unit.x / model.x, 1.0, spot.height() * unit.y / model.y);
        let before = p.t;
        p.t += dt;
        let k = (p.t / p.long).clamp(0.0, 1.0);
        let ease = if p.high > 0.0 { k * k * (3.0 - 2.0 * k) } else { k * k };
        place.translation = p.from.lerp(p.to, ease) + Vec3::Y * (k * PI).sin() * p.high;
        if before < 0.0 {
            place.translation.y = -4.0;
        }
        place.rotation = Quat::from_rotation_z((k * PI).sin() * p.high * 0.35);
        let since = p.t - p.long;
        // Flat for a moment as it lands.
        let give = if (0.0..0.35).contains(&since) { (1.0 - since / 0.35).powi(2) * (since * 26.0).cos() * 0.22 } else { 0.0 };
        let chosen = way.at == Some(p.n) || way.hint == Some(p.n);
        let grown = 1.0 + give * 0.3 + if chosen { 0.05 + (clock * 5.0).sin() * 0.02 } else { 0.0 };
        place.scale = p.size * Vec3::new(grown, 1.0 - give, grown);
        if before < p.long && p.t >= p.long && p.high != 0.03 {
            if water && at.is_some() {
                effects.write(Effect::Splash);
                colour.ring(p.to, 0.55);
            } else {
                effects.write(Effect::Land);
            }
        }
    }
}

/// Words lie on their pieces, and the call to cross is there as soon as something is laid.
fn words(
    way: Res<Way>,
    running: Res<Running>,
    ui: Res<UiScale>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    stones: Query<(&Piece, &GlobalTransform)>,
    mut all: Query<(&Word, &mut Node, &mut UiTransform, &mut Visibility, &Children), Without<Cross>>,
    mut texts: Query<&mut TextColor>,
    mut cross: Query<&mut UiTransform, With<Cross>>,
) {
    if running.exercise != Exercise::Causeway || way.home.is_empty() {
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let late = way.late.as_ref().map(|l| l.0);
    for (word, mut node, mut place, mut seen, children) in &mut all {
        let Some((p, at)) = stones.iter().find(|s| s.0.n == word.0) else { continue };
        let there = p.t >= 0.0;
        seen.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
        let top = at.translation() + Vec3::Y * 0.11;
        let Some(spot) = on_screen(top, eye, w.size()).map(|s| s / ui.0) else { continue };
        let size = way.home[word.0].size();
        if node.width != px(size.x) {
            (node.width, node.height) = (px(size.x), px(size.y));
        }
        place.translation = Val2::px(spot.x - size.x / 2.0, spot.y - size.y / 2.0);
        let colour = match () {
            () if late == Some(word.0) => CORAL,
            () if way.shown && way.laid.contains(&word.0) || way.hint == Some(word.0) => SEA,
            () => INK,
        };
        for c in children {
            if let Ok(mut t) = texts.get_mut(*c) {
                t.set_if_neq(TextColor(colour));
            }
        }
    }
    let ready = running.is_open() && way.late.is_none() && !way.laid.is_empty();
    for mut c in &mut cross {
        let want = if ready { 1.0 } else { 0.0 };
        let step = (want - c.scale.x) * (time.delta_secs() * 12.0).min(1.0);
        if step.abs() > 1e-4 {
            c.scale += Vec2::splat(step);
        }
    }
}

fn came(
    on: On<Came>,
    mut way: ResMut<Way>,
    mut running: ResMut<Running>,
    mut people: Query<&mut Person>,
) {
    if running.exercise != Exercise::Causeway {
        return;
    }
    let Some(all) = build(&running).map(<[String]>::to_vec) else { return };
    let out = &on.outcome;
    match out.mark {
        Mark::Near => {
            // The wrong one sinks where it lies, and those after it come back with it.
            if let Some(Note::Piece { place, .. }) = &out.note
                && let Some(n) = way.laid.get(*place).copied()
            {
                way.late = Some((n, way.laid.clone(), 1.3));
            }
        }
        Mark::Right | Mark::Noted => {
            way.walks = Some(0.0);
            (way.shown, way.step) = (true, 0);
            running.stays = running.stays.max(1.6 + way.laid.len() as f32 * pace(way.laid.len()));
        }
        _ => {
            // As it should have been.
            if let Some(a) = &out.answer {
                let mut free: Vec<usize> = (0..all.len()).collect();
                let find = |p: &String| {
                    let at = free.iter().position(|n| all[*n].to_lowercase() == p.to_lowercase())?;
                    Some(free.remove(at))
                };
                way.laid = pieces(&a.text).iter().filter_map(find).collect();
            }
            way.shown = true;
            running.stays += 0.8;
            people.iter_mut().for_each(|mut p| p.act = Some("sorry"));
        }
    }
}

/// Seconds for each stone. A long way is walked faster.
fn pace(count: usize) -> f32 {
    (2.8 / count.max(1) as f32).clamp(0.24, 0.42)
}

/// From stone to stone, and each gives its note.
fn walk(
    time: Res<Time>,
    mut way: ResMut<Way>,
    here: Res<Here>,
    running: Res<Running>,
    stones: Query<&Piece>,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
) {
    let Some(t) = way.walks.map(|t| t + time.delta_secs()) else { return };
    way.walks = Some(t);
    let second = running.roles.taker().0;
    // A plank on a table carries nobody.
    if !here.has_water() || running.step != Step::Told {
        return;
    }
    let Some(mut who) = people.iter_mut().find(|p| p.second == second) else { return };
    let top = |n: usize| stones.iter().find(|s| s.n == n).map(|s| s.to + Vec3::Y * 0.115);
    let mut path = vec![here.spot(second).translation];
    path.extend(way.laid.iter().filter_map(|n| top(*n)));
    let each = pace(way.laid.len());
    let along = (t - 0.35).max(0.0) / each;
    let last = path.len() - 1;
    let i = (along as usize).min(last.saturating_sub(1));
    let k = (along - i as f32).clamp(0.0, 1.0);
    let (from, to) = (path[i], path[(i + 1).min(last)]);
    let far = (to - from).xz();
    let at = from.lerp(to, k * k * (3.0 - 2.0 * k)) + Vec3::Y * (k * PI).sin() * (0.10 + far.length() * 0.14);
    // Towards the next one, and at the end to the player.
    let ahead = if along >= last as f32 { 0.0 } else { far.x.atan2(far.y.max(0.25)) };
    let before = who.led.map_or(Quat::IDENTITY, |l| l.rotation);
    let turn = before.slerp(Quat::from_rotation_y(ahead), (time.delta_secs() * 12.0).min(1.0));
    who.led = Some(Transform::from_translation(at).with_rotation(turn));
    let step = (along as usize).min(last);
    if step > way.step {
        way.step = step;
        effects.write(Effect::Right(step as u32 - 1));
        if step == last {
            who.act = Some("cheer");
        }
    }
}

/// The water rises while time goes by, and falls when the way is laid.
fn tide(
    time: Res<Time>,
    way: Res<Way>,
    running: Res<Running>,
    here: Res<Here>,
    mut water: Query<(&Name, &Rest, &mut Transform)>,
) {
    if !here.has_water() {
        return;
    }
    let left = running.left().unwrap_or(0.7);
    let want = if way.walks.is_some() { -TIDE } else { 0.02 - TIDE * left };
    let k = (time.delta_secs() * if way.walks.is_some() { 1.6 } else { 0.9 }).min(1.0);
    for (_, rest, mut place) in water.iter_mut().filter(|w| w.0.as_str() == "water") {
        let y = rest.0.translation.y + want;
        place.translation.y += (y - place.translation.y) * k;
    }
}

/// The one that comes next shows itself, or the wrong one sinks.
fn helped(on: On<Helped>, running: Res<Running>, mut way: ResMut<Way>) {
    if running.exercise != Exercise::Causeway {
        return;
    }
    match &on.0 {
        Note::Next(n) => way.hint = Some(*n),
        Note::Piece { place, .. } => {
            if let Some(n) = way.laid.get(*place).copied() {
                way.late = Some((n, way.laid.clone(), 1.6));
            }
        }
        _ => {}
    }
}

/// The pieces of a right answer in their order.
fn right_order(running: &Running, book: &Book) -> Option<Vec<usize>> {
    let Task::Build { line, pieces: all } = running.task()? else { return None };
    let mut free: Vec<usize> = (0..all.len()).collect();
    let find = |p: &String| {
        let at = free.iter().position(|n| all[*n] == *p)?;
        Some(free.remove(at))
    };
    Some(pieces(line.text().get(book.to())).iter().filter_map(find).collect())
}

fn by_itself(
    args: Res<Args>,
    time: Res<Time>,
    book: Res<Book>,
    mut way: ResMut<Way>,
    mut running: ResMut<Running>,
    mut commands: Commands,
    mut effects: MessageWriter<Effect>,
) {
    if !args.auto || !running.is_open() || running.t < 0.6 || way.home.is_empty() || way.late.is_some() {
        return;
    }
    way.wait -= time.delta_secs();
    if way.wait > 0.0 {
        return;
    }
    way.wait = 0.45;
    let errs = running.errs();
    let Some(mut want) = right_order(&running, &book) else { return };
    let last = want.len() - 1;
    if errs && last > 0 {
        want.swap(last, last - 1);
    }
    let Some(play) = running.play.as_mut() else { return };
    match want.get(play.laid().len()) {
        Some(n) => turn(play, &mut way, *n, &mut effects),
        None => {
            way.wait = 1.0;
            commands.trigger(Give(Answer::Ready));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::content::a1;

    const SCREEN: Vec2 = Vec2::new(390.0, 845.0);

    #[test]
    fn a_way_is_read_like_a_text() {
        let (at, count) = rows(&[100.0, 150.0, 90.0, 200.0, 60.0], 360.0);
        assert_eq!(count, 2);
        assert_eq!(at.iter().map(|a| a.0).collect::<Vec<_>>(), [0, 0, 0, 1, 1]);
        assert!(at[0].1 < at[1].1 && at[1].1 < at[2].1 && at[3].1 < at[4].1);
        assert!((at[3].1 - 100.0 + at[4].1 + 30.0).abs() < 1e-3, "in the middle: {at:?}");
    }

    #[test]
    fn a_spot_of_the_screen_is_found_in_the_world() {
        let shot = Shot::new(Vec3::new(0.0, 0.37, 1.0), 5.7, 0.0, 0.42);
        let room = Room { screen: SCREEN, top: 400.0, bottom: 740.0 };
        for y in [420.0, 600.0, 740.0] {
            let (at, unit) = room.ground(&shot, Vec2::new(100.0, y), 0.1);
            let seen = shot.sees(at, SCREEN.x / SCREEN.y).unwrap();
            let back = Vec2::new(seen.x + 1.0, 1.0 - seen.y) / 2.0 * SCREEN;
            assert!((at.y - 0.1).abs() < 1e-3 && (back - Vec2::new(100.0, y)).length() < 0.1, "{back}");
            let aside = shot.sees(at + Vec3::X * unit.x * 50.0, SCREEN.x / SCREEN.y).unwrap();
            assert!(((aside.x - seen.x) / 2.0 * SCREEN.x - 50.0).abs() < 0.5);
        }
    }

    #[test]
    fn every_sentence_has_room() {
        use falatide_core::Lang;
        let here = Here::at("harbour");
        let shot = Shot::new(Vec3::new(0.0, 0.374, 1.05), 5.75, 0.0, 0.42);
        let room = Room::new(&here, &shot, SCREEN, 0.0);
        assert!(room.rows() >= 5, "{room:?}");
        for line in a1().lines() {
            for lang in Lang::ALL {
                let all = pieces(line.text().get(lang));
                let fits = |size: f32| {
                    // A letter of the font is 0.56 of its size wide, or a little less. Three more try to mislead.
                    let wide = |p: &String| (p.chars().count() as f32 * size * 0.56 + EDGE).max(54.0);
                    let own: Vec<f32> = all.iter().map(wide).collect();
                    let more = [own.clone(), vec![EDGE + size * 3.4; 3]].concat();
                    let (way, stock) = (rows(&own, room.wide()).1, rows(&more, room.wide()).1);
                    way + stock <= room.rows()
                };
                assert!(LETTERS.iter().any(|l| fits(*l)), "{} {lang:?} {all:?}", line.id);
            }
        }
    }
}
