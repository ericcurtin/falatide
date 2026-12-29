// SPDX-License-Identifier: Apache-2.0
//! The wall with the badges: six tiles for each language learned, which are one picture of the bay, and a badge of its own
//! for each of the two courses that only teach what is different. A new one is set into the wall before the player's eyes.

use crate::{
    args::Args,
    arrival::Asking,
    book::Book,
    frame::{GoOn, Only, Scene, big_button, paper_button, tr},
    glazed::{self, Glaze, Glazed, State, Turn},
    insets::Insets,
    labels,
    ui::{self, Fonts, Free, INK, Moves, PAPER, Tap, label},
    voice::Effect,
    warm::{Calm, Lifted, Shaders},
};
use bevy::{input::keyboard::Key, prelude::*, ui::UiScale, window::PrimaryWindow};
use chrono::Datelike;
use falatide_core::{Direction, Lang, badges::Badge, level::Level, plan};

/// What the wall shows at a time: the tiles of a language, or the badge of a course that has no level.
fn shelf(badge: Badge) -> Badge {
    match badge {
        Badge::Level(to, _) => Badge::Level(to, Level::A1),
        between => between,
    }
}

/// What can be won from the language spoken, and all that was begun or won besides.
fn shelves(book: &Book) -> Vec<Badge> {
    let begun =
        |d: &Direction| book.save.journeys.get(&d.key()).is_some_and(|j| !j.stages.is_empty() || !j.passed.is_empty());
    let near = Direction::all().filter(|d| d.from() == book.from());
    let all = near.chain(Direction::all().filter(begun)).map(|d| Badge::of(d, Level::A1));
    let mut out = Vec::new();
    for s in all.chain(book.save.badges_won().into_iter().map(|b| shelf(b.0))) {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

/// Leads to the wall, and from there back to a scene. One that is new is set into it first.
#[derive(Event, Clone, Copy, Debug)]
pub struct Visit(pub Scene);

#[derive(Resource, Debug)]
struct Wall {
    shelf: Badge,
    back: Scene,
    /// What a badge stands for lies over the wall.
    sheet: bool,
    /// The badge that is being set into the wall, and for how many seconds.
    new: Option<(Badge, f32)>,
    /// Whether all of it can be drawn. Nothing moves before that.
    calm: Calm,
    drawn: bool,
    waited: f32,
}

impl Wall {
    /// What the new one is, and since when, is told only once it is in its place, however slow the pictures are.
    fn is_told(&self) -> bool {
        self.new.is_none_or(|(_, t)| t >= TOLD)
    }

    /// Lets something come after so many seconds if there is a new one. Before that it only keeps its room.
    fn tell(&self, mut what: EntityCommands, wait: f32) {
        match self.new {
            None => {}
            Some(_) if self.is_told() => _ = what.insert((Moves::up(wait), ui::unseen())),
            Some(_) => _ = what.insert((Later(wait), Visibility::Hidden)),
        }
    }
}

#[derive(Component)]
struct Page;

/// The new one, on its way into the wall.
#[derive(Component)]
struct Comes;

/// Comes so many seconds after the new one is in its place.
#[derive(Component)]
struct Later(f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum Choice {
    Shelf(Badge),
    /// What a badge stands for.
    Sheet,
    Close,
}

pub struct WallPlugin;

impl Plugin for WallPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Warm>()
            .add_observer(visit)
            .add_systems(Update, early.run_if(in_state(Scene::Arrival).or_else(in_state(Scene::Festival))))
            .add_systems(Update, greet.run_if(in_state(Scene::Arrival)).run_if(resource_exists::<Lifted>))
            .add_systems(
                Update,
                (choose, fill, draws, comes, tell)
                    .chain()
                    .run_if(in_state(Scene::Wall))
                    .run_if(resource_exists::<Wall>),
            );
    }
}

fn visit(
    on: On<Visit>,
    mut commands: Commands,
    (book, args): (Res<Book>, Res<Args>),
    mut next: ResMut<NextState<Scene>>,
) {
    // On the command line one can be looked at that nobody has won.
    let sample = (args.page.as_deref() == Some("badge")).then(|| Badge::of(book.direction(), Level::A1));
    let new = book.save.badge_to_show().map(|b| b.0).or(sample).map(|b| (b, 0.0));
    let shelf = new.map_or_else(|| shelf(Badge::of(book.direction(), Level::A1)), |(b, _)| shelf(b));
    commands.insert_resource(Wall {
        shelf,
        back: on.0,
        sheet: args.page.as_deref() == Some("sheet"),
        new,
        calm: Calm::default(),
        drawn: false,
        waited: 0.0,
    });
    next.set(Scene::Wall);
}

/// All that the page of a new badge needs, as small as a dot: so its pictures and its light programs are there before it comes.
#[derive(Component)]
struct Early;

/// Whether all of it was drawn as a dot, so that the page has nothing to wait for.
#[derive(Resource, Default)]
struct Warm(bool);

fn early(
    mut commands: Commands,
    (book, time, server): (Res<Book>, Res<Time>, Res<AssetServer>),
    at: Res<bevy::prelude::State<Scene>>,
    old: Query<&Children, With<Early>>,
    (shaders, glazes): (Res<Shaders>, Option<Res<Assets<Glaze>>>),
    parts: Query<&MaterialNode<Glaze>>,
    mut warm: ResMut<Warm>,
    mut calm: Local<Calm>,
) {
    if let Some(dots) = old.iter().next() {
        let there = |e: Entity| parts.get(e).ok().zip(glazes.as_ref()).and_then(|(m, all)| all.get(&m.0));
        let all = dots.iter().all(|e| there(e).is_some_and(|g| g.is_there(&server)));
        warm.0 |= calm.after(time.delta_secs(), all, &shaders);
        return;
    }
    (warm.0, *calm) = (false, Calm::default());
    let Some((badge, _)) = book.save.badge_to_show() else { return };
    let dot = Node { position_type: PositionType::Absolute, ..default() };
    commands.spawn((Early, Only(*at.get()), GlobalZIndex(-9), dot, Pickable::IGNORE)).with_children(|p| match badge {
        Badge::Level(to, level) => {
            p.spawn(glazed::wall(to, [State::Ahead; 6], 1.0));
            p.spawn(glazed::tile(level, 1.0));
        }
        Badge::Between(_) => {
            [State::Ahead, State::Won].into_iter().for_each(|s| _ = p.spawn(glazed::plate(badge.to(), s, 1.0)));
        }
    });
}

/// Who won one without seeing it, such as before there was a wall, sees it right after the start.
fn greet(
    mut commands: Commands,
    book: Res<Book>,
    asking: Res<Asking>,
    warm: Res<Warm>,
    mut waited: Local<f32>,
    time: Res<Time>,
) {
    /// The title is read first.
    const SOON: f32 = 1.4;
    /// Where something is missing nobody waits for it.
    const LATE: f32 = 4.0;
    let due = *asking == Asking::Nothing && book.save.badge_to_show().is_some();
    *waited = if due { *waited + time.delta_secs() } else { 0.0 };
    if *waited > if warm.0 { SOON } else { LATE } {
        *waited = 0.0;
        commands.trigger(Visit(Scene::Arrival));
    }
}

/// When the new one is large, when it goes to its place, and when it is there, in seconds.
const LARGE: f32 = 0.7;
const GOES: f32 = 2.5;
const LANDS: f32 = 3.2;
/// It is pressed twice, and then the words come.
const AGAIN: f32 = 3.45;
const TOLD: f32 = 3.8;

fn choose(
    (choices, large): (Query<(&Tap, &Choice)>, Query<&Tap, With<GoOn>>),
    windows: Query<&Window, With<PrimaryWindow>>,
    (mouse, touches): (Res<ButtonInput<MouseButton>>, Res<Touches>),
    (keys, named): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<Key>>),
    (time, args): (Res<Time>, Res<Args>),
    book: Res<Book>,
    mut wall: ResMut<Wall>,
    mut next: ResMut<NextState<Scene>>,
    mut effects: MessageWriter<Effect>,
    mut waited: Local<f32>,
) {
    *waited = if wall.is_added() { 0.0 } else { *waited + time.delta_secs() };
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]);
    let out = named.just_pressed(Key::Escape) || named.just_pressed(Key::BrowserBack);
    if let Some((_, t)) = wall.new.filter(|n| n.1 < TOLD) {
        // Whoever touches anything has seen enough, and still sees it come to its place.
        let touched = windows.iter().any(|w| ui::press(w, &mouse, &touches).is_some());
        if (touched || enter || out) && t > 0.2 && t < GOES {
            wall.new.iter_mut().for_each(|n| n.1 = GOES);
        }
        return;
    }
    let all = shelves(&book);
    let at = all.iter().position(|s| *s == wall.shelf).unwrap_or(0);
    let side = |n: Option<usize>| {
        n.and_then(|n| all.get(n)).map(|s| Choice::Shelf(*s)).filter(|_| wall.new.is_none() && !wall.sheet)
    };
    let by_key = match () {
        () if out || enter || args.auto && args.hands.is_none() && *waited > 9.0 => Some(Choice::Close),
        // The large button below a new badge.
        () if large.iter().any(|t| t.hit) => Some(Choice::Close),
        () if keys.just_pressed(KeyCode::ArrowRight) => side(Some(at + 1)),
        () if keys.just_pressed(KeyCode::ArrowLeft) => side(at.checked_sub(1)),
        () => None,
    };
    let Some(choice) = by_key.or_else(|| choices.iter().find(|c| c.0.hit).map(|c| *c.1)) else { return };
    effects.write(Effect::Tap);
    match choice {
        Choice::Shelf(shelf) => wall.shelf = shelf,
        Choice::Sheet => wall.sheet = true,
        Choice::Close if wall.sheet => wall.sheet = false,
        Choice::Close => {
            wall.new = None;
            next.set(wall.back);
        }
    }
}

