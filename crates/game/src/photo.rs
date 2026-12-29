// SPDX-License-Identifier: Apache-2.0
//! How a talk ended, as a picture to keep. In a lovely one the player stands beside their new friend, when it went
//! fine somebody waves, and where something went oddly wrong the crab gets into the picture.

use crate::{
    args::Args,
    book::Book,
    camera::{Eye, Gaze, Lean, Shot},
    frame::{Exercise, GoOn, Only, Out, Running, Scene, Step, Turned, big_button, hop, lamps, tr},
    insets::Insets,
    labels,
    paint::Colour,
    person::{Cast, Mood, Person, joy, tall},
    stage::{Here, Nipper},
    talk::{Named, Spoken},
    things::{Flies, Toys},
    ui::{CORAL, Fonts, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, label},
    voice::Effect,
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    content::{Ending, Who},
    play::{Moment, Play, endings},
};

/// The last line has been said.
#[derive(Event, Clone, Copy, Debug)]
pub struct TakePicture(pub Ending);

#[derive(Resource)]
struct Photo {
    ending: Ending,
    t: f32,
    /// Seconds after which it was taken.
    taken: Option<f32>,
    posed: bool,
}

/// White for a moment, as the picture is taken.
#[derive(Component)]
struct Flash(f32);

/// Belongs to the picture, and is laid out anew when the window changes its size.
#[derive(Component)]
struct Paper;

/// The picture lands on the screen.
#[derive(Component)]
struct Lands(f32);

/// Gets into the picture from below.
#[derive(Component)]
struct Peeps {
    /// Seen from the eye, which always sways a little: so close to it she would sway out of the picture.
    home: Vec3,
    t: f32,
}

const EDGE: f32 = 12.0;
/// From the free top of the screen to the paper.
const TOP: [f32; 2] = [62.0, 50.0];
/// The same on a phone held sideways. The endings and the button stand beside the paper there, in a column of this width.
const LOW: f32 = 40.0;
const COLUMN: f32 = 225.0;
const BETWEEN: f32 = 16.0;

/// From the free top of the screen to the paper.
fn above(screen: Vec2) -> f32 {
    if labels::is_low(screen) { LOW } else { TOP[usize::from(screen.x > screen.y * 1.2)] }
}

/// The left edge of the window.
fn left(screen: Vec2, size: Vec2) -> f32 {
    if !labels::is_low(screen) {
        return (screen.x - size.x) / 2.0;
    }
    let all = EDGE + size.x + EDGE + BETWEEN + COLUMN;
    ((screen.x - all) / 2.0).max(0.0) + EDGE
}

pub struct PhotoPlugin;

impl Plugin for PhotoPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(begin)
            .add_observer(turned)
            .add_systems(Update, (take, go_on).chain().run_if(resource_exists::<Photo>))
            .add_systems(Update, (flash, lands, peeps))
            .add_systems(OnExit(Exercise::Talk), |mut commands: Commands, crabs: Query<Entity, With<Nipper>>| {
                commands.remove_resource::<Photo>();
                crabs.iter().for_each(|e| _ = commands.entity(e).insert(Visibility::Inherited));
            });
    }
}

/// How large the letters of the line below the picture are.
fn letters(line: &str) -> f32 {
    if line.chars().count() > 64 { 18.0 } else { 21.0 }
}

/// How high the last line and its meaning are on paper of this width, rather too much than too little.
fn lines(line: &str, meaning: &str, wide: f32) -> f32 {
    let rows = |text: &str, size: f32| (text.chars().count() as f32 * size * 0.56 / wide).ceil().max(1.0) * size * 1.25;
    rows(line, letters(line)) + rows(meaning, 15.0)
}

/// The last line of the talk and its meaning.
fn last(running: &Running, book: &Book) -> (String, String) {
    let Some(Moment::Talk(ask)) = running.play.as_ref().map(Play::now) else { return default() };
    let text = ask.step.text();
    (text.get(book.to()).into(), text.get(book.from()).into())
}

