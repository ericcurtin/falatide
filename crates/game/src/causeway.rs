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
    faults::Covers,
    focus::Item,
    frame::{
        Asked, Came, Exercise, Give, Helped, LOW_END, OfTask, Only, Running, Scene, Speak, Step, paper_button, tr, whom,
    },
    hands::Press,
    insets::Insets,
    labels,
    paint::{Colour, Paints},
    person::{Person, tall},
    stage::{Bell, Here, Rest},
    table,
    things::{Flies, Toys},
    ui::{self, CORAL, Fonts, INK, PAPER, SEA, SUN, Tap, label},
    verdict::Judged,
    voice::{Effect, Speech},
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    ui::UiScale,
    window::PrimaryWindow,
};
use falatide_core::{
    content::Who,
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
    close: f32,
    /// Where each piece lies when it is not used, on the screen.
    home: Vec<Rect>,
    /// There is only room for all rows if the others close up when one is taken.
    tight: bool,
    /// The order in which pieces are shown in the way.
    laid: Vec<usize>,
    /// The wrong one, which sinks a little before it comes back: with those that were laid, and for how long.
    late: Option<(usize, Vec<usize>, f32)>,
    /// What takes the place of a wrong sentence once it was seen for long enough.
    then: Option<Vec<usize>>,
    /// Asked for with help.
    hint: Option<usize>,
    /// Stones in the water, and not planks on a table.
    water: bool,
    /// The middle of the raft on this side.
    raft: Option<Vec3>,
    /// It is right, and somebody walks on it. Seconds since then.
    walks: Option<f32>,
    /// When the first step is made: once the sentence was said, for the words must be free until then.
    from: Option<f32>,
    /// From the quay past the words to the raft, or empty where they leave no room beside them.
    path: Vec<Vec3>,
    step: usize,
    /// The right order is there, and for how long.
    shown: bool,
    after: f32,
    wait: f32,
    /// What to say was shown once more at the second try.
    again: bool,
    /// A stone was laid only to take it back, by who plays by itself.
    tried: bool,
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

/// Lies on the table below the planks that are still to choose, and lifts off with them.
#[derive(Component)]
struct Cloth;

/// Calls whoever waits on the other side.
#[derive(Component)]
struct Cross;

/// In the place of the wrong one, when no single piece is wrong because some are missing.
const NOT_ONE: usize = usize::MAX;
/// Seconds in which a wrong sentence is seen before the right one comes.
const WRONG: f32 = 1.8;

impl Way {
    /// What is wrong is seen for a moment, and then gives way.
    fn goes_on(&mut self, seconds: f32) {
        if let Some(late) = &mut self.late {
            late.2 -= seconds;
            if late.2 <= 0.0 {
                self.late = None;
                if let Some(right) = self.then.take() {
                    (self.laid, self.shown) = (right, true);
                }
            }
        }
        self.after += if self.shown { seconds } else { 0.0 };
    }
}

/// Height of a row and of a piece on the screen beside that of its letters, and the gap between two.
const ROW: f32 = 2.4;
const HIGH: f32 = 2.02;
const GAP: f32 = 7.0;
/// Letters, the largest first, and what a piece has beside its word.
const LETTERS: [f32; 4] = [25.0, 21.0, 18.0, 15.0];
const EDGE: f32 = 27.0;
/// How large the models are.
const STONE: Vec2 = Vec2::new(0.62, 0.42);
const PLANK: Vec2 = Vec2::new(0.62, 0.20);
/// How the water is seen, on an upright and on a wide screen.
pub const SHOTS: [Shot; 2] =
    [Shot::new(Vec3::new(0.0, 0.374, 1.05), 5.75, 0.0, 0.42), Shot::new(Vec3::new(0.0, 0.66, 1.05), 6.7, 0.0, 0.40)];
/// The same on a phone held sideways, from further to the right, where the boat is else.
const FLAT: Shot = Shot::new(Vec3::new(1.0, 0.85, 1.2), 5.2, 0.0, 0.35);
/// How high a word lies above the foot of its stone or plank.
const TOP: [f32; 2] = [0.11, 0.045];
/// Metres of free water: for the way, and for the raft further out.
const WATER: Vec2 = Vec2::new(1.71, 1.62);
/// The same where the boat makes room.
const OPEN: f32 = 3.7;
/// How high the cloth lies over the marks of the table, which has folds and is not flat everywhere.
const CLOTH: f32 = 0.024;
/// Seconds in which the right sentence is read before anybody stands on it.
const READ: f32 = 1.1;
/// How high the pieces fly as they come. Later on they fly higher or lower.
const COMES: f32 = 0.14;
/// Seconds until the stones beside the words are there.
const RISES: f32 = 0.25;
/// Seconds until the cloth lies on the table.
const LAID: f32 = 0.30;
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
                ((measure, taps, by_itself, move_all, walk).chain(), tide, level).run_if(in_state(Exercise::Causeway)),
            )
            .add_systems(PostUpdate, words.after(TransformSystems::Propagate).before(bevy::ui::UiSystems::Prepare))
            .add_systems(OnExit(Exercise::Causeway), leave);
    }
}

