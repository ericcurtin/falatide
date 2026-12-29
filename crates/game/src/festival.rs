// SPDX-License-Identifier: Apache-2.0
//! The end of a round: what was painted shines, and the points are told. Nothing is seen in colour that is not won. The
//! great festival, with the whole place in colour, comes once in every place.

use crate::{
    args::Args,
    book::{Book, now},
    camera::Gaze,
    cards,
    download::{self, On},
    finale,
    frame::{Goal, Only, Running, Scene, big_button, lamps, life, tr},
    insets::Insets,
    labels::is_low,
    paint::{Colour, Paints},
    parts,
    person::{Mood, Person, joy, tall},
    pictures::Signs,
    pieces,
    stage::{Here, PLACES, chapter},
    ui::{self, CORAL, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, label, paper},
    voice::Effect,
    warm::Paper,
    way,
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    content::{Skill, Word, a1},
    exam::NEED_EACH,
    path::{CHECKPOINT, Game, PASS, STAGES, all_stops},
    play::{End, Exam, HOPELESS, Play},
    progress::{Points, Record, Report, Tally},
    rng::Rng,
    round::Task,
};

#[derive(Component)]
struct Confetti {
    speed: Vec3,
    turn: Vec3,
    left: f32,
}

pub struct FestivalPlugin;

impl Plugin for FestivalPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Scene::Festival), festival)
            .add_systems(OnExit(Scene::Festival), |mut commands: Commands| commands.remove_resource::<Turns>())
            .add_systems(
                Update,
                (confetti, shower.run_if(in_state(Scene::Festival)), turn.run_if(resource_exists::<Turns>)),
            );
    }
}

/// How large the feast is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Party {
    None,
    /// Something was played again, or old words were kept from fading.
    Again,
    Stage,
    Unit,
    /// The whole place has its colour back, or the course is complete.
    Place,
}

impl Party {
    /// It is evening, and the lamps burn.
    fn is_evening(self) -> bool {
        matches!(self, Party::Unit | Party::Place)
    }

    /// Pieces of paper.
    fn sparks(self) -> usize {
        match self {
            Party::None => 0,
            Party::Again => 12,
            Party::Stage => 28,
            Party::Unit => 50,
            Party::Place => 110,
        }
    }
}

/// Seconds until the eye goes from the new piece back to the whole place.
#[derive(Resource)]
struct Turns(f32);

fn turn(mut commands: Commands, time: Res<Time>, here: Res<Here>, mut left: ResMut<Turns>, mut gaze: ResMut<Gaze>) {
    left.0 -= time.delta_secs();
    if left.0 <= 0.0 {
        gaze.want = here.shot("end");
        commands.remove_resource::<Turns>();
    }
}

/// So many words that came back are named. With more of them the card would lie over the faces.
const NAMED: usize = 8;

/// The words of a round that were known, each once.
fn came_back(play: &Play) -> Vec<&'static Word> {
    let mut out: Vec<&'static Word> = Vec::new();
    for first in play.results().iter().filter(|r| r.credit.is_some_and(|c| c > 0)) {
        if let Some(Task::Pick { word, .. } | Task::Find { word, .. } | Task::Write { word }) =
            play.round().tasks.get(first.task)
            && !out.contains(word)
        {
            out.push(word);
        }
    }
    out.truncate(NAMED);
    out
}

/// How far the place is: a sign for each of its pieces, and the new one stands out.
fn signs(p: &mut ChildSpawnerCommands, all: &[f32], new: Option<usize>) {
    p.spawn(Node { column_gap: px(3), align_items: AlignItems::Center, ..default() }).with_children(|p| {
        for (n, share) in all.iter().enumerate() {
            let is_new = new == Some(n + 1);
            let colour = match () {
                () if is_new => CORAL,
                () if *share >= 1.0 => SEA,
                () => QUIET.with_alpha(0.22),
            };
            let size = px(if is_new { 11 } else { 7 });
            // Three units of eight.
            let margin = UiRect::left(px(if n > 0 && n % 8 == 0 { 7 } else { 0 }));
            p.spawn((
                BackgroundColor(colour),
                Node { width: size, height: size, margin, border_radius: BorderRadius::all(px(6)), ..default() },
            ));
        }
    });
}