/// What stands beside the wall or below it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Words {
    /// That a new one is won, and else when those on the wall were.
    head: String,
    /// What the open ones are, once for all of them, so that no label lies on the drawings.
    open: String,
    /// What the badge stands for. All of it is on a sheet of its own.
    what: &'static str,
    others: Vec<Badge>,
}

/// Letters of the head and of all else, and how large a tile of another language is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Style {
    head: f32,
    text: f32,
    small: f32,
}

impl Style {
    /// A large window has the usual size for reading.
    fn of(room: Vec2) -> Self {
        if room.min_element() >= 600.0 {
            Style { head: 25.0, text: 19.0, small: 88.0 }
        } else {
            Style { head: 18.0, text: 15.0, small: 60.0 }
        }
    }
}

impl Words {
    fn of(book: &Book, wall: &Wall) -> Self {
        let won = book.save.badges_won();
        let own = won.iter().filter(|(b, _)| shelf(*b) == wall.shelf);
        let Some((new, _)) = wall.new else {
            let dates = own.map(|(b, w)| match b {
                Badge::Level(_, level) => format!("{level:?} \u{b7} {}", date(book, w.day)),
                Badge::Between(_) => date(book, w.day),
            });
            let dates: Vec<String> = dates.collect();
            // Two in a row.
            let head = dates.chunks(2).map(|c| c.join("   ")).collect::<Vec<_>>().join("\n");
            let others = shelves(book).into_iter().filter(|s| *s != wall.shelf).collect();
            let head_is_empty = head.is_empty();
            return Words {
                head,
                open: open(book, wall.shelf),
                what: if head_is_empty { "" } else { tr(book, "exam.note") },
                others,
            };
        };
        let told = match new {
            Badge::Level(_, level) => tr(book, "badge.won").replace("{level}", &format!("{level:?}")),
            Badge::Between(_) => tr(book, "badge.knot.won").into(),
        };
        let head = told.replace("{lang}", tr(book, &format!("lang.{}", new.to().key())));
        Words { head, open: String::new(), what: tr(book, stands_for(wall.shelf, true)), others: vec![] }
    }