fn leave(
    mut way: ResMut<Way>,
    mut people: Query<&mut Person>,
    mut water: Query<(&Name, &Rest, &mut Transform)>,
    mut hidden: Query<(&Name, &mut Visibility), Or<(With<Bell>, With<Rest>)>>,
) {
    let mine = |n: &Name| ["bell", "boat", "moorings"].contains(&n.as_str());
    hidden.iter_mut().filter(|h| mine(h.0)).for_each(|(_, mut h)| *h = Visibility::Inherited);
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

/// How wide the pieces of the right sentence are, one after the other.
fn sentence(running: &Running, book: &Book, widths: &[f32]) -> Vec<f32> {
    let Some(Task::Build { line, pieces: all }) = running.task() else { return vec![] };
    let own = pieces(line.text().get(book.to()));
    own.iter().filter_map(|p| all.iter().position(|a| a == p)).filter_map(|i| widths.get(i).copied()).collect()
}

/// Fills rows with pieces of these widths, each row in the middle and as wide as there is room for it. The result
/// has the same order.
fn rows(widths: &[f32], most: impl Fn(usize) -> f32) -> (Vec<(usize, f32)>, usize) {
    let mut lines: Vec<Vec<usize>> = vec![vec![]];
    let mut full = 0.0;
    for (i, w) in widths.iter().enumerate() {
        if full > 0.0 && full + w > most(lines.len() - 1) {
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

/// The same for a phone held sideways, where a row has to hold more of them.
fn edge(low: bool) -> f32 {
    if low { 20.0 } else { EDGE }
}

/// What the button that says it is done takes from the right side, with some room beside it.
const DONE: f32 = 126.0;

/// Where the way begins and where the raft ends, from the top, and how wide both may be.
#[derive(Clone, Copy, Debug)]
struct Room {
    screen: Vec2,
    /// The middle of all rows, across, and how wide a row may be at most.
    middle: f32,
    side: f32,
    top: f32,
    bottom: f32,
    letters: f32,
    /// How far apart the rows are, where 1 is as it should be.
    close: f32,
    /// How wide the raft may be.
    wide: f32,
    /// The same for the way: at its first row, and how much more for each unit further down.
    way: Vec2,
}

impl Room {
    fn new(here: &Here, shot: &Shot, screen: Vec2, free: Insets, (letters, close): (f32, f32)) -> Self {
        let shape = screen.x / screen.y;
        // Just below the edge of the quay, or behind on the table.
        let at = if here.has_water() {
            Vec3::new(0.0, 0.1, 0.30)
        } else {
            here.slot(0).lerp(here.slot(3), 0.5) - Vec3::Z * 0.1
        };
        let top = shot.sees(at, shape).map_or(0.5, |s| (1.0 - s.y) / 2.0) * screen.y;
        let bottom = match letters {
            // A stone is thick, and its front is seen below its face.
            _ if labels::is_low(screen) && here.has_water() => (14.0 - free.bottom).max(5.0),
            _ if labels::is_low(screen) => 5.0,
            // The buttons are in the corners of a wide screen, and the raft has the middle for itself.
            _ if shape > 1.2 && here.has_water() => 52.0,
            // Where the letters are smallest the last row may come close to the button.
            l if l <= 15.0 => 127.0,
            _ => 134.0,
        };
        let bottom = screen.y - free.bottom - bottom;
        // On a phone held sideways the rows lie beside the dots. On a table the button that says it is done is higher.
        let low = labels::is_low(screen);
        let (left, right) = match low {
            true => {
                let side = if here.has_water() { DONE } else { 14.0 };
                (free.left + LOW_END + 8.0, screen.x - free.right - side)
            }
            false => (9.0, screen.x - 9.0),
        };
        let (middle, wide) = ((left + right) / 2.0, right - left);
        let mut room = Room { screen, middle, side: wide, top, bottom, letters, close, wide, way: Vec2::ZERO };
        // The way lies between the post of the jetty and the boat, and the raft beside the boat. On a table
        // both have as much room.
        let table = here.slot(3).x - here.slot(0).x + if labels::is_low(screen) { 0.70 } else { 0.40 };
        let (way, raft) = if here.has_water() && labels::is_low(screen) {
            (OPEN, OPEN)
        } else if here.has_water() {
            (WATER.x, WATER.y)
        } else {
            (table, table)
        };
        let units = |y: f32, metres: f32| metres / room.ground(shot, Vec2::new(middle, y), at.y).1.x;
        let first = units(top, way);
        let grows = (units(top + 100.0, way) - first) / 100.0;
        let raft = units((top + bottom) / 2.0, raft);
        (room.way, room.wide) = (Vec2::new(first, grows), room.wide.min(raft));
        if low {
            // No further to the side than the dots ask for.
            room.middle = middle.min((left + room.wide / 2.0).max(screen.x / 2.0));
            room.side = (room.middle - left).min(right - room.middle) * 2.0;
            // On a table the row behind may be as wide as the one in front.
            room.way.x = if here.has_water() { room.way.x } else { room.way.x.max(room.wide) };
        }
        room
    }

    fn rows(&self) -> usize {
        ((self.bottom - self.top) / self.row()) as usize
    }

    /// Whether these pieces and the sentence that is made of some of them have room at the same time.
    fn holds(&self, sentence: &[f32], widths: &[f32]) -> bool {
        rows(widths, |_| self.wide).1 + rows(sentence, |r| self.free(r)).1 <= self.rows()
    }

    /// On a phone held sideways a long sentence has room only if its rows are close: how close, if they have to be.
    fn closer(&self, mut order: Vec<usize>, widths: &[f32]) -> Option<f32> {
        // Those that mislead may be laid too.
        let others: Vec<usize> = (0..widths.len()).filter(|n| !order.contains(n)).collect();
        order.extend(others);
        let most = self.most(&order, widths);
        (most > self.rows()).then(|| ((self.bottom - self.top) / self.row() / most as f32).clamp(0.66, 1.0))
    }

    /// The most rows that there are at a time while these pieces are laid one after the other, and the others close up.
    fn most(&self, order: &[usize], widths: &[f32]) -> usize {
        let at = |k: usize| {
            let laid: Vec<f32> = order[..k].iter().map(|n| widths[*n]).collect();
            let left: Vec<f32> = (0..widths.len()).filter(|n| !order[..k].contains(n)).map(|n| widths[n]).collect();
            [(rows(&laid, |r| self.free(r)).1, k), (rows(&left, |_| self.wide).1, left.len())]
                .map(|(rows, pieces)| if pieces > 0 { rows } else { 0 })
                .iter()
                .sum()
        };
        (0..=order.len()).map(at).max().unwrap_or(0)
    }

    fn row(&self) -> f32 {
        self.letters * ROW * self.close
    }

    /// Free water for a row of the way.
    fn free(&self, row: usize) -> f32 {
        let most = if labels::is_low(self.screen) { self.side } else { self.screen.x - 18.0 };
        (self.way.x + self.way.y * row as f32 * self.row()).min(most)
    }

    fn rect(&self, middle: Vec2, wide: f32) -> Rect {
        Rect::from_center_size(middle, Vec2::new(wide, self.letters * HIGH * self.close))
    }

    /// The pieces that are not used, from the bottom up.
    fn homes(&self, widths: &[f32]) -> Vec<Rect> {
        let (at, count) = rows(widths, |_| self.wide);
        let first = self.bottom - (count as f32 - 0.5) * self.row();
        at.iter()
            .zip(widths)
            .map(|((r, x), w)| self.rect(Vec2::new(self.middle + x, first + *r as f32 * self.row()), *w))
            .collect()
    }

    /// The way, from the top down.
    fn way(&self, widths: &[f32]) -> Vec<Rect> {
        let (at, _) = rows(widths, |r| self.free(r));
        let first = self.top + self.row() / 2.0;
        at.iter()
            .zip(widths)
            .map(|((r, x), w)| self.rect(Vec2::new(self.middle + x, first + *r as f32 * self.row()), *w))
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
        let unit =
            2.0 * far * (shot.place(Vec2::Y, 1.0, shape) - shot.place(Vec2::ZERO, 1.0, shape)).length() / self.screen.y;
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
    mut people: Query<&mut Person>,
    mut bells: Query<&mut Visibility, With<Bell>>,
    (ui, insets, windows): (Res<UiScale>, Res<Insets>, Query<&Window, With<PrimaryWindow>>),
    mut boats: Query<(&Name, &mut Visibility), (With<Rest>, Without<Bell>)>,
) {
    if on.0 != Exercise::Causeway {
        return;
    }
    // The planks need its place.
    bells.iter_mut().for_each(|mut b| *b = Visibility::Hidden);
    // Whoever came over the way before goes back, or they would stand on the next words.
    people.iter_mut().for_each(|mut p| p.led = None);
    let screen = windows.single().map_or(Vec2::new(390.0, 845.0), |w| w.size() / ui.0);
    let free = windows.single().map_or_else(|_| Insets::default(), |w| insets.units(w, ui.0));
    let low = labels::is_low(screen);
    gaze.want = if here.has_water() && low {
        // The boat makes room, and the way lies where it was.
        boats
            .iter_mut()
            .filter(|b| ["boat", "moorings"].contains(&b.0.as_str()))
            .for_each(|(_, mut b)| *b = Visibility::Hidden);
        [FLAT; 2]
    } else if here.has_water() {
        SHOTS
    } else {
        let all: Vec<Vec3> = (0..8).map(|i| here.slot(i)).collect();
        // The words need room, so the eye is further away here, and an awning would hang before the heads.
        const UNDER_A_ROOF: f32 = 0.30;
        // A short phone has no room for that.
        let flat = running.shape < 0.52 && here.steepest().is_some();
        let most = if flat { UNDER_A_ROOF } else { f32::MAX };
        let shot =
            table::flatter(&here, &running.roles.all(), (running.shape, free.top), &all, Vec2::new(0.30, 0.12), most);
        if running.shape > 1.2 { [near(&here, &running.roles.all(), (screen, free), shot[1]); 2] } else { shot }
    };
    if running.shape <= 1.2 && screen.y < 760.0 && !here.has_water() {
        gaze.want = [higher(&here, &running, gaze.want[0], screen); 2];
    }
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
                (Word(n), Covers("word"), Item, Judged::default()),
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
                BackgroundColor(Color::NONE),
                Visibility::Hidden,
            ))
            .with_child((label(text.clone(), &fonts.bold, LETTERS[0], INK), TextLayout::no_wrap()));
    }
    let count = all.len();
    *way = Way {
        shot: Some(shot),
        letters: LETTERS[0],
        close: 1.0,
        words: vec![0.0; count],
        water: here.has_water(),
        ..default()
    };
    running.comes = 1.3 + count as f32 * 0.05 + if here.has_water() { 0.0 } else { LAID - 0.1 };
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
            (Cross, Covers("done"), Item),
            Tap::default(),
            UiTransform::from_scale(Vec2::ZERO),
            paper_button(SUN),
            Node {
                height: px(56),
                // On a low table the words need all of the row, so it is above them.
                margin: UiRect::new(px(0), px(14), px(0), px(if low && !here.has_water() { 140 } else { 44 })),
                padding: UiRect::horizontal(px(20)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(28)),
                ..default()
            },
        ))
        .with_child(label(tr(&book, "cross"), &fonts.bold, 18.0, INK));
    });
}

