// SPDX-License-Identifier: Apache-2.0
//! The exam has parts. Between two of them is a page to take a breath, and at the end there is one for each skill, which
//! tells line by line what went well and what is worth another look.

use crate::{
    book::Book,
    festival::AsksNext,
    frame::{GoOn, OfTask, Only, Out, Scene, paper_button, tr},
    insets::Insets,
    labels::is_low,
    pictures::Pictures,
    ui::{self, CORAL, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, label, paper},
    verdict,
    voice::{self, Effect},
    way::{self, OPEN},
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    content::{Skill, a1},
    exam::PARTS,
    play::{CanDone, Exam, Play},
    round::Round,
};

/// The skills of a round, one for each part of it, in their order.
pub fn of(round: &Round) -> Vec<Skill> {
    let mut all: Vec<Skill> = (0..round.tasks.len()).filter_map(|i| round.skill(i)).collect();
    all.dedup();
    all
}

/// Where a task is in its part: the skill, which one it is, from 1, and how many there are.
pub fn place(round: &Round, task: usize) -> Option<(Skill, usize, usize)> {
    let last = round.tasks.len().checked_sub(1)?;
    let task = task.min(last);
    let skill = round.skill(task)?;
    let same = |i: &usize| round.skill(*i) == Some(skill);
    let before = (0..task).rev().take_while(same).count();
    let after = (task + 1..=last).take_while(same).count();
    Some((skill, before + 1, before + 1 + after))
}

/// One thing that a learner can do.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    /// False for what is worth another look. Nobody is told that they cannot do it: few tasks were asked for each.
    pub good: bool,
    /// Where in the town it can be practised.
    pub place: String,
}

/// One skill in the result of an exam.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub skill: Skill,
    pub right: usize,
    pub asked: usize,
    pub lines: Vec<Line>,
}

/// The result of the last exam. The card with the points leads to it.
#[derive(Resource, Clone, Debug, Default)]
pub struct Result(pub Vec<Part>);

/// What an exam showed, skill by skill. Between the two kinds of Portuguese there is no such table.
pub fn result(book: &Book, exam: &Exam) -> Vec<Part> {
    let title = |id: &str| a1().unit(id).map_or("", |u| u.title.get(book.from())).to_string();
    let text = |id: &str| a1().can_do.iter().find(|c| c.id == id).map_or("", |c| c.text.get(book.from())).to_string();
    let part = |skill: Skill| {
        let own: Vec<_> = exam.can.iter().filter(|c| c.skill == skill).collect();
        let lines = own.iter().map(|c| Line { text: text(c.id), good: c.went_well(), place: title(c.unit) }).collect();
        let sum = |of: fn(&CanDone) -> u32| own.iter().map(|c| of(c)).sum::<u32>() as usize;
        Part { skill, right: sum(|c| c.right), asked: sum(|c| c.of), lines }
    };
    PARTS.into_iter().map(part).filter(|p| !p.lines.is_empty()).collect()
}

/// Leads from the card to the lines.
#[derive(Component)]
pub struct Details;

#[derive(Component, Clone, Copy)]
struct Turn(usize);

#[derive(Component)]
struct Page;

/// Which page is open.
#[derive(Resource)]
struct Open(usize);

pub struct PartsPlugin;

impl Plugin for PartsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Result>()
            .add_systems(OnExit(Scene::Festival), |mut commands: Commands| commands.remove_resource::<Open>())
            .add_systems(Update, (turn, fill).chain().run_if(in_state(Scene::Festival)));
    }
}

/// Opens the lines without the card before them.
pub fn open(commands: &mut Commands, all: Vec<Part>) {
    commands.insert_resource(Result(all));
    commands.insert_resource(Open(0));
}

