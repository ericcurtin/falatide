// SPDX-License-Identifier: Apache-2.0
//! Messages in bottles. The cork pops, and the sheet unrolls into the picture: something to read and to answer, a
//! word to write, or a letter with a gap.

use crate::{
    args::Args,
    book::Book,
    camera::{Gaze, Shot},
    faults::Covers,
    focus::Item,
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Running, Step, in_words, is_exam, tr},
    hands::{Aim, Press},
    insets::Insets,
    keyboard::{self, Board, Fingers, Keyboard, Typed},
    labels::is_low,
    person::{Mood, Person, tall},
    stage::Here,
    talk,
    things::{Flies, Toys},
    ui::{CORAL, Fonts, INK, PAPER, QUIET, SEA, Tap, label},
    verdict::ByColour,
    voice::{Effect, Say, heard},
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    content::a1,
    play::{Answer, Mark, Note},
    round::Task,
};

#[derive(Resource, Default)]
struct Sheet {
    /// How the one who reads is seen: from where, the head, its spot on the screen, and how far away.
    head: Option<(Shot, Vec3, Vec2, f32)>,
    /// What the player has written so far.
    text: String,
    /// Letters from the first on that are known to be right.
    sure: usize,
    /// How it went, once that is known.
    told: Option<bool>,
    /// The option that was chosen, and one that is known to be wrong.
    chosen: Option<usize>,
    not: Option<usize>,
    /// Popped already, and what is heard was said.
    open: bool,
    said: bool,
    /// Who plays by itself has pressed a wrong key once.
    slipped: bool,
    wait: f32,
}

/// The part of the sheet that has unrolled.
#[derive(Component)]
struct Unrolls(f32);

/// What was written, in two parts: what is right for sure, and the rest.
#[derive(Component, Clone, Copy, PartialEq)]
enum Ink {
    Sure,
    Rest,
}

/// Comes to light with the answer: what was heard, what would have been right, and why.
#[derive(Component, Clone, Copy, PartialEq)]
enum Told {
    Heard,
    Right,
    Note,
    Meaning,
}

/// Where the next letter comes.
#[derive(Component)]
struct Caret;

/// Under what is written.
#[derive(Component)]
struct Line;

#[derive(Component)]
struct Choice(usize);

#[derive(Component)]
struct Bottle;

/// Seconds until the sheet unrolls, and for that.
const POPS: f32 = 0.85;
const LONG: f32 = 0.45;

pub struct LetterPlugin;

impl Plugin for LetterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sheet>()
            .add_observer(asked)
            .add_observer(typed)
            .add_observer(came)
            .add_observer(helped)
            .add_systems(
                Update,
                ((by_itself, choose).chain(), hold, unroll, unheard, ink).run_if(in_state(Exercise::Letter)),
            )
            .add_systems(OnExit(Exercise::Letter), |mut sheet: ResMut<Sheet>, mut running: ResMut<Running>| {
                (*sheet, running.own_help, running.own_ask) = (Sheet::default(), false, false);
            });
    }
}

fn is_written(running: &Running) -> bool {
    matches!(running.task(), Some(Task::Write { .. } | Task::Fill { .. }))
}

/// Where the heads begin below a sheet that lies beside the keys, and what the buttons take beside a sheet to read.
const UNDER: f32 = 222.0;
const BUTTONS: f32 = 252.0;
/// How wide the line to write on is beside the keys, and how large its letters are.
const NARROW: (f32, f32) = (205.0, 18.0);

