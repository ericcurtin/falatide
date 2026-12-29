// SPDX-License-Identifier: Apache-2.0
//! The way through the course: the units of a place, their stages, and what comes next. And how one gets from
//! page to page.

use crate::{
    args::Args,
    arrival::{Asking, halves, in_two},
    book::{Book, now},
    camera::Gaze,
    cards,
    festival::{AsksNext, ask_for_voices},
    finale::{Enough, Resting},
    frame::{Anew, Begin, GoOn, Goal, Only, Out, Running, Scene, lamps, life, paper_button, tr},
    glazed,
    insets::Insets,
    labels::is_low,
    leave::leave,
    paint::Colour,
    parts,
    pictures::{self, Picture, Pictures, Room, Signs},
    pieces,
    stage::{Here, PLACES, chapter},
    ui::{self, Fits, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, label},
    verdict,
    voice::{self, Effect},
    wall::Visit,
};
use bevy::{input::keyboard::Key, prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    Direction,
    content::a1,
    exam::{NEED_EACH, counts},
    level::Level,
    path::{CHECKPOINT, Game, PASS, STAGES, Stop, all_stops, open_stops},
    progress::Journey,
    round::{Next, can_examine, count_due, offers_repeat, what_next},
    voice::is_whole,
};

/// Which chapter is shown, and which of its stops is unfolded.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Page {
    chapter: usize,
    stop: usize,
    /// A test that has not begun: does the player want it?
    asks: Option<Goal>,
}

#[derive(Component)]
struct Panel;

/// The picture of what comes next breathes a little, so that it is found without reading.
#[derive(Component)]
struct Beckons;

fn beckon(time: Res<Time>, mut all: Query<&mut UiTransform, With<Beckons>>) {
    let size = 1.06 + (time.elapsed_secs() * 3.2).sin() * 0.09;
    all.iter_mut().for_each(|mut t| t.scale = Vec2::splat(size));
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum Choice {
    /// Other chapters.
    Chapter(usize),
    /// Unfolds a stop.
    Stop(usize),
    Play(Goal),
    /// Out of the question before a test.
    Back,
    /// What comes after the course.
    Plan,
    /// The badges.
    Wall,
    /// An exam that waits is given up for a new one.
    Anew,
    Locked,
}

pub struct WayPlugin;

impl Plugin for WayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Page>()
            .init_resource::<Pictures>()
            .init_resource::<Signs>()
            .add_systems(OnEnter(Scene::Way), way)
            .add_systems(
                Update,
                (
                    (
                        choose.run_if(in_state(Scene::Way)),
                        (signs, pictures::grey),
                        (fill, pictures::settle, beckon).chain().run_if(in_state(Scene::Way)),
                    )
                        .chain(),
                    go_on,
                    back,
                    pictures::hang.run_if(resource_exists::<pictures::Wet>),
                ),
            );
    }
}

/// Whether a kind of round has its scenes.
fn is_made(game: Game) -> bool {
    use crate::frame::Exercise as E;
    match game {
        Game::Causeway => E::Causeway.is_made(),
        Game::Talk => E::Talk.is_made(),
        Game::Echo => E::Echo.is_made(),
        Game::Letter => E::Letter.is_made(),
        Game::Lookout => E::Lookout.is_made(),
        Game::Odd => E::Odd.is_made(),
        Game::Counter => E::Counter.is_made(),
        Game::Checkpoint | Game::Exam => [E::Causeway, E::Talk, E::Echo, E::Letter].into_iter().all(E::is_made),
        _ => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Done,
    Open,
    Locked,
}

/// How a stage stands. One that has no scene yet blocks nothing.
fn stands(all: &[Stop], at: usize, stage: usize, journey: &Journey) -> Stage {
    let stop = &all[at];
    let made = |s: usize| is_made(stop.games()[s]);
    let reached = at < open_stops(all, journey) || (0..at).all(|i| left(all, i, journey).is_none());
    if journey.finished(stop.id, stage) {
        Stage::Done
    } else if !made(stage) || !reached {
        Stage::Locked
    } else if stop.is_open(journey, stage) || (0..stage).all(|s| journey.finished(stop.id, s) || !made(s)) {
        Stage::Open
    } else {
        Stage::Locked
    }
}

/// The first stage of a stop that can be played and has not been.
fn left(all: &[Stop], at: usize, journey: &Journey) -> Option<usize> {
    let games = all[at].games();
    (0..STAGES).find(|s| is_made(games[*s]) && !journey.finished(all[at].id, *s))
}

/// Whether the exam can be taken, and what it waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exam {
    Open,
    /// It has no scene yet.
    Closed,
    /// Listening cannot be tested in this language.
    Recordings,
    /// Nor with the voices that are here, but there are more to download.
    Rest,
    /// Voices are switched off.
    Voices,
}

impl Exam {
    /// `made` if it has its scenes, `on` if voices are on, and the clips that are there.
    fn new(direction: Direction, made: bool, on: bool, has: impl Fn(&str) -> bool) -> Self {
        match (made, can_examine(a1(), direction, has), on) {
            (false, ..) => Exam::Closed,
            (_, false, _) => Exam::Recordings,
            (.., false) => Exam::Voices,
            _ => Exam::Open,
        }
    }

    fn of(book: &Book) -> Self {
        match Exam::new(book.direction(), is_made(Game::Exam), book.save.settings.voices, |id| {
            voice::heard(book.to(), id)
        }) {
            Exam::Recordings if !is_whole(book.to()) => Exam::Rest,
            exam => exam,
        }
    }

    /// The line for who has come as far as the exam.
    fn waits(self) -> Option<&'static str> {
        match self {
            Exam::Recordings => Some("exam.wait"),
            Exam::Rest => Some("exam.rest"),
            Exam::Voices => Some("exam.quiet"),
            Exam::Open | Exam::Closed => None,
        }
    }
}

/// What the rules want next, or the nearest thing to it that has a scene.
fn next(all: &[Stop], journey: &Journey, last: Option<Game>, exam: Exam) -> Goal {
    match what_next(all, journey, now(), last) {
        Next::HighTide => Goal::Tide,
        // Whoever has passed it looks after the words, and tries it again only when they like.
        Next::Exam if journey.exam.is_some() && last != Some(Game::HighTide) && count_due(all, journey, now()) > 0 => {
            Goal::Tide
        }
        Next::Exam if exam == Exam::Open => Goal::Exam,
        Next::Exam => Goal::Tide,
        Next::Stage(from, _) => {
            let first = (from..all.len()).find_map(|at| Some(Goal::Stage(all[at].id, left(all, at, journey)?)));
            first.unwrap_or(Goal::Tide)
        }
    }
}

/// Grounds of stages that are done, that can be played, and that cannot be played yet.
pub const DONE: Color = Color::srgb(0.74, 0.90, 0.86);
pub const OPEN: Color = Color::srgb(0.90, 0.93, 0.92);
pub const LOCKED: Color = Color::srgb(0.955, 0.945, 0.92);

/// Fetches the signs of the place where the player is and of every page that is opened. Whoever turns the pages comes back,
/// so all of them stay until the way is left.
fn signs(
    server: Res<AssetServer>,
    here: Option<Res<Here>>,
    page: Res<Page>,
    at: Res<State<Scene>>,
    mut signs: ResMut<Signs>,
) {
    let Some(here) = here.filter(|h| h.is_changed() || page.is_changed() || at.is_changed()) else { return };
    signs.fetch(&server, here.place);
    if *at.get() == Scene::Way {
        signs.fetch(&server, PLACES[page.chapter]);
    } else {
        signs.keep(here.place);
    }
}