/// So that both pages can be looked at without an exam: `--page lines` and `--page pause`.
pub fn example(book: &Book) -> Vec<Part> {
    let part = |skill, right| {
        let own = a1().can_do.iter().filter(|c| c.skill == skill).enumerate();
        let place =
            |id: &String| a1().units.iter().find(|u| u.can_do.contains(id)).map_or("", |u| u.title.get(book.from()));
        let lines = own.map(|(i, c)| Line {
            text: c.text.get(book.from()).into(),
            good: i % 4 != 2,
            place: place(&c.id).into(),
        });
        Part { skill, right, asked: if skill == Skill::Speaking { 5 } else { 12 }, lines: lines.collect() }
    };
    PARTS.into_iter().zip([10, 11, 8, 8, 3]).map(|(skill, right)| part(skill, right)).collect()
}

fn name(book: &Book, skill: Skill) -> &'static str {
    tr(book, &format!("skill.{skill:?}").to_lowercase())
}

/// The part that an exam goes on with, such as "Part 3 of 5: Sentences".
pub fn next(book: &Book, play: &Play) -> String {
    let all = of(play.round());
    let Some((skill, ..)) = place(play.round(), play.progress().0) else { return String::new() };
    let at = all.iter().position(|s| *s == skill).unwrap_or(0);
    title(book, at, &all)
}

fn title(book: &Book, at: usize, all: &[Skill]) -> String {
    let text = tr(book, "part.name").replace("{n}", &(at + 1).to_string()).replace("{all}", &all.len().to_string());
    text.replace("{skill}", name(book, all[at]))
}

/// How the lines fit a screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sizes {
    low: bool,
    wide: f32,
    /// So many of them at a time.
    most: usize,
}

impl Sizes {
    fn of(screen: Vec2, free: Insets) -> Self {
        /// The longest line in three rows with its place, and the gap below it.
        const ROW: f32 = 81.0;
        let room = screen - Vec2::new(free.left + free.right, free.top + free.bottom);
        let low = is_low(screen);
        let rows = |high: f32| ((high / ROW) as usize).max(2);
        if low {
            // Held sideways a phone has them in two columns.
            Sizes { low, wide: (room.x - 24.0).min(760.0), most: 2 * rows(room.y - 190.0) }
        } else {
            Sizes { low, wide: 350.0, most: rows(room.y - 210.0) }
        }
    }
}

/// Every skill has its page, and one with too many lines has more. None of them has a single line left over.
fn pages(all: &[Part], most: usize) -> Vec<(usize, std::ops::Range<usize>)> {
    let mut out = Vec::new();
    for (n, part) in all.iter().enumerate() {
        let lines = part.lines.len();
        let each = lines.div_ceil(lines.div_ceil(most).max(1)).max(1);
        out.extend((0..lines.max(1)).step_by(each).map(|from| (n, from..(from + each).min(lines))));
    }
    out
}

fn turn(
    mut commands: Commands,
    details: Query<&Tap, With<Details>>,
    turns: Query<(&Tap, &Turn)>,
    keys: Res<ButtonInput<KeyCode>>,
    cards: Query<(Entity, &Only), Without<ChildOf>>,
    mut open: Option<ResMut<Open>>,
    mut effects: MessageWriter<Effect>,
) {
    if details.iter().any(|t| t.hit) {
        effects.write(Effect::Tap);
        // The card makes room, and what comes after it comes after the lines.
        for (e, _) in cards.iter().filter(|(_, o)| o.0 == Scene::Festival) {
            commands.entity(e).remove::<AsksNext>().try_despawn();
        }
        commands.insert_resource(Open(0));
        return;
    }
    let Some(open) = &mut open else { return };
    let key = [(KeyCode::ArrowRight, 1), (KeyCode::ArrowLeft, -1)].into_iter().find(|(k, _)| keys.just_pressed(*k));
    let by_key = key.and_then(|(_, by)| {
        let to = open.0.checked_add_signed(by)?;
        turns.iter().find(|(_, t)| t.0 == to).map(|_| to)
    });
    if let Some(to) = by_key.or_else(|| turns.iter().find(|t| t.0.hit).map(|t| t.1.0)) {
        effects.write(Effect::Tap);
        open.0 = to;
    }
}