/// On a wide screen there is no room to waste: the table reaches down to the buttons and the heads up to the edge.
fn near(here: &Here, people: &[(bool, Who)], (screen, free): (Vec2, Insets), shot: Shot) -> Shot {
    let (shape, low) = (screen.x / screen.y, labels::is_low(screen));
    const PART: Rect = Rect { min: Vec2::new(-0.92, -0.66), max: Vec2::new(0.92, 0.74) };
    let mut all: Vec<Vec3> = [0, 3].map(|i| here.slot(i)).into();
    all.extend([4, 7].map(|i| here.slot(i) + Vec3::Z * 0.16));
    for (second, who) in people {
        let head = here.stand(*second, *who).translation + Vec3::Y * (tall(*who) + 0.03);
        all.extend([head - Vec3::X * 0.30, head + Vec3::X * 0.30]);
    }
    let pitch = here.steepest().unwrap_or(0.74);
    // Held sideways a phone needs every bit of it.
    const ALL: Rect = Rect { min: Vec2::new(-0.92, -0.86), max: Vec2::new(0.92, 0.98) };
    let shot = Shot { pitch, ..shot }.fit_in(&all, shape, if low { ALL } else { PART });
    // There the middle of the table is where the words have their room, beside the dots.
    let room = Room::new(here, &shot, screen, free, (LETTERS[0], 1.0));
    let unit = room.ground(&shot, Vec2::new(screen.x / 2.0, room.bottom), here.slot(0).y).1.x;
    Shot { at: shot.at - Vec3::X * (room.middle - screen.x / 2.0) * unit, ..shot }
}

/// On a short phone the heads go up as far as a bubble allows, so that the words have more of the screen.
fn higher(here: &Here, running: &Running, shot: Shot, screen: Vec2) -> Shot {
    /// Two lines and their meaning.
    const BUBBLE: f32 = 112.0;
    let heads = running.roles.all().into_iter().filter_map(|(second, who)| {
        let head = here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
        shot.sees(head, running.shape).map(|s| (1.0 - s.y) / 2.0 * screen.y)
    });
    let free = heads.fold(f32::MAX, f32::min) - BUBBLE - (running.free.top - 10.0).max(0.0);
    if !(0.0..screen.y).contains(&free) {
        return shot;
    }
    // So much of the world as the screen has too much of it above the heads.
    let down = shot.place(Vec2::Y * (1.0 - 2.0 * free / screen.y), shot.away, running.shape)
        - shot.place(Vec2::Y, shot.away, running.shape);
    Shot { at: shot.at + down, ..shot }
}

/// The piece that is won may move the eye, but rows of words stay level, and on a low screen nothing may move them.
fn level(way: Res<Way>, running: Res<Running>, mut gaze: ResMut<Gaze>, ui: Res<UiScale>, windows: Query<&Window>) {
    let Some(shot) = way.shot else { return };
    let lean = gaze.lean[usize::from(running.shape > 1.2)];
    let low = windows.iter().any(|w| labels::is_low(w.size() / ui.0));
    gaze.want = [if low { lean.before(shot) } else { Shot { yaw: shot.yaw - lean.yaw, ..shot } }; 2];
}

/// Once the words are as wide as they are, each piece gets its place. Smaller letters where they do not fit.
fn measure(
    mut commands: Commands,
    toys: Toys,
    mut way: ResMut<Way>,
    (running, book): (Res<Running>, Res<Book>),
    here: Res<Here>,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    windows: Query<&Window, With<PrimaryWindow>>,
    all: Query<(&Word, &Children)>,
    mut texts: Query<(&ComputedNode, &mut TextFont)>,
    mut stones: Query<&mut Piece>,
    (mut meshes, paints): (ResMut<Assets<Mesh>>, Res<Paints>),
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
    let low = labels::is_low(w.size() / ui.0);
    let widths: Vec<f32> = widths.iter().map(|w| (w + edge(low)).max(54.0)).collect();
    let mut room = Room::new(&here, &shot, w.size() / ui.0, insets.units(w, ui.0), (way.letters, way.close));
    // The sentence as it should be, for some of the pieces are not part of it.
    way.tight = !room.holds(&sentence(&running, &book, &widths), &widths);
    if way.tight && size + 1 < LETTERS.len() {
        if LETTERS[size + 1] < 18.0 && running.shape > 1.2 {
            warn!("small letters: {} pieces in {} rows", widths.len(), room.rows());
        }
        way.letters = LETTERS[size + 1];
        for c in all.iter().flat_map(|a| a.1) {
            if let Ok((_, mut font)) = texts.get_mut(*c) {
                font.font_size = FontSize::Px(way.letters);
            }
        }
        return;
    }
    if let Some(close) = right_order(&running, &book).and_then(|all| room.closer(all, &widths)) {
        way.close = close;
        room = Room::new(&here, &shot, w.size() / ui.0, insets.units(w, ui.0), (way.letters, way.close));
    }
    way.home = room.homes(&widths);
    // Where the sentence will lie, so that nothing else goes there.
    let own = room.way(&sentence(&running, &book, &widths));
    if let Some(all) = own.into_iter().reduce(|a, b| a.union(b)) {
        let place = Node {
            position_type: PositionType::Absolute,
            left: px(all.min.x),
            top: px(all.min.y),
            width: px(all.width()),
            height: px(all.height()),
            ..default()
        };
        commands.spawn((OfTask, Covers("way"), place, Pickable::IGNORE));
    }
    // Seconds until the raft or the cloth is there.
    let mut wait = 0.1;
    if here.has_water() {
        way.raft = Some(raft(&mut commands, &toys, &room, &shot, &way.home));
    } else {
        let (at, size) = cloth_place(&here, &room, &shot, &way.home);
        let to = Transform::from_translation(at);
        let from = Transform::from_translation(at + Vec3::Y * 0.12).with_scale(Vec3::new(1.0, 1.0, 0.04));
        let flight = Flies { long: 0.28, high: 0.04, ..Flies::new(from, to) };
        let mesh = Mesh3d(meshes.add(cloth(size, cloth_colour(here.place))));
        commands.spawn((OfTask, Cloth, mesh, MeshMaterial3d(paints.alive.clone()), from, flight));
        wait = LAID;
    }
    for mut p in &mut stones {
        // One after the other they come from the side of the player, low, so that no face is behind them.
        let (to, _) = room.ground(&shot, way.home[p.n].center(), 0.0);
        let hand = if here.has_water() { Vec3::new(0.0, 0.1, 1.5) } else { Vec3::new(0.0, 0.06, 0.6) };
        (p.from, p.t, p.long, p.high) = (to + hand, -wait - p.n as f32 * 0.05, 0.36, COMES);
    }
}