/// The name of a game. Where there is no water it is played with other things.
pub fn key(game: Game, water: bool) -> &'static str {
    match game {
        Game::Catch if water => "game.catch",
        Game::Catch => "game.catch.land",
        Game::Lookout => "game.lookout",
        Game::Causeway if water => "game.causeway",
        Game::Causeway => "game.causeway.land",
        Game::Counter => "game.counter",
        Game::Odd => "game.odd",
        Game::Talk => "game.talk",
        Game::Echo => "game.echo",
        Game::Letter if water => "game.letter",
        Game::Letter => "game.letter.land",
        Game::Checkpoint if water => "game.checkpoint",
        Game::Checkpoint => "game.checkpoint.land",
        Game::HighTide if water => "game.tide",
        Game::HighTide => "game.tide.land",
        Game::Exam => "game.exam",
    }
}

/// The stage that comes next, whether or not old words come first. None once all of them are done.
pub fn next_stage(book: &Book) -> Option<&'static str> {
    let blank = Journey::default();
    let journey = book.save.journey().unwrap_or(&blank);
    let all = all_stops(book.direction());
    match next(all, journey, Some(Game::HighTide), Exam::Closed) {
        Goal::Stage(id, _) => Some(id),
        _ => None,
    }
}

/// Where the game opens: in the place of the round that was left open, or of the next stage. So the title, the way and
/// the round are one place, and what was painted there is the first thing to be seen.
pub fn opens_in(book: &Book) -> &'static str {
    let open = book.save.round.as_ref().and_then(|p| p.round().at).map(|(id, _)| id);
    open.or_else(|| next_stage(book)).map_or(PLACES[0], |id| PLACES[chapter(id)])
}

/// Whether this place is finished and the next stage is in another one.
fn moves_on(book: &Book, place: &str) -> bool {
    next_stage(book).is_some_and(|id| PLACES[chapter(id)] != place) && life(&book.save, place) >= 1.0
}

/// Whether a goal is played in the harbour. Old words come to the place the player has reached.
fn by_the_water(goal: Goal, book: &Book) -> bool {
    goal.place(book) == PLACES[0]
}

fn way(
    mut commands: Commands,
    book: Res<Book>,
    here: Res<Here>,
    running: Res<Running>,
    mut page: ResMut<Page>,
    mut gaze: ResMut<Gaze>,
    mut colour: ResMut<Colour>,
) {
    // The newest piece is seen between the cards and the button, or beside them.
    let won = pieces::Plan::of(&book.save, here.place).newest();
    // An exam wins none, so after it all of the place is seen.
    let won = won.filter(|_| running.last != Some(Game::Exam));
    let piece = won.and_then(|n| pieces::of(here.place).get(n - 1));
    let title = here.shot("title");
    let turns = [0, 1].map(|wide| cards::turn(here.place, won.unwrap_or(0), wide));
    // The cards lie over the heads.
    gaze.want = piece.map_or(title, |p| p.beside(here.place, title, pieces::ON_THE_WAY, turns, &[]));
    (colour.lamps_want, colour.dusk_want) = (lamps(&book), 0.0);
    let all = all_stops(book.direction());
    let blank = Journey::default();
    let goal = next(all, book.save.journey().unwrap_or(&blank), running.last, Exam::of(&book));
    if let Goal::Stage(id, _) = goal {
        let stop = all.iter().position(|s| s.id == id).unwrap_or(0);
        *page = Page { chapter: chapter(id), stop, asks: None };
    } else if let Some(id) = next_stage(&book) {
        // Old words come first, and the page is that of the place all the same.
        let stop = all.iter().position(|s| s.id == id).unwrap_or(0);
        *page = Page { chapter: chapter(id), stop, asks: None };
    } else {
        page.asks = None;
    }
    if moves_on(&book, here.place) {
        // First the finished place is looked at, and the button leads on.
        let mine = |s: &Stop| PLACES[chapter(s.id)] == here.place;
        let stop = all.iter().rposition(mine).unwrap_or(0);
        *page = Page { chapter: chapter(all[stop].id), stop, asks: None };
    }
    commands
        .spawn((Only(Scene::Way), Free, crate::frame::whole(AlignItems::Stretch), Pickable::IGNORE))
        .with_child(panel());
    if goal == Goal::Exam || book.save.journey().is_some_and(|j| j.exam.is_some()) {
        // What the exam wins, as small as a dot: so it is there as soon as the question is.
        let dot = Node { position_type: PositionType::Absolute, ..default() };
        commands
            .spawn((Only(Scene::Way), GlobalZIndex(-9), dot, Pickable::IGNORE))
            .with_children(|p| prize(p, &book, 1.0));
    }
}

/// All of the page, as it stands on each screen.
fn panel() -> impl Bundle {
    (
        Panel,
        Node::default(),
        Fits {
            tall: Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::new(px(0), px(0), px(26), px(22)),
                ..default()
            },
            wide: Node {
                width: px(400),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::new(px(40), px(0), px(26), px(22)),
                ..default()
            },
            low: Some(Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Start,
                padding: UiRect::axes(px(14), px(12)),
                ..default()
            }),
        },
        Pickable::IGNORE,
    )
}

fn fill(
    mut commands: Commands,
    fonts: Res<Fonts>,
    book: Res<Book>,
    running: Res<Running>,
    (pictures, signs, here): (Res<Pictures>, Res<Signs>, Res<Here>),
    page: Res<Page>,
    panels: Query<(Entity, Ref<Panel>)>,
    (windows, ui, insets): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>, Res<Insets>),
    mut had: Local<(bool, Sides)>,
) {
    let Ok((e, panel)) = panels.single() else { return };
    let none = signs.none(PLACES[page.chapter]);
    let sides =
        windows.single().map_or_else(|_| Sides::default(), |w| Sides::of(w.size() / ui.0, insets.units(w, ui.0)));
    let has = (none, sides);
    if !panel.is_added() && !page.is_changed() && has == *had {
        return;
    }
    *had = has;
    let first = if panel.is_added() { 0.15 } else { 0.0 };
    let exam = Exam::of(&book);
    lay(&mut commands, e, (&fonts, &pictures, &signs), &book, &here, running.last, exam, &page, sides, first);
}