fn fill(
    mut commands: Commands,
    (fonts, book, pictures): (Res<Fonts>, Res<Book>, Res<Pictures>),
    result: Res<Result>,
    open: Option<ResMut<Open>>,
    old: Query<Entity, With<Page>>,
    (windows, ui, insets): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>, Res<Insets>),
    mut had: Local<Option<Sizes>>,
) {
    let (Some(mut open), Ok(w)) = (open, windows.single()) else { return };
    let sizes = Sizes::of(w.size() / ui.0, insets.units(w, ui.0));
    if !open.is_changed() && *had == Some(sizes) {
        return;
    }
    *had = Some(sizes);
    let all = pages(&result.0, sizes.most);
    if all.is_empty() {
        return;
    }
    // A window that was turned may have fewer pages.
    let at = open.bypass_change_detection();
    at.0 = at.0.min(all.len() - 1);
    old.iter().for_each(|e| commands.entity(e).despawn());
    lay(&mut commands, (&fonts, &pictures), &book, &result.0, at.0, sizes);
}

/// In the middle of the screen.
fn middle() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(10),
        ..default()
    }
}

fn card(wide: f32, low: bool) -> Node {
    Node {
        width: px(wide),
        flex_direction: FlexDirection::Column,
        padding: UiRect::axes(px(20), px(if low { 12 } else { 16 })),
        row_gap: px(if low { 7 } else { 10 }),
        border_radius: BorderRadius::all(px(26)),
        ..default()
    }
}

/// One page of the lines.
fn lay(
    commands: &mut Commands,
    (fonts, pictures): (&Fonts, &Pictures),
    book: &Book,
    result: &[Part],
    at: usize,
    sizes: Sizes,
) {
    let all = pages(result, sizes.most);
    let (n, lines) = all[at].clone();
    let part = &result[n];
    commands.spawn((Page, Only(Scene::Festival), Free, middle(), Pickable::IGNORE)).with_children(|p| {
        let ways = [at.checked_sub(1), Some(at + 1).filter(|n| *n < all.len())].map(|n| n.map(Turn));
        way::head(p, fonts, pictures, name(book, part.skill), ways, 0.0, (350.0, false));
        p.spawn((paper(PAPER), card(sizes.wide, sizes.low))).with_children(|p| {
            let count = format!("{} / {}", part.right, part.asked);
            let count = match part.skill {
                Skill::Speaking => format!("{}: {count}", tr(book, "can.said")),
                _ => count,
            };
            p.spawn(label(count, &fonts.bold, 18.0, SEA));
            let rows = Node {
                flex_wrap: if sizes.low { FlexWrap::Wrap } else { FlexWrap::NoWrap },
                flex_direction: if sizes.low { FlexDirection::Row } else { FlexDirection::Column },
                column_gap: px(20),
                row_gap: px(9),
                ..default()
            };
            p.spawn((rows, Pickable::IGNORE)).with_children(|p| {
                let own = if sizes.low { (sizes.wide - 60.0) / 2.0 } else { sizes.wide - 40.0 };
                part.lines[lines].iter().for_each(|l| line(p, fonts, book, l, own));
            });
        });
        let button = Node { min_height: px(if sizes.low { 50 } else { 60 }), ..button_node() };
        p.spawn((GoOn, Tap::default(), Moves::up(0.2), ui::unseen(), paper_button(SUN), button)).with_child(label(
            tr(book, "go-on"),
            &fonts.bold,
            21.0,
            INK,
        ));
    });
}

fn button_node() -> Node {
    Node {
        padding: UiRect::axes(px(40), px(8)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(30)),
        ..default()
    }
}