fn asked(
    on: On<Asked>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    mut sheet: ResMut<Sheet>,
    here: Res<Here>,
    book: Res<Book>,
    fonts: Res<Fonts>,
    toys: Toys,
    (ui, insets, fingers): (Res<UiScale>, Res<Insets>, Res<Fingers>),
    windows: Query<&Window, With<PrimaryWindow>>,
    mut gaze: ResMut<Gaze>,
    mut people: Query<&mut Person>,
) {
    let (Exercise::Letter, Some(task)) = (on.0, running.task().cloned()) else { return };
    *sheet = Sheet::default();
    let writes = is_written(&running);
    // Everything stands on the sheet, so nobody has to say it in a bubble.
    (running.own_help, running.own_ask) = (writes, true);
    let wide = running.shape > 1.2;
    let Ok(w) = windows.single() else { return };
    let screen = w.size() / ui.0;
    let free = insets.units(w, ui.0);
    let (over, under) = (free.top, free.bottom);
    // On a short phone or above the letters all of it is a little higher, and a phone held sideways has no height to spare.
    let up = if screen.y < 760.0 || writes && !wide { 54.0 } else { 0.0 };
    let (low, short) = (is_low(screen), screen.y < 760.0);
    let how = match (wide, fingers.0) {
        (false, _) => Keyboard::Upright,
        (true, true) if low => Keyboard::Right,
        (true, true) => Keyboard::Middle,
        (true, false) => Keyboard::Strip,
    };
    // All the keys need the right half of a low screen, and the sheet lies beside them.
    let beside = writes && how == Keyboard::Right;
    // The head is high up, with room for a bubble, and the sheet is below or beside it.
    let (second, who) = running.roles.taker();
    let head = here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
    let deep = if wide { 4.6 } else { 4.3 };
    let shot = here.shot("talk")[usize::from(wide)];
    let spot = if beside {
        // Below the sheet, for the keys are beside it.
        let left = (free.left + screen.x - free.right - keyboard::BESIDE) / 2.0;
        let apart = here.spot(second).translation.x - here.spot(!second).translation.x;
        let aside = if running.roles.second.is_some() { 48.0 * apart.signum() } else { 0.0 };
        Vec2::new((left + aside) / screen.x * 2.0 - 1.0, 1.0 - 2.0 * UNDER / screen.y)
    } else if wide {
        Vec2::new(-0.42, 0.36)
    } else {
        let aside = talk::aside(&here, running.roles, shot, deep, running.shape);
        Vec2::new(aside, 1.0 - 2.0 * (over + 150.0 - up) / screen.y)
    };
    gaze.want = [shot.put(head, spot, deep, running.shape); 2];
    sheet.head = Some((shot, head, spot, deep));
    running.comes = POPS + LONG + 0.35;
    people.iter_mut().for_each(|mut p| p.look = Some(head - Vec3::Y * 0.6 + Vec3::Z * 0.6));

    // The bottle comes out of the water, or from wherever the player has it.
    let hands = here.hands(second, who) + Vec3::Y * 0.10;
    let to = Transform::from_translation(hands)
        .with_rotation(Quat::from_rotation_z(0.5) * Quat::from_rotation_y(0.5))
        .with_scale(Vec3::splat(0.85));
    let from = to.with_translation(hands + Vec3::new(0.25, -0.9, 1.3)).with_rotation(Quat::from_rotation_y(2.5));
    toys.piece(&mut commands, "bottle", from).insert((
        OfTask,
        Bottle,
        Flies { wait: 0.05, long: 0.55, high: 0.10, ..Flies::new(from, to) },
    ));

    let board = keyboard::height(!wide);
    let broad = (screen.x - free.left - free.right - if beside { keyboard::BESIDE + 24.0 } else { BUTTONS }).min(530.0);
    let place = if wide {
        Node {
            position_type: PositionType::Absolute,
            right: match () {
                () if beside => px(free.right + keyboard::BESIDE + 12.0),
                () if low => px(free.right + 14.0),
                () => percent(5),
            },
            top: px(over + if low { 10.0 } else { 70.0 }),
            width: px(if low { broad } else { 560.0 }),
            justify_content: JustifyContent::Center,
            ..default()
        }
    } else {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(over + 272.0 - up),
            height: px(screen.y - under - over - 272.0 + up - if writes { board + 46.0 } else { 122.0 }),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        }
    };
    commands.spawn((OfTask, place, GlobalZIndex(2), Pickable::IGNORE)).with_children(|p| {
        p.spawn((
            Node {
                width: px(match wide {
                    _ if low => broad - 8.0,
                    true => 540.0,
                    false => 364.0,
                }),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            roll(p);
            p.spawn((
                (Unrolls(0.0), Covers("sheet")),
                BackgroundColor(PAPER),
                BoxShadow::new(Color::srgba(0.07, 0.09, 0.22, 0.26), px(0), px(6), px(-1), px(16)),
                Node { max_height: px(0), margin: UiRect::horizontal(px(8)), overflow: Overflow::clip(), ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                let inside = Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(if short { 7 } else { 10 }),
                    padding: UiRect::axes(px(20), px(if short { 10 } else { 16 })),
                    ..default()
                };
                p.spawn((inside, Pickable::IGNORE))
                    .with_children(|p| content(p, &fonts, &book, &task, (short, beside)));
            });
            roll(p);
        });
    });
    if writes {
        keyboard::spawn(&mut commands, &fonts, &book, how, !is_exam(&running), (under, free.right), screen);
    }
}