/// The stage that wins a piece where nothing was given: its unit, and its number in it from 0.
fn stage_of(place: &str, piece: usize) -> (&'static str, usize) {
    let own: Vec<_> = a1().units.iter().filter(|u| PLACES[chapter(&u.id)] == place).collect();
    let n = piece.saturating_sub(1);
    (own.get(n / STAGES).map_or("u01", |u| u.id.as_str()), n % STAGES)
}

/// How a round may have ended, to look at its card.
fn example() -> End {
    let tally = Tally { right: 15, wrong: 1, ..default() };
    let report = Report {
        points: Points::of(&tally, true),
        quests: vec![],
        records: vec![],
        new_day: false,
        streak: 1,
        level_up: None,
    };
    End { report, tally, percent: None, passed: true, listened: true, missed: vec![], exam: None, badge: None }
}

fn festival(
    mut commands: Commands,
    fonts: Res<Fonts>,
    mut running: ResMut<Running>,
    here: Res<Here>,
    (mut book, voices, sheets): (ResMut<Book>, Res<download::Voices>, Res<Signs>),
    mut colour: ResMut<Colour>,
    mut gaze: ResMut<Gaze>,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
    (ui, windows, args, insets): (Res<UiScale>, Query<&Window, With<PrimaryWindow>>, Res<Args>, Res<Insets>),
) {
    if args.page.as_deref() == Some("pause") {
        let screen = windows.single().map_or(Vec2::new(390.0, 845.0), |w| w.size() / ui.0);
        parts::pause(
            &mut commands,
            &fonts,
            &book,
            (args.stage.map_or(1, |s| s.saturating_sub(1)).min(4), 12),
            &falatide_core::exam::PARTS,
            screen,
            Scene::Festival,
        );
        return;
    }
    if args.page.as_deref() == Some("exam") {
        let size = windows.single().map_or(Vec2::new(390.0, 845.0), |w| w.size() / ui.0);
        let free = windows.single().map_or_else(|_| Insets::default(), |w| insets.units(w, ui.0));
        let lines = parts::example(&book);
        let level = !book.direction().is_contrast();
        // Between the two kinds of Portuguese nobody is asked to read or to speak.
        let asked = |s: Skill| level || !matches!(s, Skill::Reading | Skill::Speaking);
        let share = |p: &parts::Part| asked(p.skill).then_some((p.right * 100 / p.asked) as u8);
        let skills = lines.iter().map(|p| (p.skill, share(p))).collect();
        let weakest = vec![Skill::Interaction, Skill::Writing];
        let exam = Exam { percent: 77, skills, weakest, of: 48, right: 37, ..default() };
        let end = End { percent: Some(77), exam: Some(exam), ..example() };
        commands.insert_resource(parts::Result(if level { lines } else { Vec::new() }));
        exam_card(&mut commands, &fonts, &book, &end, level, size, free, 0.0);
        return;
    }
    if args.page.as_deref() == Some("lines") {
        parts::open(&mut commands, parts::example(&book));
        return;
    }
    gaze.want = here.shot("end");
    let two = people.iter().count() > 1;
    for mut p in &mut people {
        (p.mood, p.act, p.look) = (Mood::Glad, Some(joy(p.second, two)), None);
    }
    // Each task counts once, as it went at the first try.
    let play = running.play.take();
    let firsts = play.as_ref().map_or(vec![], |p| p.results().to_vec());
    let at = play.as_ref().and_then(|p| p.round().at);
    let known = firsts.iter().filter(|r| r.credit == Some(2)).count();
    let mut counted = (known, firsts.len());
    let is_won = |book: &Book, id| book.save.journey().is_some_and(|j| j.passed.contains_key(id));
    let was_won = at.is_some_and(|(id, _)| is_won(&book, id));
    let is_done = |book: &Book, (id, stage)| book.save.journey().is_some_and(|j| j.finished(id, stage));
    let was_done = at.is_none_or(|a| was_won || is_done(&book, a));
    let tide = play.as_ref().is_some_and(|p| p.round().game == Game::HighTide);
    let back = play.as_ref().filter(|_| tide).map_or(vec![], came_back);
    let had_exam = book.save.journey().is_some_and(|j| j.exam.is_some());
    let end = play.and_then(|mut p| p.finish(&mut book.save, now()));
    let lines = end.as_ref().and_then(|e| e.exam.as_ref()).map_or(vec![], |e| parts::result(&book, e));
    commands.insert_resource(parts::Result(lines.clone()));
    // The course is complete once.
    let completes = !had_exam && end.as_ref().is_some_and(|e| e.passed && e.exam.is_some());
    if end.is_some() {
        book.save.started = true;
        book.keep();
    }
    // On the command line: `--page result --life 0.5` is the result of the twelfth piece, on a card as after its stage.
    let sample = (args.page.as_deref() == Some("result")).then(|| {
        let n = (args.life.unwrap_or(0.0) * pieces::MOST as f32).round().max(1.0) as usize;
        let (unit, stage) = stage_of(here.place, n);
        let stop = all_stops(book.direction()).iter().find(|s| s.id == unit);
        running.met = stop.map_or(vec![], |s| s.new_words(stage).to_vec());
        counted = (15, 16);
        (n, unit, stage)
    });
    let at = at.or(sample.map(|(_, unit, stage)| (unit, stage)));
    let end = end.or_else(|| sample.map(|_| example()));
    // Who failed a test of what was never taught learns it now.
    let failed = at.filter(|_| end.as_ref().is_some_and(|e| !e.passed));
    running.then = failed.and_then(|(id, _)| {
        let stage = (0..CHECKPOINT).find(|s| !book.save.journey().is_some_and(|j| j.finished(id, *s)))?;
        Some(Goal::Stage(id, stage))
    });
    // A unit is won once. On the command line its end can be looked at without playing.
    let won = at.filter(|(id, _)| !was_won && is_won(&book, id)).map(|a| a.0);
    let won = won.or_else(|| (args.page.as_deref() == Some("end")).then(|| args.unit.as_deref().unwrap_or("u01")));
    let won = won.or(sample.filter(|s| s.2 == CHECKPOINT).map(|s| s.1));
    let shown = args.life.is_some_and(|l| l >= 1.0) && sample.is_none();
    let party = match () {
        // Nobody celebrates a test that has to be played again.
        () if end.as_ref().is_some_and(|e| !e.passed) => Party::None,
        () if shown || completes || !was_done && life(&book.save, here.place) >= 1.0 => Party::Place,
        () if won.is_some() => Party::Unit,
        () if !was_done => Party::Stage,
        () => Party::Again,
    };
    (colour.lamps_want, colour.dusk_want) = if party.is_evening() { (1.0, 0.85) } else { (lamps(&book), 0.0) };
    if party == Party::None {
        people.iter_mut().for_each(|mut p| (p.mood, p.act) = (Mood::Calm, Some("give")));
    } else {
        effects.write(Effect::Win);
        commands.insert_resource(Shower(party.sparks()));
    }
    if party.is_evening() {
        effects.write(Effect::Bloom);
    }
    let mut piece = None;
    if !was_done && party != Party::None {
        // Who passes a test wins the whole unit.
        let plan = pieces::Plan::of(&book.save, here.place);
        let new: Vec<usize> = at.map_or(vec![], |(id, stage)| {
            let first = if won.is_some() { 0 } else { stage };
            (first..=stage).flat_map(|s| plan.numbers(id, s)).collect()
        });
        colour.shine(running.before, pieces::bits(&new));
        piece = new.last().and_then(|n| pieces::of(here.place).get(n - 1).map(|p| (*n, p)));
    }
    if let Some((n, ..)) = sample {
        piece = pieces::of(here.place).get(n - 1).map(|p| (n, p));
    }
    // First the new piece shines, and nothing lies over it.
    let later = match piece {
        Some(_) => 1.9,
        None if party == Party::Stage => 1.1,
        None => 0.0,
    };
    if let Some((n, p)) = piece {
        let turns = [0, 1].map(|wide| cards::turn(here.place, n, wide));
        let heads: Vec<Vec3> =
            people.iter().map(|p| here.stand(p.second, p.who).translation + Vec3::Y * tall(p.who)).collect();
        let spots = if won.is_some() { pieces::AT_THE_END } else { pieces::AFTER };
        gaze.want = p.beside(here.place, here.shot("end"), spots, turns, &heads);
        // The whole place is seen at its very end only, and else the piece stays where it can be seen.
        if party == Party::Place {
            commands.insert_resource(Turns(later + 0.7));
        }
    }
    let size = windows.single().map_or(Vec2::new(390.0, 845.0), |w| w.size() / ui.0);
    let (wide, high) = (size.x > size.y * 1.2, size.y > 560.0);
    if let Some(stop) = won.and_then(|id| finale::stop_of(id, &book)) {
        let score = end.as_ref().map_or(String::new(), |e| {
            let percent = e.percent.map_or(String::new(), |n| format!("{n} % \u{b7} "));
            let unheard = result(&book, e, false).map_or(String::new(), |t| format!("\n{t}"));
            format!("{percent}{}{unheard}", told(&book, e))
        });
        finale::show(&mut commands, &fonts, &book, &stop, &score, wide, size.y, later);
        return;
    }
    if let Some(end) = end.as_ref().filter(|e| e.exam.is_some()) {
        let free = windows.single().map_or_else(|_| Insets::default(), |w| insets.units(w, ui.0));
        let mut card = exam_card(&mut commands, &fonts, &book, end, !lines.is_empty(), size, free, later);
        if voices.asks(&book) && high {
            card.insert(AsksNext);
        }
        return;
    }
    let mut card = commands.spawn((Only(Scene::Festival), Free, below(wide), Pickable::IGNORE));
    card.with_children(|p| {
        p.spawn((Moves::up(1.3 + later), ui::unseen(), paper(PAPER), self::card(wide))).with_children(|p| {
            // The words that came back. The story is told once, at the end of the unit.
            let met = &running.met;
            let unit = at.and_then(|(id, _)| a1().unit(id));
            let unit = unit
                .or_else(|| a1().units.iter().rev().find(|u| u.words.iter().any(|w| met.iter().any(|m| m.id == w.id))));
            let unit = unit.unwrap_or(&a1().units[0]);
            let title = match () {
                () if tide => tr(&book, way::key(Game::HighTide, here.has_water())),
                () => unit.title.get(book.from()),
            };
            p.spawn(label(title, &fonts.bold, 25.0, INK));
            if tide {
                let thanks = label(tr(&book, "done.tide"), &fonts.bold, 18.0, SEA);
                p.spawn((thanks, TextLayout::justify(Justify::Center)));
            }
            let shares = pieces::Plan::of(&book.save, here.place).shares();
            if let Some((n, _)) = piece {
                if let Some(line) =
                    pieces::told(here.place, n, if sample.is_some() { 1.0 } else { shares[n - 1] }, book.from())
                {
                    let row = Node { align_items: AlignItems::Center, column_gap: px(10), ..default() };
                    p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                        sheets.show(here.place, n, false, 60.0).into_iter().for_each(|sign| _ = p.spawn(sign));
                        p.spawn((label(line, &fonts.bold, 18.0, SEA), Node { max_width: px(226), ..default() }));
                    });
                }
                signs(p, &shares, Some(n));
            }
            // The town only gets something back for what was passed.
            let text = if end.as_ref().is_some_and(|e| !e.passed) {
                String::new()
            } else {
                let all = if tide { &back } else { met };
                all.iter().map(|w| w.text().get(book.to()).to_string()).collect::<Vec<_>>().join("  \u{b7}  ")
            };
            if !text.is_empty() {
                p.spawn((label(text, &fonts.text, 17.0, QUIET), TextLayout::justify(Justify::Center)));
            }
            if let Some(end) = &end {
                let score = match end.percent {
                    Some(n) => format!("{n} %"),
                    None => format!("{} / {}", counted.0, counted.1),
                };
                // A talk has no tasks to count.
                if end.percent.is_some() || counted.1 > 0 {
                    p.spawn(label(score, &fonts.bold, 34.0, if end.passed { SEA } else { INK }));
                }
                if let Some(text) = result(&book, end, running.then.is_some()) {
                    p.spawn((label(text, &fonts.text, 17.0, INK), TextLayout::justify(Justify::Center)));
                }
                p.spawn((label(told(&book, end), &fonts.bold, 18.0, INK), TextLayout::justify(Justify::Center)));
            }
            // On a small screen the title page says it.
            if let Some(line) = voices.tells(&book).filter(|_| size.y > 700.0 && sample.is_none()) {
                p.spawn((label(line, &fonts.text, 15.0, QUIET), TextLayout::justify(Justify::Center)));
                download::told(&mut book);
            }
            big_button(p, &fonts, tr(&book, "go-on"), 1.7 + later);
        });
    });
    // A low window has no room for it, so it is asked on the title page only.
    if voices.asks(&book) && high && sample.is_none() {
        card.insert(AsksNext);
    }
}