/// Lays the page out.
fn lay(
    commands: &mut Commands,
    e: Entity,
    (fonts, pictures, signs): (&Fonts, &Pictures, &Signs),
    book: &Book,
    here: &Here,
    before: Option<Game>,
    exam: Exam,
    page: &Page,
    sides: Sides,
    first: f32,
) {
    let low = sides.low;
    let all = all_stops(book.direction());
    let blank = Journey::default();
    let journey = book.save.journey().unwrap_or(&blank);
    let goal = next(all, journey, before, exam);
    let offers = goal != Goal::Tide && offers_repeat(all, journey, now());
    let mine: Vec<usize> = (0..all.len()).filter(|i| chapter(all[*i].id) == page.chapter).collect();
    commands.entity(e).despawn_related::<Children>().with_children(|p| {
        if let Some(goal) = page.asks {
            question(p, fonts, pictures, book, all, goal, low);
            return;
        }
        let column = Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(sides.gap),
            ..default()
        };
        p.spawn((column.clone(), Pickable::IGNORE)).with_children(|p| {
            let name = tr(book, &format!("place.{}", PLACES[page.chapter]));
            let ways = [page.chapter.checked_sub(1), Some(page.chapter + 1).filter(|n| *n < PLACES.len())];
            let ways = ways.map(|n| n.map(Choice::Chapter));
            head(p, fonts, pictures, name, ways, first, (sides.open, sides.is_narrow()));
            // Held sideways a phone has room for the open one only. The others stand over the buttons.
            for (n, at) in mine.iter().enumerate().filter(|(_, at)| !low || **at == page.stop) {
                let wait = first + 0.08 * n as f32;
                stop(p, fonts, (pictures, signs), book, all, *at, journey, *at == page.stop, goal, wait, sides);
            }
        });
        let below = Node { height: percent(100), justify_content: JustifyContent::End, ..column.clone() };
        p.spawn((if low { below } else { column }, Pickable::IGNORE)).with_children(|p| {
            for (n, at) in mine.iter().enumerate().filter(|(_, at)| low && **at != page.stop) {
                let wait = first + 0.08 * n as f32;
                stop(p, fonts, (pictures, signs), book, all, *at, journey, false, goal, wait, sides);
            }
            // What the rules want next, whatever page is open.
            let (game, small) = match goal {
                Goal::Tide => (Game::HighTide, tr(book, "tide.first").to_string()),
                Goal::Exam => (Game::Exam, String::new()),
                Goal::Stage(id, stage) => {
                    let game = all.iter().find(|s| s.id == id).map_or(Game::Catch, |s| s.games()[stage]);
                    let n = tr(book, "stage").replace("{n}", &(stage + 1).to_string());
                    (game, n.replace("{all}", &STAGES.to_string()))
                }
            };
            let done = all.iter().all(|s| s.is_passed(journey));
            if let Some(key) = exam.waits().filter(|_| done) {
                note(p, fonts, tr(book, key), first + 0.2, sides);
            }
            let water = by_the_water(goal, book);
            let small_one = |p: &mut ChildSpawnerCommands, text: &str, goal: Goal, leads: bool| {
                let mut b = p.spawn((slim(PAPER, first + 0.38, sides), Choice::Play(goal)));
                b.with_child(label(text, &fonts.bold, 15.0, INK));
                if leads {
                    b.insert(GoOn);
                }
            };
            // Where there is little height the small ones stand side by side, if their words are short enough.
            let flat = low || sides.short;
            let row = Node {
                flex_direction: if flat { FlexDirection::Row } else { FlexDirection::Column },
                flex_wrap: if flat { FlexWrap::Wrap } else { FlexWrap::NoWrap },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                max_width: px(if low { sides.beside } else { 360.0 }),
                column_gap: px(6),
                row_gap: px(sides.gap),
                ..default()
            };
            // Whoever took a break in the exam finds the way back, whatever comes next.
            let waiting = book.save.open_exam(book.direction()).filter(|_| exam == Exam::Open);
            let waits = waiting.is_some();
            let on_the_way = waiting.map_or(String::new(), |play| parts::next(book, play));
            let exam_name = tr(book, if waits { "part.back" } else { "game.exam" });
            // After the exam nothing has to be done any more.
            let (over, free) = (journey.exam.is_some() && exam == Exam::Open, goal == Goal::Exam);
            if over && free {
                // Beside the open unit there is no room for all of it in one line.
                let free = tr(book, "way.free");
                note(p, fonts, &if low { in_two(free) } else { free.into() }, first + 0.2, sides);
            } else {
                let on = matches!(goal, Goal::Stage(..)) && moves_on(book, here.place);
                let place = format!("place.{}", goal.place(book));
                let (text, small) = match on {
                    _ if goal == Goal::Exam && waits => (exam_name, on_the_way.as_str()),
                    true => (tr(book, &place), tr(book, "place.next")),
                    false => (tr(book, key(game, water)), small.as_str()),
                };
                main(p, fonts, pictures, (pictures::of(game, water), text), small, first + 0.3, goal, sides);
            }
            // The plan of a contrast course says nothing about later.
            let plans = over && free && !book.direction().is_contrast();
            // The first evenings have enough that is new, and the plan leads to them from the first day on.
            let badges = sides.roomy && (!journey.passed.is_empty() || !book.save.badges_won().is_empty());
            if over || offers || badges || waits {
                p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                    if plans {
                        let text = label(tr(book, "way.then"), &fonts.bold, 15.0, INK);
                        p.spawn((slim(PAPER, first + 0.3, sides), Choice::Plan)).with_child(text);
                    }
                    if over || waits && goal != Goal::Exam {
                        small_one(p, exam_name, Goal::Exam, free);
                    }
                    // Whoever has passed it can do without, where there is little room.
                    if waits && (sides.roomy || !over) {
                        let text = label(tr(book, "exam.anew"), &fonts.bold, 15.0, INK);
                        p.spawn((slim(PAPER, first + 0.38, sides), Choice::Anew)).with_child(text);
                    }
                    if badges {
                        let text = label(tr(book, "badge.all"), &fonts.bold, 15.0, INK);
                        p.spawn((slim(PAPER, first + 0.38, sides), Choice::Wall)).with_child(text);
                    }
                    if offers {
                        let text = tr(book, key(Game::HighTide, by_the_water(Goal::Tide, book)));
                        small_one(p, text, Goal::Tide, false);
                    }
                });
            }
        });
    });
}

/// How the page fits a screen: whether it is a low one, how wide the open unit is there and what stands beside it, how
/// large a stage is, and how far things are from each other.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sides {
    low: bool,
    /// Not a low one, but not high enough for everything as large as usual.
    short: bool,
    /// So high that there is room for one more button.
    roomy: bool,
    open: f32,
    beside: f32,
    tile: f32,
    gap: f32,
}

impl Sides {
    fn of(screen: Vec2, free: Insets) -> Self {
        const OPEN: f32 = 350.0;
        const BESIDE: f32 = 300.0;
        const AIR: f32 = 10.0;
        let usual = Sides {
            low: is_low(screen),
            short: false,
            roomy: false,
            open: OPEN,
            beside: BESIDE,
            tile: 72.0,
            gap: 11.0,
        };
        // Off the edges as in `panel`.
        let across = screen.x - free.left - free.right - 28.0;
        if !usual.low {
            // The buttons stand below the units, and all of it needs the whole height of the smallest.
            let high = screen.y - free.top - free.bottom;
            let short = high < 700.0;
            let roomy = high > 710.0;
            return if short { Sides { short, tile: 63.0, gap: 7.0, ..usual } } else { Sides { roomy, ..usual } };
        }
        if across >= OPEN + AIR + BESIDE {
            return Sides { gap: 8.0, ..usual };
        }
        let open = 300.0;
        Sides { open, beside: across - open - AIR, tile: 63.0, gap: 7.0, ..usual }
    }

    /// Whether what stands beside the open unit has less room than usual.
    fn is_narrow(self) -> bool {
        self.low && self.tile < 72.0
    }
}

/// A smaller thing to press, with less paper around its words where there is little room.
fn slim(colour: Color, wait: f32, sides: Sides) -> impl Bundle {
    let (tap, moves, unseen, look, node) = button(colour, wait, 48.0);
    let sides = if sides.is_narrow() || sides.short { 12.0 } else { 22.0 };
    (tap, moves, unseen, look, Node { padding: UiRect::axes(px(sides), px(6)), ..node })
}

/// A line above the buttons.
fn note(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, wait: f32, sides: Sides) {
    let pill = Node {
        max_width: px(if sides.low { sides.beside } else { 330.0 }),
        padding: UiRect::axes(px(18), px(10)),
        border_radius: BorderRadius::all(px(20)),
        ..default()
    };
    p.spawn((Moves::up(wait), ui::unseen(), ui::paper(PAPER), pill))
        .with_child((label(text, &fonts.bold, 15.0, INK), TextLayout::justify(Justify::Center)));
}