    /// Of the head. Many dates are smaller.
    fn letters(&self, style: Style) -> f32 {
        if self.head.contains('\n') { style.text } else { style.head }
    }

    /// How high all of it is, with so much room for each line, and the gaps between.
    fn high(&self, wide: f32, gap: f32, style: Style) -> f32 {
        let rows = |text: &str, size: f32| -> f32 {
            let rows =
                text.lines().map(|l| (labels::long(l, size) * 1.06 / (wide - 16.0)).ceil().max(1.0)).sum::<f32>();
            if text.is_empty() { 0.0 } else { rows * size * 1.2 + gap }
        };
        let texts = rows(&self.head, self.letters(style)) + rows(&self.open, style.text) + rows(self.what, style.text);
        texts + if self.others.is_empty() { 64.0 } else { style.small + 3.0 + 2.4 * style.text + gap + 48.0 }
    }
}

/// What was tested for a badge. In the courses between the two kinds of Portuguese that is less.
fn stands_for(badge: Badge, won: bool) -> &'static str {
    match (badge, won) {
        (Badge::Between(_), true) => "badge.what.between",
        (Badge::Between(_), false) => "badge.ahead.between",
        (_, true) => "badge.what",
        (_, false) => "badge.ahead.what",
    }
}

/// The levels that are not won yet, those with a course and those without one, each kind once.
fn open(book: &Book, shelf: Badge) -> String {
    let Badge::Level(to, _) = shelf else { return String::new() };
    let say = |there: bool| {
        let all = Level::ALL.into_iter().filter(|l| l.has_course() == there);
        let all: Vec<Level> = all.filter(|l| book.save.badge(Badge::Level(to, *l)).is_none()).collect();
        let names = match all.as_slice() {
            [] => return None,
            [one] => format!("{one:?}"),
            [first, .., last] => format!("{first:?}\u{2013}{last:?}"),
        };
        Some(format!("{names}: {}", tr(book, if there { "badge.ahead" } else { "badge.none" })))
    };
    [say(true), say(false)].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ")
}

/// How the wall fits a screen: whether the words stand beside the tiles, how large these are, and how wide the words may be.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sizes {
    beside: bool,
    tile: f32,
    words: f32,
    gap: f32,
    style: Style,
}