/// The piece that is won turns the eye, but the heads stay above the sheet.
fn hold(sheet: Res<Sheet>, running: Res<Running>, mut gaze: ResMut<Gaze>) {
    let Some((shot, head, spot, deep)) = sheet.head else { return };
    gaze.hold(shot, head, spot, deep, running.shape);
}

/// The end of the sheet that is still rolled up.
fn roll(p: &mut ChildSpawnerCommands) {
    let shade = |k: f32| Color::srgb(0.93 * k, 0.86 * k, 0.73 * k);
    let round = LinearGradient::to_bottom(vec![
        ColorStop::percent(shade(0.90), 0.0),
        ColorStop::percent(shade(1.08), 35.0),
        ColorStop::percent(shade(0.72), 100.0),
    ]);
    p.spawn((
        BackgroundGradient(vec![round.into()]),
        BoxShadow::new(Color::srgba(0.07, 0.09, 0.22, 0.30), px(0), px(3), px(0), px(6)),
        ZIndex(1),
        Node { height: px(17), border_radius: BorderRadius::all(px(8)), ..default() },
        Pickable::IGNORE,
    ));
}

fn content(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, task: &Task, (short, beside): (bool, bool)) {
    let (from, to) = (book.from(), book.to());
    match task {
        Task::Write { word } => {
            // Beside the keys the longest answer has room only in small letters.
            let (least, size) = if beside { NARROW } else { (250.0, 25.0) };
            p.spawn(label(ask_for(book), &fonts.bold, 15.0, SEA));
            p.spawn(label(word.text().get(from), &fonts.bold, 25.0, INK));
            if let Some(hint) = word.hint {
                let key = format!("hint.{hint:?}").to_lowercase();
                p.spawn(label(tr(book, &key), &fonts.text, 17.0, QUIET));
            }
            let row = Node { margin: UiRect::vertical(px(8)), ..default() };
            p.spawn((row, Pickable::IGNORE)).with_children(|p| gap(p, fonts, least, size));
            told(p, fonts, size);
        }
        Task::Fill { text, before, after, .. } => {
            let unit = a1().units.iter().find(|u| u.letter.lines.iter().any(|l| std::ptr::eq(l, *text)));
            let title = unit.map_or("", |u| u.letter.title.get(to));
            p.spawn(label(title, &fonts.bold, 15.0, SEA));
            let row = Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(6),
                row_gap: px(8),
                align_items: AlignItems::Baseline,
                margin: UiRect::vertical(px(6)),
                ..default()
            };
            p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                let (words, near) = before.rsplit_once(' ').map_or(("", before.as_str()), |(a, b)| (a, b));
                let (close, rest) = after.split_once(' ').unwrap_or((after, ""));
                for w in words.split_whitespace() {
                    p.spawn(label(w, &fonts.bold, 21.0, INK));
                }
                // Signs stay at the gap that they belong to.
                p.spawn((Node { align_items: AlignItems::Baseline, ..default() }, Pickable::IGNORE)).with_children(
                    |p| {
                        if !near.is_empty() {
                            p.spawn(label(near, &fonts.bold, 21.0, INK));
                        }
                        gap(p, fonts, 96.0, if beside { NARROW.1 } else { 25.0 });
                        if !close.is_empty() {
                            p.spawn(label(close, &fonts.bold, 21.0, INK));
                        }
                    },
                );
                for w in rest.split_whitespace() {
                    p.spawn(label(w, &fonts.bold, 21.0, INK));
                }
            });
            let meaning = falatide_core::content::blank(text, from).map(|(a, b, c)| format!("{a}{}{c}", b[0]));
            p.spawn((Told::Meaning, label(meaning.unwrap_or_default(), &fonts.text, 17.0, QUIET)));
            // A whole sentence, as large as the one above.
            told(p, fonts, 21.0);
        }
        Task::Notice { notice, options, .. } => {
            if notice.heard {
                // What cannot be heard is read.
                let silent = !(book.save.settings.voices && heard(to, &notice.id));
                let node = if silent { Node::default() } else { hidden() };
                p.spawn((Told::Heard, node, label(notice.text.get(to), &fonts.bold, 18.0, INK)));
            } else {
                let text = notice.text.get(to);
                let size = if text.chars().count() > 90 { 18.0 } else { 21.0 };
                p.spawn(label(text, &fonts.bold, size, INK));
                p.spawn((
                    BackgroundColor(INK.with_alpha(0.14)),
                    Node { height: px(1.5), margin: UiRect::vertical(px(4)), ..default() },
                    Pickable::IGNORE,
                ));
            }
            p.spawn(label(notice.ask.get(from), &fonts.bold, 18.0, SEA));
            for (i, o) in options.iter().enumerate() {
                p.spawn((
                    (Choice(i), Item, ByColour),
                    Tap::default(),
                    UiTransform::default(),
                    BackgroundColor(INK.with_alpha(0.07)),
                    BorderColor::all(INK.with_alpha(0.16)),
                    Node {
                        min_height: px(if short { 48 } else { 54 }),
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(16), px(9)),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(16)),
                        ..default()
                    },
                ))
                .with_child(label(o.get(from), &fonts.bold, 18.0, INK));
            }
        }
        _ => {}
    }
}

