// SPDX-License-Identifier: Apache-2.0
//! Bottles drift through the harbour, each with a word on its tag. Take out the one you hear, and
//! its word gives the town some of its colour back.

use crate::{
    args::Args,
    arrival::Asking,
    book::{Book, now},
    camera::{Eye, Gaze, Shot, on_screen},
    download,
    insets::Insets,
    labels,
    leave::leave,
    paint::{ALL, Colour, Paints},
    person::{Mood, PLACE, Person},
    stage::{Built, Kind, Models, spring, tree},
    ui::{self, CORAL, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, label, paper, press},
    voice::{self, Effect, Say},
    warm::Paper,
};
use bevy::{
    gltf::Gltf,
    input::keyboard::Key,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    ui::UiScale,
    window::PrimaryWindow,
};
use falatide_core::{
    content::{Word, a1, interface},
    path::stops,
    play::{Answer, Ask, End, Feel, Mark, Moment, Play},
    progress::Record,
    rng::Rng,
    round::{Cue, Maker, Meet, Round, Task},
};
use std::f32::consts::PI;

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scene {
    #[default]
    Loading,
    /// The grey harbour, and a girl who waves.
    Arrival,
    Round,
    /// Everything has its colour back.
    Festival,
}

/// One word to find among four.
#[derive(Clone)]
struct Find {
    word: &'static Word,
    options: Vec<&'static Word>,
    right: usize,
    /// The tags show the language learned, not the meaning.
    target: bool,
    /// Seconds until nobody takes it.
    seconds: Option<f32>,
}

#[derive(Resource)]
pub struct Game {
    /// The rules of the round, and what is asked now.
    play: Option<Play>,
    find: Option<Find>,
    /// Which task of the round it is.
    at: usize,
    /// Words met in this round.
    met: Vec<&'static Word>,
    /// Seconds in the present step.
    t: f32,
    step: Step,
    said: bool,
}

impl Game {
    /// Shows what the rules ask for next. False when the round is over.
    fn open(&mut self) -> bool {
        (self.t, self.said, self.find) = (0.0, false, None);
        while let Some(play) = &mut self.play {
            self.at = play.progress().0;
            let (step, find) = match play.now() {
                Moment::Meet(Meet::Word { word, .. }) => {
                    let find = Find { word, options: vec![], right: 0, target: false, seconds: None };
                    (Step::Meet, Some(find))
                }
                Moment::Meet(_) => (Step::Meet, None),
                Moment::Task(Ask { task: Task::Pick { word, options, right, target, .. }, seconds, .. }) => {
                    let seconds = seconds.map(|s| s as f32);
                    (
                        Step::Coming,
                        Some(Find { word, options: options.clone(), right: *right, target: *target, seconds }),
                    )
                }
                _ => return false,
            };
            if find.is_some() {
                (self.step, self.find) = (step, find);
                return true;
            }
            play.next(0.0);
        }
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Lia says a new word and what it means.
    Meet,
    /// Bottles bob up.
    Coming,
    Open,
    /// Taken: which, and whether it was right.
    Taken(usize, bool),
    /// Nobody took it in time.
    Gone,
}

#[derive(Component)]
struct Bottle {
    lane: usize,
    /// A turn of its own.
    own: f32,
    taken_from: Option<Vec3>,
}

/// The tag of a bottle, above everything in the world.
#[derive(Component)]
struct Tag {
    lane: usize,
    /// Where it is now.
    spot: Rect,
}

/// Belongs to the open scene and goes with it.
#[derive(Component)]
pub struct Only(pub Scene);

#[derive(Component)]
struct Bubble;

#[derive(Component)]
struct Progress(usize);

/// Holds the dots.
#[derive(Component)]
struct Row;

#[derive(Component)]
struct Again(bool);

#[derive(Component)]
struct GoOn;

#[derive(Component)]
struct Confetti {
    speed: Vec3,
    turn: Vec3,
    left: f32,
}

const DRIFT: f32 = 11.0;
/// Where bottles come up: across and towards the viewer.
// Two columns of two. With these places and the view of a round every label finds room, also the longest
// ones on the narrowest phone; `--long` checks it.
const LANES: [Vec2; 4] =
    [Vec2::new(-0.569, -1.467), Vec2::new(0.569, -1.514), Vec2::new(-0.522, 0.629), Vec2::new(0.502, 0.564)];
/// How large a bottle is beside its model.
const BOTTLE: f32 = 1.2;
const POOL: Vec3 = Vec3::new(0.0, 0.0, 1.75);

pub struct CatchPlugin;

impl Plugin for CatchPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Scene>()
            .add_observer(took)
            .add_systems(Startup, begin)
            .add_systems(Update, start.run_if(resource_added::<Built>))
            .add_systems(OnEnter(Scene::Round), round)
            .add_systems(OnEnter(Scene::Festival), festival)
            .add_systems(
                Update,
                (
                    (taps, by_itself, play, bottles, tags).chain().run_if(in_state(Scene::Round)),
                    go_on,
                    back,
                    bubble,
                    confetti,
                    shower.run_if(in_state(Scene::Festival)),
                ),
            );
        for s in [Scene::Arrival, Scene::Round, Scene::Festival] {
            app.add_systems(OnExit(s), move |mut commands: Commands, all: Query<(Entity, &Only)>| {
                all.iter().filter(|(_, o)| o.0 == s).for_each(|(e, _)| commands.entity(e).try_despawn());
            });
        }
    }
}

