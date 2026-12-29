// SPDX-License-Identifier: Apache-2.0
//! The wall with the badges: six tiles for each language learned, which are one picture of the bay, and a badge of its own
//! for each of the two courses that only teach what is different. A new one is set into the wall before the player's eyes.

use crate::{
    args::Args,
    arrival::Asking,
    book::{Book, now},
    frame::{Only, Scene, big_button, paper_button, tr},
    insets::Insets,
    labels,
    ui::{self, Fonts, Free, INK, Moves, PAPER, QUIET, Tap, label},
    voice::Effect,
    warm::Lifted,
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
}

impl Wall {
    /// What the new one is, and since when, is told only once it is in its place, however slow the pictures are.
    fn is_told(&self) -> bool {
        self.new.is_none_or(|(_, t)| t >= LANDS)
    }

    /// Comes after so many seconds if there is a new one. Before that it only keeps its room.
    fn told(&self, wait: f32) -> impl Bundle {
        let seen = if self.is_told() { Visibility::Inherited } else { Visibility::Hidden };
        (Moves::up(if self.new.is_some() { wait } else { 0.0 }), ui::unseen(), seen)
    }
}

#[derive(Component)]
struct Page;

/// The new one, on its way into the wall.
#[derive(Component)]
struct Comes;

/// The light on it when it is in its place.
#[derive(Component)]
struct Shine;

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
        app.add_observer(visit)
            .add_systems(Update, greet.run_if(in_state(Scene::Arrival)).run_if(resource_exists::<Lifted>))
            .add_systems(
                Update,
                (choose, fill, comes).chain().run_if(in_state(Scene::Wall)).run_if(resource_exists::<Wall>),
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
    commands.insert_resource(Wall { shelf, back: on.0, sheet: args.page.as_deref() == Some("sheet"), new });
    next.set(Scene::Wall);
}

/// Who won one without seeing it, such as before there was a wall, sees it right after the start.
fn greet(mut commands: Commands, book: Res<Book>, asking: Res<Asking>, mut waited: Local<f32>, time: Res<Time>) {
    /// The title is read first.
    const SOON: f32 = 1.4;
    let due = *asking == Asking::Nothing && book.save.badge_to_show().is_some();
    *waited = if due { *waited + time.delta_secs() } else { 0.0 };
    if *waited > SOON {
        *waited = 0.0;
        commands.trigger(Visit(Scene::Arrival));
    }
}

/// When the new one is large, when it goes to its place, and when it is there, in seconds.
const LARGE: f32 = 0.7;
const GOES: f32 = 2.5;
const LANDS: f32 = 3.2;