/// The window in the paper, in units of the interface: as high as line, endings and button leave room for. `bars` is what
/// a camera hole takes at the top, and a bar at the bottom, over which the button stands.
fn opening(screen: Vec2, bars: Vec2, (line, meaning): &(String, String)) -> Vec2 {
    let wide = screen.x > screen.y * 1.2;
    let rest = screen.y - bars.x - above(screen) - 2.0 * EDGE;
    if labels::is_low(screen) {
        let across = 400.0_f32.min(screen.x - 3.0 * EDGE - BETWEEN - COLUMN);
        // Off the bar of a phone that has one at its lower edge.
        let high = rest - 58.0 - lines(line, meaning, across - 16.0);
        return Vec2::new(across, high.max(150.0));
    }
    // Edges of the paper, the endings with their words, and the button.
    const BELOW: f32 = 206.0;
    let across = if wide { 520.0 } else { 322.0 };
    let high = rest - bars.y - BELOW - lines(line, meaning, across - 16.0);
    Vec2::new(across, high.clamp(if wide { 250.0 } else { 280.0 }, if wide { 420.0 } else { 520.0 }))
}

/// The window of the picture on the screen, from -1 to 1.
fn window(screen: Vec2, bars: Vec2, last: &(String, String)) -> Rect {
    let size = opening(screen, bars, last);
    let from = Vec2::new(left(screen, size), bars.x + above(screen) + EDGE);
    let at = |p: Vec2| Vec2::new(p.x / screen.x * 2.0 - 1.0, 1.0 - p.y / screen.y * 2.0);
    Rect::from_corners(at(from), at(from + size))
}

/// Everybody in the window: two side by side, or one with their hands.
fn compose(here: &Here, people: &[(bool, Who)], window: Rect, crab: bool, shape: f32) -> Shot {
    let mut part = window.inflate(-0.03);
    if crab {
        // She needs a corner.
        part.max.x -= window.width() * 0.24;
    }
    let (aside, low) = if people.len() > 1 { (0.34, 0.42) } else { (0.40, 0.42) };
    let all = people.iter().flat_map(|(second, who)| {
        let at = here.stand(*second, *who);
        let side = at.rotation * Vec3::X * aside;
        let feet = at.translation;
        [feet + side + Vec3::Y * tall(*who) * 0.8, feet - side + Vec3::Y * tall(*who) * 0.8]
            .into_iter()
            .chain([feet + Vec3::Y * (tall(*who) + 0.10), feet + Vec3::Y * tall(*who) * low])
    });
    here.shot("talk")[usize::from(shape > 1.2)].fit_in(&all.collect::<Vec<_>>(), shape, part)
}

fn screen(w: &Window, ui: &UiScale, insets: &Insets) -> (Vec2, Vec2) {
    let free = insets.units(w, ui.0);
    (w.size() / ui.0, Vec2::new(free.top, free.bottom))
}

fn in_picture(ending: Ending, running: &Running) -> Vec<(bool, Who)> {
    let roles = running.roles;
    let mut all = roles.all();
    if ending == Ending::Great && roles.second.is_none() {
        all.push((true, Who::You));
    }
    all
}

fn begin(
    on: On<TakePicture>,
    mut commands: Commands,
    running: Res<Running>,
    here: Res<Here>,
    book: Res<Book>,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cast: ResMut<Cast>,
    mut colour: ResMut<Colour>,
    mut gaze: ResMut<Gaze>,
    crabs: Query<Entity, With<Nipper>>,
    mut lines: Query<&mut Moves, With<Spoken>>,
    named: Query<(Entity, &Transform), With<Named>>,
    mut effects: MessageWriter<Effect>,
) {
    let Ok(w) = windows.single() else { return };
    let ending = on.0;
    let all = in_picture(ending, &running);
    cast.ask(running.roles.first, all.iter().find(|p| p.0).map(|p| p.1));
    let (screen, bars) = screen(w, &ui, &insets);
    let win = window(screen, bars, &last(&running, &book));
    gaze.want = exactly(compose(&here, &all, win, ending == Ending::Odd, running.shape), gaze.lean);
    // The place stands in it as it is.
    (colour.lamps_want, colour.dusk_want) = match ending {
        Ending::Great => (1.0, 0.62),
        Ending::Fine => (0.8, 0.40),
        Ending::Odd => (lamps(&book), 0.0),
    };
    effects.write(Effect::Bloom);
    // The line stands under the picture, and what it was about is not part of it.
    for mut m in &mut lines {
        (m.leaving, m.t) = (true, 0.0);
    }
    for (e, at) in &named {
        let to = Transform { scale: Vec3::splat(0.001), ..*at };
        commands.entity(e).remove::<Named>().insert(Flies { gone: true, long: 0.3, high: 0.1, ..Flies::new(*at, to) });
    }
    if ending == Ending::Odd {
        // There is only one of her.
        crabs.iter().for_each(|e| _ = commands.entity(e).insert(Visibility::Hidden));
    }
    commands.insert_resource(Photo { ending, t: 0.0, taken: None, posed: false });
}