/// Something to press, as high as a finger needs it.
fn button(colour: Color, wait: f32, high: f32) -> (Tap, Moves, impl Bundle, impl Bundle, Node) {
    (
        Tap::default(),
        Moves::up(wait),
        ui::unseen(),
        paper_button(colour),
        Node {
            min_height: px(high),
            padding: UiRect::axes(px(22), px(6)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(high / 2.0)),
            ..default()
        },
    )
}

/// The name of a place, or of a wall, between the ways to those before and after it.
pub fn head(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    pictures: &Pictures,
    name: &str,
    ways: [Option<impl Component>; 2],
    wait: f32,
    (wide, narrow): (f32, bool),
) {
    p.spawn((
        Node {
            width: px(wide),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            margin: UiRect::bottom(px(4)),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        for (to, back) in ways.into_iter().zip([true, false]) {
            if !back {
                p.spawn((
                    label(name, &fonts.bold, if narrow { 21.0 } else { 25.0 }, INK),
                    Moves::up(wait),
                    ui::unseen(),
                    TextLayout::justify(Justify::Center),
                    // Behind it are roofs.
                    BackgroundColor(PAPER),
                    Node {
                        max_width: px(wide - 114.0),
                        padding: UiRect::axes(px(16), px(5)),
                        border_radius: BorderRadius::all(px(22)),
                        ..default()
                    },
                ));
            }
            let round = Node {
                width: px(48),
                height: px(48),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(24)),
                ..default()
            };
            let Some(to) = to else {
                p.spawn(round);
                continue;
            };
            p.spawn((to, Tap::default(), Moves::up(wait), ui::unseen(), paper_button(PAPER), round)).with_child((
                pictures.show(Picture::Arrow, false, 26.0),
                UiTransform::from_rotation(if back { Rot2::PI } else { Rot2::IDENTITY }),
            ));
        }
    });
}

/// The name of a unit on a phone held sideways, and the size of its letters: in one line where it can be, or else in two
/// that are about as long, so that no word stands alone.
fn short(title: &str, narrow: bool) -> (String, f32) {
    match title.chars().count() {
        0..=16 if narrow => (title.into(), 15.0),
        _ if narrow => (halves(title), 15.0),
        0..=17 => (title.into(), 17.0),
        18..=20 => (title.into(), 15.0),
        _ => (halves(title), 17.0),
    }
}

/// A unit: its name and what is done, and unfolded all of its stages.
fn stop(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    (pictures, signs): (&Pictures, &Signs),
    book: &Book,
    all: &[Stop],
    at: usize,
    journey: &Journey,
    open: bool,
    goal: Goal,
    wait: f32,
    sides: Sides,
) {
    let low = sides.low;
    let stop = &all[at];
    let title = stop.units[0].title.get(book.from());
    let (title, letters) = if low && !open { short(title, sides.is_narrow()) } else { (title.to_string(), 18.0) };
    let mut card = p.spawn((
        Moves::up(wait),
        ui::unseen(),
        paper_button(PAPER),
        Node {
            width: px(if low && !open { sides.beside } else { sides.open }),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(
                px(if sides.is_narrow() { 14 } else { 18 }),
                px(if sides.short {
                    9
                } else if low {
                    10
                } else {
                    13
                }),
            ),
            row_gap: px(if sides.short { 7 } else { 10 }),
            border_radius: BorderRadius::all(px(24)),
            ..default()
        },
    ));
    if !open {
        card.insert((Choice::Stop(at), Tap::default()));
    }
    let games = stop.games();
    let plan = pieces::Plan::of(&book.save, PLACES[chapter(stop.id)]);
    let shares = plan.shares();
    card.with_children(|p| {
        p.spawn((
            Node { align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, ..default() },
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                label(title, &fonts.bold, letters, INK),
                Node {
                    max_width: px(if low && !open { sides.beside - 124.0 } else { sides.open - 136.0 }),
                    ..default()
                },
            ));
            p.spawn((Node { column_gap: px(4), ..default() }, Pickable::IGNORE)).with_children(|p| {
                for s in 0..STAGES {
                    let c = if stands(all, at, s, journey) == Stage::Done { SEA } else { QUIET.with_alpha(0.22) };
                    p.spawn((
                        BackgroundColor(c),
                        Node { width: px(8), height: px(8), border_radius: BorderRadius::all(px(4)), ..default() },
                    ));
                }
            });
        });
        if !open {
            return;
        }
        // What was won last tells more than what was planned.
        let place = PLACES[chapter(stop.id)];
        let last = (0..STAGES).rev().find(|s| stands(all, at, *s, journey) == Stage::Done);
        let last = last.filter(|_| !pieces::of(place).is_empty());
        let last = last.and_then(|s| plan.numbers(stop.id, s).pop());
        if let Some(play) = book.save.open_test(book.direction(), stop.id) {
            let (done, count) = play.progress();
            let line = tr(book, "test.waits").replace("{n}", &done.to_string()).replace("{all}", &count.to_string());
            p.spawn(label(line, &fonts.bold, 15.0, SEA));
        } else if let Some(line) = last.and_then(|n| pieces::told(place, n, shares[n - 1], book.from())) {
            p.spawn(label(line, &fonts.bold, 15.0, SEA));
        } else if let [unit] = stop.units.as_slice() {
            p.spawn(label(unit.goal.get(book.from()), &fonts.text, 15.0, QUIET));
        }
        p.spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: px(7),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            for (s, game) in games.into_iter().enumerate() {
                let here = Goal::Stage(stop.id, s);
                let state = stands(all, at, s, journey);
                let back = match state {
                    _ if here == goal => SUN,
                    Stage::Done => DONE,
                    Stage::Open => OPEN,
                    Stage::Locked => LOCKED,
                };
                p.spawn((
                    if state == Stage::Locked { Choice::Locked } else { Choice::Play(here) },
                    Tap::default(),
                    UiTransform::default(),
                    BackgroundColor(back),
                    Node {
                        width: px(sides.tile),
                        height: px(sides.tile),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(22)),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    if state == Stage::Done {
                        verdict::won(p);
                    }
                    let what = pictures::of(game, by_the_water(here, book));
                    let place = PLACES[chapter(stop.id)];
                    let piece = plan.numbers(stop.id, s).pop().unwrap_or(1);
                    // What the stage wins, in its colours once it is won, and small what is played for it.
                    let pale = shares[piece - 1] < 1.0 && here != goal;
                    let mut e = if signs.none(place) {
                        let grey = state == Stage::Locked && here != goal;
                        p.spawn((pictures.show(what, grey, 52.0), UiTransform::default()))
                    } else {
                        let corner = Node {
                            position_type: PositionType::Absolute,
                            right: px(-3),
                            bottom: px(-3),
                            padding: UiRect::all(px(3)),
                            border_radius: BorderRadius::all(px(10)),
                            ..default()
                        };
                        p.spawn((corner, BackgroundColor(PAPER), ZIndex(1), Pickable::IGNORE))
                            .with_child(pictures.show(what, state == Stage::Locked && here != goal, 21.0));
                        p.spawn((Room { place, piece, pale, size: 54.0 }.empty(), UiTransform::default()))
                    };
                    if here == goal {
                        e.insert(Beckons);
                    }
                });
            }
        });
    });
}