fn choose(
    choices: Query<(&Tap, &Choice)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    (mouse, touches): (Res<ButtonInput<MouseButton>>, Res<Touches>),
    (keys, named): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<Key>>),
    (time, args): (Res<Time>, Res<Args>),
    mut book: ResMut<Book>,
    mut wall: ResMut<Wall>,
    mut next: ResMut<NextState<Scene>>,
    mut effects: MessageWriter<Effect>,
    mut waited: Local<f32>,
) {
    *waited = if wall.is_added() { 0.0 } else { *waited + time.delta_secs() };
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]);
    let out = named.just_pressed(Key::Escape) || named.just_pressed(Key::BrowserBack);
    if let Some((_, t)) = wall.new.filter(|n| n.1 < LANDS) {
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
        () if out || enter || args.auto && *waited > 9.0 => Some(Choice::Close),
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
            if let Some((seen, _)) = wall.new.take() {
                book.save.badge_shown(seen);
                book.keep();
            }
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

/// Letters of the head, and of all else.
const HEAD: f32 = 18.0;
const TEXT: f32 = 15.0;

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
        Words { head, open: String::new(), what: tr(book, "badge.what"), others: vec![] }
    }

    /// Of the head. Many dates are smaller.
    fn letters(&self) -> f32 {
        if self.head.contains('\n') { TEXT } else { HEAD }
    }

    /// How high all of it is, with so much room for each line, and the gaps between.
    fn high(&self, wide: f32, gap: f32) -> f32 {
        let rows = |text: &str, size: f32| -> f32 {
            let rows =
                text.lines().map(|l| (labels::long(l, size) * 1.06 / (wide - 16.0)).ceil().max(1.0)).sum::<f32>();
            if text.is_empty() { 0.0 } else { rows * size * 1.2 + gap }
        };
        let texts = rows(&self.head, self.letters()) + rows(&self.open, TEXT) + rows(self.what, TEXT);
        texts + if self.others.is_empty() { 64.0 } else { SMALL + 40.0 + gap + 48.0 }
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sizes {
    beside: bool,
    tile: f32,
    words: f32,
    gap: f32,
}

const EDGE: f32 = 12.0;
/// How wide the frame is, for a tile of 1.
const FRAME: f32 = 0.17;
/// A tile of another language.
const SMALL: f32 = 60.0;

impl Sizes {
    fn of(screen: Vec2, free: Insets, words: &Words) -> Self {
        let room = screen - Vec2::new(free.left + free.right, free.top + free.bottom) - 2.0 * EDGE;
        let beside = screen.x > screen.y * 1.2;
        let gap = if room.y < 700.0 { 7.0 } else { 16.0 };
        // Two tiles across and three above each other, in the frame. The name hangs a little below it.
        let (across, above) = (2.0 + 2.0 * FRAME, 3.0 + 2.0 * FRAME);
        if beside {
            let tile = ((room.y - 14.0) / above).min((room.x - 290.0) / across).min(200.0).floor();
            let words = (room.x - across * tile - 30.0).min(420.0);
            return Sizes { beside, tile, words, gap };
        }
        let wide = room.x.min(420.0);
        let tile =
            ((room.y - words.high(wide, gap) - 14.0 - gap) / above).min(room.x * 0.8 / across).min(190.0).floor();
        Sizes { beside, tile, words: wide, gap }
    }
}

/// The ground of the wall.
const PLASTER: Color = Color::srgb(0.93, 0.90, 0.84);
/// Where a tile is still to come.
const BARE: Color = Color::srgb(0.88, 0.845, 0.78);

/// The colour of the frame for each language learned. Its name always stands beside it.
fn frame(to: Lang) -> Color {
    match to {
        Lang::Pt => Color::srgb_u8(0x24, 0x50, 0xb8),
        Lang::Br => Color::srgb_u8(0x14, 0x8a, 0x5b),
        Lang::Es => Color::srgb_u8(0xd9, 0x48, 0x2f),
        Lang::En => Color::srgb_u8(0x6a, 0x3c, 0x86),
    }
}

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
    mut had: Local<Option<(Vec2, Insets, Badge, bool, bool)>>,
) {
    let Ok(w) = windows.single() else { return };
    let (screen, free) = (w.size() / ui.0, insets.units(w, ui.0));
    let has = Some((screen, free, wall.shelf, wall.is_told(), wall.sheet));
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
                Badge::Level(to, _) => tiles(p, fonts, book, to, wall, sizes.tile),
                Badge::Between(_) => knot(p, fonts, book, wall, sizes.tile * 2.4),
            }
            plate(p, fonts, wall.shelf, sizes.tile);
        });
        let own = Node { width: px(sizes.words), ..column(sizes.gap) };
        p.spawn((own, Pickable::IGNORE)).with_children(|p| {
            let middle = || TextLayout::justify(Justify::Center);
            let room = || Node { padding: UiRect::axes(px(8), px(0)), ..default() };
            if !words.head.is_empty() {
                p.spawn((
                    wall.told(0.2),
                    label(ui::whole(&words.head), &fonts.bold, words.letters(), INK),
                    middle(),
                    room(),
                ));
            }
            if !words.open.is_empty() {
                p.spawn((label(words.open.as_str(), &fonts.text, TEXT, INK), middle(), room()));
            }
            if !words.others.is_empty() {
                let row = Node { column_gap: px(12), justify_content: JustifyContent::Center, ..default() };
                let size = ((sizes.words + 12.0) / words.others.len() as f32 - 16.0).min(SMALL).floor();
                p.spawn((row, Pickable::IGNORE))
                    .with_children(|p| words.others.iter().for_each(|s| other(p, fonts, book, *s, size)));
            }
            if !words.what.is_empty() {
                p.spawn((wall.told(0.7), label(words.what, &fonts.text, TEXT, INK), middle(), room()));
            }
            if wall.new.is_some() {
                let seen = if wall.is_told() { Visibility::Inherited } else { Visibility::Hidden };
                p.spawn((column(0.0), seen, Pickable::IGNORE))
                    .with_children(|p| big_button(p, fonts, tr(book, "go-on"), 1.1));
            } else {
                p.spawn((Node { column_gap: px(10), ..default() }, Pickable::IGNORE)).with_children(|p| {
                    pill(p, fonts, tr(book, "badge.about"), Choice::Sheet);
                    pill(p, fonts, tr(book, "close"), Choice::Close);
                });
            }
        });
    });
}