/// The raft on this side of the water, under all the pieces. It comes up with them, and its middle is where the
/// way ends.
fn raft(commands: &mut Commands, toys: &Toys, room: &Room, shot: &Shot, home: &[Rect]) -> Vec3 {
    const THICK: f32 = 0.055;
    const HIGH: f32 = crate::stage::RAFT - THICK * 0.72;
    let all = home.iter().fold(home[0], |a, b| a.union(*b)).inflate(7.0);
    let at = |x: f32, y: f32| room.ground(shot, Vec2::new(x, y), crate::stage::RAFT).0;
    let (behind, front) = (at(all.min.x, all.min.y), at(all.min.x, all.max.y));
    // As wide as the row in front needs, so that nothing hangs over its edge.
    let right = at(all.max.x, all.min.y).x.max(at(all.max.x, all.max.y).x);
    let (middle, half) = if labels::is_low(room.screen) {
        let left = behind.x.min(front.x);
        ((left + right) / 2.0, (right - left) / 2.0)
    } else {
        (0.0, right.max(-behind.x))
    };
    let deep = front.z - behind.z;
    let count = (deep / 0.24).round().max(2.0);
    for i in 0..count as usize {
        for side in 0..2 {
            let own = ((i * 2 + side) as f32 * 2.3).sin();
            let place = Vec3::new(
                middle + (side as f32 - 0.5) * half + own * 0.02,
                HIGH + own * 0.004,
                behind.z + (i as f32 + 0.5) / count * deep,
            );
            let to = Transform::from_translation(place)
                .with_rotation(Quat::from_rotation_y(own * 0.010))
                .with_scale(Vec3::new(half / PLANK.x * 0.985, 1.4, deep / count / PLANK.y * 0.95));
            let from = to.with_translation(place - Vec3::Y * 0.5);
            let flight = Flies { long: 0.3 + i as f32 * 0.03, high: 0.05, ..Flies::new(from, to) };
            toys.piece(commands, "plank", from).insert((OfTask, flight));
        }
    }
    // At its side, where nobody stands before the words.
    Vec3::new(middle + half * 0.60, crate::stage::RAFT, behind.z * 0.6 + front.z * 0.4)
}

/// Where the cloth lies, and how large it is: below all pieces, but not over the sides of the table.
fn cloth_place(here: &Here, room: &Room, shot: &Shot, home: &[Rect]) -> (Vec3, Vec2) {
    let high = here.slot(0).y + CLOTH;
    let all = home.iter().fold(home[0], |a, b| a.union(*b)).inflate(9.0);
    let at = |x: f32, y: f32| room.ground(shot, Vec2::new(x, y), high).0;
    let corners =
        [at(all.min.x, all.min.y), at(all.max.x, all.min.y), at(all.min.x, all.max.y), at(all.max.x, all.max.y)];
    let low = corners.into_iter().fold(Vec3::MAX, Vec3::min);
    let top = corners.into_iter().fold(Vec3::MIN, Vec3::max);
    let edge = 0.30;
    let (left, right) = (low.x.max(here.slot(0).x - edge), top.x.min(here.slot(3).x + edge));
    (Vec3::new((left + right) / 2.0, high, (low.z + top.z) / 2.0), Vec2::new(right - left, top.z - low.z))
}

/// Quiet colours that belong to a place, and in which the light wood of the planks stands out.
fn cloth_colour(place: &str) -> Color {
    match place {
        "cafe" => Color::srgb(0.25, 0.47, 0.46),
        "townhall" => Color::srgb(0.49, 0.25, 0.30),
        "school" => Color::srgb(0.28, 0.46, 0.37),
        "station" => Color::srgb(0.26, 0.34, 0.52),
        "island" => Color::srgb(0.24, 0.44, 0.53),
        _ => Color::srgb(0.31, 0.44, 0.62),
    }
}

/// A cloth with a light stripe along its hem, lying flat, its middle at the origin.
fn cloth(size: Vec2, colour: Color) -> Mesh {
    const HEM: f32 = 0.022;
    const STRIPE: f32 = 0.040;
    let (own, light) = (colour.to_linear(), Color::srgb(0.86, 0.84, 0.76).to_linear());
    let half = size / 2.0;
    let stops = |h: f32, inside: &[f32]| {
        let edge = [-h, HEM - h, STRIPE - h];
        let all = edge.into_iter().chain(inside.iter().map(|k| k * h)).chain(edge.into_iter().rev().map(|x| -x));
        all.collect::<Vec<f32>>()
    };
    let (across, along) = (stops(half.x, &[-0.35, 0.3]), stops(half.y, &[]));
    let (mut at, mut paint, mut faces) = (vec![], vec![], vec![]);
    let (last, end) = (across.len() - 2, along.len() - 2);
    for (j, z) in along.windows(2).enumerate() {
        for (i, x) in across.windows(2).enumerate() {
            let stripe = i.min(last - i).min(j.min(end - j)) == 1;
            let c = if stripe { light } else { own };
            let first = at.len() as u32;
            for (x, z) in [(x[0], z[0]), (x[0], z[1]), (x[1], z[1]), (x[1], z[0])] {
                // Nobody lays a cloth quite straight.
                let hand = Vec2::new((z * 9.0).sin(), (x * 7.0 + 1.0).sin()) * 0.007;
                at.push([x + hand.x, 0.0, z + hand.y]);
                paint.push([c.red, c.green, c.blue, 1.0]);
            }
            faces.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
        }
    }
    let count = at.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, paint)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; count])
        .with_inserted_indices(Indices::U32(faces))
}