const EDGE: f32 = 12.0;
impl Sizes {
    fn of(screen: Vec2, free: Insets, words: &Words) -> Self {
        let room = screen - Vec2::new(free.left + free.right, free.top + free.bottom) - 2.0 * EDGE;
        let beside = screen.x > screen.y * 1.2;
        let gap = if room.y < 700.0 { 7.0 } else { 16.0 };
        let style = Style::of(room);
        // The name hangs a little below the frame.
        let (across, above) = (glazed::WALL.x, glazed::WALL.y);
        if beside {
            let tile = ((room.y - 14.0) / above)
                .min((room.x - if style.text > 15.0 { 420.0 } else { 290.0 }) / across)
                .min(200.0)
                .floor();
            let words = (room.x - across * tile - 30.0).min(if style.text > 15.0 { 520.0 } else { 420.0 });
            return Sizes { beside, tile, words, gap, style };
        }
        let wide = room.x.min(if style.text > 15.0 { 560.0 } else { 420.0 });
        let tile = ((room.y - words.high(wide, gap, style) - 14.0 - gap) / above)
            .min(room.x * 0.8 / across)
            .min(190.0)
            .floor();
        Sizes { beside, tile, words: wide, gap, style }
    }
}

/// The ground of the wall.
const PLASTER: Color = Color::srgb(0.93, 0.90, 0.84);
/// Such as "29 Dec 2026".
fn date(book: &Book, day: i64) -> String {
    let Some(at) = i32::try_from(day).ok().and_then(chrono::NaiveDate::from_epoch_days) else { return String::new() };
    let month = tr(book, "badge.months").split(' ').nth(at.month0() as usize).unwrap_or_default();
    format!("{} {month} {}", at.day(), at.year())
}

fn fill(
    mut commands: Commands,
    (fonts, book): (Res<Fonts>, Res<Book>),
    wall: Res<Wall>,
    pages: Query<Entity, With<Page>>,
    (windows, ui, insets): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>, Res<Insets>),
    mut had: Local<Option<(Vec2, Insets, Badge, bool)>>,
) {
    let Ok(w) = windows.single() else { return };
    let (screen, free) = (w.size() / ui.0, insets.units(w, ui.0));
    let has = Some((screen, free, wall.shelf, wall.sheet));
    if !pages.is_empty() && *had == has {
        return;
    }
    *had = has;
    pages.iter().for_each(|e| commands.entity(e).despawn());
    if wall.sheet {
        sheet(&mut commands, &fonts, &book, wall.shelf, screen, free);
    } else {
        lay(&mut commands, &fonts, &book, &wall, screen, free);
    }
}

fn column(row_gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(row_gap), ..default() }
}

/// Lays the wall out.
fn lay(commands: &mut Commands, fonts: &Fonts, book: &Book, wall: &Wall, screen: Vec2, free: Insets) {
    let words = Words::of(book, wall);
    let sizes = Sizes::of(screen, free, &words);
    let page = Node {
        width: percent(100),
        height: percent(100),
        flex_direction: if sizes.beside { FlexDirection::Row } else { FlexDirection::Column },
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(30),
        row_gap: px(sizes.gap),
        ..default()
    };
    commands.spawn((Page, Only(Scene::Wall), Free, page, BackgroundColor(PLASTER))).with_children(|p| {
        p.spawn((column(0.0), Pickable::IGNORE)).with_children(|p| {
            match wall.shelf {
                Badge::Level(to, _) => tiles(p, book, to, wall, sizes.tile),
                Badge::Between(_) => knot(p, book, wall, sizes.tile * 2.0),
            }
            plate(p, fonts, wall.shelf, sizes.tile);
        });
        let own = Node { width: px(sizes.words), ..column(sizes.gap) };
        p.spawn((own, Pickable::IGNORE)).with_children(|p| {
            let middle = || TextLayout::justify(Justify::Center);
            let room = || Node { padding: UiRect::axes(px(8), px(0)), ..default() };
            let style = sizes.style;
            if !words.head.is_empty() {
                let head = label(ui::whole(&words.head), &fonts.bold, words.letters(style), INK);
                wall.tell(p.spawn((head, middle(), room())), 0.1);
            }
            if !words.open.is_empty() {
                p.spawn((label(words.open.as_str(), &fonts.text, style.text, INK), middle(), room()));
            }
            if !words.others.is_empty() {
                let row = Node { column_gap: px(12), justify_content: JustifyContent::Center, ..default() };
                let size = ((sizes.words + 12.0) / words.others.len() as f32 - 16.0).min(style.small).floor();
                p.spawn((row, Pickable::IGNORE))
                    .with_children(|p| words.others.iter().for_each(|s| other(p, fonts, book, *s, size, style.text)));
            }
            if !words.what.is_empty() {
                wall.tell(p.spawn((label(words.what, &fonts.text, style.text, INK), middle(), room())), 0.6);
            }
            if wall.new.is_some() {
                let mut button = p.spawn((column(0.0), UiTransform::default(), Pickable::IGNORE));
                button.with_children(|p| big_button(p, fonts, tr(book, "go-on"), 0.0));
                wall.tell(button, 1.0);
            } else {
                p.spawn((Node { column_gap: px(10), ..default() }, Pickable::IGNORE)).with_children(|p| {
                    pill(p, fonts, tr(book, "badge.about"), Choice::Sheet, style);
                    pill(p, fonts, tr(book, "close"), Choice::Close, style);
                });
            }
        });
    });
}