/// The name of the language, on the lower edge of the frame.
fn plate(p: &mut ChildSpawnerCommands, fonts: &Fonts, shelf: Badge, tile: f32) {
    let name = shelf.to().name();
    let room = tile * (2.0 + 2.0 * FRAME) - 20.0;
    let size = [21.0, 18.0, 17.0].into_iter().find(|s| labels::long(name, *s) <= room).unwrap_or(15.0);
    let node = Node {
        margin: UiRect::top(px(-size)),
        padding: UiRect::axes(px(8), px(1)),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(4)),
        ..default()
    };
    let edge = BorderColor::all(frame(shelf.to()));
    p.spawn((node, BackgroundColor(PAPER), edge, ZIndex(2), Pickable::IGNORE))
        .with_child((label(name, &fonts.bold, size, INK), TextLayout::no_wrap()));
}

/// The wall of another language, small, with the highest level that is won there. It leads to it.
fn other(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, own: Badge, size: f32) {
    let won = book.save.badges_won().into_iter().rev().map(|b| b.0).find(|b| shelf(*b) == own);
    let name = match own {
        Badge::Level(Lang::Br, _) => "Brasil",
        Badge::Level(Lang::Pt, _) => "Portugal",
        Badge::Level(to, _) => to.name(),
        Badge::Between(_) => tr(book, "badge.knot"),
    };
    let node = Node { width: px(size + 4.0), ..column(3.0) };
    p.spawn((Choice::Shelf(own), Tap::default(), UiTransform::default(), node)).with_children(|p| {
        let round = if matches!(own, Badge::Between(_)) { size / 2.0 } else { 3.0 };
        let slot = Node {
            width: px(size),
            height: px(size),
            border: UiRect::all(px(6)),
            border_radius: BorderRadius::all(px(round)),
            justify_content: JustifyContent::Center,
            ..column(0.0)
        };
        let edge = BorderColor::all(frame(own.to()));
        p.spawn((slot, BackgroundColor(BARE), edge, Pickable::IGNORE)).with_children(|p| match (own, won) {
            (Badge::Level(..), Some(Badge::Level(_, level))) => {
                p.spawn(picture(level, size - 12.0));
                p.spawn((label(format!("{level:?}"), &fonts.bold, TEXT, INK), ZIndex(1)));
            }
            (Badge::Level(..), _) => _ = p.spawn(label("A1", &fonts.bold, TEXT, QUIET)),
            (_, Some(_)) => _ = p.spawn((over(size - 12.0), BackgroundColor(frame(own.to())), Pickable::IGNORE)),
            _ => {}
        });
        p.spawn((label(name, &fonts.bold, TEXT, INK), TextLayout::justify(Justify::Center)));
    });
}

fn pill(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, choice: Choice) {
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
        TEXT,
        INK,
    ));
}