fn begin(mut commands: Commands) {
    let step = Step::Coming;
    commands.insert_resource(Game { play: None, find: None, at: 0, met: vec![], t: 0.0, step, said: false });
}

fn start(mut next: ResMut<NextState<Scene>>, mut colour: ResMut<Colour>, args: Res<Args>) {
    if let Some(life) = args.life {
        colour.want = life * (ALL * 0.62 + 1.0) - 1.0;
        colour.now = colour.want;
        if life >= 1.0 {
            (colour.lamps, colour.dusk) = (1.0, 0.85);
            next.set(Scene::Festival);
            return;
        }
    }
    next.set(Scene::Arrival);
}

pub fn tr(book: &Book, key: &str) -> &'static str {
    interface(key, book.from()).unwrap_or_default()
}

pub fn big_button(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, wait: f32) {
    p.spawn((
        GoOn,
        Tap::default(),
        Moves::up(wait),
        ui::unseen(),
        paper_button(SUN),
        Node {
            min_height: px(64),
            padding: UiRect::axes(px(44), px(14)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(32)),
            ..default()
        },
    ))
    .with_child(label(text, &fonts.bold, 21.0, INK));
}

pub fn paper_button(c: Color) -> impl Bundle {
    (BackgroundColor(c), BoxShadow::new(Color::srgba(0.07, 0.09, 0.22, 0.30), px(0), px(6), px(-1), px(14)))
}

/// The whole screen, with its parts at the top and at the bottom.
pub fn whole(align_items: AlignItems) -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween,
        align_items,
        ..default()
    }
}