/// The name of the language, on the lower edge of the frame.
fn plate(p: &mut ChildSpawnerCommands, fonts: &Fonts, shelf: Badge, tile: f32) {
    let name = shelf.to().name();
    let room = tile * glazed::WALL.x - 20.0;
    let size = [21.0, 18.0, 17.0].into_iter().find(|s| labels::long(name, *s) <= room).unwrap_or(15.0);
    let node = Node {
        // Only on the frame, for the level stands at the lower edge of its tile.
        margin: UiRect::top(px(if matches!(shelf, Badge::Level(..)) { 1.0 - tile * glazed::EDGE } else { -size })),
        padding: UiRect::axes(px(8), px(1)),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(4)),
        ..default()
    };
    let edge = BorderColor::all(glazed::frame(shelf.to()));
    p.spawn((node, BackgroundColor(PAPER), edge, ZIndex(2), Pickable::IGNORE))
        .with_child((label(name, &fonts.bold, size, INK), TextLayout::no_wrap()));
}

/// The wall of another language, small, with the highest level that is won there. It leads to it.
fn other(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, own: Badge, size: f32, letters: f32) {
    let won = book.save.badges_won().into_iter().rev().map(|b| b.0).find(|b| shelf(*b) == own);
    let name = match own {
        Badge::Level(Lang::Br, _) => "Brasil",
        Badge::Level(Lang::Pt, _) => "Portugal",
        Badge::Level(to, _) => to.name(),
        Badge::Between(_) => tr(book, "badge.knot"),
    };
    let node = Node { width: px(size + 4.0), ..column(3.0) };
    p.spawn((Choice::Shelf(own), Tap::default(), UiTransform::default(), node)).with_children(|p| {
        match (own, won) {
            (Badge::Level(to, _), Some(Badge::Level(_, level))) => {
                _ = p.spawn(glazed::small(to, level, State::Won, size))
            }
            (Badge::Level(to, level), _) => _ = p.spawn(glazed::small(to, level, State::Ahead, size)),
            (Badge::Between(d), won) => {
                let state = if won.is_some() { State::Won } else { State::Ahead };
                // Its room to turn is part of it.
                p.spawn(glazed::plate(d.to(), state, size * size / glazed::around(size).x));
            }
        }
        p.spawn((label(name, &fonts.bold, letters, INK), TextLayout::justify(Justify::Center)));
    });
}

fn pill(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, choice: Choice, style: Style) {
    let node = Node {
        min_height: px(48),
        padding: UiRect::axes(px(18), px(6)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(24)),
        ..default()
    };
    p.spawn((choice, Tap::default(), UiTransform::default(), paper_button(PAPER), node)).with_child(label(
        text,
        &fonts.bold,
        if style.text > 15.0 { 18.0 } else { 15.0 },
        INK,
    ));
}

/// What helps besides, and how the hours that were played stand to those that courses count for the level.
fn hours(book: &Book, shelf: Badge) -> Option<String> {
    /// Who came with the language and went straight to the exam did not learn it here.
    const FEW: u32 = 10;
    let Badge::Level(to, level) = shelf else { return None };
    let won = book.save.badge(shelf)?;
    let done = plan::hours_done(&book.save) as u32;
    let usual = plan::hours(level, Direction::new(won.from, to)?)?;
    if done < FEW {
        return Some(tr(book, "badge.hours.few").into());
    }
    Some(tr(book, "badge.hours").replace("{n}", &done.to_string()).replace("{m}", &usual.to_string()))
}