/// Hours that were played with this language, and those that courses count for its level, once there is something to say.
fn hours(book: &Book, shelf: Badge) -> Option<String> {
    let Badge::Level(to, level) = shelf else { return None };
    let won = book.save.badge(shelf)?;
    let done = plan::hours_done(&book.save) as u32;
    let usual = plan::hours(level, Direction::new(won.from, to)?)?;
    let text = tr(book, "badge.hours").replace("{n}", &done.to_string()).replace("{m}", &usual.to_string());
    (done >= 2).then_some(text)
}

/// What a badge stands for, what it does not, and what helps besides.
fn sheet(commands: &mut Commands, fonts: &Fonts, book: &Book, shelf: Badge, screen: Vec2, free: Insets) {
    let wide =
        (screen.x - free.left - free.right - 2.0 * EDGE).min(if screen.x > screen.y * 1.2 { 640.0 } else { 366.0 });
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
            for text in ["badge.what", "badge.person"]
                .map(|key| tr(book, key).to_string())
                .into_iter()
                .chain(hours(book, shelf))
            {
                p.spawn(label(text, &fonts.text, TEXT, INK));
            }
        });
        pill(p, fonts, tr(book, "close"), Choice::Close);
    });
}

/// Two tiles across and three above each other without a gap, for they are one picture: the shore below, then the harbour,
/// and the heights of the town above.
const ROWS: [[Level; 2]; 3] = [[Level::C1, Level::C2], [Level::B1, Level::B2], [Level::A1, Level::A2]];

fn tiles(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, to: Lang, wall: &Wall, size: f32) {
    let new = |level| wall.new.is_some_and(|(b, _)| b == Badge::Level(to, level));
    let has = |level| book.save.badge(Badge::Level(to, level)).is_some() || new(level);
    let paint = frame(to);
    let edge = Node { border: UiRect::all(px(size * FRAME)), border_radius: BorderRadius::all(px(4)), ..column(0.0) };
    p.spawn((edge, BorderColor::all(paint), BackgroundColor(paint), Pickable::IGNORE)).with_children(|p| {
        for row in ROWS {
            p.spawn((Node::default(), Pickable::IGNORE)).with_children(|p| {
                for level in row {
                    let slot = Node {
                        width: px(size),
                        height: px(size),
                        border: UiRect::all(px(1)),
                        justify_content: JustifyContent::Center,
                        ..column(2.0)
                    };
                    let line = BorderColor::all(paint.with_alpha(0.5));
                    p.spawn((slot, BackgroundColor(BARE), line, Pickable::IGNORE)).with_children(|p| {
                        let there = level.has_course();
                        if !has(level) || new(level) {
                            let name = format!("{level:?}");
                            p.spawn(label(name, &fonts.bold, 25.0, if there { INK } else { QUIET }));
                        }
                        if has(level) {
                            let mut tile = p.spawn(picture(level, size - 2.0));
                            if new(level) {
                                tile.insert((Comes, ui::unseen()));
                                if !wall.is_told() {
                                    tile.insert(GlobalZIndex(5));
                                }
                                tile.with_child((Shine, BackgroundColor(Color::NONE), over(size - 2.0)));
                            }
                        }
                    });
                }
            });
        }
    });
}

fn over(size: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: px(size),
        height: px(size),
        ..default()
    }
}

/// Its part of the picture.
fn picture(level: Level, size: f32) -> impl Bundle {
    let sky = [0.62, 0.70, 0.78, 0.55, 0.46, 0.38][level as usize];
    let ground = LinearGradient::to_bottom(vec![
        ColorStop::percent(Color::srgb(sky, 0.80, 0.90), 0.0),
        ColorStop::percent(Color::srgb(1.0, 0.86, 0.66), 52.0),
        ColorStop::percent(Color::srgb(0.10, 0.48, 0.56), 54.0),
        ColorStop::percent(Color::srgb(0.05, 0.34, 0.46), 100.0),
    ]);
    (over(size), BackgroundGradient(vec![ground.into()]), Pickable::IGNORE)
}