/// The result of an exam: how much of each skill was right, what that says, and the way to its lines. Held sideways a phone
/// has the numbers and the words side by side.
fn exam_card<'a>(
    commands: &'a mut Commands,
    fonts: &Fonts,
    book: &Book,
    end: &End,
    lines: bool,
    screen: Vec2,
    free: Insets,
    later: f32,
) -> EntityCommands<'a> {
    let (wide, low) = (screen.x > screen.y * 1.2, is_low(screen));
    let room = screen - Vec2::new(free.left + free.right, free.top + free.bottom);
    let short = room.y < 700.0;
    let (gap, letters) = if short { (6.0, 15.0) } else { (10.0, 17.0) };
    let column = || Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(gap),
        flex_shrink: 0.0,
        ..default()
    };
    let whole = if low { Node { justify_content: JustifyContent::Center, ..below(true) } } else { below(wide) };
    let width = if low { (room.x - 24.0).min(680.0) } else { 350.0 };
    let card = Node {
        width: px(width),
        max_width: px(width),
        flex_direction: if low { FlexDirection::Row } else { FlexDirection::Column },
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(18),
        row_gap: px(gap),
        padding: UiRect::axes(px(if low { 18 } else { 22 }), px(if short { 12 } else { 20 })),
        margin: if low { UiRect::ZERO } else { self::card(wide).margin },
        ..self::card(wide)
    };
    let centred = || TextLayout::justify(Justify::Center);
    let mut all = commands.spawn((Only(Scene::Festival), Free, whole, Pickable::IGNORE));
    all.with_children(|p| {
        p.spawn((Moves::up(1.3 + later), ui::unseen(), paper(PAPER), card)).with_children(|p| {
            p.spawn((column(), Pickable::IGNORE)).with_children(|p| {
                // The courses between the two kinds of Portuguese have no level.
                let done = end.passed && !book.direction().is_contrast();
                let head = match end.passed {
                    true if done => "exam.done",
                    true => "exam.done.between",
                    false => "game.exam",
                };
                if done {
                    p.spawn(label(tr(book, "game.exam"), &fonts.bold, 15.0, SEA));
                }
                p.spawn((label(tr(book, head), &fonts.bold, 25.0, INK), centred()));
                let percent = format!("{} %", end.percent.unwrap_or(0));
                p.spawn(label(percent, &fonts.bold, 34.0, if end.passed { SEA } else { INK }));
                end.exam.iter().for_each(|e| skills(p, fonts, book, e));
            });
            let words = if low { Node { width: px(width - 36.0 - 18.0 - SKILLS), ..column() } } else { column() };
            p.spawn((words, Pickable::IGNORE)).with_children(|p| {
                if let Some(text) = result(book, end, false) {
                    p.spawn((label(text, &fonts.text, letters, INK), centred()));
                }
                p.spawn((label(told(book, end), &fonts.bold, if short { 15.0 } else { 18.0 }, INK), centred()));
                let row = Node {
                    flex_direction: if short { FlexDirection::Row } else { FlexDirection::Column },
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(8),
                    row_gap: px(gap),
                    ..default()
                };
                p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                    if lines {
                        parts::details(p, fonts, book, 1.6 + later);
                    }
                    parts::on(p, fonts, book, short, 1.7 + later);
                });
            });
        });
    });
    all
}