/// Takes what the player touches: a piece into the way or back, and the call to cross.
fn taps(
    mut commands: Commands,
    mut way: ResMut<Way>,
    mut running: ResMut<Running>,
    book: Res<Book>,
    keys: Res<ButtonInput<KeyCode>>,
    pressed: Query<(&Word, &Tap, &Visibility)>,
    cross: Query<&Tap, With<Cross>>,
    mut effects: MessageWriter<Effect>,
) {
    // Whoever is quick begins as soon as there are words, and not only when it is their turn.
    if !matches!(running.step, Step::Coming | Step::Open) || way.home.is_empty() {
        return;
    }
    let count = way.home.len();
    if !running.is_open() && keys.just_pressed(KeyCode::Enter) {
        return;
    }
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
    let by_key = NUMBERS.iter().position(|k| keys.just_pressed(*k)).filter(|n| *n < count);
    let last = running.play.as_ref().and_then(|p| p.laid().last().copied());
    let by_key = by_key.or(keys.just_pressed(KeyCode::Backspace).then_some(last).flatten());
    let hit = pressed.iter().find(|p| p.1.hit && *p.2 != Visibility::Hidden).map(|p| p.0.0).or(by_key);
    let read = running.question.as_ref().filter(|q| q.second_try).and_then(|q| Some((q.read.clone()?, whom(&book, q))));
    if let (Some(n), Some(play)) = (hit, running.play.as_mut()) {
        turn(play, &mut way, n, &mut effects);
        // What was wrong has been read, and now the sentence is wanted again.
        if let (Some((text, meaning)), false) = (read, std::mem::replace(&mut way.again, true)) {
            commands.trigger(Speak { text, meaning, ..default() });
        }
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
    mut stones: Query<(&mut Piece, &mut Transform), Without<Cloth>>,
    mut cloths: Query<&mut Transform, (With<Cloth>, Without<Flies>)>,
    mut effects: MessageWriter<Effect>,
) {
    let (Ok(w), Some(shot)) = (windows.single(), way.shot) else { return };
    if way.home.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let clock = time.elapsed_secs();
    let room = Room::new(&here, &shot, w.size() / ui.0, insets.units(w, ui.0), (way.letters, way.close));
    way.goes_on(dt);
    // While it is told how it should be, the way shows that.
    if matches!(running.step, Step::Coming | Step::Open) {
        way.laid = running.play.as_ref().map_or(vec![], |p| p.laid().to_vec());
    }
    // With the planks that nobody needs it goes.
    let left = if way.shown { (1.0 - way.after * 3.0).max(0.001) } else { 1.0 };
    cloths.iter_mut().for_each(|mut c| c.scale.z = left);
    let laid = way.late.as_ref().map_or(&way.laid, |l| &l.1);
    let widths: Vec<f32> = laid.iter().map(|n| way.home[*n].width()).collect();
    let spots = room.way(&widths);
    // Where those lie that are not used.
    let mut home = way.home.clone();
    if way.tight && !way.shown {
        let left: Vec<usize> = (0..home.len()).filter(|n| !laid.contains(n)).collect();
        let widths: Vec<f32> = left.iter().map(|n| home[*n].width()).collect();
        left.into_iter().zip(room.homes(&widths)).for_each(|(n, r)| home[n] = r);
    }
    let water = here.has_water();
    let (model, up) = if water {
        (STONE, [0.0, crate::stage::RAFT])
    } else {
        (PLANK, [here.slot(0).y, here.slot(0).y + CLOTH - 0.004])
    };
    for (mut p, mut place) in &mut stones {
        let at = laid.iter().position(|n| *n == p.n);
        let spot = at.map_or(home[p.n], |i| spots[i]);
        let mut height = up[usize::from(at.is_none())];
        if water && at.is_some() {
            // It gives way a little, and the tide does not reach the top.
            height += -0.012 + (clock * 1.3 + p.n as f32 * 1.7).sin() * 0.006;
            if way.late.as_ref().is_some_and(|l| l.0 == p.n) {
                height -= 0.065;
            }
        }
        let (mut to, unit) = room.ground(&shot, spot.center(), height + TOP[usize::from(!water)]);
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
        let give =
            if (0.0..0.35).contains(&since) { (1.0 - since / 0.35).powi(2) * (since * 26.0).cos() * 0.22 } else { 0.0 };
        // What nobody needs makes room for the one who comes.
        let gone = if way.shown && at.is_none() { (1.0 - way.after * 3.0).max(0.001) } else { 1.0 };
        let chosen = way.hint == Some(p.n);
        let grown = 1.0 + give * 0.3 + if chosen { 0.05 + (clock * 5.0).sin() * 0.02 } else { 0.0 };
        place.scale = p.size * Vec3::new(grown, 1.0 - give, grown) * gone;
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

/// Whether the word on piece `n` lies below or on another one: a piece that flies covers the others, and one that slides to
/// another row shows its word again once it is past them.
fn is_under(n: usize, all: &[(usize, Rect, Option<bool>)]) -> bool {
    let Some((_, own, moves)) = all.iter().find(|a| a.0 == n) else { return false };
    let rank = |moves: &Option<bool>| match moves {
        Some(true) => 2,
        Some(false) => 0,
        None => 1,
    };
    // Two that lie still never hide each other.
    let above = |o: &&(usize, Rect, Option<bool>)| {
        o.0 != n && (o.2.is_some() || moves.is_some()) && (rank(&o.2), o.0) > (rank(moves), n)
    };
    all.iter().filter(above).any(|o| {
        let both = own.intersect(o.1).size();
        both.min_element() > 1.0
    })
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
    mut all: Query<
        (&Word, &mut Node, &mut UiTransform, &mut Visibility, &mut BackgroundColor, &mut Judged, &Children),
        Without<Cross>,
    >,
    mut texts: Query<&mut TextColor>,
    mut cross: Query<&mut UiTransform, With<Cross>>,
    people: Query<(&Person, &GlobalTransform)>,
) {
    if running.exercise != Exercise::Causeway || way.home.is_empty() {
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let late = way.late.as_ref().map(|l| l.0);
    // Where some are missing all of it is wrong, and the sign hangs at its end.
    let short = way.late.as_ref().filter(|l| l.0 == NOT_ONE).map_or(&[][..], |l| &l.1);
    // Whoever walks here stands before the words, and not behind them.
    let walker = people.iter().filter(|p| p.0.led.is_some()).find_map(|(p, at)| {
        let feet = at.translation();
        let head = on_screen(feet + Vec3::Y * tall(p.who), eye, w.size())? / ui.0;
        let feet = on_screen(feet, eye, w.size())? / ui.0;
        let wide = (feet.y - head.y) * 0.24;
        Some(Rect::from_corners(Vec2::new(head.x - wide, head.y), Vec2::new(head.x + wide, feet.y)))
    });
    // Where each piece is, and whether it flies over the others or slides between them.
    let spots: Vec<(usize, Rect, Option<bool>)> = stones
        .iter()
        // Those that nobody needs are gone once it is right.
        .filter(|(p, _)| !way.shown || way.laid.contains(&p.n))
        .filter_map(|(p, at)| {
            let top = at.translation() + Vec3::Y * TOP[usize::from(!way.water)];
            let spot = on_screen(top, eye, w.size())? / ui.0;
            let moves = (0.0..p.long).contains(&p.t).then_some(p.high > 0.1);
            // As high as its letters: rows may be closer than their planks are deep.
            let size = Vec2::new((way.home[p.n].width() - 14.0).max(1.0), way.letters * 0.9);
            Some((p.n, Rect::from_center_size(spot, size), moves))
        })
        .collect();
    for (word, mut node, mut place, mut seen, mut back, mut judged, children) in &mut all {
        let Some((p, at)) = stones.iter().find(|s| s.0.n == word.0) else { continue };
        // A plank is flatter than a stone, and its word lies on it just as well.
        let top = at.translation() + Vec3::Y * TOP[usize::from(!way.water)];
        let Some(spot) = on_screen(top, eye, w.size()).map(|s| s / ui.0) else { continue };
        let size = way.home[word.0].size();
        let own = Rect::from_center_size(spot, (size - 18.0).max(Vec2::ONE));
        let hidden = walker.is_some_and(|r| !r.intersect(own).is_empty()) || is_under(word.0, &spots);
        // The word comes last, once its piece lies there.
        let there =
            p.t >= if p.high == COMES { p.long } else { 0.0 } && !hidden && !(way.shown && !way.laid.contains(&word.0));
        seen.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
        if node.width != px(size.x) {
            (node.width, node.height) = (px(size.x), px(size.y));
        }
        place.translation = Val2::px(spot.x - size.x / 2.0, spot.y - size.y / 2.0);
        let colour = match () {
            () if late == Some(word.0) || short.contains(&word.0) => CORAL,
            () if way.shown && way.laid.contains(&word.0) || way.hint == Some(word.0) => SEA,
            () => INK,
        };
        judged.set_if_neq(Judged((late == Some(word.0) || short.last() == Some(&word.0)).then_some(false)));
        // Coloured letters are hard to read, so the piece itself is painted.
        back.set_if_neq(BackgroundColor(if colour == INK { Color::NONE } else { colour }));
        let colour = if colour == SEA { PAPER } else { INK };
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

fn came(on: On<Came>, mut way: ResMut<Way>, mut running: ResMut<Running>, mut people: Query<&mut Person>) {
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
            (way.shown, way.step, way.from) = (true, 0, None);
            running.stays = running.stays.max(shown_for(way.laid.len(), way.water));
        }
        _ => {
            let mut free: Vec<usize> = (0..all.len()).collect();
            let find = |p: &String| {
                let at = free.iter().position(|n| all[*n].to_lowercase() == p.to_lowercase())?;
                Some(free.remove(at))
            };
            let right: Option<Vec<usize>> =
                out.answer.as_ref().map(|a| pieces(&a.text).iter().filter_map(find).collect());
            running.stays += 0.8;
            match right {
                // First what was laid, or it would look as if that had been right. Then as it should have been.
                Some(right) if !way.laid.is_empty() && way.laid != right => {
                    let wrong = match &out.note {
                        Some(Note::Piece { place, .. }) => way.laid.get(*place).copied(),
                        _ => None,
                    };
                    way.late = Some((wrong.unwrap_or(NOT_ONE), way.laid.clone(), WRONG));
                    way.then = Some(right);
                    running.stays += WRONG;
                }
                right => {
                    way.laid = right.unwrap_or_else(|| way.laid.clone());
                    way.shown = true;
                }
            }
            people.iter_mut().for_each(|mut p| p.act = Some("sorry"));
        }
    }
}

/// How long the right sentence stays. Over stones somebody comes to the player, on a table it is only read.
fn shown_for(words: usize, water: bool) -> f32 {
    if water { 1.55 + READ + (words + 2) as f32 * pace(words + 2) } else { 1.6 + words as f32 * 0.25 }
}

/// Seconds for each stone. A long way is walked faster.
fn pace(count: usize) -> f32 {
    (2.2 / count.max(1) as f32).clamp(0.18, 0.40)
}

/// Stones beside the words, one for each row, and the raft at the end. None where a row needs all the water.
fn past(rows: &[(f32, f32)], raft: Vec3, most: f32) -> Vec<Vec3> {
    /// From the last word to the middle of whoever passes.
    const ASIDE: f32 = 0.30;
    let lane = rows.iter().map(|r| r.0).fold(f32::MIN, f32::max) + ASIDE;
    if rows.is_empty() || lane > most {
        return vec![];
    }
    let mut out: Vec<Vec3> = rows.iter().map(|r| Vec3::new(lane, 0.0, r.1)).collect();
    out.sort_by(|a, b| a.z.total_cmp(&b.z));
    // One for each row is enough.
    out.dedup_by(|a, b| (a.z - b.z).abs() < 0.08);
    out.push(raft.with_x(raft.x.max(lane)));
    out
}

/// From stone to stone beside the words, so that all of them can still be read, and each stone gives its note.
fn walk(
    mut commands: Commands,
    time: Res<Time>,
    toys: Toys,
    mut way: ResMut<Way>,
    here: Res<Here>,
    mut running: ResMut<Running>,
    (book, speech): (Res<Book>, Res<Speech>),
    stones: Query<&Piece>,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
    mut colour: ResMut<Colour>,
) {
    let Some(t) = way.walks.map(|t| t + time.delta_secs()) else { return };
    way.walks = Some(t);
    let second = running.roles.taker().0;
    // A plank on a table carries nobody.
    if !here.has_water() || running.step != Step::Told {
        return;
    }
    let Some(mut who) = people.iter_mut().find(|p| p.second == second) else { return };
    let Some(from) = way.from else {
        let read = if book.save.settings.voices { READ } else { READ + way.laid.len() as f32 * 0.2 };
        if t < read || speech.busy() {
            return;
        }
        way.from = Some(t);
        let ends = |n: &usize| {
            let s = stones.iter().find(|s| s.n == *n)?;
            Some((s.to.x + s.size.x * STONE.x / 2.0, s.to.z))
        };
        let rows: Vec<(f32, f32)> = way.laid.iter().filter_map(ends).collect();
        let low = way.shot.is_some_and(|s| s == FLAT);
        let most = if low { FLAT.at.x + OPEN / 2.0 } else { WATER.x / 2.0 };
        way.path = way.raft.map_or(vec![], |raft| past(&rows, raft, most));
        // Only as far as all of them stays in the picture.
        let whole = |p: &Vec3| {
            let head = *p + Vec3::new(0.24, tall(who.who) - 0.3, 0.0);
            way.shot.and_then(|s| s.sees(head, running.shape)).is_some_and(|s| s.x < 1.0)
        };
        let seen = way.path.iter().take_while(|p| whole(p)).count();
        way.path.truncate(seen);
        let count = way.path.len();
        if count == 0 {
            // Glad where they stand.
            who.act = Some(running.cheer(who.who, "cheer"));
            return;
        }
        // The raft is there already.
        let stones = way.path.iter().filter(|p| p.y == 0.0);
        for at in stones {
            let to = Transform::from_translation(*at).with_scale(Vec3::new(0.55, 0.95, 0.70));
            let below = to.with_translation(*at - Vec3::Y * 0.4);
            toys.piece(&mut commands, "stone", below)
                .insert((OfTask, Flies { long: 0.3, high: 0.03, ..Flies::new(below, to) }));
        }
        way.path.insert(0, here.stand(second, who.who).translation);
        way.path[1..].iter_mut().filter(|p| p.y == 0.0).for_each(|p| p.y = TOP[0]);
        running.stays = running.stays.max(t + RISES + count as f32 * pace(count) + 0.9);
        return;
    };
    let Some(last) = way.path.len().checked_sub(1) else { return };
    let along = ((t - from - RISES) / pace(last)).max(0.0);
    let i = (along as usize).min(last.saturating_sub(1));
    let k = (along - i as f32).clamp(0.0, 1.0);
    let (from, to) = (way.path[i], way.path[(i + 1).min(last)]);
    let far = (to - from).xz();
    let at = from.lerp(to, k * k * (3.0 - 2.0 * k)) + Vec3::Y * (k * PI).sin() * (0.10 + far.length() * 0.14);
    // Towards the next one, and at the end to the player.
    let ahead = if along >= last as f32 { 0.0 } else { far.x.atan2(far.y.max(0.25)) };
    let before = who.led.map_or(Quat::IDENTITY, |l| l.rotation);
    let turn = before.slerp(Quat::from_rotation_y(ahead), (time.delta_secs() * 12.0).min(1.0));
    who.led = Some(Transform::from_translation(at).with_rotation(turn));
    let step = (along as usize).min(last);
    if step > way.step {
        colour.ring(from, 0.5);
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
    (keys, cross): (Query<(Entity, &Word)>, Query<Entity, With<Cross>>),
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
    let at = running.at;
    let Some(play) = running.play.as_mut() else { return };
    let next = want.get(play.laid().len()).copied();
    if args.hands.is_some() {
        // A stone that does not belong comes back, and the first way begins with one.
        let laid = play.laid();
        let strange = (0..way.home.len()).find(|n| !want.contains(n)).filter(|_| at < 3 && !way.tried);
        let wrong = laid.iter().zip(&want).find(|(a, b)| a != b).map(|p| *p.0);
        way.tried |= strange.is_some() && laid.is_empty();
        let next = strange.filter(|_| laid.is_empty()).or(wrong).or(next);
        let word = next.and_then(|n| keys.iter().find(|w| w.1.0 == n)).map(|w| w.0);
        way.wait = 0.9;
        word.or_else(|| cross.iter().next()).into_iter().for_each(|e| commands.trigger(Press::node(e)));
        return;
    }
    match next {
        Some(n) => turn(play, &mut way, n, &mut effects),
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
    fn two_words_never_lie_on_each_other() {
        let at = |x: f32| Rect::from_center_half_size(Vec2::new(x, 0.0), Vec2::new(30.0, 8.0));
        let shown =
            |all: &[(usize, Rect, Option<bool>)]| (0..all.len()).filter(|n| !is_under(*n, all)).collect::<Vec<_>>();
        assert_eq!(shown(&[(0, at(0.0), None), (1, at(70.0), None)]), [0, 1]);
        assert_eq!(shown(&[(0, at(0.0), None), (1, at(20.0), Some(false))]), [0], "it slides past");
        assert_eq!(shown(&[(0, at(0.0), None), (1, at(20.0), Some(true))]), [1], "it flies over");
        assert_eq!(shown(&[(0, at(0.0), Some(false)), (1, at(20.0), Some(false))]), [1]);
        assert_eq!(shown(&[(0, at(0.0), None), (1, at(20.0), None)]), [0, 1], "what lies still is always read");
    }

    #[test]
    fn a_way_is_read_like_a_text() {
        let (at, count) = rows(&[100.0, 150.0, 90.0, 200.0, 60.0], |_| 360.0);
        assert_eq!(count, 2);
        assert_eq!(at.iter().map(|a| a.0).collect::<Vec<_>>(), [0, 0, 0, 1, 1]);
        assert!(at[0].1 < at[1].1 && at[1].1 < at[2].1 && at[3].1 < at[4].1);
        assert!((at[3].1 - 100.0 + at[4].1 + 30.0).abs() < 1e-3, "in the middle: {at:?}");
    }

    #[test]
    fn a_spot_of_the_screen_is_found_in_the_world() {
        let shot = Shot::new(Vec3::new(0.0, 0.37, 1.0), 5.7, 0.0, 0.42);
        let room = Room {
            screen: SCREEN,
            middle: SCREEN.x / 2.0,
            side: 372.0,
            top: 400.0,
            bottom: 740.0,
            letters: 21.0,
            close: 1.0,
            wide: 372.0,
            way: Vec2::splat(300.0),
        };
        for y in [420.0, 600.0, 740.0] {
            let (at, unit) = room.ground(&shot, Vec2::new(100.0, y), 0.1);
            let seen = shot.sees(at, SCREEN.x / SCREEN.y).unwrap();
            let back = Vec2::new(seen.x + 1.0, 1.0 - seen.y) / 2.0 * SCREEN;
            assert!((at.y - 0.1).abs() < 1e-3 && (back - Vec2::new(100.0, y)).length() < 0.1, "{back}");
            let aside = shot.sees(at + Vec3::X * unit.x * 50.0, SCREEN.x / SCREEN.y).unwrap();
            assert!(((aside.x - seen.x) / 2.0 * SCREEN.x - 50.0).abs() < 0.5);
        }
    }

    /// What stands in the harbour and hides what is behind it: from the left behind to the right in front, and its height.
    const STANDS: [(&str, [f32; 4], f32); 4] = [
        ("hut", [-2.60, -0.96, -0.40, 1.20], 1.58),
        ("post", [-1.05, -0.87, 1.00, 1.25], 0.58),
        ("boat", [0.95, 3.00, 0.10, 2.27], 0.70),
        ("buoy", [-1.76, -1.35, 2.70, 3.10], 0.57),
    ];

    /// Which of them is between the eye and a place.
    fn hides(eye: Vec3, at: Vec3) -> Option<&'static str> {
        let inside = |p: Vec3, (l, r, b, f): (f32, f32, f32, f32), high: f32| {
            (l..r).contains(&p.x) && (b..f).contains(&p.z) && p.y < high
        };
        let stands = STANDS.iter().find(|(_, [l, r, b, f], high)| {
            (0..400).any(|i| inside(at.lerp(eye, i as f32 / 400.0), (*l, *r, *b, *f), *high))
        });
        stands.map(|s| s.0)
    }

    #[test]
    fn nothing_stands_before_a_word() {
        let here = Here::at("harbour");
        for (screen, wide) in [(SCREEN, 0), (Vec2::new(390.0, 888.0), 0), (Vec2::new(1312.0, 820.0), 1)] {
            let shot = SHOTS[wide];
            for letters in LETTERS {
                let room = Room::new(&here, &shot, screen, Insets::default(), (letters, 1.0));
                let words = [vec![90.0; 9], vec![room.free(0); 2], vec![150.0; 6]];
                for (all, home) in words.iter().flat_map(|w| [(room.way(w), false), (room.homes(w), true)]) {
                    for (i, r) in all.iter().enumerate() {
                        assert!(all[..i].iter().all(|o| o.intersect(*r).is_empty()), "words on each other");
                        for p in [r.min, r.max, Vec2::new(r.min.x, r.max.y), Vec2::new(r.max.x, r.min.y)] {
                            // The raft lies beyond the way, however many rows that has.
                            if !home && p.y > room.bottom - 2.0 * room.row() {
                                continue;
                            }
                            let at = room.ground(&shot, p, 0.10).0;
                            assert_eq!(hides(shot.eye(), at), None, "{screen} {letters} {p} {at}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn whoever_comes_passes_beside_the_words() {
        let raft = Vec3::new(0.5, 0.17, 1.6);
        let path = past(&[(0.2, 0.5), (0.45, 0.5), (0.3, 0.8)], raft, 0.86);
        assert_eq!(path.len(), 3);
        assert!(path.iter().all(|p| p.x >= 0.45 + 0.25) && path.windows(2).all(|p| p[0].z < p[1].z), "{path:?}");
        assert!(past(&[(0.8, 0.5)], raft, 0.86).is_empty() && past(&[], raft, 0.86).is_empty());
    }

    #[test]
    fn a_sentence_stays_long_enough_to_be_read() {
        for words in 2..12 {
            let (stones, planks) = (shown_for(words, true), shown_for(words, false));
            assert!(planks >= 2.0 && planks < stones && stones < 6.0, "{words}: {planks} {stones}");
            assert!(planks / words as f32 >= 0.35, "{words} words in {planks} s");
        }
    }

    #[test]
    fn a_cloth_is_small_and_lies_on_the_table() {
        let mesh = cloth(Vec2::new(1.6, 0.4), Color::WHITE);
        assert!(mesh.indices().unwrap().len() / 3 <= 100);
        // Seen from above every face looks up.
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("no corners")
        };
        let all: Vec<usize> = mesh.indices().unwrap().iter().collect();
        for f in all.chunks(3) {
            let [a, b, c] = [f[0], f[1], f[2]].map(|i| Vec3::from(at[i]));
            assert!((b - a).cross(c - a).y > 0.0);
        }
    }

    /// The view of a table without a roof, on a phone held sideways.
    fn table_shot(here: &Here, screen: Vec2, free: Insets) -> Shot {
        let all: Vec<Vec3> = (0..8).map(|i| here.slot(i)).collect();
        let people = [(false, Who::Bruno), (true, Who::Marta)];
        let shot =
            table::flatter(here, &people, (screen.x / screen.y, free.top), &all, Vec2::new(0.30, 0.12), f32::MAX);
        near(here, &people, (screen, free), shot[1])
    }

    /// Rows of words never come under the dots, the button for help or the one that says it is done, whatever is laid.
    #[test]
    fn words_are_free_on_a_phone_held_sideways() {
        use falatide_core::Lang;
        // 640x360 and 800x360, in units of the interface, and an iPhone with its hole at both sides and its bar.
        let phone = Insets::new([59.0, 0.0, 59.0, 21.0]);
        for (wide, free) in [(693.0, Insets::default()), (867.0, Insets::default()), (844.0, phone)] {
            let screen = Vec2::new(wide, 390.0);
            for here in [Here::at("harbour"), Here::at("market")] {
                let shot = if here.has_water() { FLAT } else { table_shot(&here, screen, free) };
                for (line, lang) in a1().lines().flat_map(|l| Lang::ALL.map(|lang| (l, lang))) {
                    let own = pieces(line.text().get(lang));
                    if own.len() < 2 {
                        continue;
                    }
                    let widths = |size: f32| -> Vec<f32> {
                        let wide = |n: usize| (n as f32 * size * 0.56 + edge(true)).max(54.0);
                        own.iter().map(|p| wide(p.chars().count())).chain([wide(6); 3]).collect()
                    };
                    let made = |size, close| Room::new(&here, &shot, screen, free, (size, close));
                    let holds = |size: &f32| made(*size, 1.0).holds(&widths(*size)[..own.len()], &widths(*size));
                    let fits = LETTERS.into_iter().find(holds);
                    let (size, tight) = (fits.unwrap_or(LETTERS[3]), fits.is_none());
                    let close = made(size, 1.0).closer((0..own.len()).collect(), &widths(size));
                    let room = made(size, close.unwrap_or(1.0));
                    let all = widths(room.letters);
                    let home = room.homes(&all);
                    let fault = (0..=all.len()).find_map(|k| {
                        let way = room.way(&all[..k]);
                        let left = if tight { room.homes(&all[k..]) } else { home[k..].to_vec() };
                        let rects: Vec<Rect> = way.into_iter().chain(left).collect();
                        let out = |r: &Rect| {
                            r.min.x < free.left + LOW_END
                                || r.max.x > screen.x - free.right - if here.has_water() { DONE - 10.0 } else { 9.0 }
                                || r.max.y > screen.y - free.bottom
                        };
                        let over =
                            |i: usize| rects[..i].iter().any(|o| o.intersect(rects[i]).size().min_element() > 4.0);
                        (0..rects.len()).find(|i| out(&rects[*i]) || over(*i)).map(|i| (k, rects[i]))
                    });
                    assert_eq!(fault, None, "{screen} {}: {} {lang:?}", here.place, line.id);
                }
            }
        }
    }

    /// The front of a piece, below its face, is on the screen too, how close the rows may ever be.
    #[test]
    fn no_rim_is_cut_on_a_phone_held_sideways() {
        let phone = Insets::new([59.0, 0.0, 59.0, 21.0]);
        for (wide, free) in [(611.0, Insets::default()), (867.0, Insets::default()), (844.0, phone)] {
            let screen = Vec2::new(wide, 390.0);
            for here in [Here::at("harbour"), Here::at("market")] {
                let shot = if here.has_water() { FLAT } else { table_shot(&here, screen, free) };
                for (size, close) in LETTERS.into_iter().flat_map(|l| [1.0, 0.8, 0.66].map(|c| (l, c))) {
                    let room = Room::new(&here, &shot, screen, free, (size, close));
                    let spot = room.homes(&[80.0])[0];
                    let up = if here.has_water() { crate::stage::RAFT } else { here.slot(0).y + CLOTH - 0.004 };
                    let edge = Vec2::new(spot.center().x, spot.max.y);
                    let face = room.ground(&shot, edge, up + TOP[usize::from(!here.has_water())]).0;
                    let foot = shot.sees(Vec3::new(face.x, up, face.z), wide / 390.0).unwrap();
                    let y = (1.0 - foot.y) / 2.0 * 390.0;
                    assert!(y <= 390.0, "{screen} {} {size} {close}: {y:.1}", here.place);
                }
            }
        }
    }

    #[test]
    fn every_sentence_has_room() {
        use falatide_core::Lang;
        let here = Here::at("harbour");
        let screens = [(SCREEN, SHOTS[0]), (Vec2::new(1312.0, 820.0), SHOTS[1]), (Vec2::new(867.0, 390.0), FLAT)];
        for (line, (screen, shot)) in a1().lines().flat_map(|l| screens.map(|s| (l, s))) {
            for lang in Lang::ALL {
                let all = pieces(line.text().get(lang));
                let fits = |size: f32| {
                    // A letter of the font is 0.56 of its size wide, or a little less. Three more try to mislead.
                    let wide = |p: &String| (p.chars().count() as f32 * size * 0.56 + EDGE).max(54.0);
                    let own: Vec<f32> = all.iter().map(wide).collect();
                    let more = [own.clone(), vec![EDGE + size * 3.4; 3]].concat();
                    let room = Room::new(&here, &shot, screen, Insets::default(), (size, 1.0));
                    let (way, stock) = (rows(&own, |r| room.free(r)).1, rows(&more, |_| room.wide).1);
                    // On a phone held sideways the others close up while the way grows, and the rows are close.
                    let order: Vec<usize> = (0..own.len()).collect();
                    let close = || (room.most(&order, &more) as f32) * room.row() * 0.7 <= room.bottom - room.top;
                    way + stock <= room.rows() || screen.y < 400.0 && close()
                };
                assert!(LETTERS.iter().any(|l| fits(*l)), "{screen} {} {lang:?} {all:?}", line.id);
            }
        }
    }

    /// Every sentence of every exam can be laid with a finger, word by word, and handed in with the button.
    #[test]
    fn a_finger_lays_every_sentence_of_the_exam() {
        use falatide_core::{
            Direction,
            play::{Moment, Play},
            round::Round,
        };
        let mut count = 0;
        for direction in Direction::all() {
            let (book, tasks) = crate::laid::exam(direction);
            let mut app = crate::laid::app(SCREEN, Insets::default());
            crate::laid::with_fingers(&mut app);
            app.add_systems(Update, taps).add_message::<Effect>();
            let settings = book.save.settings.clone();
            app.insert_resource(book);
            for task in tasks.into_iter().filter(|t| matches!(t, Task::Build { .. })) {
                let Task::Build { pieces, .. } = &task else { continue };
                let mut running = crate::laid::asks(&task, Exercise::Causeway);
                let (game, tasks) = (falatide_core::path::Game::Exam, vec![task.clone()]);
                let round = Round { game, at: None, meet: Vec::new(), tasks, talk: None, can: Vec::new() };
                let mut play = Play::new(round, direction, &settings);
                while !matches!(play.now(), Moment::Task(_)) {
                    play.next(0.0);
                }
                running.play = Some(play);
                let spot = |n: usize| {
                    Rect::from_corners(Vec2::new(20.0, 60.0 * n as f32), Vec2::new(180.0, 60.0 * n as f32 + 48.0))
                };
                let place = |n: usize| {
                    let r = spot(n);
                    let position_type = PositionType::Absolute;
                    Node {
                        position_type,
                        left: px(r.min.x),
                        top: px(r.min.y),
                        width: px(160),
                        height: px(48),
                        ..default()
                    }
                };
                let words: Vec<Entity> = (0..pieces.len())
                    .map(|n| app.world_mut().spawn((Word(n), Tap::default(), UiTransform::default(), place(n))).id())
                    .collect();
                let cross = (Cross, Tap::default(), UiTransform::default(), place(pieces.len()));
                let cross = app.world_mut().spawn(cross).id();
                app.insert_resource(Way { home: (0..pieces.len()).map(spot).collect(), ..default() });
                app.insert_resource(running);
                let order = right_order(app.world().resource::<Running>(), app.world().resource::<Book>()).unwrap();
                (0..2).for_each(|_| app.update());
                for n in &order {
                    let at = crate::laid::rect(&app, words[*n]).center();
                    assert_eq!(crate::laid::finger(&mut app, at), []);
                }
                assert_eq!(
                    app.world().resource::<Running>().play.as_ref().unwrap().laid(),
                    order,
                    "{}",
                    direction.key()
                );
                let at = crate::laid::rect(&app, cross).center();
                assert_eq!(crate::laid::finger(&mut app, at), [Answer::Ready]);
                crate::laid::clear(&mut app);
                count += 1;
            }
        }
        assert!(count > 40, "{count}");
    }

    /// What was laid wrongly is seen with its sign before the right sentence comes, in an exam and at the last try of a round.
    #[test]
    fn a_wrong_sentence_does_not_look_right() {
        use falatide_core::{
            Direction,
            path::Game,
            play::{Moment, Play},
            progress::Save,
            round::Round,
        };
        let (mut count, mut short) = (0, 0);
        for (direction, game) in Direction::all().flat_map(|d| [Game::Exam, Game::Checkpoint].map(|game| (d, game))) {
            let (book, tasks) = crate::laid::exam(direction);
            for task in tasks.into_iter().filter(|t| matches!(t, Task::Build { .. })) {
                for less in [false, true] {
                    let mut app = App::new();
                    app.add_observer(came);
                    let mut running = crate::laid::asks(&task, Exercise::Causeway);
                    let right = right_order(&running, &book).unwrap();
                    let mut own = right.clone();
                    if less {
                        own.pop();
                    } else {
                        own.swap(0, right.len() - 1);
                    }
                    let round = Round {
                        game,
                        at: None,
                        meet: Vec::new(),
                        tasks: vec![task.clone()],
                        talk: None,
                        can: Vec::new(),
                    };
                    let mut play = Play::new(round, direction, &book.save.settings);
                    while !matches!(play.now(), Moment::Task(_)) {
                        play.next(0.0);
                    }
                    own.iter().for_each(|n| assert!(play.lay(*n)));
                    let mut save = Save::default();
                    let mut outcome = play.answer(&mut save, Answer::Ready, 3.0, crate::book::now()).unwrap();
                    if outcome.mark == Mark::Near {
                        // A test has a second try as well.
                        own.retain(|n| play.lay(*n) || play.laid().contains(n));
                        outcome = play.answer(&mut save, Answer::Ready, 3.0, crate::book::now()).unwrap();
                    }
                    // Another order may be right too.
                    if outcome.mark != Mark::Wrong {
                        continue;
                    }
                    running.stays = 2.9;
                    app.insert_resource(running);
                    app.insert_resource(Way { laid: own.clone(), ..default() });
                    app.world_mut().trigger(Came { answer: Answer::Ready, outcome });
                    let stays = app.world().resource::<Running>().stays;
                    let mut way = app.world_mut().resource_mut::<Way>();
                    let (wrong, seen, _) = way.late.clone().expect("it is seen that it is wrong");
                    assert_eq!((seen, way.shown), (own.clone(), false));
                    assert!(own.contains(&wrong) || wrong == NOT_ONE);
                    short += usize::from(wrong == NOT_ONE);
                    way.goes_on(WRONG - 0.1);
                    assert!(way.late.is_some() && !way.shown);
                    way.goes_on(0.2);
                    assert!(way.late.is_none() && way.shown && way.laid.len() == right.len());
                    assert!(stays > WRONG + 2.0, "the right one is read as long as ever");
                    count += 1;
                }
            }
        }
        assert!(count > 100 && short > 40, "{count} {short}");
    }
}