/// Waits until everybody is there and stands well.
fn take(
    mut commands: Commands,
    time: Res<Time>,
    mut photo: ResMut<Photo>,
    running: Res<Running>,
    toys: Toys,
    book: Res<Book>,
    fonts: Res<Fonts>,
    gaze: Res<Gaze>,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    windows: Query<&Window, With<PrimaryWindow>>,
    here: Res<Here>,
    out: Query<Entity, With<Out>>,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
) {
    let p = &mut *photo;
    let before = p.t;
    p.t += time.delta_secs();
    let wanted = in_picture(p.ending, &running);
    if let Some(taken) = p.taken {
        // The picture is alive.
        let since = |t: f32| ((t - taken) / 3.4) as i32;
        if since(p.t) != since(before) {
            let again = match p.ending {
                Ending::Great => ["laugh", "nod"],
                Ending::Fine => ["wave", "nod"],
                Ending::Odd => ["shake-head", "laugh"],
            }[since(p.t) as usize % 2];
            people.iter_mut().for_each(|mut p| p.act = Some(again));
        }
        return;
    }
    let there = wanted.iter().all(|(s, who)| people.iter().any(|p| p.who == *who && p.second == *s && p.is_there()));
    if !p.posed && (there && p.t > 1.0 || p.t > 3.0) {
        (p.posed, p.t) = (true, 3.0);
        let two = people.iter().count() > 1;
        for mut q in &mut people {
            let (act, mood) = match p.ending {
                Ending::Great => (joy(q.second, two), Mood::Glad),
                Ending::Fine => ("wave", Mood::Glad),
                Ending::Odd => ("think", Mood::Wow),
            };
            (q.act, q.mood, q.look, q.speaks) = (Some(act), mood, None, false);
        }
    }
    // Hands are up by then.
    if !p.posed || p.t < 3.75 {
        return;
    }
    p.taken = Some(p.t);
    // The button to go on comes where the arrow is, and whoever pressed its edge would lose the whole talk.
    out.iter().for_each(|e| commands.entity(e).despawn());
    let Ok(w) = windows.single() else { return };
    let (screen, bars) = screen(w, &ui, &insets);
    effects.write(Effect::Pop);
    effects.write(Effect::Right(4));
    commands.spawn((
        Only(Scene::Round),
        Flash(0.0),
        BackgroundColor(PAPER),
        GlobalZIndex(8),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        Pickable::IGNORE,
    ));
    develop(
        &mut commands,
        (&fonts, &book, &running, &here),
        &toys,
        p.ending,
        seen(&gaze, running.shape),
        (screen, bars),
    );
}

/// The picture is made exactly like this, whatever turns the eye for the piece that is won.
fn exactly(shot: Shot, lean: [Lean; 2]) -> [Shot; 2] {
    lean.map(|l| l.before(shot))
}

/// From where the picture is seen in the end.
fn seen(gaze: &Gaze, shape: f32) -> Shot {
    let wide = usize::from(shape > 1.2);
    gaze.lean[wide].of(gaze.want[wide])
}

/// Where the crab peeps in, and how big: close to the lens, in the free corner, with both claws in the picture.
fn corner(shot: &Shot, win: Rect, shape: f32) -> Transform {
    const DEEP: f32 = 1.25;
    let at = |x: f32| shot.place(Vec2::new(win.min.x + win.width() * x, win.min.y + win.height() * 0.05), DEEP, shape);
    // She is about a metre wide, and gets half of the picture.
    Transform::from_translation(at(0.75))
        .with_rotation(Quat::from_rotation_y(shot.yaw - 0.25))
        .with_scale(Vec3::splat((at(0.0).distance(at(1.0)) * 0.5).min(0.29)))
}