/// A sign, what it is about, and where it can be practised if it is worth another look.
fn line(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, line: &Line, wide: f32) {
    const SIGN: f32 = 22.0;
    let row = Node { width: px(wide), column_gap: px(10), ..default() };
    p.spawn((row, Pickable::IGNORE)).with_children(|p| {
        let round = Node {
            width: px(SIGN),
            height: px(SIGN),
            flex_shrink: 0.0,
            border: UiRect::all(px(if line.good { 0 } else { 4 })),
            border_radius: BorderRadius::all(px(SIGN / 2.0)),
            ..default()
        };
        let ground = BackgroundColor(if line.good { way::DONE } else { PAPER });
        let mut sign = p.spawn((round, ground, BorderColor::all(CORAL), Pickable::IGNORE));
        if line.good {
            sign.with_children(verdict::tick);
        }
        let words = Node { width: px(wide - SIGN - 10.0), flex_direction: FlexDirection::Column, ..default() };
        p.spawn((words, Pickable::IGNORE)).with_children(|p| {
            p.spawn(label(line.text.as_str(), &fonts.text, 15.0, INK));
            if !line.good {
                let again = format!("{}: {}", tr(book, "can.again"), line.place);
                p.spawn(label(again, &fonts.bold, 15.0, QUIET));
            }
        });
    });
}

/// The button that leads from the result to its lines.
pub fn details(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, wait: f32) {
    let node = Node { min_height: px(48), padding: UiRect::axes(px(22), px(6)), ..button_node() };
    p.spawn((Details, Tap::default(), Moves::up(wait), ui::unseen(), paper_button(OPEN), node)).with_child(label(
        tr(book, "part.lines"),
        &fonts.bold,
        15.0,
        INK,
    ));
}

/// The button that goes on from the result, beside the other one where there is little height.
pub fn on(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, short: bool, wait: f32) {
    let node = Node { min_height: px(if short { 50 } else { 64 }), ..button_node() };
    p.spawn((GoOn, Tap::default(), Moves::up(wait), ui::unseen(), paper_button(SUN), node)).with_child(label(
        tr(book, "go-on"),
        &fonts.bold,
        if short { 18.0 } else { 21.0 },
        INK,
    ));
}