/// The large button that always goes on.
fn main(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    pictures: &Pictures,
    (picture, text): (Picture, &str),
    small: &str,
    wait: f32,
    goal: Goal,
    sides: Sides,
) {
    let (low, narrow) = (sides.low, sides.is_narrow());
    // Its long name has the place of the arrow where there is little height.
    let long = low && goal == Goal::Exam && !small.is_empty();
    p.spawn((button(SUN, wait, if sides.short { 68.0 } else { 80.0 }), Choice::Play(goal), GoOn)).with_children(|p| {
        let row = Node { align_items: AlignItems::Center, column_gap: px(if narrow { 8 } else { 14 }), ..default() };
        p.spawn((row, Pickable::IGNORE)).with_children(|p| {
            p.spawn(pictures.show(picture, false, if low || sides.short { 44.0 } else { 60.0 }));
            let words = Node {
                flex_direction: FlexDirection::Column,
                max_width: px(match () {
                    () if long && narrow => 168,
                    () if long => 190,
                    () if narrow => 130,
                    () if low => 146,
                    () => 190,
                }),
                ..default()
            };
            p.spawn((words, Pickable::IGNORE)).with_children(|p| {
                p.spawn(label(text, &fonts.bold, if long { 18.0 } else { 21.0 }, INK));
                if !small.is_empty() {
                    p.spawn(label(small, &fonts.text, 15.0, INK));
                }
            });
            if !long {
                p.spawn((pictures.show(Picture::Arrow, false, 30.0), UiTransform::default(), Beckons));
            }
        });
    });
}

/// Whether a test needs a question before it begins: nobody should get into one by accident. One that was cut
/// off goes on without.
fn asks_first(book: &Book, goal: Goal) -> bool {
    if book.save.round.as_ref().is_some_and(|p| Goal::of(p.round()) == goal) {
        return false;
    }
    match goal {
        Goal::Exam => book.save.open_exam(book.direction()).is_none(),
        Goal::Stage(id, CHECKPOINT) if book.save.open_test(book.direction(), id).is_some() => false,
        Goal::Stage(id, CHECKPOINT) => {
            let learned = |j: &Journey| j.passed.contains_key(id) || (0..CHECKPOINT).all(|s| j.finished(id, s));
            !book.save.journey().is_some_and(learned)
        }
        _ => false,
    }
}

/// What the exam wins: the tile, or the knot between the two kinds of Portuguese.
fn prize(p: &mut ChildSpawnerCommands, book: &Book, size: f32) {
    let slot = Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() };
    p.spawn((slot, Pickable::IGNORE)).with_children(|p| {
        if book.direction().is_contrast() {
            p.spawn(glazed::plate(book.to(), glazed::State::Won, size));
        } else {
            p.spawn(glazed::small(book.to(), Level::A1, glazed::State::Won, size));
        }
    });
}

/// How much of the exam has to be right, and what it wins.
fn needed(book: &Book) -> String {
    let of = counts(book.direction());
    let need = (of * u32::from(PASS)).div_ceil(100);
    let mut text = tr(book, if book.direction().is_contrast() { "exam.need.between" } else { "exam.need" }).to_string();
    for (key, n) in [("{need}", need), ("{all}", of), ("{each}", NEED_EACH.0), ("{of}", NEED_EACH.1)] {
        text = text.replace(key, &n.to_string());
    }
    text
}

/// What a test is, and a way into it and out of it, both as large.
fn question(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    pictures: &Pictures,
    book: &Book,
    all: &[Stop],
    goal: Goal,
    low: bool,
) {
    // Held sideways a phone has just the height for it.
    let (high, edge, picture) = if low { (52.0, 14.0, 44.0) } else { (64.0, 24.0, 72.0) };
    // With an exam that waits, the question is whether to lose it.
    let waits = goal == Goal::Exam && book.save.open_exam(book.direction()).is_some();
    let (game, text, yes) = match goal {
        Goal::Exam if waits => (Game::Exam, tr(book, "exam.ask.anew").into(), "exam.anew"),
        Goal::Stage(id, _) => {
            let units = all.iter().find(|s| s.id == id).map_or(&[][..], |s| &s.units);
            let names: Vec<&str> = units.iter().map(|u| u.title.get(book.from())).collect();
            (Game::Checkpoint, tr(book, "test.ask").replace("{unit}", &names.join(", ")), "place.skip")
        }
        _ => {
            let key = if book.direction().is_contrast() { "exam.ask.between" } else { "exam.ask" };
            (Game::Exam, tr(book, key).into(), "exam.start")
        }
    };
    let card = Node {
        // There is more to say about the exam than about a test.
        width: px(if low && goal == Goal::Exam { 480 } else { 350 }),
        margin: UiRect::vertical(Val::Auto),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        padding: UiRect::axes(px(26), px(edge)),
        row_gap: px(if low { 10 } else { 14 }),
        border_radius: BorderRadius::all(px(30)),
        ..default()
    };
    p.spawn((Moves::up(0.0), ui::unseen(), ui::paper(PAPER), card)).with_children(|p| {
        let head = Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() };
        p.spawn((head, Pickable::IGNORE)).with_children(|p| {
            if goal == Goal::Exam {
                prize(p, book, picture);
            } else {
                p.spawn(pictures.show(pictures::of(game, by_the_water(goal, book)), false, picture));
            }
            p.spawn(label(tr(book, key(game, by_the_water(goal, book))), &fonts.bold, 25.0, INK));
        });
        p.spawn((label(text, &fonts.text, if low { 15.0 } else { 17.0 }, INK), TextLayout::justify(Justify::Center)));
        if goal == Goal::Exam && !waits {
            p.spawn((label(needed(book), &fonts.bold, 15.0, INK), TextLayout::justify(Justify::Center)));
        }
        let word = |key| (label(tr(book, key), &fonts.bold, 21.0, INK), TextLayout::justify(Justify::Center));
        // The large yellow button never takes anything away.
        if waits {
            p.spawn((button(SUN, 0.15, high), Choice::Back, GoOn)).with_child(word("back"));
            p.spawn((button(OPEN, 0.22, high), Choice::Play(goal))).with_child(word(yes));
            return;
        }
        p.spawn((button(SUN, 0.15, high), Choice::Play(goal), GoOn)).with_child(word(yes));
        p.spawn((button(OPEN, 0.22, high), Choice::Back)).with_child(word("back"));
    });
}

fn choose(
    mut commands: Commands,
    book: Res<Book>,
    choices: Query<(&Tap, &Choice, Has<GoOn>)>,
    keys: Res<ButtonInput<KeyCode>>,
    args: Res<Args>,
    time: Res<Time>,
    mut page: ResMut<Page>,
    (mut asking, mut next): (ResMut<Asking>, ResMut<NextState<Scene>>),
    mut effects: MessageWriter<Effect>,
    mut waited: Local<f32>,
) {
    *waited += time.delta_secs();
    if choices.is_empty() {
        *waited = 0.0;
    }
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) || args.auto && *waited > 3.5;
    let turned = match page.chapter {
        n if keys.just_pressed(KeyCode::ArrowRight) && n + 1 < PLACES.len() => Some(Choice::Chapter(n + 1)),
        n if keys.just_pressed(KeyCode::ArrowLeft) && n > 0 => Some(Choice::Chapter(n - 1)),
        _ => None,
    };
    let by_key = turned.or_else(|| choices.iter().find(|c| enter && c.2).map(|c| *c.1));
    let Some(choice) = by_key.or_else(|| choices.iter().find(|c| c.0.hit).map(|c| *c.1)) else { return };
    *waited = 0.0;
    effects.write(if choice == Choice::Locked { Effect::Near } else { Effect::Tap });
    match choice {
        Choice::Chapter(chapter) => {
            // The first stop of that chapter. In the contrast course a stop is a whole chapter.
            let unit = &a1().units[chapter * 3].id;
            *page = Page { chapter, stop: page.stop, asks: None };
            commands.queue(move |world: &mut World| {
                let all = all_stops(world.resource::<Book>().direction());
                if let Some(at) = all.iter().position(|s| s.units.iter().any(|u| u.id == *unit)) {
                    world.resource_mut::<Page>().stop = at;
                }
            });
        }
        Choice::Stop(stop) => page.stop = stop,
        Choice::Play(goal) if page.asks != Some(goal) && asks_first(&book, goal) => page.asks = Some(goal),
        // It is asked what that means first.
        Choice::Anew => page.asks = Some(Goal::Exam),
        Choice::Play(goal) => {
            // Whoever was told what is lost, and wants it all the same.
            commands.insert_resource(Anew(goal == Goal::Exam && page.asks == Some(goal)));
            commands.trigger(Begin(goal));
        }
        Choice::Back => page.asks = None,
        Choice::Plan => {
            *asking = Asking::Plan;
            next.set(Scene::Arrival);
        }
        Choice::Wall => commands.trigger(Visit(Scene::Way)),
        Choice::Locked => {}
    }
}