/// How wide the skills are with their numbers.
const SKILLS: f32 = 312.0;

/// The result after which the rest of the voices is offered, on a card of its own.
#[derive(Component)]
pub struct AsksNext;

/// Where a card stands at the end of a round: below, or beside the people on a wide screen.
fn below(wide: bool) -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        align_items: if wide { AlignItems::Center } else { AlignItems::End },
        // People stand in the middle, so on a wide screen it is beside them.
        justify_content: if wide { JustifyContent::End } else { JustifyContent::Center },
        ..default()
    }
}

/// How such a card looks.
fn card(wide: bool) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::axes(px(26), px(20)),
        margin: if wide { UiRect::right(percent(5)) } else { UiRect::bottom(px(24)) },
        row_gap: px(10),
        max_width: px(350),
        border_radius: BorderRadius::all(px(30)),
        ..default()
    }
}

/// Offers the rest of the voices in the place of the result.
pub fn ask_for_voices(commands: &mut Commands, wide: bool) {
    commands.spawn((Only(Scene::Festival), Free, below(wide), Pickable::IGNORE)).with_children(|p| {
        p.spawn((Moves::up(0.1), ui::unseen(), paper(PAPER), card(wide)))
            .with_children(|p| download::row(p, On::Festival, percent(100)));
    });
}