/// The paper with the picture in it, seen from `shot`, and who peeps into it.
fn develop(
    commands: &mut Commands,
    (fonts, book, running, here): (&Fonts, &Book, &Running, &Here),
    toys: &Toys,
    ending: Ending,
    shot: Shot,
    (screen, bars): (Vec2, Vec2),
) {
    paper(commands, fonts, book, running, ending, screen, bars);
    if let Some((second, who)) = in_picture(ending, running).iter().find(|w| w.1 == Who::You) {
        // Nobody has seen themselves here before.
        let win = window(screen, bars, &last(running, book));
        let at = here.stand(*second, *who).translation + Vec3::Y * 0.6;
        let across = shot.sees(at, running.shape).map_or(win.center().x, |s| s.x);
        name_tag(commands, fonts, tr(book, "who.you"), Vec2::new(across, win.min.y), screen);
    }
    if ending == Ending::Odd {
        let win = window(screen, bars, &last(running, book));
        let there = corner(&shot, win, running.shape);
        let home = shot.turn().inverse() * (there.translation - shot.eye());
        let at = there.with_translation(there.translation - Vec3::Y * 0.5);
        toys.piece(commands, "crab", at).insert((Only(Scene::Round), Paper, Peeps { home, t: 0.0 }));
    }
}

/// A phone was turned, or somebody pulled at the window.
fn turned(
    _: On<Turned>,
    mut commands: Commands,
    photo: Option<Res<Photo>>,
    running: Res<Running>,
    (fonts, book, here): (Res<Fonts>, Res<Book>, Res<Here>),
    toys: Toys,
    mut gaze: ResMut<Gaze>,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    windows: Query<&Window, With<PrimaryWindow>>,
    old: Query<Entity, With<Paper>>,
) {
    let (Some(photo), Ok(w)) = (photo, windows.single()) else { return };
    let (screen, bars) = screen(w, &ui, &insets);
    let win = window(screen, bars, &last(&running, &book));
    let shot = compose(&here, &in_picture(photo.ending, &running), win, photo.ending == Ending::Odd, running.shape);
    gaze.want = exactly(shot, gaze.lean);
    if photo.taken.is_some() {
        old.iter().for_each(|e| commands.entity(e).try_despawn());
        develop(&mut commands, (&fonts, &book, &running, &here), &toys, photo.ending, shot, (screen, bars));
    }
}