fn round(
    mut commands: Commands,
    fonts: Res<Fonts>,
    models: Res<Models>,
    paints: Res<Paints>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<bevy::gltf::GltfNode>>,
    meshes: Res<Assets<bevy::gltf::GltfMesh>>,
    mut game: ResMut<Game>,
    mut book: ResMut<Book>,
    args: Res<Args>,
    mut gaze: ResMut<Gaze>,
) {
    gaze.want = [
        Shot::new(Vec3::new(0.0, 0.374, 0.913), 5.587, 0.0, 0.40),
        Shot::new(Vec3::new(0.0, 0.74, 0.75), 7.6, 0.0, 0.37),
    ];
    // One that was cut off goes on where it was.
    let direction = book.direction();
    let kept = book
        .save
        .round
        .take()
        .filter(|p| p.direction() == direction && p.round().game == falatide_core::path::Game::Catch);
    game.play = Some(kept.unwrap_or_else(|| {
        let all = stops(a1(), direction);
        let blank = Default::default();
        let mut made = Maker {
            course: a1(),
            stops: &all,
            direction,
            journey: book.save.journey().unwrap_or(&blank),
            now: now(),
            rng: Rng::new(now().secs as u64),
        }
        .adrift();
        if args.long {
            longest(&mut made, &book);
        }
        Play::new(made, direction, &book.save.settings)
    }));
    game.met.clear();
    game.open();
    let results = game.play.as_ref().map_or(vec![], |p| p.results().to_vec());
    let count = game.play.as_ref().map_or(0, |p| p.progress().1);

    let bottle = gltfs.get(&models.parts).and_then(|g| g.named_nodes.get("bottle")).and_then(|h| nodes.get(h));
    for lane in 0..LANES.len() {
        let mut e = commands.spawn((
            Only(Scene::Round),
            Bottle { lane, own: lane as f32 * 1.7, taken_from: None },
            Transform::from_xyz(0.0, -3.0, 0.0),
            Visibility::default(),
        ));
        if let Some(b) = bottle {
            e.with_children(|c| tree(c, b, Kind::Alive, &paints, &nodes, &meshes));
        }
        commands
            .spawn((
                Only(Scene::Round),
                Tag { lane, spot: Rect::EMPTY },
                paper(PAPER),
                UiTransform::default(),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    max_width: px(labels::WIDEST),
                    padding: UiRect::axes(px(14), px(8)),
                    border_radius: BorderRadius::all(px(16)),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_child((label("", &fonts.bold, 21.0, INK), TextLayout::justify(Justify::Center)));
    }

    commands
        .spawn((
            Only(Scene::Round),
            Free,
            Node {
                width: percent(100),
                height: percent(100),
                // Below the two buttons, so that nothing covers the town.
                flex_direction: FlexDirection::ColumnReverse,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                Moves::up(0.2),
                ui::unseen(),
                paper(PAPER),
                Node {
                    margin: UiRect::bottom(px(12)),
                    padding: UiRect::axes(px(12), px(7)),
                    column_gap: px(6),
                    max_width: px(250),
                    border_radius: BorderRadius::all(px(13)),
                    ..default()
                },
                Row,
            ))
            .with_children(|p| {
                for i in 0..count {
                    let done = results.get(i).and_then(|r| r.credit).map(|c| if c > 0 { SEA } else { CORAL });
                    p.spawn(dot(i, done.unwrap_or(QUIET.with_alpha(0.22))));
                }
            });
            p.spawn((
                Node {
                    margin: UiRect::bottom(px(11)),
                    column_gap: px(14),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                for (slow, size, colour) in [(false, 72.0, SEA), (true, 54.0, PAPER)] {
                    p.spawn((
                        Again(slow),
                        Tap::default(),
                        Moves::up(0.5),
                        ui::unseen(),
                        paper_button(colour),
                        Node {
                            width: px(size),
                            height: px(size),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: px(size * 0.05),
                            border_radius: BorderRadius::all(px(size / 2.0)),
                            ..default()
                        },
                    ))
                    .with_children(|p| {
                        // A little sound wave, wider apart when slow.
                        let bars: &[f32] = if slow { &[0.16, 0.34, 0.16] } else { &[0.14, 0.30, 0.44, 0.26, 0.14] };
                        for h in bars {
                            p.spawn((
                                BackgroundColor(if slow { INK } else { PAPER }),
                                Node {
                                    width: px(size * 0.065),
                                    height: px(size * h),
                                    margin: UiRect::horizontal(px(if slow { 2.0 } else { 0.0 })),
                                    border_radius: BorderRadius::all(px(4)),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                        }
                    });
                }
            });
        });
}

/// One task of the round. More of them share the same room.
fn dot(i: usize, colour: Color) -> impl Bundle {
    (
        Progress(i),
        BackgroundColor(colour),
        Node { width: px(12), height: px(12), border_radius: BorderRadius::all(px(6)), ..default() },
    )
}

/// The longest texts of the course on all labels, to see whether they fit.
fn longest(round: &mut Round, book: &Book) {
    round.meet.clear();
    round.tasks.clear();
    for show in [false, true] {
        let lang = if show { book.to() } else { book.from() };
        let mut all: Vec<&'static Word> = a1().words().collect();
        all.sort_by_key(|w| std::cmp::Reverse(w.text().get(lang).chars().count()));
        for (i, four) in all.chunks(4).take(5).enumerate() {
            let (right, word) = (i % 4, four[i % 4]);
            let cue = Cue::Hear(word.id.clone());
            round.tasks.push(Task::Pick { word, cue, options: four.to_vec(), right, target: show });
        }
    }
}

/// Where a bottle floats at a moment: it comes up, then drifts towards the open sea.
fn floats(lane: usize, own: f32, t: f32, clock: f32) -> Vec3 {
    let up = spring((t / 0.9 - lane as f32 * 0.12).clamp(0.0, 1.0));
    let drift = (t / DRIFT).powi(2) * 0.15;
    let l = LANES[lane];
    let bob = (clock * 1.5 + own).sin() * 0.035;
    POOL + Vec3::new(l.x + (clock * 0.5 + own).sin() * 0.05 + drift * 0.10, -0.7 + up * 0.76 + bob, l.y + drift)
}

fn bottles(
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut colour: ResMut<Colour>,
    mut all: Query<(&mut Bottle, &mut Transform)>,
) {
    game.t += time.delta_secs();
    let clock = time.elapsed_secs();
    let t = game.t;
    for (mut b, mut place) in &mut all {
        // They lie across, so that each looks like a bottle and leaves room for its label.
        let across = 1.02 + if b.lane % 2 == 0 { 0.0 } else { PI };
        let tilt = Quat::from_rotation_y(across + (clock * 0.35 + b.own).sin() * 0.38)
            * Quat::from_rotation_z(0.22 + (clock * 1.2 + b.own).cos() * 0.10);
        match game.step {
            Step::Taken(lane, right) if lane == b.lane => {
                let from = *b.taken_from.get_or_insert(place.translation);
                if right {
                    // Out of the water in an arc, into Lia's hands.
                    let k = (t / 0.75).clamp(0.0, 1.0);
                    let to = PLACE + Vec3::new(0.24, 0.62, 0.22);
                    place.translation = from.lerp(to, k * k * (3.0 - 2.0 * k)) + Vec3::Y * (k * PI).sin() * 0.85;
                    place.rotation = Quat::from_rotation_z(k * PI * 2.0 + 0.2) * Quat::from_rotation_y(b.own);
                    place.scale = Vec3::splat(BOTTLE - (k - 0.8).max(0.0) * 1.2);
                } else {
                    place.translation = from - Vec3::Y * (t * 0.55).min(1.2);
                    place.rotation = Quat::from_rotation_z(0.2 + t * 0.9) * Quat::from_rotation_y(b.own);
                }
            }
            Step::Taken(..) | Step::Gone => {
                let from = *b.taken_from.get_or_insert(place.translation);
                let right = game.find.as_ref().is_some_and(|f| f.right == b.lane);
                // The others dive. The right one stays a while after a mistake, to be read.
                let wait = if right { 1.6 } else { 0.15 };
                place.translation = from - Vec3::Y * ((t - wait).max(0.0) * 1.3).min(1.2);
            }
            Step::Meet => place.translation = floats(b.lane, b.own, 0.0, clock) - Vec3::Y,
            _ => {
                b.taken_from = None;
                place.scale = Vec3::splat(BOTTLE);
                // Without time limits they stay near.
                let limit = game.find.as_ref().and_then(|f| f.seconds);
                let far = limit.map_or(t.min(DRIFT * 0.4), |l| t * DRIFT / l);
                place.translation = floats(b.lane, b.own, far, clock);
                place.rotation = tilt;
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
    game: Res<Game>,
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
) {
    let (Ok(w), Ok(eye), Some(find)) = (windows.single(), eye.single(), &game.find) else { return };
    let screen = w.size() / ui.0;
    let keep = labels::buttons(screen, insets.bottom / w.scale_factor() / ui.0);
    let lang = if find.target { book.to() } else { book.from() };
    let (mut places, mut sizes) = ([Rect::EMPTY; LANES.len()], [Vec2::ZERO; LANES.len()]);
    for (b, place) in &bottles {
        if let Some(r) = labels::covers(place, eye, w.size(), ui.0) {
            places[b.lane] = r;
        }
    }
    tags.iter().for_each(|(t, _, _, size, ..)| sizes[t.lane] = size.size() * size.inverse_scale_factor());
    let spots = labels::above(&places, &sizes, keep, screen);
    for (mut tag, mut seen, mut back, _, mut move_, children) in &mut tags {
        let answer = tag.lane == find.right;
        let (show, colour, ink) = match game.step {
            Step::Meet => (false, PAPER, INK),
            Step::Coming => (game.t > 0.45 + tag.lane as f32 * 0.1, PAPER, INK),
            Step::Open => (true, PAPER, INK),
            Step::Taken(lane, true) => (lane == tag.lane && game.t < 0.12, SUN, INK),
            Step::Taken(lane, false) if lane == tag.lane => (game.t < 2.2, CORAL, PAPER),
            _ => (answer && game.t < 2.2, SEA, PAPER),
        };
        let want = if show { Visibility::Inherited } else { Visibility::Hidden };
        seen.set_if_neq(want);
        back.set_if_neq(BackgroundColor(colour));
        let mut text = find.options.get(tag.lane).map_or(String::new(), |o| o.text().get(lang).to_string());
        if game.step == Step::Taken(tag.lane, false) {
            // What the one taken means.
            let other = if find.target { book.from() } else { book.to() };
            text += &find.options.get(tag.lane).map_or(String::new(), |o| format!("\n{}", o.text().get(other)));
        }
        for c in children {
            if let Ok((mut t, mut c, mut f)) = texts.get_mut(*c) {
                if t.0 != text {
                    t.0 = text.clone();
                    f.font_size = FontSize::Px(labels::letters(&text));
                }
                c.set_if_neq(TextColor(ink));
            }
        }
        // Once one is taken the labels stay where they are, to be read, while the bottles dive.
        if matches!(game.step, Step::Meet | Step::Coming | Step::Open) {
            tag.spot = spots[tag.lane];
        }
        move_.translation = Val2::px(tag.spot.min.x, tag.spot.min.y);
    }
    // Watched while the game plays by itself.
    if args.long && game.step == Step::Open {
        let faults = labels::faults(&places, &spots, keep, screen);
        looked.0 += 1;
        if !faults.is_empty() || (1.92..2.08).contains(&game.t) {
            let out = format!("{}/long-{:02}-{:04}.png", args.out.as_deref().unwrap_or("shots"), game.at, looked.0);
            looks.spawn(Screenshot::primary_window()).observe(save_to_disk(out));
        }
        looked.1 += usize::from(!faults.is_empty());
        if !faults.is_empty() || looked.0.is_multiple_of(10) || (1.92..2.08).contains(&game.t) {
            let texts: Vec<String> = find.options.iter().map(|o| o.text().get(lang).to_string()).collect();
            info!("labels: {} of {} pictures with faults; {:.1} s {faults:?} {texts:?}", looked.1, looked.0, game.t);
        }
    }
}

/// A finger or the mouse takes the nearest bottle or tag.
fn taps(
    game: Res<Game>,
    book: Res<Book>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    bottles: Query<(&Bottle, &Transform)>,
    tags: Query<&Tag>,
    ui: Res<UiScale>,
    again: Query<(&Tap, &Again)>,
    mut say: MessageWriter<Say>,
    mut out: Commands,
) {
    for (i, a) in &again {
        if i.hit
            && let Some(f) = &game.find
        {
            say.write(Say { lang: book.to(), id: f.word.id.clone(), slow: a.0 });
            return;
        }
    }
    if game.step != Step::Open {
        return;
    }
    let numbers = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    let by_key = numbers.iter().position(|k| keys.just_pressed(*k));
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let point = press(w, &mouse, &touches);
    let reach = w.width().min(w.height()) * 0.17;
    let by_point = point.and_then(|p| {
        if let Some(t) = tags.iter().find(|t| t.spot.contains(p / ui.0)) {
            return Some(t.lane);
        }
        let far = |b: &Bottle, t: &Transform| Some(((on_screen(t.translation, eye, w.size())? - p).length(), b.lane));
        let near = bottles.iter().filter_map(|(b, t)| far(b, t)).min_by(|a, b| a.0.total_cmp(&b.0));
        near.filter(|n| n.0 < reach).map(|n| n.1)
    });
    if let Some(lane) = by_key.or(by_point) {
        out.trigger(Took(lane));
    }
}

/// The bottle of a lane was taken.
#[derive(Event)]
struct Took(usize);

/// Shows the game to somebody who only watches.
fn by_itself(args: Res<Args>, game: Res<Game>, mut out: Commands) {
    if args.auto && game.step == Step::Open && game.t > if args.long { DRIFT - 0.5 } else { 2.3 } {
        let right = game.find.as_ref().map_or(0, |f| f.right);
        // One mistake, so that it is seen too.
        out.trigger(Took(if game.at == 3 && !args.long { (right + 1) % 4 } else { right }));
    }
}

fn took(
    on: On<Took>,
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut book: ResMut<Book>,
    mut colour: ResMut<Colour>,
    mut people: Query<&mut Person>,
    bottles: Query<(&Bottle, &Transform)>,
    mut dots: Query<(&Progress, &mut BackgroundColor)>,
    mut effects: MessageWriter<Effect>,
    mut say: MessageWriter<Say>,
    rows: Query<Entity, With<Row>>,
    fonts: Res<Fonts>,
    old: Query<Entity, With<Bubble>>,
) {
    let g = &mut *game;
    let Some(play) = &mut g.play else { return };
    let Some(end) = play.answer(&mut book.save, Answer::Choose(on.0), g.t, now()) else { return };
    let right = end.mark == Mark::Right;
    (g.step, g.t) = (Step::Taken(on.0, right), 0.0);
    // The game may be closed at any time.
    book.save.round = Some(play.clone());
    book.keep();
    let place = bottles.iter().find(|(b, _)| b.lane == on.0).map_or(POOL, |(_, t)| t.translation);
    colour.ring(place, 1.0);
    if right {
        effects.write(Effect::Splash);
        effects.write(Effect::Right(end.combo.saturating_sub(1)));
        // Every word brings its share of the harbour back.
        let done = play.tally().right + play.tally().half;
        let share = done as f32 / play.progress().1.max(1) as f32;
        colour.from = PLACE + Vec3::Y * 0.6;
        colour.want = colour.want.max(share.powf(0.9) * ALL * 0.62);
    } else {
        effects.write(Effect::Wrong);
    }
    for mut p in &mut people {
        p.mood = match end.feel {
            Feel::Glad => Mood::Glad,
            Feel::Wow => Mood::Wow,
            Feel::Calm => Mood::Calm,
            Feel::Sorry => Mood::Sorry,
        };
        p.act = Some(if right { "cheer" } else { "think" });
        p.speaks = true;
    }
    mark(&mut commands, &mut dots, &rows, g.at, right, end.back);
    let to = book.to();
    if let Some(id) = end.say {
        say.write(Say { lang: to, id, slow: false });
    }
    old.iter().for_each(|e| commands.entity(e).despawn());
    if let Some(a) = end.answer {
        speech_bubble(&mut commands, &fonts, &a.text, &a.meaning, Scene::Round);
    }
}

/// Shows how a task went, and one more when it comes back.
fn mark(
    commands: &mut Commands,
    dots: &mut Query<(&Progress, &mut BackgroundColor)>,
    rows: &Query<Entity, With<Row>>,
    at: usize,
    right: bool,
    back: bool,
) {
    for (p, mut c) in dots.iter_mut() {
        if p.0 == at {
            c.0 = if right { SEA } else { CORAL };
        }
    }
    let count = dots.iter().count();
    if let (true, Ok(row)) = (back, rows.single()) {
        commands.entity(row).with_children(|p| _ = p.spawn(dot(count, QUIET.with_alpha(0.22))));
    }
}

fn speech_bubble(commands: &mut Commands, fonts: &Fonts, text: &str, meaning: &str, scene: Scene) {
    commands
        .spawn((
            Only(scene),
            Bubble,
            Moves::up(0.15),
            ui::unseen(),
            Node { position_type: PositionType::Absolute, ..default() },
            GlobalZIndex(3),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                paper(PAPER),
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(18), px(11)),
                    max_width: px(270),
                    border_radius: BorderRadius { bottom_left: px(5).into(), ..BorderRadius::all(px(22)) },
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn(label(text, &fonts.bold, 25.0, INK));
                if !meaning.is_empty() {
                    p.spawn(label(meaning, &fonts.text, 17.0, QUIET));
                }
            });
        });
}

/// What is said stays beside the head of who says it.
fn bubble(
    ui: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    mut all: Query<(&mut Node, &ComputedNode), With<Bubble>>,
) {
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let Some(beside) = on_screen(PLACE + Vec3::new(0.36, 1.12, 0.0), eye, w.size()) else { return };
    let Some(over) = on_screen(PLACE + Vec3::new(-0.1, 1.42, 0.0), eye, w.size()) else { return };
    for (mut n, size) in &mut all {
        let size = size.size() * size.inverse_scale_factor();
        let edge = w.size() / ui.0 - size - 10.0;
        // A wide one goes over the head, never in front of the face.
        let at = if beside.x / ui.0 > edge.x { over } else { beside };
        let at = (at / ui.0 - Vec2::new(0.0, size.y)).clamp(Vec2::splat(10.0), edge.max(Vec2::splat(10.0)));
        (n.left, n.top) = (px(at.x), px(at.y));
    }
}

fn play(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut book: ResMut<Book>,
    mut say: MessageWriter<Say>,
    mut next: ResMut<NextState<Scene>>,
    mut people: Query<&mut Person>,
    old: Query<Entity, With<Bubble>>,
    mut effects: MessageWriter<Effect>,
    fonts: Res<Fonts>,
    mut dots: Query<(&Progress, &mut BackgroundColor)>,
    rows: Query<Entity, With<Row>>,
) {
    let g = &mut *game;
    let Some(f) = g.find.clone() else { return };
    match g.step {
        Step::Meet => {
            if g.t > 0.5 && !g.said {
                g.said = true;
                g.met.push(f.word);
                say.write(Say { lang: book.to(), id: f.word.id.clone(), slow: true });
                let text = f.word.text();
                speech_bubble(&mut commands, &fonts, text.get(book.to()), text.get(book.from()), Scene::Round);
                people.iter_mut().for_each(|mut p| (p.mood, p.speaks) = (Mood::Glad, true));
            }
            if g.t > 3.0 {
                old.iter().for_each(|e| commands.entity(e).despawn());
                let t = g.t;
                g.play.as_mut().map(|p| p.next(t));
                g.open();
            }
        }
        Step::Coming => {
            if g.t > 0.7 && !g.said {
                g.said = true;
                say.write(Say { lang: book.to(), id: f.word.id.clone(), slow: book.save.settings.slow });
                // A word that cannot be heard is shown.
                if !(book.save.settings.voices && voice::heard(book.to(), &f.word.id)) {
                    speech_bubble(&mut commands, &fonts, f.word.text().get(book.to()), "", Scene::Round);
                }
                people.iter_mut().for_each(|mut p| {
                    p.mood = Mood::Calm;
                    p.speaks = true;
                });
            }
            if g.t > 1.2 {
                g.step = Step::Open;
            }
        }
        Step::Open if f.seconds.is_some_and(|l| g.t > l) => {
            let Some(play) = &mut g.play else { return };
            let end = play.answer(&mut book.save, Answer::TimeOut, g.t, now());
            (g.step, g.t) = (Step::Gone, 0.0);
            mark(&mut commands, &mut dots, &rows, g.at, false, end.is_some_and(|e| e.back));
            effects.write(Effect::Wrong);
            people.iter_mut().for_each(|mut p| p.mood = Mood::Wow);
        }
        Step::Open => {}
        Step::Taken(_, right) if g.t < if right { 1.9 } else { 2.9 } => {}
        Step::Gone if g.t < 2.9 => {}
        _ => {
            old.iter().for_each(|e| commands.entity(e).despawn());
            let t = g.t;
            g.play.iter_mut().for_each(|p| p.spend(t));
            if !g.open() {
                next.set(Scene::Festival);
            }
        }
    }
}

fn festival(
    mut commands: Commands,
    fonts: Res<Fonts>,
    mut game: ResMut<Game>,
    mut book: ResMut<Book>,
    mut colour: ResMut<Colour>,
    mut gaze: ResMut<Gaze>,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
) {
    colour.want = ALL;
    (colour.lamps_want, colour.dusk_want) = (1.0, 0.85);
    gaze.want = [
        Shot::new(Vec3::new(0.0, 1.6, -0.6), 9.8, -0.08, 0.12),
        Shot::new(Vec3::new(0.2, 1.45, -0.6), 10.0, -0.08, 0.10),
    ];
    effects.write(Effect::Win);
    effects.write(Effect::Bloom);
    for mut p in &mut people {
        (p.mood, p.act) = (Mood::Glad, Some("cheer"));
    }
    // Each task counts once, as it went at the first try.
    let firsts = game.play.as_ref().map_or(vec![], |p| p.results().to_vec());
    let known = firsts.iter().filter(|r| r.credit == Some(2)).count();
    let end = game.play.take().and_then(|mut p| p.finish(&mut book.save, now()));
    if end.is_some() {
        book.save.started = true;
        book.save.round = None;
        book.keep();
    }
    commands.insert_resource(Shower(90));
    commands
        .spawn((
            Only(Scene::Festival),
            Free,
            Node {
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::End,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                Moves::up(1.3),
                ui::unseen(),
                paper(PAPER),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(26), px(20)),
                    margin: UiRect::bottom(px(24)),
                    row_gap: px(10),
                    max_width: px(350),
                    border_radius: BorderRadius::all(px(30)),
                    ..default()
                },
            ))
            .with_children(|p| {
                // The words that came back, or the start of the story.
                let met = &game.met;
                let unit = a1().units.iter().rev().find(|u| u.words.iter().any(|w| met.contains(&w)));
                let unit = unit.unwrap_or(&a1().units[0]);
                p.spawn(label(unit.title.get(book.from()), &fonts.bold, 25.0, INK));
                let text = if met.is_empty() {
                    unit.story.get(book.from()).to_string()
                } else {
                    met.iter().map(|w| w.text().get(book.to()).to_string()).collect::<Vec<_>>().join("  \u{b7}  ")
                };
                p.spawn((label(text, &fonts.text, 17.0, QUIET), TextLayout::justify(Justify::Center)));
                if let Some(end) = &end {
                    let score = format!("{known} / {}", firsts.len());
                    p.spawn(label(score, &fonts.bold, 34.0, SEA));
                    p.spawn(label(told(&book, end), &fonts.bold, 18.0, INK));
                }
                if download::missed(&book) {
                    download::row(p);
                }
                big_button(p, &fonts, tr(&book, "again"), 1.7);
            });
        });
}

/// The points of a round, and the best thing about it.
fn told(book: &Book, end: &End) -> String {
    let points = format!("+{} XP", end.report.points.total());
    let more = if let Some((record, ..)) = end.report.records.first() {
        let key = match record {
            Record::Combo => "record.combo",
            Record::RoundXp => "record.round",
            Record::DayXp => "record.day",
            Record::DayRight => "record.right",
        };
        format!("{}: {}", tr(book, "record"), tr(book, key))
    } else if !end.report.quests.is_empty() {
        tr(book, "points.quest").into()
    } else if end.tally.wrong == 0 {
        tr(book, "points.clean").into()
    } else {
        return points;
    };
    format!("{points}\n{more}")
}

fn go_on(
    pressed: Query<&Tap, With<GoOn>>,
    buttons: Query<(), With<GoOn>>,
    keys: Res<ButtonInput<KeyCode>>,
    args: Res<Args>,
    time: Res<Time>,
    now: Res<State<Scene>>,
    mut next: ResMut<NextState<Scene>>,
    mut colour: ResMut<Colour>,
    mut effects: MessageWriter<Effect>,
    mut exit: MessageWriter<AppExit>,
    mut waited: Local<f32>,
) {
    if buttons.is_empty() {
        *waited = 0.0;
        return;
    }
    *waited += time.delta_secs();
    if args.long && *now.get() == Scene::Festival && *waited > 3.0 {
        exit.write(AppExit::Success);
    }
    let auto = args.auto && *waited > if *now.get() == Scene::Arrival { 4.0 } else { 9.0 };
    let yes = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) || auto;
    if !yes && !pressed.iter().any(|t| t.hit) {
        return;
    }
    *waited = 0.0;
    effects.write(Effect::Tap);
    if *now.get() == Scene::Festival {
        (colour.want, colour.lamps_want, colour.dusk_want) = (-1.0, 0.0, 0.0);
    }
    next.set(Scene::Round);
}

/// Escape, or Back on Android: out of a round to the harbour, and from there out of the game.
fn back(
    keys: Res<ButtonInput<Key>>,
    now: Res<State<Scene>>,
    mut next: ResMut<NextState<Scene>>,
    mut book: ResMut<Book>,
    mut asking: ResMut<Asking>,
    mut exit: MessageWriter<AppExit>,
) {
    // Android has a name for its Back button but no place on a keyboard.
    if !(keys.just_pressed(Key::Escape) || keys.just_pressed(Key::BrowserBack)) {
        return;
    }
    match now.get() {
        Scene::Round => {
            // What was learned so far is kept, the round is not.
            book.save.round = None;
            book.keep();
            next.set(Scene::Arrival);
        }
        Scene::Festival => next.set(Scene::Arrival),
        // Out of a question first.
        _ if matches!(*asking, Asking::Settings | Asking::Plan) => *asking = Asking::Nothing,
        _ if *asking == Asking::Learns => *asking = Asking::Speaks,
        _ if *asking == Asking::Speaks && book.save.started => *asking = Asking::Nothing,
        _ => leave(&mut exit),
    }
}

/// Pieces of paper that are still to come, a few in each picture.
#[derive(Resource)]
struct Shower(usize);

fn shower(mut commands: Commands, left: Option<ResMut<Shower>>, paper: Res<Paper>, paints: Res<Paints>) {
    const FEW: usize = 8;
    let Some(mut left) = left else { return };
    let mut dice = Rng::new(11 + left.0 as u64);
    let mut roll = |a: f32, b: f32| a + (b - a) * dice.below(1000) as f32 / 1000.0;
    for i in 0..left.0.min(FEW) {
        commands.spawn((
            Only(Scene::Festival),
            Confetti {
                speed: Vec3::new(roll(-1.6, 1.6), roll(3.2, 6.0), roll(-0.9, 1.4)),
                turn: Vec3::new(roll(-7.0, 7.0), roll(-7.0, 7.0), roll(-7.0, 7.0)),
                left: roll(3.0, 5.0),
            },
            Mesh3d(paper.0[i % 4].clone()),
            MeshMaterial3d(paints.alive.clone()),
            Transform::from_xyz(roll(-1.6, 1.6), roll(0.2, 0.8), roll(0.0, 1.4)),
        ));
    }
    left.0 = left.0.saturating_sub(FEW);
    if left.0 == 0 {
        commands.remove_resource::<Shower>();
    }
}

fn confetti(mut commands: Commands, time: Res<Time>, mut all: Query<(Entity, &mut Confetti, &mut Transform)>) {
    let dt = time.delta_secs();
    for (e, mut c, mut place) in &mut all {
        c.left -= dt;
        c.speed.y -= 5.5 * dt;
        // Paper falls slowly and never straight.
        c.speed = Vec3::new(c.speed.x * (1.0 - dt), c.speed.y.max(-1.1), c.speed.z * (1.0 - dt));
        place.translation += (c.speed + Vec3::X * (c.left * 5.0).sin() * 0.4) * dt;
        place.rotate(Quat::from_scaled_axis(c.turn * dt));
        if c.left <= 0.0 || place.translation.y < -0.1 {
            commands.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottles_come_up_and_drift_away_from_each_other() {
        for t in [1.5, 5.0, 9.0] {
            let all: Vec<Vec3> = (0..4).map(|l| floats(l, l as f32, t, 0.0)).collect();
            for i in 0..4 {
                assert!(all[i].y > -0.05, "{t}: {:?}", all[i]);
                assert!((i + 1..4).all(|k| (all[i] - all[k]).xz().length() > 0.45), "{t}");
            }
        }
        assert!(floats(0, 0.0, 0.0, 0.0).y < -0.5, "they start under water");
    }

    #[test]
    fn a_round_goes_on_to_its_end() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        let (all, direction, blank) = (stops(a1(), book.direction()), book.direction(), Default::default());
        let rng = Rng::new(3);
        let round = Maker { course: a1(), stops: &all, direction, journey: &blank, now: now(), rng }.adrift();
        let play = Some(Play::new(round, direction, &book.save.settings));
        let mut game = Game { play, find: None, at: 0, met: vec![], t: 0.0, step: Step::Coming, said: false };
        let (mut met, mut asked) = (0, 0);
        while game.open() {
            let find = game.find.clone().unwrap();
            let play = game.play.as_mut().unwrap();
            if game.step == Step::Meet {
                assert!(play.next(3.0));
                met += 1;
                continue;
            }
            assert_eq!(find.options.len(), LANES.len(), "one for each bottle");
            assert_eq!((game.step, game.at), (Step::Coming, asked));
            // Two mistakes, which come back at the end.
            let lane = if asked < 2 { (find.right + 1) % 4 } else { find.right };
            let end = play.answer(&mut book.save, Answer::Choose(lane), 2.0, now()).unwrap();
            assert_eq!((end.mark == Mark::Right, end.back), (asked >= 2, asked < 2));
            asked += 1;
        }
        assert_eq!((met, asked), (5, 12));
        let end = game.play.unwrap().finish(&mut book.save, now()).unwrap();
        assert_eq!((end.tally.right, end.tally.half, end.tally.wrong), (8, 2, 2));
        assert!(told(&book, &end).starts_with(&format!("+{} XP", end.report.points.total())));
    }
}