/// A bar for each skill of the exam, with its percent. What was skipped has none.
fn skills(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, exam: &Exam) {
    const LONG: f32 = 118.0;
    // As high as its rows, whatever the card thinks of the words before it knows their width.
    // Between the two kinds of Portuguese nobody is asked to read or to speak.
    let asked = |s: &&(Skill, Option<u8>)| s.1.is_some() || !book.direction().is_contrast();
    let high = exam.skills.iter().filter(asked).count() as f32 * 23.0;
    let column = Node { flex_direction: FlexDirection::Column, height: px(high), flex_shrink: 0.0, ..default() };
    p.spawn((column, Pickable::IGNORE)).with_children(|p| {
        for (skill, percent) in exam.skills.iter().filter(asked) {
            let row = Node { height: px(23), column_gap: px(10), align_items: AlignItems::Center, ..default() };
            p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                let name = tr(book, &format!("skill.{skill:?}").to_lowercase());
                p.spawn((Node { width: px(128), ..default() }, Pickable::IGNORE)).with_child(label(
                    name,
                    &fonts.bold,
                    15.0,
                    INK,
                ));
                let bar = |wide: f32| Node {
                    width: px(wide),
                    height: px(12),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                };
                // The player judges it, so it is no share of what has to be right.
                if *skill == Skill::Speaking {
                    p.spawn((label(tr(book, "skill.own"), &fonts.text, 15.0, QUIET), TextLayout::no_wrap()));
                    return;
                }
                let share = f32::from(percent.unwrap_or(0)) / 100.0;
                let colour = if percent.is_some_and(|n| n < HOPELESS) { CORAL } else { SEA };
                p.spawn((BackgroundColor(QUIET.with_alpha(0.18)), bar(LONG), Pickable::IGNORE)).with_child((
                    BackgroundColor(if share > 0.0 { colour } else { Color::NONE }),
                    bar((LONG * share).max(12.0)),
                    Pickable::IGNORE,
                ));
                let text = percent.map_or("\u{b7}".into(), |n| format!("{n} %"));
                p.spawn((label(text, &fonts.bold, 15.0, INK), TextLayout::no_wrap()));
            });
        }
    });
}