fn hidden() -> Node {
    Node { display: Display::None, ..default() }
}

/// Room for what is told afterwards.
fn told(p: &mut ChildSpawnerCommands, fonts: &Fonts, size: f32) {
    p.spawn((Told::Note, hidden(), label("", &fonts.bold, 15.0, SEA)));
    p.spawn((Told::Right, hidden(), label("", &fonts.bold, size, SEA)));
}

fn ask_for(book: &Book) -> String {
    tr(book, "word.type").replace("{lang}", keyboard::lang_name(book))
}

/// Where the player writes: letters, the place of the next one, and a line below.
fn gap(p: &mut ChildSpawnerCommands, fonts: &Fonts, least: f32, size: f32) {
    p.spawn((
        Line,
        BorderColor::all(SEA),
        Node {
            min_width: px(least),
            min_height: px(36),
            align_items: AlignItems::Baseline,
            padding: UiRect::axes(px(5), px(2)),
            border: UiRect::bottom(px(3)),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn((Ink::Sure, label("", &fonts.bold, size, SEA), TextLayout::no_wrap()));
        p.spawn((Ink::Rest, label("", &fonts.bold, size, INK), TextLayout::no_wrap()));
        p.spawn((
            Caret,
            BackgroundColor(SEA),
            Node {
                width: px(2.5),
                height: px(24),
                margin: UiRect::left(px(1.5)),
                align_self: AlignSelf::Center,
                ..default()
            },
            Pickable::IGNORE,
        ));
    });
}

/// The cork pops, and then the sheet unrolls. Before the next task it goes.
fn unroll(
    mut commands: Commands,
    running: Res<Running>,
    mut sheet: ResMut<Sheet>,
    mut all: Query<(&mut Unrolls, &mut Node)>,
    bottles: Query<(Entity, &Transform), (With<Bottle>, Without<Flies>)>,
    mut effects: MessageWriter<Effect>,
    book: Res<Book>,
    mut say: MessageWriter<Say>,
) {
    let coming = running.step == Step::Coming;
    if coming && running.t > POPS && !sheet.open {
        sheet.open = true;
        effects.write(Effect::Pop);
        for (e, at) in &bottles {
            let to = Transform { scale: Vec3::splat(0.001), ..*at };
            commands.entity(e).insert(Flies { gone: true, long: 0.30, high: 0.02, turns: 1.0, ..Flies::new(*at, to) });
        }
    }
    if let (true, false, Some(id)) =
        (is_flat(&running), sheet.said, running.question.as_ref().and_then(|q| q.hear.clone()))
    {
        sheet.said = true;
        say.write(Say { lang: book.to(), id, slow: book.save.settings.slow });
    }
    let ends = running.step == Step::Told && running.t > running.stays - 0.3;
    let k = match () {
        () if ends => (running.stays - running.t).max(0.0) / 0.3,
        () if coming => ((running.t - POPS) / LONG).clamp(0.0, 1.0),
        () => 1.0,
    };
    let k = k * k * (3.0 - 2.0 * k);
    for (mut u, mut node) in &mut all {
        if u.0 != k {
            u.0 = k;
            node.max_height = if k >= 1.0 { Val::Auto } else { px(460.0 * k) };
        }
    }
}

/// The sheet lies open.
fn is_flat(running: &Running) -> bool {
    running.step != Step::Coming || running.t > POPS + LONG
}

fn typed(
    on: On<Typed>,
    mut commands: Commands,
    mut sheet: ResMut<Sheet>,
    mut running: ResMut<Running>,
    mut fingers: ResMut<Fingers>,
    mut effects: MessageWriter<Effect>,
) {
    if running.exercise != Exercise::Letter || !running.is_open() || !is_written(&running) {
        return;
    }
    const MOST: usize = 40;
    match on.0 {
        Board::Letter(c) if sheet.text.chars().count() < MOST => sheet.text.push(c),
        Board::Back => {
            sheet.text.pop();
        }
        Board::Help => {
            running.asks_help = true;
            return;
        }
        Board::All => {
            fingers.0 = true;
            running.anew();
            return;
        }
        Board::Ready => {
            if !sheet.text.trim().is_empty() {
                commands.trigger(Give(Answer::Type(sheet.text.trim().to_string())));
            }
            return;
        }
        Board::Letter(_) => return,
    }
    sheet.told = None;
    let count = sheet.text.chars().count();
    sheet.sure = sheet.sure.min(count);
    effects.write(Effect::Tap);
}

fn choose(
    mut commands: Commands,
    sheet: Res<Sheet>,
    running: Res<Running>,
    keys: Res<ButtonInput<KeyCode>>,
    options: Query<(&Choice, &Tap)>,
) {
    let Some(Task::Notice { options: all, .. }) = running.task() else { return };
    if !running.is_open() {
        return;
    }
    let count = all.len();
    let numbers = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];
    let by_number = numbers.iter().position(|k| keys.just_pressed(*k)).filter(|n| *n < count);
    let by_hand = options.iter().find(|o| o.1.hit).map(|o| o.0.0);
    if let Some(n) = by_hand.or(by_number).filter(|n| sheet.not != Some(*n)) {
        commands.trigger(Give(Answer::Choose(n)));
    }
}