/// From the title and from the end of a round to the way through the course.
fn go_on(
    mut commands: Commands,
    (pressed, enough): (Query<&Tap, With<GoOn>>, Query<&Tap, With<Enough>>),
    mut resting: ResMut<Resting>,
    buttons: Query<(), With<GoOn>>,
    keys: Res<ButtonInput<KeyCode>>,
    args: Res<Args>,
    time: Res<Time>,
    (book, running): (Res<Book>, Res<Running>),
    (asks, windows): (Query<Entity, With<AsksNext>>, Query<&Window, With<PrimaryWindow>>),
    at: Res<State<Scene>>,
    mut next: ResMut<NextState<Scene>>,
    mut effects: MessageWriter<Effect>,
    mut exit: MessageWriter<AppExit>,
    mut waited: Local<f32>,
) {
    let scene = *at.get();
    if buttons.is_empty() || !matches!(scene, Scene::Arrival | Scene::Festival) {
        *waited = 0.0;
        return;
    }
    *waited += time.delta_secs();
    if args.long && scene == Scene::Festival && *waited > 3.0 {
        exit.write(AppExit::Success);
    }
    if enough.iter().any(|t| t.hit) {
        effects.write(Effect::Tap);
        resting.0 = true;
        next.set(Scene::Arrival);
        return;
    }
    let auto = args.auto && *waited > if scene == Scene::Arrival { 4.0 } else { 9.0 };
    let yes = keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) || auto;
    if !yes && !pressed.iter().any(|t| t.hit) {
        return;
    }
    *waited = 0.0;
    effects.write(Effect::Tap);
    if let Ok(result) = asks.single() {
        commands.entity(result).despawn();
        ask_for_voices(&mut commands, windows.single().is_ok_and(|w| w.width() > w.height() * 1.2));
        return;
    }
    // Who did not know it yet begins to learn it at once.
    if let (Scene::Festival, Some(goal)) = (scene, running.then) {
        commands.trigger(Begin(goal));
        return;
    }
    // The very first time leads straight into the water.
    let new = is_beginner(&book);
    if scene == Scene::Arrival && new {
        let all = all_stops(book.direction());
        commands.trigger(Begin(self::next(all, &Journey::default(), None, Exam::Closed)));
    } else if scene == Scene::Festival && book.save.badge_to_show().is_some() {
        commands.trigger(Visit(Scene::Way));
    } else {
        next.set(Scene::Way);
    }
}

/// Whether nothing was won yet. Who passed a test without playing any stage is no beginner.
fn is_beginner(book: &Book) -> bool {
    book.save.journey().is_none_or(|j| j.stages.is_empty() && j.passed.is_empty())
}

/// Escape, Back on Android, or the arrow of a round: out of a round to the way, from there to the title, and out of the game.
fn back(
    mut commands: Commands,
    keys: Res<ButtonInput<Key>>,
    out: Query<&Tap, With<Out>>,
    at: Res<State<Scene>>,
    mut next: ResMut<NextState<Scene>>,
    mut book: ResMut<Book>,
    mut running: ResMut<Running>,
    mut asking: ResMut<Asking>,
    mut page: ResMut<Page>,
    mut exit: MessageWriter<AppExit>,
) {
    // Android has a name for its Back button but no place on a keyboard.
    if !(keys.just_pressed(Key::Escape) || keys.just_pressed(Key::BrowserBack) || out.iter().any(|t| t.hit)) {
        return;
    }
    match at.get() {
        Scene::Round => {
            // It goes on where it was. An exam and the test of a unit wait however long it takes, and any other round until
            // another one begins.
            if let Some(play) = running.play.take().filter(|p| p.is_exam() || p.has_begun()) {
                book.save.keep_open(&play);
            }
            book.keep();
            next.set(Scene::Way);
        }
        Scene::Festival if book.save.badge_to_show().is_some() => commands.trigger(Visit(Scene::Way)),
        Scene::Festival => next.set(Scene::Way),
        // It has its own way back.
        Scene::Wall => {}
        Scene::Way if page.asks.is_some() => page.asks = None,
        Scene::Way => next.set(Scene::Arrival),
        // Out of a question first.
        _ if matches!(*asking, Asking::Settings | Asking::Plan) => *asking = Asking::Nothing,
        _ if *asking == Asking::Learns => *asking = Asking::Speaks,
        _ if *asking == Asking::Speaks && book.save.started => *asking = Asking::Nothing,
        _ => leave(&mut exit),
    }
}