/// The badge of a course that only teaches what is different: one large one.
fn knot(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, wall: &Wall, size: f32) {
    let new = wall.new.is_some();
    let has = book.save.badge(wall.shelf).map(|w| w.day).or(new.then(|| now().day));
    let paint = frame(wall.shelf.to());
    let slot = Node {
        width: px(size),
        height: px(size),
        border: UiRect::all(px(4)),
        border_radius: BorderRadius::all(px(size / 2.0)),
        justify_content: JustifyContent::Center,
        ..column(4.0)
    };
    let line = BorderColor::all(paint);
    p.spawn((slot, BackgroundColor(BARE), line, Pickable::IGNORE)).with_children(|p| {
        if has.is_none() || new {
            p.spawn(label(tr(book, "badge.ahead"), &fonts.text, 17.0, INK));
        }
        if has.is_some() {
            let side = size - 8.0;
            let round = Node { border_radius: BorderRadius::all(px(side / 2.0)), ..over(side) };
            let mut knot = p.spawn((round.clone(), BackgroundColor(paint), Pickable::IGNORE));
            if new {
                knot.insert((Comes, ui::unseen()));
                if !wall.is_told() {
                    knot.insert(GlobalZIndex(5));
                }
                knot.with_child((Shine, BackgroundColor(Color::NONE), round));
            }
        }
    });
}

/// From the middle of the screen to its place in the wall.
fn comes(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut wall: ResMut<Wall>,
    slots: Query<(&UiGlobalTransform, &ComputedNode)>,
    mut new: Query<(&ChildOf, &mut UiTransform), With<Comes>>,
    mut shine: Query<&mut BackgroundColor, With<Shine>>,
    mut effects: MessageWriter<Effect>,
) {
    let (Ok(w), Some((_, t))) = (windows.single(), &mut wall.bypass_change_detection().new) else { return };
    let before = *t;
    *t += time.delta_secs().min(0.25);
    let at = *t;
    if before == 0.0 {
        effects.write(Effect::Bloom);
    }
    if before < LANDS && at >= LANDS {
        effects.write(Effect::Land);
    }
    for (slot, mut place) in &mut new {
        let Ok((there, node)) = slots.get(slot.parent()) else { continue };
        let k = node.inverse_scale_factor();
        let size = node.size().x * k;
        let screen = w.physical_size().as_vec2() * k;
        let off = screen / 2.0 - there.translation * k;
        let (moved, scale) = on_its_way(at, screen.min_element() * 0.62 / size.max(1.0));
        place.translation = Val2::px(off.x * moved, off.y * moved);
        place.scale = Vec2::splat(scale);
    }
    // It flashes as wet tiles do, and never so brightly that it blinds.
    let light = if at < LANDS { 0.0 } else { (1.0 - (at - LANDS) / 0.7).max(0.0) * 0.6 };
    shine.iter_mut().for_each(|mut c| _ = c.set_if_neq(BackgroundColor(PAPER.with_alpha(light))));
}

/// How far from its place it still is, 1 to 0, and how large, where `large` is its size in the middle of the screen.
fn on_its_way(t: f32, large: f32) -> (f32, f32) {
    let ease = |k: f32| k * k * (3.0 - 2.0 * k);
    if t < GOES {
        return (1.0, large * crate::stage::spring((t / LARGE).min(1.0)));
    }
    let k = ease(((t - GOES) / (LANDS - GOES)).min(1.0));
    // It gives way a little when it lands.
    let press = ((t - LANDS) / 0.25).clamp(0.0, 1.0);
    let press = if press > 0.0 { (press * std::f32::consts::PI).sin() * 0.05 } else { 0.0 };
    (1.0 - k, large + (1.0 - large) * k - press)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laid;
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
                    let wall =
                        Wall { shelf, back: Scene::Way, sheet: false, new: (state == 2).then_some((own, LANDS + 1.0)) };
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