/// What a badge stands for, what it does not, and what helps besides.
fn sheet(commands: &mut Commands, fonts: &Fonts, book: &Book, shelf: Badge, screen: Vec2, free: Insets) {
    let room = screen - Vec2::new(free.left + free.right, free.top + free.bottom) - 2.0 * EDGE;
    let style = Style::of(room);
    let wide = room.x.min(match screen.x > screen.y * 1.2 {
        true => 700.0,
        false if style.text > 15.0 => 560.0,
        false => 366.0,
    });
    let page =
        Node { width: percent(100), height: percent(100), justify_content: JustifyContent::Center, ..column(12.0) };
    let card = Node {
        width: px(wide),
        flex_direction: FlexDirection::Column,
        row_gap: px(10),
        padding: UiRect::axes(px(20), px(16)),
        border_radius: BorderRadius::all(px(24)),
        ..default()
    };
    commands.spawn((Page, Only(Scene::Wall), Free, page, BackgroundColor(PLASTER))).with_children(|p| {
        p.spawn((ui::paper(PAPER), card)).with_children(|p| {
            p.spawn(label(tr(book, "badge.about"), &fonts.bold, 21.0, INK));
            for text in [stands_for(shelf, book.save.badge(shelf).is_some()), "badge.person"]
                .map(|key| tr(book, key).to_string())
                .into_iter()
                .chain(hours(book, shelf))
            {
                p.spawn(label(text, &fonts.text, style.text, INK));
            }
        });
        pill(p, fonts, tr(book, "close"), Choice::Close, style);
    });
}

/// The six tiles are one picture. The new one has a slot in it, over the drawing of what was still ahead.
fn tiles(p: &mut ChildSpawnerCommands, book: &Book, to: Lang, wall: &Wall, size: f32) {
    let new = wall.new.map(|(b, _)| b);
    let is_new = |level| new == Some(Badge::Level(to, level));
    let has = |level| book.save.badge(Badge::Level(to, level)).is_some() && !is_new(level);
    let states = Level::ALL.map(|level| match level.has_course() {
        _ if has(level) => State::Won,
        true => State::Ahead,
        false => State::None,
    });
    p.spawn(glazed::wall(to, states, size)).with_children(|p| {
        Level::ALL.into_iter().filter(|l| has(*l)).for_each(|l| _ = p.spawn(glazed::tile(l, size)));
        for level in Level::ALL.into_iter().filter(|l| is_new(*l)) {
            let at = glazed::spot(level) * size;
            let slot = Node { left: px(at.x), top: px(at.y), ..inside(Vec2::splat(size)) };
            p.spawn((slot, Pickable::IGNORE)).with_children(|p| {
                let mut tile = p.spawn(glazed::tile(level, size));
                tile.insert(centred(size));
                comes_in(tile, wall);
            });
        }
    });
}

fn inside(size: Vec2) -> Node {
    Node { position_type: PositionType::Absolute, width: px(size.x), height: px(size.y), ..default() }
}

/// In the middle of its slot, for it is larger by the room that it needs to turn.
fn centred(size: f32) -> Node {
    let all = glazed::around(size);
    let side = px((size - all.x) / 2.0);
    Node { left: side, top: side, ..inside(all) }
}

/// The new one flies over everything until it is told what it is.
fn comes_in(mut what: EntityCommands, wall: &Wall) {
    what.insert((Comes, ui::unseen()));
    if !wall.is_told() {
        what.insert(GlobalZIndex(5));
    }
}

/// The badge of a course that only teaches what is different: one large plate.
fn knot(p: &mut ChildSpawnerCommands, book: &Book, wall: &Wall, size: f32) {
    let to = wall.shelf.to();
    let won = book.save.badge(wall.shelf).is_some() && wall.new.is_none();
    let slot = Node { width: px(size), height: px(size), ..default() };
    p.spawn((slot, Pickable::IGNORE)).with_children(|p| {
        p.spawn(glazed::plate(to, if won { State::Won } else { State::Ahead }, size)).insert(centred(size));
        if wall.new.is_some() {
            let mut plate = p.spawn(glazed::plate(to, State::Won, size));
            plate.insert(centred(size));
            comes_in(plate, wall);
        }
    });
}

/// Lies over the wall until all of it can be drawn.
#[derive(Component)]
struct Cover;

/// Pictures and light programs come beside the game, on a slow phone a second later. The wall comes to light with all of it.
fn draws(
    mut commands: Commands,
    time: Res<Time>,
    server: Res<AssetServer>,
    (shaders, glazes, warm): (Res<Shaders>, Option<Res<Assets<Glaze>>>, Res<Warm>),
    parts: Query<Option<&MaterialNode<Glaze>>, With<Glazed>>,
    mut wall: ResMut<Wall>,
    mut covers: Query<(Entity, &mut BackgroundColor), With<Cover>>,
) {
    /// Where a picture is missing nobody waits for it for long.
    const MOST: f32 = 4.0;
    let wall = wall.bypass_change_detection();
    if !wall.drawn {
        let there = |m: Option<&MaterialNode<Glaze>>| {
            m.zip(glazes.as_ref()).and_then(|(m, all)| all.get(&m.0)).is_some_and(|g| g.is_there(&server))
        };
        let seconds = time.delta_secs();
        wall.waited += seconds.min(0.25);
        let all = !parts.is_empty() && parts.iter().all(there);
        wall.drawn = all && warm.0 || wall.calm.after(seconds, all, &shaders) || wall.waited > MOST || wall.sheet;
        if covers.is_empty() {
            let all =
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
            commands.spawn((
                Cover,
                Only(Scene::Wall),
                BackgroundColor(PLASTER),
                GlobalZIndex(6),
                all,
                Pickable::IGNORE,
            ));
        }
        return;
    }
    for (e, mut c) in &mut covers {
        let left = c.0.alpha() - time.delta_secs().min(0.1) * 3.5;
        if left > 0.0 {
            c.0.set_alpha(left);
        } else {
            commands.entity(e).try_despawn();
        }
    }
}