/// As if somebody had pressed the button for a new exam, which needs voices.
#[cfg(test)]
pub fn ask_for_a_new_exam(world: &mut World) {
    world.resource_mut::<Page>().asks = Some(Goal::Exam);
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::laid;
    use falatide_core::{Lang, path::stops, play::Play, progress::Settings, round::Maker};

    #[test]
    fn the_game_opens_where_the_next_stage_is() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        assert_eq!(opens_in(&book), "harbour", "the very first start");
        let finish = |book: &mut Book, id: &str| {
            (0..STAGES).for_each(|s| _ = book.save.journey_mut().finish(id, s));
            book.save.journey_mut().passed.insert(id.into(), 90);
        };
        ["u01", "u02"].iter().for_each(|u| finish(&mut book, u));
        assert_eq!(opens_in(&book), "harbour");
        finish(&mut book, "u03");
        assert_eq!(opens_in(&book), "cafe");
        // Old words that are due come with the tide, but the place stays.
        let long_ago = falatide_core::progress::Now { secs: 1_000_000, day: 11 };
        for w in &a1().units[0].words {
            book.save.journey_mut().learn(&w.id, falatide_core::fsrs::Grade::Good, long_ago);
        }
        assert_eq!(opens_in(&book), "cafe");
        a1().units.iter().for_each(|u| finish(&mut book, &u.id));
        assert_eq!(opens_in(&book), "harbour", "everything is done");
    }

    #[test]
    fn no_name_promises_water_where_there_is_none() {
        use falatide_core::{Lang, content::interface};
        let all = stops(a1(), Direction::DEFAULT);
        let wet = |t: &str| {
            let t = t.to_lowercase();
            [
                "water", "bottle", "harbour", "stone", "água", "garrafa", "porto", "pedra", "agua", "botella",
                "puerto", "piedra",
            ]
            .iter()
            .any(|w| t.contains(w))
        };
        for stop in &all {
            for (stage, game) in stop.games().into_iter().enumerate() {
                let water = chapter(stop.id) == 0;
                assert_eq!(water, ["u01", "u02", "u03"].contains(&stop.id));
                for lang in Lang::ALL {
                    let name = interface(key(game, water), lang).unwrap();
                    assert!(water || !wet(name), "{} {stage}: {name}", stop.id);
                }
                let picture = pictures::of(game, water);
                assert!(water || !matches!(picture, Picture::Bottle | Picture::Stones), "{} {stage}", stop.id);
            }
        }
    }

    #[test]
    fn old_words_come_to_the_place_of_the_next_stage() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        assert!(by_the_water(Goal::Tide, &book));
        for u in ["u01", "u02", "u03"] {
            (0..STAGES).for_each(|s| _ = book.save.journey_mut().finish(u, s));
            book.save.journey_mut().passed.insert(u.into(), 90);
        }
        assert!(!by_the_water(Goal::Tide, &book) && by_the_water(Goal::Stage("u01", 0), &book));
        assert_eq!(key(Game::HighTide, false), "game.tide.land");
    }

    #[test]
    fn the_way_goes_on_past_what_has_no_scene_yet() {
        let all = stops(a1(), Direction::DEFAULT);
        let mut j = Journey::default();
        assert_eq!(next(&all, &j, None, Exam::Closed), Goal::Stage("u01", 0));
        let mut played = Vec::new();
        for _ in 0..24 * STAGES {
            let Goal::Stage(id, stage) = next(&all, &j, None, Exam::Closed) else { break };
            let at = all.iter().position(|s| s.id == id).unwrap();
            assert_eq!(stands(&all, at, stage, &j), Stage::Open, "{id} {stage}");
            assert!(j.finish(id, stage));
            if stage == STAGES - 1 {
                j.passed.insert(id.into(), 90);
            }
            assert_eq!(stands(&all, at, stage, &j), Stage::Done);
            played.push((at, stage));
        }
        assert!(played.len() >= 24 * 3 && played.is_sorted());
        assert_eq!(played.last().unwrap().0, 23);
    }

    #[test]
    fn the_exam_waits_for_its_recordings() {
        let all = stops(a1(), Direction::DEFAULT);
        let mut j = Journey::default();
        for s in &all {
            (0..STAGES).for_each(|n| _ = j.finish(s.id, n));
            j.passed.insert(s.id.into(), 90);
        }
        // Notices alone are not enough: there are orders, questions and sentences to say as well.
        let few = |id: &str| a1().units.iter().flat_map(|u| &u.notices).any(|n| n.id == id);
        let enough = |_: &str| true;
        assert_eq!(Exam::new(Direction::DEFAULT, true, true, few), Exam::Recordings);
        assert_eq!(Exam::new(Direction::DEFAULT, true, true, enough), Exam::Open);
        assert_eq!(Exam::new(Direction::DEFAULT, true, false, enough), Exam::Voices);
        assert_eq!(Exam::new(Direction::DEFAULT, false, true, enough), Exam::Closed);
        assert_eq!(next(&all, &j, None, Exam::Open), Goal::Exam);
        for exam in [Exam::Recordings, Exam::Rest, Exam::Voices, Exam::Closed] {
            assert_eq!(next(&all, &j, None, exam), Goal::Tide, "there is always something to play");
        }
        for lang in falatide_core::Lang::ALL {
            for key in ["exam.wait", "exam.rest", "exam.quiet"] {
                assert!(falatide_core::content::interface(key, lang).is_some_and(|t| t.len() > 20));
            }
        }
    }

    #[test]
    fn the_plan_opens_from_the_way() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin)).insert_state(Scene::Way);
        app.insert_resource(Book::open(&Args { auto: true, ..default() })).init_resource::<Args>();
        app.init_resource::<ButtonInput<KeyCode>>().init_resource::<Page>().init_resource::<Asking>();
        app.add_message::<Effect>().add_systems(Update, choose);
        let mut tap = Tap::default();
        tap.press();
        app.world_mut().spawn((tap, Choice::Plan));
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<Asking>(), Asking::Plan);
        assert_eq!(*app.world().resource::<State<Scene>>().get(), Scene::Arrival);
    }

    #[test]
    fn who_turns_back_finds_the_signs_that_were_there() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::state::app::StatesPlugin));
        app.init_asset::<Image>().insert_state(Scene::Way).insert_resource(Here::at("harbour"));
        app.init_resource::<Page>().init_resource::<Signs>().add_systems(Update, signs);
        let turn = |app: &mut App, chapter: usize| {
            app.world_mut().resource_mut::<Page>().chapter = chapter;
            app.update();
        };
        let mut sheets = vec![];
        for (n, place) in PLACES.into_iter().enumerate() {
            turn(&mut app, n);
            assert!(app.world().resource::<Signs>().sheets(place).is_some(), "{place} is not asked for");
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            let both = [0, 1].map(|_| Some(images.add(Image::default())));
            sheets.push(both.clone());
            app.world_mut().resource_mut::<Signs>().come(place, both);
        }
        // Who asks again gets new ones.
        for n in (0..PLACES.len()).rev().chain([5, 2, 7]) {
            turn(&mut app, n);
            let signs = app.world().resource::<Signs>();
            assert!(PLACES.iter().zip(&sheets).all(|(p, both)| signs.sheets(p) == Some(both)), "back at {n}");
        }
        app.world_mut().resource_mut::<NextState<Scene>>().set(Scene::Arrival);
        app.update();
        let signs = app.world().resource::<Signs>();
        let left: Vec<_> = PLACES.into_iter().filter(|p| signs.sheets(p).is_some()).collect();
        assert_eq!(left, ["harbour"], "only the place where the player is");
        assert_eq!(signs.sheets("harbour"), Some(&sheets[0]));
    }

    #[test]
    fn nobody_gets_into_a_test_by_accident() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        let test = Goal::Stage("u01", CHECKPOINT);
        assert!(asks_first(&book, test) && asks_first(&book, Goal::Exam));
        assert!(!asks_first(&book, Goal::Stage("u01", 0)) && !asks_first(&book, Goal::Tide));
        let direction = book.direction();
        let finish = |book: &mut Book, all: std::ops::Range<usize>| {
            all.for_each(|s| _ = book.save.journey_of(direction).finish("u01", s));
        };
        finish(&mut book, 0..CHECKPOINT - 1);
        assert!(asks_first(&book, test), "one stage is missing");
        finish(&mut book, CHECKPOINT - 1..CHECKPOINT);
        assert!(!asks_first(&book, test), "all of it was taught");
        assert!(asks_first(&book, Goal::Stage("u02", CHECKPOINT)));
        book.save.journey_of(direction).passed.insert("u02".into(), 80);
        assert!(!asks_first(&book, Goal::Stage("u02", CHECKPOINT)), "passed before");
    }

    #[test]
    fn a_finished_place_is_looked_at_before_the_next() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        let finish = |book: &mut Book, id: &str| {
            (0..STAGES).for_each(|s| _ = book.save.journey_mut().finish(id, s));
            book.save.journey_mut().passed.insert(id.into(), 90);
        };
        ["u01", "u02"].iter().for_each(|u| finish(&mut book, u));
        assert!(!moves_on(&book, "harbour"));
        finish(&mut book, "u03");
        assert!(moves_on(&book, "harbour") && !moves_on(&book, "cafe"));
        a1().units.iter().for_each(|u| finish(&mut book, &u.id));
        assert!(!moves_on(&book, "island"), "there is no next one");
    }

    #[test]
    fn after_the_exam_nothing_has_to_be_done() {
        let all = stops(a1(), Direction::DEFAULT);
        let mut j = Journey::default();
        for s in &all {
            (0..STAGES).for_each(|n| _ = j.finish(s.id, n));
            j.passed.insert(s.id.into(), 90);
        }
        let long_ago = falatide_core::progress::Now { secs: 1_000_000, day: 11 };
        j.learn("hello", falatide_core::fsrs::Grade::Good, long_ago);
        assert_eq!(next(&all, &j, None, Exam::Open), Goal::Exam, "one word is no reason to wait");
        j.exam = Some(90);
        assert_eq!(next(&all, &j, None, Exam::Open), Goal::Tide);
        assert_eq!(next(&all, &j, Some(Game::HighTide), Exam::Open), Goal::Exam, "never twice, and only offered");
        j.cards.clear();
        assert_eq!(next(&all, &j, None, Exam::Open), Goal::Exam);
    }

    #[test]
    fn who_passed_a_test_is_no_beginner() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        assert!(is_beginner(&book));
        book.save.journey_mut().passed.insert("u01".into(), 80);
        assert!(!is_beginner(&book));
    }

    #[test]
    fn later_places_are_locked() {
        let all = stops(a1(), Direction::DEFAULT);
        let j = Journey::default();
        assert_eq!(stands(&all, 0, 1, &j), Stage::Locked);
        assert_eq!(stands(&all, 5, 0, &j), Stage::Locked);
    }

    #[test]
    fn everything_on_the_page_has_a_name() {
        let book = Book::open(&Args { auto: true, ..default() });
        for p in PLACES {
            assert!(!tr(&book, &format!("place.{p}")).is_empty(), "{p}");
        }
        for s in stops(a1(), Direction::DEFAULT) {
            assert!(
                s.games()
                    .into_iter()
                    .all(|g| !tr(&book, key(g, true)).is_empty() && !tr(&book, key(g, false)).is_empty())
            );
        }
    }

    /// Every place in every language, for somebody who begins, who is half way, who may take the exam and who has passed
    /// it, with old words to repeat and without.
    #[test]
    fn the_whole_page_is_seen_on_every_screen() {
        let long_ago = falatide_core::progress::Now { secs: 1_000_000, day: 11 };
        let mut bad = Vec::new();
        for (screen, holes) in laid::SCREENS {
            let mut app = laid::app(screen, holes);
            let sides = Sides::of(screen, holes);
            for (n, from) in Lang::ALL.into_iter().enumerate() {
                let to = Lang::ALL.into_iter().rev().find(|l| Direction::new(from, *l).is_some()).unwrap();
                for state in 0..8 {
                    let mut book = Book::open(&Args { auto: true, ..default() });
                    (book.save.settings.from, book.save.settings.to) = (from, to);
                    let all = all_stops(book.direction());
                    let done = if state == 0 {
                        0
                    } else if state == 1 {
                        all.len() / 2
                    } else {
                        all.len()
                    };
                    for stop in &all[..done] {
                        (0..STAGES).for_each(|s| _ = book.save.journey_mut().finish(stop.id, s));
                        book.save.journey_mut().passed.insert(stop.id.into(), 90);
                    }
                    if matches!(state, 1 | 5 | 7) {
                        for w in a1().units.iter().flat_map(|u| &u.words).take(60) {
                            book.save.journey_mut().learn(&w.id, falatide_core::fsrs::Grade::Good, long_ago);
                        }
                        book.save.journey_mut().repeats.stages = 9;
                    }
                    book.save.journey_mut().exam = matches!(state, 4 | 5 | 7).then_some(80);
                    if state > 5 {
                        // An exam waits, before the first one was passed and after it.
                        let (direction, blank) = (book.direction(), Journey::default());
                        let rng = falatide_core::rng::Rng::new(3);
                        let mut maker = Maker { course: a1(), stops: all, direction, journey: &blank, now: now(), rng };
                        book.save.keep_open(&Play::new(maker.exam(), direction, &Settings::default()));
                    }
                    let exam = if state == 2 { Exam::Rest } else { Exam::Open };
                    // Every other one, and all of them in some language.
                    for chapter in
                        (0..PLACES.len()).filter(|c| (c + n + state) % 2 == 0 || matches!(state, 3 | 6) && *c == n)
                    {
                        let mine: Vec<usize> =
                            (0..all.len()).filter(|i| super::chapter(all[*i].id) == chapter).collect();
                        let asks = (matches!(state, 3 | 6) && chapter == n).then_some(Goal::Exam);
                        let page = Page { chapter, stop: mine[(chapter + state + n) % mine.len()], asks };
                        let e = app.world_mut().spawn((Free, crate::frame::whole(AlignItems::Stretch))).id();
                        let e = app.world_mut().spawn((panel(), ChildOf(e))).id();
                        let fonts = Fonts { bold: default(), text: default() };
                        let looks = (&fonts, &Pictures::blank(), &Signs::default());
                        let here = Here::at("harbour");
                        let mut commands = app.world_mut().commands();
                        lay(&mut commands, e, looks, &book, &here, None, exam, &page, sides, 0.0);
                        (0..2).for_each(|_| app.update());
                        let what = format!("{screen} {} {from:?} {state} {}", holes.top, PLACES[chapter]);
                        let found = laid::cut_off(&mut app, screen, holes);
                        let found = found.into_iter().chain(laid::words_cut_off(&mut app, screen, holes));
                        bad.extend(found.map(|b| format!("{what}: {b}")));
                        laid::clear(&mut app);
                    }
                }
            }
        }
        let some: Vec<_> = bad.iter().step_by(bad.len() / 40 + 1).cloned().collect();
        assert!(bad.is_empty(), "{}\n{}", bad.len(), some.join("\n"));
    }

    /// The question before every exam, new or with one that waits, and the page of a unit whose test waits.
    #[test]
    fn what_waits_and_what_is_needed_has_room() {
        let mut bad = Vec::new();
        for (screen, holes) in laid::SCREENS {
            let mut app = laid::app(screen, holes);
            let sides = Sides::of(screen, holes);
            for direction in Direction::all() {
                for state in 0..3 {
                    let mut book = Book::open(&Args { auto: true, ..default() });
                    (book.save.settings.from, book.save.settings.to) = (direction.from(), direction.to());
                    let (all, blank) = (all_stops(direction), Journey::default());
                    let rng = falatide_core::rng::Rng::new(3);
                    let mut maker = Maker { course: a1(), stops: all, direction, journey: &blank, now: now(), rng };
                    let round = if state == 2 { maker.stage(0, CHECKPOINT) } else { maker.exam() };
                    if state > 0 {
                        book.save.keep_open(&Play::new(round, direction, &Settings::default()));
                    }
                    assert_eq!(book.save.open_test(direction, all[0].id).is_some(), state == 2);
                    let page = Page { chapter: 0, stop: 0, asks: (state < 2).then_some(Goal::Exam) };
                    let e = app.world_mut().spawn((Free, crate::frame::whole(AlignItems::Stretch))).id();
                    let e = app.world_mut().spawn((panel(), ChildOf(e))).id();
                    let fonts = Fonts { bold: default(), text: default() };
                    let looks = (&fonts, &Pictures::blank(), &Signs::default());
                    let mut commands = app.world_mut().commands();
                    lay(&mut commands, e, looks, &book, &Here::at("harbour"), None, Exam::Open, &page, sides, 0.0);
                    (0..2).for_each(|_| app.update());
                    let found = laid::cut_off(&mut app, screen, holes);
                    let found = found.into_iter().chain(laid::words_cut_off(&mut app, screen, holes));
                    bad.extend(found.map(|b| format!("{screen} {} {} {state}: {b}", holes.top, direction.key())));
                    laid::clear(&mut app);
                }
            }
        }
        let some: Vec<_> = bad.iter().step_by(bad.len() / 40 + 1).cloned().collect();
        assert!(bad.is_empty(), "{}\n{}", bad.len(), some.join("\n"));
    }
}