/// A name at the lower edge of the picture, below whoever has it.
fn name_tag(commands: &mut Commands, fonts: &Fonts, name: &str, at: Vec2, screen: Vec2) {
    const WIDE: f32 = 120.0;
    let row = Node {
        position_type: PositionType::Absolute,
        left: px((at.x + 1.0) / 2.0 * screen.x - WIDE / 2.0),
        top: px((1.0 - at.y) / 2.0 * screen.y - 36.0),
        width: px(WIDE),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let tag = Node { padding: UiRect::axes(px(11), px(3)), border_radius: BorderRadius::all(px(12)), ..default() };
    commands.spawn((Only(Scene::Round), Paper, row, GlobalZIndex(6), Pickable::IGNORE)).with_children(|p| {
        p.spawn((BackgroundColor(SUN), tag, Pickable::IGNORE)).with_child(label(name, &fonts.bold, 15.0, INK));
    });
}

/// The paper around the picture with the last line on it, and which endings of this talk have been seen.
fn paper(
    commands: &mut Commands,
    fonts: &Fonts,
    book: &Book,
    running: &Running,
    ending: Ending,
    screen: Vec2,
    bars: Vec2,
) {
    let Some(play) = &running.play else { return };
    let (Moment::Talk(ask), Some((unit, talk))) = (play.now(), play.round().talk) else { return };
    let low = labels::is_low(screen);
    let size = opening(screen, bars, &last(running, book));
    let text = ask.step.text();
    let line = text.get(book.to());
    let (key, colour, ink) = match ending {
        Ending::Great => ("ending.great", SUN, INK),
        Ending::Fine => ("ending.fine", SEA, PAPER),
        Ending::Odd => ("ending.odd", CORAL, INK),
    };
    let all = book.save.journey().map_or(vec![], |j| endings(unit, talk, j));
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        padding: UiRect {
            top: px(bars.x + above(screen)),
            left: px(if low { left(screen, size) - EDGE } else { 0.0 }),
            ..default()
        },
        flex_direction: FlexDirection::Column,
        align_items: if low { AlignItems::Start } else { AlignItems::Center },
        ..default()
    };
    commands.spawn((Only(Scene::Round), Paper, whole, GlobalZIndex(5), Pickable::IGNORE)).with_children(|p| {
        p.spawn((
            Lands(0.0),
            UiTransform::default(),
            BorderColor::all(PAPER),
            // All around it is dark.
            Outline { width: px(1600), offset: px(0), color: INK.with_alpha(0.72) },
            Node {
                width: px(size.x + 2.0 * EDGE),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(EDGE)),
                border_radius: BorderRadius::all(px(20)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((Node { height: px(size.y), ..default() }, Pickable::IGNORE));
            p.spawn((
                BackgroundColor(PAPER),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::new(px(8), px(8), px(12), px(6)),
                    row_gap: px(4),
                    // No gap between the paper and its edge.
                    margin: UiRect::new(px(-1), px(-1), px(0), px(-1)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                let size = letters(line);
                p.spawn((label(crate::ui::whole(line), &fonts.bold, size, INK), TextLayout::justify(Justify::Center)));
                p.spawn((label(text.get(book.from()), &fonts.text, 15.0, QUIET), TextLayout::justify(Justify::Center)));
            });
            p.spawn((
                BackgroundColor(colour),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(-31),
                    align_self: AlignSelf::Center,
                    padding: UiRect::axes(px(20), px(8)),
                    border_radius: BorderRadius::all(px(22)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(label(tr(book, key), &fonts.bold, 21.0, ink));
        });
        if !low {
            endings_seen(p, fonts, book, &all, &ask.step.id, 330.0);
        }
    });
    if low {
        let beside = Node {
            position_type: PositionType::Absolute,
            left: px(left(screen, size) + size.x + EDGE + BETWEEN),
            width: px(COLUMN),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(6),
            ..default()
        };
        commands.spawn((Only(Scene::Round), Paper, beside, GlobalZIndex(6), Pickable::IGNORE)).with_children(|p| {
            endings_seen(p, fonts, book, &all, &ask.step.id, COLUMN - 14.0);
            p.spawn(Node { height: px(14), ..default() });
            big_button(p, fonts, tr(book, "go-on"), 1.3);
        });
        return;
    }
    let below = Node {
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::End,
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands
        .spawn((Only(Scene::Round), Paper, crate::ui::Free, below, GlobalZIndex(6), Pickable::IGNORE))
        .with_children(|p| {
            p.spawn((Node { margin: UiRect::bottom(px(26)), ..default() }, Pickable::IGNORE))
                .with_children(|p| big_button(p, fonts, tr(book, "go-on"), 1.3));
        });
}

/// The endings of a talk, `here` the one that was just reached, and how many of them have been seen.
fn endings_seen(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    book: &Book,
    all: &[(&str, Ending, bool)],
    here: &str,
    wide: f32,
) {
    let seen = all.iter().filter(|e| e.2).count();
    // The endings of this talk, and those that nobody has seen yet.
    let row = Node { margin: UiRect::top(px(18)), column_gap: px(10), align_items: AlignItems::Center, ..default() };
    p.spawn((row, Moves::up(0.8), crate::ui::unseen(), Pickable::IGNORE)).with_children(|p| {
        for (id, kind, seen) in all {
            let now = *id == here;
            let colour = match kind {
                Ending::Great => SUN,
                Ending::Fine => SEA,
                Ending::Odd => CORAL,
            };
            let big = if now { 24.0 } else { 16.0 };
            p.spawn((
                BackgroundColor(if *seen { colour } else { Color::NONE }),
                BorderColor::all(PAPER.with_alpha(if *seen { 1.0 } else { 0.55 })),
                Node {
                    width: px(big),
                    height: px(big),
                    border: UiRect::all(px(if *seen && !now { 0.0 } else { 2.5 })),
                    border_radius: BorderRadius::all(px(big / 2.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
    });
    let more = tr(book, "ending.more").replace("{n}", &all.len().to_string()).replace("{seen}", &seen.to_string());
    p.spawn((
        Node { margin: UiRect::top(px(9)), max_width: px(wide), ..default() },
        Moves::up(0.9),
        crate::ui::unseen(),
        Pickable::IGNORE,
    ))
    .with_child((label(more, &fonts.bold, 15.0, PAPER), TextLayout::justify(Justify::Center)));
}

/// On to the end of the round.
fn go_on(
    args: Res<Args>,
    photo: Res<Photo>,
    mut running: ResMut<Running>,
    keys: Res<ButtonInput<KeyCode>>,
    pressed: Query<&Tap, With<GoOn>>,
) {
    let Some(taken) = photo.taken else { return };
    let since = photo.t - taken;
    let yes = pressed.iter().any(|t| t.hit) || since > 1.0 && keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]);
    if running.step != Step::Told && (yes || args.auto && since > 6.0) {
        running.play.as_mut().map(|p| p.next(since));
        (running.step, running.t, running.stays) = (Step::Told, 0.0, 0.0);
    }
}

fn flash(mut commands: Commands, time: Res<Time>, mut all: Query<(Entity, &mut Flash, &mut BackgroundColor)>) {
    for (e, mut f, mut colour) in &mut all {
        f.0 += time.delta_secs() * 2.2;
        colour.0 = PAPER.with_alpha((1.0 - f.0).max(0.0).powi(2));
        if f.0 >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}

fn lands(time: Res<Time>, mut all: Query<(&mut Lands, &mut UiTransform)>) {
    for (mut l, mut shape) in &mut all {
        if l.0 >= 1.0 {
            continue;
        }
        l.0 = (l.0 + time.delta_secs() * 1.9).min(1.0);
        let k = 1.0 - crate::stage::spring(l.0);
        shape.scale = Vec2::splat(1.0 + 0.16 * k);
        shape.rotation = Rot2::radians(-0.09 * k);
    }
}

/// Up she comes, and hops for joy.
fn peeps(
    time: Res<Time>,
    eye: Single<&Transform, (With<Eye>, Without<Peeps>)>,
    mut all: Query<(&mut Peeps, &mut Transform)>,
) {
    for (mut p, mut place) in &mut all {
        p.t += time.delta_secs();
        let up = crate::stage::spring((p.t * 1.5).min(1.0));
        let hops = if p.t > 1.0 { hop((p.t * 1.1).fract() * 2.2) * 0.022 } else { 0.0 };
        place.translation = eye.transform_point(p.home) + Vec3::Y * (hops - 0.32 * (1.0 - up));
        place.rotation *= Quat::from_rotation_z((p.t * 5.0).cos() * 0.10 * time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_covers_no_words() {
        use falatide_core::{Lang, content::a1};
        let phone = Vec2::new(390.0, 845.0);
        // Without holes, an iPhone, and an Android phone with three buttons in its bar.
        for (screen, top, bar) in
            [(phone, 14.0, 0.0), (Vec2::new(1312.0, 820.0), 14.0, 0.0), (phone, 59.0, 34.0), (phone, 32.0, 48.0)]
        {
            let wide = usize::from(screen.x > screen.y);
            for step in a1().units.iter().flat_map(|u| &u.talk.steps).filter(|s| s.ending.is_some()) {
                for (to, from) in [(Lang::Pt, Lang::En), (Lang::Es, Lang::Br), (Lang::En, Lang::Es)] {
                    let last = (step.text().get(to).to_string(), step.text().get(from).to_string());
                    let size = opening(screen, Vec2::new(top, bar), &last);
                    // The dots and their words end here, and the button begins 90 above the edge or the bar.
                    let words = lines(&last.0, &last.1, size.x - 16.0);
                    let end = top + TOP[wide] + 2.0 * EDGE + size.y + 22.0 + words + 18.0 + 24.0 + 9.0 + 19.0;
                    assert!(end + 6.0 < screen.y - bar - 90.0, "{screen} {bar} {} {last:?}: {end}", step.id);
                }
            }
        }
    }

    #[test]
    fn a_phone_held_sideways_shows_every_word_of_an_ending() {
        use falatide_core::{Lang, content::a1};
        for wide in [693.0, 844.0, 867.0] {
            let screen = Vec2::new(wide, 390.0);
            for step in a1().units.iter().flat_map(|u| &u.talk.steps).filter(|s| s.ending.is_some()) {
                for (to, from) in [(Lang::Pt, Lang::En), (Lang::Es, Lang::Br), (Lang::En, Lang::Es)] {
                    let last = (step.text().get(to).to_string(), step.text().get(from).to_string());
                    let size = opening(screen, Vec2::ZERO, &last);
                    let end = LOW + 2.0 * EDGE + size.y + 22.0 + lines(&last.0, &last.1, size.x - 16.0);
                    assert!(end <= screen.y - 21.0 && size.y >= 150.0, "{wide} {}: {end} {size}", step.id);
                    let from = left(screen, size) - EDGE;
                    let to = from + size.x + 2.0 * EDGE + BETWEEN + COLUMN;
                    // Behind the camera hole of an iPhone there is nothing.
                    let hole = if wide == 844.0 { 59.0 } else { 0.0 };
                    assert!(from >= hole && to <= wide - hole, "{wide}: {from} to {to}");
                }
            }
        }
    }

    #[test]
    fn everybody_is_in_the_window() {
        let here = Here::at("harbour");
        for screen in
            [Vec2::new(390.0, 845.0), Vec2::new(390.0, 888.0), Vec2::new(1312.0, 820.0), Vec2::new(693.0, 390.0)]
        {
            let shape = screen.x / screen.y;
            let win = window(
                screen,
                Vec2::X * if screen.y < 400.0 { 0.0 } else { 30.0 },
                &("x".repeat(104), "x".repeat(104)),
            );
            assert!(win.min.x > -1.0 && win.max.y < 1.0 && win.height() > 0.5, "{win:?}");
            for people in [vec![(false, Who::Lia), (true, Who::You)], vec![(false, Who::Marta)]] {
                let shot = compose(&here, &people, win, false, shape);
                for (second, who) in people {
                    let at = here.spot(second).translation;
                    for y in [0.45, 0.8, 1.0] {
                        let seen = shot.sees(at + Vec3::Y * tall(who) * y, shape).unwrap();
                        assert!(win.contains(seen), "{who:?} {y}: {seen} {win:?}");
                    }
                }
            }
        }
    }

    /// Whatever piece turns the eye, everybody is in the picture, and the crab in its corner.
    #[test]
    fn a_piece_that_turns_the_eye_moves_nobody_out_of_the_picture() {
        let words = ("x".repeat(60), "x".repeat(60));
        for screen in [Vec2::new(390.0, 845.0), Vec2::new(611.0, 390.0), Vec2::new(1280.0, 800.0)] {
            let shape = screen.x / screen.y;
            let win = window(screen, Vec2::ZERO, &words);
            for place in crate::stage::PLACES {
                let here = Here::at(place);
                for piece in crate::pieces::of(place) {
                    for people in [vec![(false, Who::Lia), (true, Who::You)], vec![(false, Who::Marta)]] {
                        let crab = people.len() == 1;
                        let shot = compose(&here, &people, win, crab, shape);
                        let gaze = Gaze { want: exactly(shot, piece.leans), lean: piece.leans, ..default() };
                        let eye = seen(&gaze, shape);
                        for (second, who) in &people {
                            let head = here.stand(*second, *who).translation + Vec3::Y * (tall(*who) - 0.3);
                            assert!(win.contains(eye.sees(head, shape).unwrap()), "{screen} {place} {who:?}");
                        }
                        let home = corner(&eye, win, shape);
                        // The box around the model of the crab.
                        for (x, z) in [(-0.467, -0.238), (-0.467, 0.342), (0.396, -0.238), (0.396, 0.342)] {
                            let end = eye.sees(home.transform_point(Vec3::new(x, 0.449, z)), shape).unwrap();
                            assert!(win.contains(end), "{screen} {place}: {end} {win:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_crab_stays_in_her_corner_when_the_eye_sways() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, peeps);
        let eye = app.world_mut().spawn((Eye, Transform::default())).id();
        let home = Vec3::new(0.2, -0.1, -1.25);
        let crab = app.world_mut().spawn((Peeps { home, t: 1.0 }, Transform::default())).id();
        for sway in [-0.022, 0.0, 0.022] {
            let turn = Quat::from_rotation_y(0.4 + sway);
            let at = Transform::from_translation(Vec3::Y + turn * Vec3::Z * 3.0).with_rotation(turn);
            *app.world_mut().get_mut::<Transform>(eye).unwrap() = at;
            app.update();
            let seen = turn.inverse() * (app.world().get::<Transform>(crab).unwrap().translation - at.translation);
            assert!(seen.distance(home) < 0.03, "{sway}: {seen}");
        }
    }
}