fn came(
    on: On<Came>,
    mut running: ResMut<Running>,
    mut sheet: ResMut<Sheet>,
    book: Res<Book>,
    mut people: Query<&mut Person>,
    mut parts: Query<(&Told, &mut Node, &mut Text)>,
) {
    if running.exercise != Exercise::Letter {
        return;
    }
    let out = &on.outcome;
    let note = out.note.as_ref().zip(running.task()).and_then(|(n, t)| in_words(&book, n, t));
    // The first line of a near miss is what the player has on the sheet already.
    let note = note.map(|(line, below)| if below.is_empty() { line } else { below });
    let near = (out.mark == Mark::Near).then(|| tr(&book, "try.second"));
    let note = [note.as_deref(), near].into_iter().flatten().collect::<Vec<_>>().join(" ");
    // An answer in the player's own way stays as it was, with what the voice says below.
    let answer = out.answer.as_ref().map_or("", |a| a.text.as_str());
    let shows_answer = matches!(out.mark, Mark::Wrong | Mark::Noted) && matches!(on.answer, Answer::Type(_));
    for (part, mut node, mut text) in &mut parts {
        let (show, new) = match part {
            Told::Heard => (true, None),
            Told::Right => (shows_answer, Some(answer)),
            Told::Note => (!note.is_empty(), Some(note.as_str())),
            // Above the keys of a phone there is no room for both, and the meaning has been read.
            Told::Meaning => (!shows_answer || running.shape > 1.2, None),
        };
        node.display = if show { Display::Flex } else { Display::None };
        new.into_iter().for_each(|n| text.0 = n.into());
    }
    let right = matches!(on.outcome.mark, Mark::Right | Mark::Noted);
    match &on.answer {
        Answer::Choose(n) => {
            sheet.chosen = Some(*n);
            running.stays += 0.6;
        }
        Answer::Type(_) => running.stays += 0.4,
        _ => {}
    }
    if on.outcome.mark == Mark::Near {
        if let Some(Note::Start(start)) = &on.outcome.note {
            sheet.sure = same(&sheet.text, start);
        }
    } else {
        sheet.told = Some(right);
    }
    people.iter_mut().for_each(|mut p| p.look = None);
}