/// It is in its place: what is said about it comes now.
fn tell(
    mut commands: Commands,
    mut book: ResMut<Book>,
    wall: Res<Wall>,
    later: Query<(Entity, &Later)>,
    high: Query<Entity, (With<Comes>, With<GlobalZIndex>)>,
) {
    if !wall.is_told() {
        return;
    }
    for (e, wait) in &later {
        commands.entity(e).remove::<Later>().insert((Moves::up(wait.0), ui::unseen(), Visibility::Inherited));
    }
    high.iter().for_each(|e| _ = commands.entity(e).remove::<GlobalZIndex>());
    // Now it was seen, also by those who leave the game here.
    if let Some((new, _)) = wall.new.filter(|(b, _)| book.save.badge(*b).is_some_and(|w| !w.shown)) {
        book.save.badge_shown(new);
        book.keep();
    }
}

/// From the middle of the screen to its place in the wall.
fn comes(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut wall: ResMut<Wall>,
    slots: Query<(&UiGlobalTransform, &ComputedNode)>,
    mut new: Query<(&ChildOf, &mut UiTransform, &mut Turn), With<Comes>>,
    mut effects: MessageWriter<Effect>,
) {
    if !wall.drawn {
        return;
    }
    let (Ok(w), Some((_, t))) = (windows.single(), &mut wall.bypass_change_detection().new) else { return };
    let before = *t;
    *t += time.delta_secs().min(0.25);
    let at = *t;
    if before == 0.0 {
        effects.write(Effect::Bloom);
    }
    // Both taps are in it, and the first one comes a moment after its beginning.
    const EARLY: f32 = 0.03;
    if before < LANDS - EARLY && at >= LANDS - EARLY {
        effects.write(Effect::Tile);
    }
    for (slot, mut place, mut turn) in &mut new {
        let Ok((there, node)) = slots.get(slot.parent()) else { continue };
        let k = node.inverse_scale_factor();
        let size = node.size().x * k;
        let screen = w.physical_size().as_vec2() * k;
        let off = screen / 2.0 - there.translation * k;
        let (moved, scale) = on_its_way(at, screen.min_element() * 0.62 / size.max(1.0));
        place.translation = Val2::px(off.x * moved, off.y * moved);
        place.scale = Vec2::splat(scale);
        turn.set_if_neq(turned(at));
    }
}

/// How far from its place it still is, 1 to 0, and how large, where `large` is its size in the middle of the screen.
fn on_its_way(t: f32, large: f32) -> (f32, f32) {
    /// It comes to its place a little above the wall, and is pressed into it.
    const ABOVE: f32 = 0.06;
    let ease = |k: f32| k * k * (3.0 - 2.0 * k);
    if t < GOES {
        return (1.0, large * crate::stage::spring((t / LARGE).min(1.0)));
    }
    let k = ease(((t - GOES) / (LANDS - GOES)).min(1.0));
    let sunk = [LANDS, AGAIN].map(|from| ease(((t - from) / 0.12).clamp(0.0, 1.0)) * ABOVE / 2.0);
    (1.0 - k, large + (1.0 + ABOVE - large) * k - sunk[0] - sunk[1])
}