/// What a test or the exam came to, in words.
fn result(book: &Book, end: &End, learns: bool) -> Option<String> {
    end.percent?;
    let Some(exam) = &end.exam else {
        let key = if learns { "test.learn" } else { "done.fail" };
        let fail = (!end.passed).then(|| tr(book, key).to_string());
        // The result says what it does not stand for.
        let unheard = (!end.listened).then(|| tr(book, "test.unheard").to_string());
        let all: Vec<String> = fail.into_iter().chain(unheard).collect();
        return (!all.is_empty()).then(|| all.join("\n"));
    };
    // How much is enough stands in the rules, and the game says it with the numbers of this exam.
    let need = (exam.of * u32::from(PASS)).div_ceil(100);
    let mut head = tr(book, if end.passed { "exam.note" } else { "exam.fail" }).to_string();
    for (key, n) in [("{need}", need), ("{all}", exam.of), ("{each}", NEED_EACH.0), ("{of}", NEED_EACH.1)] {
        head = head.replace(key, &n.to_string());
    }
    let mut out = vec![head];
    if !exam.weakest.is_empty() {
        let name = |s: &Skill| tr(book, &format!("skill.{s:?}").to_lowercase());
        let names: Vec<&str> = exam.weakest.iter().map(name).collect();
        out.push(tr(book, "exam.weakest").replace("{skill}", &names.join(", ")));
    }
    let places: Vec<&str> =
        exam.repeat.iter().filter_map(|id| a1().unit(id)).map(|u| u.title.get(book.from())).collect();
    if !places.is_empty() {
        out.push(tr(book, "exam.repeat").replace("{places}", &places.join(", ")));
    }
    Some(out.join("\n"))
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
    } else if let Some(quest) = end.report.quests.first().filter(|_| book.save.days.len() > 1) {
        // It says itself what it was. The first evening has enough that is new.
        let key = format!("quest.{:?}", quest.kind).to_lowercase();
        format!("{}: {}", tr(book, "points.quest"), tr(book, &key).replace("{n}", &quest.goal.to_string()))
    } else if end.report.points.clean > 0 {
        // Not at the second try either, or the number beside it says something else.
        tr(book, "points.clean").into()
    } else {
        return points;
    };
    format!("{points}\n{more}")
}