/// What cannot be played after all is read.
fn unheard(running: Res<Running>, mut parts: Query<(&Told, &mut Node)>) {
    let asked = running.question.as_ref();
    if !asked.is_some_and(|q| q.hear.is_none() && matches!(&q.task, Task::Notice { notice, .. } if notice.heard)) {
        return;
    }
    for (_, mut node) in parts.iter_mut().filter(|(t, n)| **t == Told::Heard && n.display == Display::None) {
        node.display = Display::Flex;
    }
}

/// How many letters of a text begin like this, whatever their case.
fn same(text: &str, start: &str) -> usize {
    let low = |c: char| c.to_lowercase().next().unwrap_or(c);
    text.chars().zip(start.chars()).take_while(|(a, b)| low(*a) == low(*b)).count()
}

fn helped(on: On<Helped>, running: Res<Running>, mut sheet: ResMut<Sheet>, mut people: Query<&mut Person>) {
    if running.exercise != Exercise::Letter {
        return;
    }
    match &on.0 {
        Note::Start(start) => {
            // The beginning is written for the player.
            sheet.text.clone_from(start);
            (sheet.sure, sheet.told) = (start.chars().count(), None);
        }
        Note::Not(n) => sheet.not = Some(*n),
        _ => {}
    }
    people.iter_mut().for_each(|mut p| (p.mood, p.act) = (Mood::Glad, Some("nod")));
}

/// Everything on the sheet that changes with what the player does.
fn ink(
    time: Res<Time>,
    sheet: Res<Sheet>,
    running: Res<Running>,
    mut texts: Query<(&Ink, &mut Text, &mut TextColor)>,
    mut carets: Query<&mut BackgroundColor, (With<Caret>, Without<Choice>)>,
    mut lines: Query<&mut BorderColor, (With<Line>, Without<Choice>)>,
    mut options: Query<(&Choice, &mut BackgroundColor, &mut BorderColor, &Children), Without<Caret>>,
    mut letters: Query<&mut TextColor, Without<Ink>>,
) {
    let end = sheet.text.char_indices().nth(sheet.sure).map_or(sheet.text.len(), |c| c.0);
    let (sure, rest) = sheet.text.split_at(end);
    for (part, mut text, mut colour) in &mut texts {
        let new = if *part == Ink::Sure { sure } else { rest };
        // Without any letter the gap would not stand on the line of the words beside it.
        let new = if *part == Ink::Rest && sheet.text.is_empty() { " " } else { new };
        if text.0 != new {
            text.0 = new.into();
        }
        let want = match (part, sheet.told) {
            (_, Some(true)) | (Ink::Sure, None) => SEA,
            (_, Some(false)) => CORAL,
            // After a near miss the slip is somewhere here.
            (Ink::Rest, None) if sheet.sure > 0 && running.question.as_ref().is_some_and(|q| q.second_try) => CORAL,
            _ => INK,
        };
        colour.set_if_neq(TextColor(want));
    }
    let blink = running.is_open() && (time.elapsed_secs() * 1.8).fract() < 0.6;
    for mut c in &mut carets {
        c.set_if_neq(BackgroundColor(if blink { SEA } else { Color::NONE }));
    }
    let line = match sheet.told {
        Some(false) => CORAL,
        _ => SEA,
    };
    lines.iter_mut().for_each(|mut l| _ = l.set_if_neq(BorderColor::all(line)));
    let Some(Task::Notice { right, .. }) = running.task() else { return };
    for (o, mut back, mut edge, children) in &mut options {
        let told = sheet.told.is_some();
        let (b, e, t) = match () {
            () if told && o.0 == *right => (SEA, SEA, PAPER),
            () if told && sheet.chosen == Some(o.0) => (CORAL, CORAL, INK),
            () if sheet.not == Some(o.0) => (Color::NONE, INK.with_alpha(0.08), INK.with_alpha(0.35)),
            () => (INK.with_alpha(0.07), INK.with_alpha(0.16), INK),
        };
        back.set_if_neq(BackgroundColor(b));
        edge.set_if_neq(BorderColor::all(e));
        for c in children {
            if let Ok(mut l) = letters.get_mut(*c) {
                l.set_if_neq(TextColor(t));
            }
        }
    }
}

