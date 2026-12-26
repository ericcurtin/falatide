// SPDX-License-Identifier: Apache-2.0
//! Bottles drift through the harbour, each with a word on its tag. Take out the one you hear, and
//! its word gives the town some of its colour back.

use crate::{
    args::Args,
    arrival::Asking,
    book::{Book, now},
    camera::{Eye, Gaze, Shot, on_screen},
    insets::Insets,
    labels,
    paint::{ALL, Colour, Paints},
    person::{Mood, PLACE, Person},
    stage::{Built, Kind, Models, spring, tree},
    ui::{self, CORAL, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, font, label, paper, press},
    voice::{self, Effect, Say},
};
use bevy::{
    gltf::Gltf,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    ui::UiScale,
    window::PrimaryWindow,
};
use falatide_core::{
    content::{Word, a1, interface},
    fsrs::Grade,
    path::stops,
    progress::Tally,
    rng::Rng,
    round::{Maker, Meet, Task, grade},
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
struct Find {
    word: &'static Word,
    options: Vec<&'static Word>,
    right: usize,
    /// The tags show the language learned, not the meaning.
    target: bool,
    /// Said and explained first.
    new: bool,
}

#[derive(Resource)]
pub struct Game {
    finds: Vec<Find>,
    at: usize,
    combo: u32,
    tally: Tally,
    /// Seconds in the present step.
    t: f32,
    step: Step,
    /// Seconds since the round began.
    long: f32,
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
    [Vec2::new(-0.53, -1.40), Vec2::new(0.53, -1.37), Vec2::new(-0.51, 0.42), Vec2::new(0.49, 0.37)];
/// How large a bottle is beside its model.
const BOTTLE: f32 = 0.89;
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
    commands.insert_resource(Game { finds: vec![], at: 0, combo: 0, tally: Tally::default(), t: 0.0, step, long: 0.0 });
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
    .with_child(label(text, &fonts.bold, 22.0, INK));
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
    book: Res<Book>,
    args: Res<Args>,
    mut gaze: ResMut<Gaze>,
) {
    gaze.want = [
        Shot::new(Vec3::new(0.0, 0.865, 1.233), 6.17, 0.0, 0.573),
        Shot::new(Vec3::new(0.0, 0.74, 0.75), 7.6, 0.0, 0.37),
    ];
    let all = stops(a1(), book.direction());
    let blank = Default::default();
    let seed = now().secs as u64;
    let made = Maker {
        course: a1(),
        stops: &all,
        direction: book.direction(),
        journey: book.save.journey().unwrap_or(&blank),
        now: now(),
        rng: Rng::new(seed),
    }
    .adrift();
    let fresh: Vec<&str> = made
        .meet
        .iter()
        .filter_map(|m| if let Meet::Word { word, .. } = m { Some(word.id.as_str()) } else { None })
        .collect();
    let mut met: Vec<&str> = Vec::new();
    let finds = made.tasks.into_iter().filter_map(|t| match t {
        Task::Pick { word, options, right, target, .. } => {
            let new = fresh.contains(&word.id.as_str()) && !met.contains(&word.id.as_str());
            met.push(&word.id);
            Some(Find { word, options, right, target, new })
        }
        _ => None,
    });
    let mut finds: Vec<Find> = finds.collect();
    if args.long {
        longest(&mut finds, &book);
    }
    let count = finds.len();
    let first = begins(&finds, 0);
    (game.finds, game.at, game.combo, game.t, game.step) = (finds, 0, 0, 0.0, first);
    (game.tally, game.long) = (Tally::default(), 0.0);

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
                    column_gap: px(7),
                    border_radius: BorderRadius::all(px(13)),
                    ..default()
                },
            ))
            .with_children(|p| {
                for i in 0..count {
                    p.spawn((
                        Progress(i),
                        BackgroundColor(QUIET.with_alpha(0.22)),
                        Node { width: px(12), height: px(12), border_radius: BorderRadius::all(px(6)), ..default() },
                    ));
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

/// The longest texts of the course on all labels, to see whether they fit.
fn longest(finds: &mut [Find], book: &Book) {
    for (n, target) in [false, true].into_iter().enumerate() {
        let lang = if target { book.to() } else { book.from() };
        let mut all: Vec<&'static Word> = a1().words().collect();
        all.sort_by_key(|w| std::cmp::Reverse(w.text().get(lang).chars().count()));
        for (i, f) in finds.iter_mut().skip(n * 5).take(5).enumerate() {
            f.options = all[i * 4..i * 4 + 4].to_vec();
            (f.right, f.target) = (i % 4, target);
            f.word = f.options[f.right];
        }
    }
}

fn begins(finds: &[Find], at: usize) -> Step {
    if finds.get(at).is_some_and(|f| f.new) { Step::Meet } else { Step::Coming }
}

/// Where a bottle floats at a moment: it comes up, then drifts towards the open sea.
fn floats(lane: usize, own: f32, t: f32, clock: f32) -> Vec3 {
    let up = spring((t / 0.9 - lane as f32 * 0.12).clamp(0.0, 1.0));
    let drift = (t / DRIFT).powi(2) * 0.25;
    let l = LANES[lane];
    let bob = (clock * 1.5 + own).sin() * 0.035;
    POOL + Vec3::new(l.x + (clock * 0.5 + own).sin() * 0.05 + drift * 0.10, -0.7 + up * 0.76 + bob, l.y + drift)
}

fn bottles(
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut colour: ResMut<Colour>,
    book: Res<Book>,
    mut all: Query<(&mut Bottle, &mut Transform)>,
) {
    game.t += time.delta_secs();
    game.long += time.delta_secs();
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
                let right = game.finds.get(game.at).is_some_and(|f| f.right == b.lane);
                // The others dive. The right one stays a while after a mistake, to be read.
                let wait = if right { 1.6 } else { 0.15 };
                place.translation = from - Vec3::Y * ((t - wait).max(0.0) * 1.3).min(1.2);
            }
            Step::Meet => place.translation = floats(b.lane, b.own, 0.0, clock) - Vec3::Y,
            _ => {
                b.taken_from = None;
                place.scale = Vec3::splat(BOTTLE);
                // Without time limits they stay near.
                let far = if book.save.settings.calm { t.min(DRIFT * 0.4) } else { t };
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
    let (Ok(w), Ok(eye), Some(find)) = (windows.single(), eye.single(), game.finds.get(game.at)) else { return };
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
            Step::Taken(lane, false) if lane == tag.lane => (game.t < 1.2, CORAL, PAPER),
            _ => (answer && game.t < 2.2, SEA, PAPER),
        };
        let want = if show { Visibility::Inherited } else { Visibility::Hidden };
        seen.set_if_neq(want);
        back.set_if_neq(BackgroundColor(colour));
        let text = find.options.get(tag.lane).map_or(String::new(), |o| o.text().get(lang).to_string());
        for c in children {
            if let Ok((mut t, mut c, mut f)) = texts.get_mut(*c) {
                if t.0 != text {
                    t.0 = text.clone();
                    f.font_size = FontSize::Px(labels::letters(&text));
                }
                c.set_if_neq(TextColor(ink));
            }
        }
        tag.spot = spots[tag.lane];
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
    mut game: ResMut<Game>,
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
            && let Some(f) = game.finds.get(game.at)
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
        let right = game.finds[game.at].right == lane;
        (game.step, game.t) = (Step::Taken(lane, right), 0.0);
        out.trigger(Took { lane, right });
    }
}

#[derive(Event)]
struct Took {
    lane: usize,
    right: bool,
}

/// Shows the game to somebody who only watches.
fn by_itself(args: Res<Args>, mut game: ResMut<Game>, mut out: Commands) {
    if args.auto && game.step == Step::Open && game.t > if args.long { DRIFT - 0.5 } else { 2.3 } {
        let f = &game.finds[game.at];
        // One mistake, so that it is seen too.
        let lane = if game.at == 3 { (f.right + 1) % 4 } else { f.right };
        let right = lane == f.right;
        (game.step, game.t) = (Step::Taken(lane, right), 0.0);
        out.trigger(Took { lane, right });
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
    fonts: Res<Fonts>,
    old: Query<Entity, With<Bubble>>,
) {
    let g = &mut *game;
    let Some(f) = g.finds.get(g.at) else { return };
    let (word, at) = (f.word, g.at);
    let place = bottles.iter().find(|(b, _)| b.lane == on.lane).map_or(POOL, |(_, t)| t.translation);
    colour.ring(place, 1.0);
    if !f.new && g.finds[..at].iter().all(|o| o.word.id != word.id) {
        g.tally.reviewed += 1;
    }
    let seen = book.save.journey().and_then(|j| j.cards.get(&word.id)).map_or(0, |c| c.seen);
    let mark: Grade = grade(on.right, false, false, seen);
    book.save.journey_mut().learn(&word.id, mark, now());
    if on.right {
        g.combo += 1;
        g.tally.right += 1;
        g.tally.combo = g.tally.combo.max(g.combo);
        effects.write(Effect::Splash);
        effects.write(Effect::Right(g.combo - 1));
        // Every word brings its share of the harbour back.
        let share = g.tally.right as f32 / g.finds.len() as f32;
        colour.from = PLACE + Vec3::Y * 0.6;
        colour.want = colour.want.max(share.powf(0.9) * ALL * 0.62);
    } else {
        g.combo = 0;
        g.tally.wrong += 1;
        effects.write(Effect::Wrong);
    }
    for mut p in &mut people {
        p.mood = if on.right { Mood::Glad } else { Mood::Sorry };
        p.act = Some(if on.right { "cheer" } else { "think" });
        p.speaks = true;
    }
    for (p, mut c) in &mut dots {
        if p.0 == at {
            c.0 = if on.right { SEA } else { CORAL };
        }
    }
    let to = book.to();
    say.write(Say { lang: to, id: word.id.clone(), slow: false });
    old.iter().for_each(|e| commands.entity(e).despawn());
    let text = word.text();
    speech_bubble(&mut commands, &fonts, text.get(to), text.get(book.from()), Scene::Round);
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
    mut said: Local<Option<(usize, bool)>>,
) {
    let g = &mut *game;
    let Some(f) = g.finds.get(g.at) else { return };
    match g.step {
        Step::Meet => {
            if g.t > 0.5 && *said != Some((g.at, true)) {
                *said = Some((g.at, true));
                g.tally.met += 1;
                say.write(Say { lang: book.to(), id: f.word.id.clone(), slow: true });
                let text = f.word.text();
                speech_bubble(&mut commands, &fonts, text.get(book.to()), text.get(book.from()), Scene::Round);
                people.iter_mut().for_each(|mut p| (p.mood, p.speaks) = (Mood::Glad, true));
            }
            if g.t > 3.0 {
                old.iter().for_each(|e| commands.entity(e).despawn());
                (g.step, g.t) = (Step::Coming, 0.0);
            }
        }
        Step::Coming => {
            if g.t > 0.7 && *said != Some((g.at, false)) {
                *said = Some((g.at, false));
                g.tally.heard += 1;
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
        Step::Open if g.t > DRIFT && !book.save.settings.calm => {
            (g.step, g.t, g.combo) = (Step::Gone, 0.0, 0);
            g.tally.wrong += 1;
            let id = f.word.id.clone();
            book.save.journey_mut().learn(&id, Grade::Again, now());
            effects.write(Effect::Wrong);
            people.iter_mut().for_each(|mut p| p.mood = Mood::Wow);
        }
        Step::Open => {}
        Step::Taken(_, right) if g.t < if right { 1.9 } else { 2.9 } => {}
        Step::Gone if g.t < 2.9 => {}
        _ => {
            old.iter().for_each(|e| commands.entity(e).despawn());
            g.at += 1;
            (g.step, g.t) = (begins(&g.finds, g.at), 0.0);
            if g.at >= g.finds.len() {
                *said = None;
                next.set(Scene::Festival);
            }
        }
    }
}

fn festival(
    mut commands: Commands,
    fonts: Res<Fonts>,
    game: Res<Game>,
    mut book: ResMut<Book>,
    mut colour: ResMut<Colour>,
    mut gaze: ResMut<Gaze>,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
    paints: Res<Paints>,
    mut meshes: ResMut<Assets<Mesh>>,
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
    let tally = Tally { seconds: game.long as u32, ..game.tally.clone() };
    if tally.right + tally.wrong > 0 {
        book.save.started = true;
        book.save.finish_round(&tally, false, now());
        book.keep();
    }
    let colours = [CORAL, SUN, SEA, PAPER].map(|c| {
        let c = c.to_linear();
        let mesh = Cuboid::new(0.055, 0.008, 0.035).mesh().build();
        let count = mesh.count_vertices();
        meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[c.red, c.green, c.blue, 1.0]; count]))
    });
    let mut dice = Rng::new(11);
    let mut roll = |a: f32, b: f32| a + (b - a) * dice.below(1000) as f32 / 1000.0;
    for i in 0..90 {
        commands.spawn((
            Only(Scene::Festival),
            Confetti {
                speed: Vec3::new(roll(-1.6, 1.6), roll(3.2, 6.0), roll(-0.9, 1.4)),
                turn: Vec3::new(roll(-7.0, 7.0), roll(-7.0, 7.0), roll(-7.0, 7.0)),
                left: roll(3.0, 5.0),
            },
            Mesh3d(colours[i % 4].clone()),
            MeshMaterial3d(paints.alive.clone()),
            Transform::from_xyz(roll(-1.6, 1.6), roll(0.2, 0.8), roll(0.0, 1.4)),
        ));
    }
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
                let met: Vec<&'static Word> = game.finds.iter().filter(|f| f.new).map(|f| f.word).collect();
                let unit = a1().units.iter().rev().find(|u| u.words.iter().any(|w| met.contains(&w)));
                let unit = unit.unwrap_or(&a1().units[0]);
                p.spawn(label(unit.title.get(book.from()), &fonts.bold, 27.0, INK));
                let text = if met.is_empty() {
                    unit.story.get(book.from()).to_string()
                } else {
                    met.iter().map(|w| w.text().get(book.to()).to_string()).collect::<Vec<_>>().join("  \u{b7}  ")
                };
                p.spawn((label(text, &fonts.text, 17.0, QUIET), TextLayout::justify(Justify::Center)));
                if tally.right + tally.wrong > 0 {
                    p.spawn((
                        Text::new(format!("{} / {}", tally.right, tally.right + tally.wrong)),
                        font(&fonts.bold, 34.0),
                        TextColor(ui::SEA),
                    ));
                }
                big_button(p, &fonts, tr(&book, "again"), 1.7);
            });
        });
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
    keys: Res<ButtonInput<KeyCode>>,
    now: Res<State<Scene>>,
    mut next: ResMut<NextState<Scene>>,
    mut book: ResMut<Book>,
    mut asking: ResMut<Asking>,
    mut exit: MessageWriter<AppExit>,
) {
    if !(keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::BrowserBack)) {
        return;
    }
    match now.get() {
        Scene::Round => {
            // What was answered so far is kept.
            book.keep();
            next.set(Scene::Arrival);
        }
        Scene::Festival => next.set(Scene::Arrival),
        // Out of a question first.
        _ if matches!(*asking, Asking::Settings | Asking::Plan) => *asking = Asking::Nothing,
        _ if *asking == Asking::Learns => *asking = Asking::Speaks,
        _ if *asking == Asking::Speaks && book.save.started => *asking = Asking::Nothing,
        _ => _ = exit.write(AppExit::Success),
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
}