/// It turns to the front as it comes, moves a little while it waits, and once it is in its place the light runs over it.
fn turned(t: f32) -> Turn {
    let k = 1.0 - (t / LARGE).min(1.0);
    let waits = ((t - LARGE) / (GOES - LARGE)).clamp(0.0, 1.0);
    let sway = (waits * std::f32::consts::TAU).sin() * 0.06;
    Turn {
        by: Vec2::new(-0.45, 0.40) * k * k + Vec2::new(sway * 0.4, sway),
        light: ((t - AGAIN) / 0.9).clamp(0.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{book::now, laid};
    use falatide_core::progress::{Day, Now};

    fn book(from: Lang, to: Lang) -> Book {
        Book::open(&Args { auto: true, from: Some(from), to: Some(to), ..default() })
    }

    #[test]
    fn a_new_one_ends_exactly_in_its_place() {
        assert_eq!(on_its_way(0.0, 2.5).1, 0.0, "nothing flashes before it comes");
        assert_eq!(on_its_way(GOES - 0.01, 2.5), (1.0, 2.5));
        let (off, size) = on_its_way(LANDS + 1.0, 2.5);
        assert!(off == 0.0 && (size - 1.0).abs() < 1e-5, "{off} {size}");
        assert_eq!(turned(TOLD + 1.0).light, 1.0);
        assert!(turned(LANDS).by.length() < 1e-5, "it lies flat when it lands");
        let way: Vec<f32> = (0..40).map(|n| on_its_way(GOES + n as f32 * 0.02, 2.5).0).collect();
        assert!(way.windows(2).all(|w| w[1] <= w[0]), "{way:?}");
    }

    #[test]
    fn a_badge_belongs_to_the_language_learned() {
        let mut book = book(Lang::En, Lang::Pt);
        let of = |to| Badge::Level(to, Level::A1);
        assert_eq!(shelves(&book), [of(Lang::Pt), of(Lang::Br), of(Lang::Es)], "all that can be learned from English");
        for from in [Lang::En, Lang::Es, Lang::Br] {
            book.save.journey_of(Direction::new(from, Lang::Pt).unwrap()).exam = Some(80);
        }
        book.save.settle_badges(now());
        let between = Badge::Between(Direction::new(Lang::Br, Lang::Pt).unwrap());
        assert_eq!(shelves(&book), [of(Lang::Pt), of(Lang::Br), of(Lang::Es), between], "from two languages it is one");
    }

    #[test]
    fn a_date_is_read_as_it_is_said() {
        assert_eq!(date(&book(Lang::En, Lang::Pt), 20_816), "29 Dec 2026");
        for from in Lang::ALL {
            let book = book(from, if from == Lang::En { Lang::Es } else { Lang::En });
            assert_eq!(tr(&book, "badge.months").split(' ').count(), 12, "{from:?}");
        }
    }

    /// The wall of every language, empty, won and just being won, in every language and on every screen.
    #[test]
    fn the_wall_is_seen_whole() {
        let mut bad = Vec::new();
        for (screen, holes) in laid::SCREENS {
            let mut app = laid::app(screen, holes);
            for d in Direction::all() {
                for state in 0..5 {
                    // Nothing yet, won, just being won, another language, and one day all of them.
                    let mut book = book(d.from(), d.to());
                    let own = Badge::of(d, Level::A1);
                    let win = |book: &mut Book, d: Direction| book.save.journey_of(d).exam = Some(80);
                    match state {
                        0 => {}
                        3 => Direction::all().for_each(|d| win(&mut book, d)),
                        _ => win(&mut book, d),
                    }
                    book.save.settle_badges(Now { secs: 0, day: 20_816 - 90 });
                    if let (4, Badge::Level(to, _)) = (state, own) {
                        let first = serde_json::to_value(book.save.badge(own).unwrap()).unwrap();
                        let all = Level::ALL.map(|l| (Badge::Level(to, l).key(), first.clone()));
                        book.save.badges = serde_json::from_value(all.into_iter().collect()).unwrap();
                        assert_eq!(book.save.badges_won().len(), 6);
                    }
                    let shelf = if state == 3 { shelves(&book)[1] } else { own };
                    let wall = Wall {
                        shelf,
                        back: Scene::Way,
                        sheet: false,
                        new: (state == 2).then_some((own, TOLD + 1.0)),
                        calm: Calm::default(),
                        drawn: true,
                        waited: 0.0,
                    };
                    let fonts = Fonts { bold: default(), text: default() };
                    lay(&mut app.world_mut().commands(), &fonts, &book, &wall, screen, holes);
                    let tile = Sizes::of(screen, holes, &Words::of(&book, &wall)).tile;
                    assert!(
                        tile >= if state == 4 { 62.0 } else { 70.0 },
                        "{screen} {} {state}: tiles of {tile}",
                        d.key()
                    );
                    let mut check = |app: &mut App, what: &str| {
                        (0..2).for_each(|_| app.update());
                        let found = laid::cut_off(app, screen, holes);
                        let found = found.into_iter().chain(laid::words_cut_off(app, screen, holes));
                        bad.extend(found.map(|b| format!("{screen} {} {} {state} {what}: {b}", holes.top, d.key())));
                        laid::clear(app);
                    };
                    check(&mut app, "wall");
                    // With as many hours as the longest number has.
                    book.save.days.insert(1, Day { seconds: 128 * 3600, ..default() });
                    assert_eq!(hours(&book, own).is_some(), state > 0 && !d.is_contrast());
                    sheet(&mut app.world_mut().commands(), &fonts, &book, own, screen, holes);
                    check(&mut app, "sheet");
                }
            }
        }
        let some: Vec<_> = bad.iter().step_by(bad.len() / 30 + 1).cloned().collect();
        assert!(bad.is_empty(), "{}\n{}", bad.len(), some.join("\n"));
    }
}