fn by_itself(
    args: Res<Args>,
    time: Res<Time>,
    book: Res<Book>,
    mut sheet: ResMut<Sheet>,
    running: Res<Running>,
    choices: Query<(Entity, &Choice)>,
    board: Query<(Entity, &Board)>,
    mut commands: Commands,
) {
    if !args.auto || !running.is_open() || running.t < 0.9 {
        return;
    }
    sheet.wait -= time.delta_secs();
    if sheet.wait > 0.0 {
        return;
    }
    let mut want: Vec<char> = match running.task() {
        Some(Task::Notice { right, options, .. }) => {
            if running.t > 2.2 {
                let n = if running.errs() { (right + 1) % options.len() } else { *right };
                match choices.iter().find(|c| c.1.0 == n) {
                    Some((e, _)) if args.hands.is_some() => commands.trigger(Press::node(e)),
                    _ => commands.trigger(Give(Answer::Choose(n))),
                }
            }
            return;
        }
        Some(Task::Write { word }) => word.text().get(book.to()).chars().collect(),
        Some(Task::Fill { answers, .. }) => answers[0].chars().collect(),
        _ => return,
    };
    // With real presses a slip is made and taken back, and a word is sent off with one letter too few.
    let second = running.question.as_ref().is_some_and(|q| q.second_try);
    let slips = args.hands.is_some() && !sheet.slipped && !second && sheet.text.chars().count() == 2;
    if running.errs() && running.clumsy {
        want = vec!['x', 'x'];
    } else if (running.errs() || args.hands.is_some() && running.at == 5 && !second) && want.len() > 3 {
        // One letter too few.
        want.remove(want.len() - 2);
    }
    // The keys on the screen have no capitals and no question marks, and nobody needs them.
    let small = |c: char| c.to_lowercase().next().unwrap_or(c);
    let fits = |c: &char| c.is_alphabetic() || matches!(c, ' ' | '-' | '\'');
    let want: Vec<char> = want.into_iter().filter(fits).map(small).collect();
    let now: Vec<char> = sheet.text.chars().map(small).collect();
    let key = if slips {
        sheet.slipped = true;
        Board::Letter('x')
    } else if now == want {
        Board::Ready
    } else if want.starts_with(&now) {
        Board::Letter(want[now.len()])
    } else {
        Board::Back
    };
    sheet.wait = if key == Board::Ready { 0.8 } else { 0.13 };
    if args.hands.is_none() {
        commands.trigger(Typed(key));
        return;
    }
    let find = |b: Board| board.iter().find(|k| *k.1 == b).map(|k| k.0);
    // Letters with accents come from a long press where their letter is there.
    let under = |c: char| ('a'..='z').find(|l| keyboard::forms(*l, book.to()).contains(&c));
    let (e, form) = match key {
        Board::Letter(c) => match under(c.to_ascii_lowercase()).and_then(|l| find(Board::Letter(l))) {
            Some(e) => (Some(e), Some(c)),
            None => (find(Board::Letter(c.to_ascii_lowercase())), None),
        },
        b => (find(b), None),
    };
    sheet.wait = if form.is_some() { 1.1 } else { 0.4 };
    if e.is_none() {
        // There are no letters on a wide screen, so whoever moves the pointer types them.
        match key {
            Board::Letter(c) => info!("hand: type {c}"),
            _ => info!("hand: back space"),
        }
    }
    if args.hands.as_deref() == Some("keys") {
        let aim = match key {
            Board::Letter(c) => Aim::Letter(Some(c)),
            Board::Ready => Aim::Letter(Some('\n')),
            _ => Aim::Letter(None),
        };
        commands.trigger(Press { aim, form: None });
        return;
    }
    e.into_iter().for_each(|e| commands.trigger(Press { form, ..Press::node(e) }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_right_stays() {
        assert_eq!(same("o bargo", "o bar"), 5);
        assert_eq!(same("O BARGO", "o bar"), 5);
        assert_eq!(same("a", "o bar"), 0);
        assert_eq!(same("ol\u{e1}", "ol\u{e1} e"), 3);
    }
}