/// Pieces of paper that are still to come, a few in each picture.
#[derive(Resource)]
struct Shower(usize);

fn shower(
    mut commands: Commands,
    left: Option<ResMut<Shower>>,
    here: Res<Here>,
    paper: Res<Paper>,
    paints: Res<Paints>,
) {
    const FEW: usize = 8;
    let Some(mut left) = left else { return };
    let front = here.spot(false).translation + Vec3::new(0.45, 0.0, 1.0);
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
            Transform::from_translation(front + Vec3::new(roll(-1.6, 1.6), roll(0.0, 0.3), roll(-0.7, 0.7))),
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
    use crate::args::Args;
    use falatide_core::{
        path::stops,
        play::{Answer, Exam, Mark, Moment},
        round::Maker,
    };

    fn book() -> Book {
        Book::open(&Args { auto: true, ..default() })
    }

    fn played(book: &mut Book) -> End {
        let (all, direction, blank) = (stops(a1(), book.direction()), book.direction(), Default::default());
        let rng = Rng::new(3);
        let round = Maker { course: a1(), stops: &all, direction, journey: &blank, now: now(), rng }.adrift();
        let mut play = Play::new(round, direction, &book.save.settings);
        let mut asked = 0;
        loop {
            let right = match play.now() {
                Moment::Meet(_) => {
                    play.next(3.0);
                    continue;
                }
                Moment::Task(ask) => {
                    let Task::Pick { right, .. } = ask.task else { panic!("only bottles here") };
                    *right
                }
                _ => break play.finish(&mut book.save, now()).unwrap(),
            };
            let choice = if asked < 2 { (right + 1) % 4 } else { right };
            let out = play.answer(&mut book.save, Answer::Choose(choice), 2.0, now()).unwrap();
            assert_eq!((out.mark == Mark::Right, out.back), (asked >= 2, asked < 2));
            asked += 1;
        }
    }

    #[test]
    fn the_end_tells_the_points() {
        let mut book = book();
        let end = played(&mut book);
        assert_eq!((end.tally.right, end.tally.half, end.tally.wrong), (8, 2, 2));
        assert!(told(&book, &end).starts_with(&format!("+{} XP", end.report.points.total())));
        assert_eq!(result(&book, &end, false), None);
    }

    #[test]
    fn no_mistakes_means_none_at_the_first_try_either() {
        let mut book = book();
        let mut end = played(&mut book);
        end.report.records.clear();
        end.report.quests.clear();
        let clean = tr(&book, "points.clean");
        for (half, praised) in [(1, false), (0, true)] {
            end.tally = Tally { right: 11, half, ..default() };
            end.report.points = Points::of(&end.tally, false);
            assert_eq!(told(&book, &end).contains(clean), praised);
        }
    }

    #[test]
    fn a_failed_exam_says_what_to_practise() {
        let mut book = book();
        let end = played(&mut book);
        let exam = Exam {
            percent: 60,
            skills: vec![],
            weakest: vec![Skill::Writing],
            repeat: vec!["u01", "u05"],
            of: 48,
            ..default()
        };
        let end = End { percent: Some(60), passed: false, exam: Some(exam), ..end };
        let text = result(&book, &end, false).unwrap();
        assert!(
            !text.contains("60")
                && text.contains("36 of 48")
                && text.contains("7 of 12")
                && text.contains("Writing")
                && text.contains("Washed ashore, "),
            "{text}"
        );
        let exam = Exam { percent: 90, skills: vec![], weakest: vec![], ..default() };
        let passed = End { percent: Some(90), passed: true, exam: Some(exam), ..end.clone() };
        assert_eq!(result(&book, &passed, false).unwrap(), tr(&book, "exam.note"));
        let end = End { exam: None, listened: true, ..end };
        let test = result(&book, &end, false).unwrap();
        assert!(!test.contains("60") && test.contains("try again") && !test.contains("Listening"), "{test}");
        assert!(result(&book, &end, true).unwrap().contains("step by step"));
        let passed = End { percent: Some(90), passed: true, ..end };
        assert_eq!(result(&book, &passed, false), None);
        let test = result(&book, &End { listened: false, ..passed }, false).unwrap();
        assert!(test.starts_with("Listening was not tested"), "{test}");
    }

    /// Whatever there is to say about the voices after a round, its answer is seen.
    #[test]
    fn the_answer_about_the_voices_is_seen_whole() {
        let mut bad = Vec::new();
        for (screen, holes) in crate::laid::SCREENS {
            let mut app = crate::laid::app(screen, holes);
            download::fills(&mut app);
            app.insert_resource(Book::open(&Args { auto: true, ..default() }));
            for from in falatide_core::Lang::ALL {
                app.world_mut().resource_mut::<Book>().save.settings.from = from;
                // Without anything to say nobody is asked.
                let mut n = 1;
                while let Some(voices) = download::show(&mut app, n) {
                    n += 1;
                    ask_for_voices(&mut app.world_mut().commands(), screen.x > screen.y * 1.2);
                    (0..4).for_each(|_| app.update());
                    let what = format!("{screen} {} {from:?} {voices}", holes.top);
                    bad.extend(
                        crate::laid::cut_off(&mut app, screen, holes).into_iter().map(|b| format!("{what}: {b}")),
                    );
                    crate::laid::clear(&mut app);
                }
            }
        }
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad[..bad.len().min(24)].join("\n"));
    }

    /// The result of an exam with all that it can say, in every direction and on every screen.
    #[test]
    fn the_result_of_an_exam_is_seen_whole() {
        let mut bad = Vec::new();
        for (screen, holes) in crate::laid::SCREENS {
            let mut app = crate::laid::app(screen, holes);
            let fonts = Fonts { bold: default(), text: default() };
            for d in falatide_core::Direction::all() {
                for passed in [true, false] {
                    let book = Book::open(&Args { auto: true, from: Some(d.from()), to: Some(d.to()), ..default() });
                    let all = [Skill::Listening, Skill::Reading, Skill::Interaction, Skill::Speaking, Skill::Writing];
                    let some = |s| !d.is_contrast() || !matches!(s, Skill::Reading | Skill::Speaking);
                    let exam = Exam {
                        percent: 88,
                        skills: all.map(|s| (s, some(s).then_some(88))).to_vec(),
                        weakest: vec![Skill::Listening, Skill::Reading, Skill::Interaction],
                        // Those with the longest names.
                        repeat: vec!["u03", "u15", "u20"],
                        of: 48,
                        ..default()
                    };
                    let mut end = End { percent: Some(88), passed, exam: Some(exam), ..example() };
                    end.report.records = vec![(Record::DayRight, 100, 90)];
                    let lines = !d.is_contrast();
                    let mut commands = app.world_mut().commands();
                    exam_card(&mut commands, &fonts, &book, &end, lines, screen, holes, 0.0);
                    (0..3).for_each(|_| app.update());
                    let found = crate::laid::cut_off(&mut app, screen, holes);
                    let found = found.into_iter().chain(crate::laid::words_cut_off(&mut app, screen, holes));
                    bad.extend(found.map(|b| format!("{screen} {} {} {passed}: {b}", holes.top, d.key())));
                    crate::laid::clear(&mut app);
                }
            }
        }
        let some: Vec<_> = bad.iter().step_by(bad.len() / 30 + 1).cloned().collect();
        assert!(bad.is_empty(), "{}\n{}", bad.len(), some.join("\n"));
    }
}