/// The page before a part, from 0, with so many tasks: what is done, what comes next, and two ways that are as good as each other.
pub fn pause(
    commands: &mut Commands,
    fonts: &Fonts,
    book: &Book,
    (done, count): (usize, usize),
    all: &[Skill],
    screen: Vec2,
    on: Scene,
) {
    let Some(next) = all.get(done) else { return };
    let low = is_low(screen);
    // Whoever is there looks over the card, or stands beside it.
    let wide = screen.x > screen.y * 1.2;
    let whole = match () {
        () if low => middle(),
        () if wide => Node { align_items: AlignItems::End, ..middle() },
        () => Node { justify_content: JustifyContent::End, ..middle() },
    };
    // The arrow that leads out is below it.
    let around = match () {
        () if low => UiRect::ZERO,
        () if wide => UiRect::right(percent(5)),
        () => UiRect::bottom(px(52)),
    };
    commands.spawn((Only(on), OfTask, Free, whole, Pickable::IGNORE)).with_children(|p| {
        let halves = Node {
            flex_direction: if low { FlexDirection::Row } else { FlexDirection::Column },
            align_items: if low { AlignItems::Center } else { AlignItems::Stretch },
            column_gap: px(26),
            row_gap: px(14),
            margin: around,
            ..card(if low { 560.0 } else { 350.0 }, low)
        };
        p.spawn((Moves::up(0.3), ui::unseen(), paper(PAPER), halves)).with_children(|p| {
            let half = Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(if low { 7 } else { 10 }),
                width: if low { px(210) } else { Val::Auto },
                flex_shrink: 0.0,
                ..default()
            };
            p.spawn((half, Pickable::IGNORE)).with_children(|p| {
                for (n, skill) in all.iter().enumerate() {
                    let row = Node { column_gap: px(12), align_items: AlignItems::Center, ..default() };
                    p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                        let now = n == done;
                        let round = Node {
                            width: px(26),
                            height: px(26),
                            border: UiRect::all(px(if n < done { 0 } else { 2 })),
                            border_radius: BorderRadius::all(px(13)),
                            ..default()
                        };
                        let ground = if n < done { way::DONE } else { PAPER };
                        let edge = BorderColor::all(if now { INK } else { QUIET.with_alpha(0.4) });
                        let mut sign = p.spawn((round, BackgroundColor(ground), edge, Pickable::IGNORE));
                        if n < done {
                            sign.with_children(verdict::tick);
                        }
                        let font = if now { &fonts.bold } else { &fonts.text };
                        p.spawn(label(name(book, *skill), font, 19.0, if n <= done { INK } else { QUIET }));
                    });
                }
            });
            let half = Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                flex_grow: 1.0,
                flex_basis: if low { px(0) } else { Val::Auto },
                ..default()
            };
            p.spawn((half, Pickable::IGNORE)).with_children(|p| {
                // Of the one before, so it comes first.
                if done > 0 {
                    p.spawn(label(tr(book, "part.done"), &fonts.bold, 15.0, SEA));
                }
                let head = title(book, done, all);
                p.spawn(label(head, &fonts.bold, 21.0, INK));
                // The exam between the two kinds of Portuguese asks in its own way.
                let what = match next {
                    Skill::Listening if book.direction().is_contrast() => "part.between.listening",
                    Skill::Writing if book.direction().is_contrast() => "part.between.writing",
                    Skill::Interaction if book.direction().is_contrast() => "part.between.interaction",
                    Skill::Listening if !voice::is_slow(book.to()) => "part.listening.some",
                    Skill::Listening => "part.listening",
                    Skill::Reading => "part.reading",
                    Skill::Interaction => "part.interaction",
                    Skill::Writing => "part.writing",
                    Skill::Speaking => "part.speaking",
                };
                p.spawn(label(tr(book, what), &fonts.text, 17.0, INK));
                p.spawn(label(tr(book, "part.rule").replace("{n}", &count.to_string()), &fonts.text, 15.0, QUIET));
                let row = Node { column_gap: px(10), margin: UiRect::top(px(6)), ..default() };
                p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                    let node = Node {
                        flex_basis: px(0),
                        flex_grow: 1.0,
                        min_height: px(60),
                        padding: UiRect::axes(px(8), px(8)),
                        ..button_node()
                    };
                    let button =
                        |colour| (Tap::default(), Moves::up(0.6), ui::unseen(), paper_button(colour), node.clone());
                    let word =
                        |key| (label(tr(book, key), &fonts.bold, 18.0, INK), TextLayout::justify(Justify::Center));
                    p.spawn((Out, button(OPEN))).with_child(word(if done > 0 { "part.pause" } else { "back" }));
                    p.spawn((GoOn, button(SUN))).with_child(word(if done > 0 { "part.next" } else { "exam.start" }));
                });
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{args::Args, laid};
    use falatide_core::Lang;

    #[test]
    fn every_line_is_on_one_page() {
        let book = Book::open(&Args { auto: true, ..default() });
        let all = example(&book);
        for most in 2..12 {
            let pages = pages(&all, most);
            for (n, part) in all.iter().enumerate() {
                let own: Vec<usize> = pages.iter().filter(|p| p.0 == n).flat_map(|p| p.1.clone()).collect();
                assert_eq!(own, (0..part.lines.len()).collect::<Vec<_>>(), "{most}: {pages:?}");
            }
            assert!(pages.iter().all(|p| p.1.len() <= most), "{most}: {pages:?}");
        }
        let alone = |most| pages(&all, most).iter().any(|p| p.1.len() == 1 && all[p.0].lines.len() > 1);
        assert!(!(3..12).any(alone), "a line stands alone");
    }

    /// Every page of the lines, all worth another look, and every pause, in every language and on every screen.
    #[test]
    fn the_pages_of_the_exam_are_seen_whole() {
        let mut bad = Vec::new();
        for (screen, holes) in laid::SCREENS {
            let mut app = laid::app(screen, holes);
            let sizes = Sizes::of(screen, holes);
            let fonts = Fonts { bold: default(), text: default() };
            let mut check = |app: &mut App, what: String| {
                (0..2).for_each(|_| app.update());
                let found = laid::cut_off(app, screen, holes);
                let found = found.into_iter().chain(laid::words_cut_off(app, screen, holes));
                bad.extend(found.map(|b| format!("{screen} {} {what}: {b}", holes.top)));
                laid::clear(app);
            };
            for from in Lang::ALL {
                // The two kinds of Portuguese with each other, for that exam has words of its own.
                let to = match from {
                    Lang::Pt => Lang::Br,
                    Lang::Br => Lang::Pt,
                    Lang::En => Lang::Es,
                    Lang::Es => Lang::En,
                };
                let book = Book::open(&Args { auto: true, from: Some(from), to: Some(to), ..default() });
                let mut all = example(&book);
                all.iter_mut().flat_map(|p| &mut p.lines).for_each(|l| l.good = false);
                for at in 0..pages(&all, sizes.most).len() {
                    let looks = (&fonts, &Pictures::blank());
                    lay(&mut app.world_mut().commands(), looks, &book, &all, at, sizes);
                    check(&mut app, format!("{from:?} page {at}"));
                }
                for done in 0..5 {
                    for all in [&PARTS[..], &[Skill::Listening, Skill::Writing, Skill::Interaction]] {
                        if done < all.len() {
                            pause(
                                &mut app.world_mut().commands(),
                                &fonts,
                                &book,
                                (done, 12),
                                all,
                                screen,
                                Scene::Round,
                            );
                            check(&mut app, format!("{from:?} pause {done} of {}", all.len()));
                        }
                    }
                }
                // The exam of a level, whether nearly all of it can be heard slowly or only some.
                let to = if from == Lang::Es { Lang::Br } else { Lang::Es };
                let book = Book::open(&Args { auto: true, from: Some(from), to: Some(to), ..default() });
                assert!(!book.direction().is_contrast());
                for (done, few) in (0..5).flat_map(|n| [(n, false), (n, true)]) {
                    crate::voice::FEW.set(few);
                    let what = (done, 12);
                    pause(&mut app.world_mut().commands(), &fonts, &book, what, &PARTS, screen, Scene::Round);
                    check(&mut app, format!("{from:?} {to:?} pause {done}, few {few}"));
                }
                crate::voice::FEW.set(false);
            }
        }
        let some: Vec<_> = bad.iter().step_by(bad.len() / 30 + 1).cloned().collect();
        assert!(bad.is_empty(), "{}\n{}", bad.len(), some.join("\n"));
    }

    /// Every exam in every direction has its parts, and each task its place in one.
    #[test]
    fn every_task_has_its_place_in_a_part() {
        use falatide_core::{Direction, path::stops, progress::Journey, rng::Rng, round::Maker};
        for direction in Direction::all() {
            let (all, blank) = (stops(a1(), direction), Journey::default());
            let mut maker = Maker {
                course: a1(),
                stops: &all,
                direction,
                journey: &blank,
                now: crate::book::now(),
                rng: Rng::new(5),
            };
            let round = maker.exam();
            let parts = of(&round);
            assert_eq!(parts.len(), if direction.is_contrast() { 3 } else { 5 }, "{}", direction.key());
            let places: Vec<_> = (0..round.tasks.len()).filter_map(|i| place(&round, i)).collect();
            assert_eq!(places.len(), round.tasks.len());
            for skill in parts {
                let own: Vec<_> = places.iter().filter(|p| p.0 == skill).collect();
                assert!(own.iter().enumerate().all(|(n, p)| p.1 == n + 1 && p.2 == own.len()), "{skill:?} {own:?}");
            }
        }
    }
}
