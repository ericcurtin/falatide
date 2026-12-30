// SPDX-License-Identifier: Apache-2.0
//! Messages in bottles. The cork pops, and the sheet unrolls into the picture: something to read and to answer, a
//! word to write, or a letter with a gap.

use crate::{
    args::Args,
    book::Book,
    camera::{Gaze, Shot},
    faults::Covers,
    focus::Item,
    frame::{Asked, Came, Exercise, Give, Helped, OfTask, Roles, Running, Step, in_words, is_exam, tr},
    hands::{self, Aim, Press},
    insets::Insets,
    keyboard::{self, Board, Fingers, Keyboard, Typed},
    labels,
    labels::is_low,
    person::{Mood, Person, tall},
    stage::Here,
    talk,
    things::{Flies, Toys},
    ui::{self, CORAL, Fonts, INK, PAPER, QUIET, SEA, Tap, label},
    verdict::ByColour,
    voice::{Effect, Say, heard},
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    Lang,
    content::{self, Hint, Line, a1},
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
    tells: Tells,
}

/// What stays on a sheet beside what is told after an answer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Tells {
    #[default]
    All,
    /// The meaning gives way, which has been read.
    NoMeaning,
    /// So does the title, and of a sentence with a gap only the missing word is told, for the rest stands above it.
    Least,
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
    Title,
}

/// Where the next letter comes.
#[derive(Component)]
struct Caret;

/// The same among the words of a whole sentence.
#[derive(Component)]
struct Bar;

/// Under what is written.
#[derive(Component)]
struct Under;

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
            // What the next task shows by itself is known by now, so nothing of that is taken back here.
            .add_systems(OnExit(Exercise::Letter), |mut sheet: ResMut<Sheet>, mut running: ResMut<Running>| {
                (*sheet, running.own_help) = (Sheet::default(), false);
            });
    }
}

fn is_written(running: &Running) -> bool {
    running.task().is_some_and(writes)
}

/// Whether somebody needs the keys for it. Every kind of task has its place here, or nobody could answer it.
fn writes(task: &Task) -> bool {
    match task {
        Task::Write { .. } | Task::Fill { .. } | Task::Sentence { .. } => true,
        Task::Pick { .. }
        | Task::Find { .. }
        | Task::Serve { .. }
        | Task::Odd { .. }
        | Task::Build { .. }
        | Task::Say { .. }
        | Task::Notice { .. }
        | Task::Reply { .. } => false,
    }
}

/// Where the heads begin below a sheet that lies beside the keys, if it leaves them there, and what the buttons take
/// beside a sheet to read.
const UNDER: f32 = 222.0;
const BUTTONS: f32 = 252.0;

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
    let shot = here.shot("talk")[usize::from(wide)];
    // On an upright phone the sheet has the room that it needs, and the heads are above it.
    let begins = over + 272.0 - up;
    let bottom = screen.y - under - if writes { keyboard::height(true) + 46.0 } else { 122.0 };
    let upright = (!wide).then(|| {
        let needs = [false, true].map(|small| high(&book, &task, (short, small)));
        above(&here, running.roles, shot, (screen, over), (begins, bottom), needs, over + 150.0 - up)
    });
    let broad = (screen.x - free.left - free.right - if beside { keyboard::BESIDE + 24.0 } else { BUTTONS }).min(530.0);
    let whole = sheet_width(wide, low, broad);
    let below = beside.then(|| below(&here, running.roles, shot, (screen, free), whole, &book, &task));
    let sizes = match below {
        Some(b) => b.sizes,
        None if low && !writes => to_read(&book, &task, whole, screen.y - under - over - TOP),
        None => Sizes::of(short, upright.is_some_and(|u| u.small)),
    };
    sheet.tells = below.map_or(Tells::All, |b| b.tells);
    let (spot, deep) = match (below, upright) {
        (Some(b), _) => (b.spot, b.deep),
        (_, Some(u)) => (u.spot, u.deep),
        _ => (Vec2::new(-0.42, 0.36), 4.6),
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

    let place = if wide {
        Node {
            position_type: PositionType::Absolute,
            right: match () {
                () if beside => px(free.right + keyboard::BESIDE + 12.0),
                () if low => px(free.right + 14.0),
                () => percent(5),
            },
            top: px(over + if low { TOP } else { 70.0 }),
            width: px(if low { broad } else { 560.0 }),
            justify_content: JustifyContent::Center,
            ..default()
        }
    } else {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(upright.map_or(begins, |u| u.top)),
            height: px(bottom - upright.map_or(begins, |u| u.top)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        }
    };
    commands.spawn((OfTask, place, GlobalZIndex(2), Pickable::IGNORE)).with_children(|p| {
        p.spawn((
            Node {
                width: px(whole),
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
                    row_gap: px(sizes.gap),
                    padding: UiRect::axes(px(sizes.side), px(sizes.edge)),
                    ..default()
                };
                p.spawn((inside, Pickable::IGNORE))
                    .with_children(|p| write_on(p, &fonts, &book, &task, &sizes, sizes.across(whole)));
            });
            roll(p);
        });
    });
    if writes {
        keyboard::spawn(&mut commands, &fonts, &book, how, !is_exam(&running), (under, free.right), screen);
    }
}

/// How large the letters on a sheet are and how far its parts are apart.
#[derive(Clone, Copy, Debug)]
struct Sizes {
    /// Between the parts, above and below all of them, and on both sides.
    gap: f32,
    edge: f32,
    side: f32,
    title: f32,
    /// A word that is asked for, a hint to it, the line to write it on, and what is written there.
    word: f32,
    hint: f32,
    line: f32,
    typed: f32,
    /// A sentence with a gap, what is written into that, and its meaning.
    large: f32,
    hole: f32,
    below: f32,
    /// How high a line to write on is, and what is free above and below it.
    high: f32,
    air: f32,
    /// Between two rows of a sentence with a gap.
    between: f32,
    /// A sentence that is asked for, what is written, and what would have been right.
    ask: f32,
    whole: f32,
    right: f32,
    note: f32,
    /// A longer text to read, the question to it and the answers to choose from.
    read: f32,
    /// How high such an answer is at least, and what is free above and below its letters.
    choice: f32,
    pad: f32,
}

impl Sizes {
    /// On a sheet that has room.
    const PLAIN: Self = Self {
        gap: 10.0,
        edge: 16.0,
        side: 20.0,
        title: 15.0,
        word: 25.0,
        hint: 17.0,
        line: 250.0,
        typed: 25.0,
        large: 21.0,
        hole: 25.0,
        below: 17.0,
        high: 36.0,
        air: 8.0,
        between: BETWEEN,
        ask: 21.0,
        whole: 21.0,
        right: 21.0,
        note: 15.0,
        read: 18.0,
        choice: 54.0,
        pad: 9.0,
    };
    /// Beside the keys: the first with which a sheet ends above the faces is taken.
    const BESIDE: [Self; 3] = {
        let first = Self {
            gap: 7.0,
            edge: 10.0,
            line: 205.0,
            typed: 18.0,
            hole: 18.0,
            ask: 17.0,
            whole: 17.0,
            right: 15.0,
            ..Self::PLAIN
        };
        let second = Self {
            gap: 5.0,
            edge: 8.0,
            side: 16.0,
            word: 19.0,
            hint: 15.0,
            line: 150.0,
            typed: 17.0,
            large: 17.0,
            hole: 17.0,
            below: 15.0,
            high: 30.0,
            air: 5.0,
            between: 5.0,
            ..first
        };
        let third = Self {
            gap: 2.0,
            edge: 4.0,
            side: 10.0,
            word: 17.0,
            line: 110.0,
            typed: 15.0,
            large: 15.0,
            hole: 15.0,
            high: 25.0,
            air: 3.0,
            between: 0.0,
            ask: 15.0,
            whole: 15.0,
            ..second
        };
        [first, second, third]
    };
    /// With answers to choose from, on a phone held sideways: the first with which all of it is on the screen is taken.
    const CHOOSE: [Self; 3] = {
        let first = Self { gap: 7.0, edge: 10.0, choice: 48.0, ..Self::PLAIN };
        let second = Self { gap: 5.0, edge: 8.0, large: 19.0, choice: 44.0, pad: 6.0, ..first };
        let third = Self { gap: 4.0, edge: 6.0, side: 16.0, large: 17.0, read: 17.0, choice: 40.0, pad: 5.0, ..second };
        [first, second, third]
    };

    /// On a short phone, and with letters that are one size smaller.
    fn of(short: bool, small: bool) -> Self {
        let mut s = Self::PLAIN;
        if short || small {
            (s.gap, s.edge) = if small { (4.0, 8.0) } else { (7.0, 10.0) };
            s.choice = 48.0;
        }
        if small {
            (s.large, s.hole, s.below, s.whole, s.right) = (18.0, 18.0, 15.0, 18.0, 18.0);
        }
        s
    }

    /// How large a text to read is: a short one is larger.
    fn notice(&self, text: &str) -> f32 {
        if text.chars().count() > 90 { self.read } else { self.large }
    }

    /// How wide the lines are on a sheet that is so wide with its rolls.
    fn across(&self, whole: f32) -> f32 {
        whole - ROLLED - 2.0 * self.side
    }
}

/// The rolls reach so far over the sheet, on both sides together, and take so much of its height.
const ROLLED: f32 = 16.0;
const ROLLS: f32 = 34.0;

/// How high a sheet gets on an upright phone, with its rolls and with all that is told after an answer: rather too much
/// than too little.
fn high(book: &Book, task: &Task, (short, small): (bool, bool)) -> f32 {
    /// How wide a line may be, and how wide a letter is for its size.
    const LINE: f32 = 308.0;
    const LETTER: f32 = 0.55;
    let rows = |text: &str, size: f32| (text.chars().count() as f32 * size * LETTER / LINE).ceil().max(1.0);
    let lines = |text: &str, size: f32| rows(text, size) * size * 1.2;
    let Sizes { gap, edge, large: size, below, whole: typed, .. } = Sizes::of(short, small);
    let (from, to) = (book.from(), book.to());
    // What is told after a near miss.
    let near = lines(&"x".repeat(62), 15.0) + gap;
    let own = match task {
        Task::Write { word } => {
            let hint = if word.hint.is_some() { 21.0 + gap } else { 0.0 };
            let right = lines(word.text().get(to), 25.0) + gap;
            18.0 + gap + lines(word.text().get(from), 25.0) + gap + hint + 57.0 + near.max(right)
        }
        Task::Fill { text, before, answers, after } => {
            let answer = answers.first().map_or("", String::as_str);
            let whole = format!("{before}{answer}{after}");
            // The gap is never shorter than eight letters.
            let open = format!("{before}{}{after}", "x".repeat(answer.chars().count().max(8)));
            let meaning =
                content::blank(text, from).map_or(0.0, |(a, b, c)| lines(&format!("{a}{}{c}", b[0]), below) + gap);
            let told = if short { near.max(meaning) } else { near + meaning };
            let first = rows(&open, size) * (size * 1.2 + BETWEEN) + 18.0;
            18.0 + gap + 12.0 + first + gap + told.max(lines(&whole, size) + gap)
        }
        Task::Notice { notice, options, .. } => {
            let text = notice.text.get(to);
            let own = if notice.heard || text.chars().count() > 90 || small { 18.0 } else { 21.0 };
            let line = if notice.heard { 0.0 } else { 9.5 + gap };
            let each = if short || small { 48.0 } else { 54.0 };
            // An answer of two lines is higher.
            let answers = options.iter().map(|o| {
                let count = (o.get(from).chars().count() as f32 * 18.0 * LETTER / (LINE - 36.0)).ceil();
                gap + (count * 21.6 + 22.0).max(each)
            });
            lines(text, own) + gap + line + lines(notice.ask.get(from), 18.0) + answers.sum::<f32>()
        }
        Task::Sentence { line } => {
            let right = lines(line.text().get(to), typed) + gap;
            let typed = typed_rows(line, to, typed, LINE) * typed * 1.2 + 17.0;
            2.0 * 18.0 + gap + lines(line.text().get(from), 21.0) + gap + typed + gap + near.max(right)
        }
        Task::Reply { options, .. } => {
            let each = if short || small { 48.0 } else { 54.0 };
            let answers = options.iter().map(|o| {
                let count = (o.text().get(to).chars().count() as f32 * 18.0 * LETTER / (LINE - 36.0)).ceil();
                gap + (count * 21.6 + 22.0).max(each)
            });
            // What was heard may need two rows, and the question has one.
            2.0 * 21.6 + gap + 21.6 + answers.sum::<f32>()
        }
        _ => 0.0,
    };
    own + 2.0 * edge + ROLLS
}

/// From this shape on an upright phone is so short that a note has the place of the meaning.
const SHORT: f32 = 390.0 / 760.0;

/// Between two rows of a sentence with a gap, between its words, and how wide the gap is at least.
const BETWEEN: f32 = 8.0;
const WORDS: f32 = 6.0;
const HOLE: f32 = 96.0;

/// Where the heads and the sheet are on an upright phone.
#[derive(Clone, Copy, Debug)]
struct Upright {
    /// Where the room for the sheet begins, from the top of the screen.
    top: f32,
    /// Where the head of the one who speaks is, from -1 to 1, and how far away.
    spot: Vec2,
    deep: f32,
    /// The letters are one size smaller.
    small: bool,
}

/// Puts all heads between what a camera hole takes and the sheet, which is as high as one of `needs`: with letters as
/// they are, or small. Its room is between `from` and `to`, and may begin higher. A head is at `like` where that does.
fn above(
    here: &Here,
    roles: Roles,
    shot: Shot,
    (screen, over): (Vec2, f32),
    (from, to): (f32, f32),
    needs: [f32; 2],
    like: f32,
) -> Upright {
    const DEEP: [f32; 6] = [4.3, 4.7, 5.2, 5.8, 6.6, 8.0];
    let shape = screen.x / screen.y;
    let (second, who) = roles.taker();
    let crown = |(second, who)| here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
    let tries = DEEP[..3].iter().map(|d| (false, *d)).chain(DEEP.map(|d| (true, d))).map(|t| (t, true));
    // On a very short phone there may be room only for the face of the one who speaks.
    let alone = DEEP.map(|d| ((true, d), false));
    let mut last = None;
    for ((small, deep), both) in tries.chain(alone) {
        let faces = if both { roles.all() } else { vec![(second, who)] };
        let need = needs[usize::from(small)];
        let top = from.min(to - need);
        // It lies in the middle of its room.
        let sheet = (top + to - need) / 2.0;
        let spot = |y: f32| Vec2::new(talk::aside(here, roles, shot, deep, shape), 1.0 - 2.0 * y / screen.y);
        let seen = shot.put(crown((second, who)), spot(like), deep, shape);
        let at = |p: Vec3| seen.sees(p, shape).map_or(like, |s| (1.0 - s.y) / 2.0 * screen.y);
        let highest = faces.iter().copied().map(|p| at(crown(p))).fold(f32::MAX, f32::min);
        let lowest = faces.iter().copied().map(|p| at(crown(p) - Vec3::Y * FACE)).fold(0.0, f32::max);
        // So far down they have to go, and so far they may.
        let (least, most) = (over + 12.0 - highest, sheet - 4.0 - lowest);
        let found = Upright { top, spot: spot(like + 0.0_f32.min(most).max(least)), deep, small };
        if least <= most {
            return found;
        }
        last = last.or((!both).then_some(found));
    }
    last.unwrap_or(Upright { top: from, spot: Vec2::ZERO, deep: DEEP[0], small: true })
}

/// How high a sheet beside the keys gets, with its rolls and with the most that is told after an answer, for each way to tell
/// it. Rather too much than too little.
fn needs(book: &Book, task: &Task, s: &Sizes, across: f32) -> [(f32, Tells); 3] {
    let (from, to) = (book.from(), book.to());
    // Some letters are wider than others.
    let wide = |text: &str, size: f32| labels::long(text, size).max(text.chars().count() as f32 * size * 0.52);
    let lines = |text: &str, size: f32| {
        rows_of(text.split_whitespace().map(|w| wide(w, size)), size * 0.24, across) * size * 1.2
    };
    let note = |key: &str| lines(&format!("{} {}", tr(book, key), tr(book, "try.second")), s.note) + s.gap;
    let near = note("note.typo").max(note("accents"));
    let right = |text: &str, size: f32| lines(text, size) + lines(tr(book, "accents"), s.note) + 2.0 * s.gap;
    let line = s.high + 2.0 * s.air;
    let (own, title, whole, least, meaning) = match task {
        Task::Write { word } => {
            let text = word.text();
            let hint = word.hint.map_or(0.0, |h| lines(tr(book, &hint_key(h)), s.hint) + s.gap);
            let title = lines(&ask_for(book), s.title) + s.gap;
            let told = right(text.get(to), s.typed);
            (lines(text.get(from), s.word) + s.gap + hint + line, title, told, told, 0.0)
        }
        Task::Fill { text, before, answers, after } => {
            let answer = answers.first().map_or("", String::as_str);
            let (words, near_it) = before.rsplit_once(' ').unwrap_or(("", before));
            let (close, rest) = after.split_once(' ').unwrap_or((after, ""));
            let hole = HOLE.max(wide(answer, s.hole) + 14.0) + wide(near_it, s.large) + wide(close, s.large);
            let parts = words.split_whitespace().map(|w| wide(w, s.large)).chain([hole]);
            let rows = rows_of(parts.chain(rest.split_whitespace().map(|w| wide(w, s.large))), WORDS, across);
            let own = (rows - 1.0) * (s.large * 1.2 + s.between) + line;
            let meaning = lines(&meaning_of(text, from), s.below) + s.gap;
            let title = lines(title_of(text, to), s.title) + s.gap;
            let whole = format!("{before}{answer}{after}");
            (own, title, right(&whole, s.large), right(answer, s.large), meaning)
        }
        Task::Sentence { line } => {
            let title = lines(&ask_line(book), s.title) + s.gap;
            let typed = typed_rows(line, to, s.whole, across) * s.whole * 1.2 + 17.0;
            let told = right(line.text().get(to), s.right);
            (lines(line.text().get(from), s.ask) + s.gap + typed, title, told, told, 0.0)
        }
        _ => (0.0, 0.0, 0.0, 0.0, 0.0),
    };
    let (own, whole, least) = (own + 2.0 * s.edge + ROLLS, near.max(whole), near.max(least));
    [
        (own + title + whole + meaning, Tells::All),
        (own + title + whole.max(meaning), Tells::NoMeaning),
        (own + least.max(title + meaning), Tells::Least),
    ]
}

/// How high a sheet with answers to choose from gets, with its rolls and with what was heard. Rather too much than too
/// little.
fn chooses(book: &Book, task: &Task, s: &Sizes, across: f32) -> f32 {
    let (from, to) = (book.from(), book.to());
    let lines = |text: &str, size: f32, across: f32| {
        let wide = |w: &str| labels::long(w, size).max(w.chars().count() as f32 * size * 0.52);
        rows_of(text.split_whitespace().map(wide), size * 0.24, across) * size * 1.2
    };
    let answer = |text: &str| s.gap + (lines(text, s.read, across - 36.0) + 2.0 * s.pad + 4.0).max(s.choice);
    let own = match task {
        Task::Notice { notice, options, .. } => {
            let text = notice.text.get(to);
            let line = if notice.heard { 0.0 } else { 9.5 + s.gap };
            let text = lines(text, if notice.heard { s.read } else { s.notice(text) }, across) + s.gap + line;
            let answers: f32 = options.iter().map(|o| answer(o.get(from))).sum();
            text + lines(notice.ask.get(from), s.read, across) + answers
        }
        Task::Reply { reply, options, .. } => {
            let text = a1().line(&reply.hear).map_or(String::new(), |l| l.text().get(to).into());
            let answers: f32 = options.iter().map(|o| answer(o.text().get(to))).sum();
            lines(&text, s.read, across) + s.gap + lines(tr(book, "reply.ask"), s.read, across) + answers
        }
        _ => 0.0,
    };
    own + 2.0 * s.edge + ROLLS
}

/// The largest letters with which a sheet with answers to choose from has room, so that every answer is on the screen.
fn to_read(book: &Book, task: &Task, whole: f32, room: f32) -> Sizes {
    let fits = |s: &Sizes| chooses(book, task, s, s.across(whole)) <= room - 4.0;
    Sizes::CHOOSE.into_iter().find(fits).unwrap_or(Sizes::CHOOSE[2])
}

/// How many rows parts of these widths need.
fn rows_of(parts: impl Iterator<Item = f32>, gap: f32, across: f32) -> f32 {
    let (mut rows, mut x) = (1.0, 0.0);
    for w in parts {
        if x > 0.0 && x + gap + w > across {
            (rows, x) = (rows + 1.0, 0.0);
        }
        x += w + if x > 0.0 { gap } else { 0.0 };
    }
    rows
}

/// Where the heads are below a sheet beside the keys, and how that is written.
#[derive(Clone, Copy, Debug)]
struct Below {
    spot: Vec2,
    deep: f32,
    sizes: Sizes,
    tells: Tells,
}

/// A sheet beside the keys begins here.
const TOP: f32 = 10.0;

/// Puts the heads between the sheet and the row of dots: where they always are if that is possible, or else further down,
/// further away, and with smaller letters above them.
fn below(
    here: &Here,
    roles: Roles,
    shot: Shot,
    (screen, free): (Vec2, Insets),
    whole: f32,
    book: &Book,
    task: &Task,
) -> Below {
    /// The arrow beside the dots reaches so high.
    const ROW: f32 = 44.0;
    const DEEP: [f32; 5] = [4.6, 5.2, 5.8, 6.6, 8.0];
    let shape = screen.x / screen.y;
    let (second, who) = roles.taker();
    let crown = |(second, who)| here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
    let left = (free.left + screen.x - free.right - keyboard::BESIDE) / 2.0;
    let apart = here.spot(second).translation.x - here.spot(!second).translation.x;
    let aside = if roles.second.is_some() { 48.0 * apart.signum() } else { 0.0 };
    let spot = |y: f32| Vec2::new((left + aside) / screen.x * 2.0 - 1.0, 1.0 - 2.0 * y / screen.y);
    let floor = screen.y - free.bottom - ROW;
    // The larger the letters are, the nearer the heads stay.
    let tries = Sizes::BESIDE.into_iter().zip([1, 3, DEEP.len()]).flat_map(|(s, n)| {
        let mut needs = needs(book, task, &s, s.across(whole)).to_vec();
        // Less is told only in the smallest letters.
        needs.truncate(if n == DEEP.len() { 3 } else { 2 });
        needs.into_iter().flat_map(move |need| DEEP[..n].iter().map(move |d| (s, need, *d)))
    });
    // On the smallest there may be room only for the face of the one who speaks.
    let tries = [true, false].into_iter().flat_map(|both| tries.clone().map(move |t| (t, both)));
    let mut last = None;
    for ((sizes, (need, tells), deep), both) in tries {
        let ends = free.top + TOP + need;
        let seen = shot.put(crown((second, who)), spot(UNDER), deep, shape);
        let at = |p: Vec3| seen.sees(p, shape).map_or(UNDER, |s| (1.0 - s.y) / 2.0 * screen.y);
        let faces = if both { roles.all() } else { vec![(second, who)] };
        let highest = faces.into_iter().map(|p| at(crown(p))).fold(f32::MAX, f32::min);
        let chin = at(crown((second, who)) - Vec3::Y * FACE);
        let (down, most) = ((ends + 4.0 - highest).max(0.0), floor - chin);
        let found = Below { spot: spot(UNDER + down.min(most.max(0.0))), deep, sizes, tells };
        if down <= most.max(0.0) {
            return found;
        }
        last = Some(found);
    }
    last.expect("there is always a try")
}

/// From the crown of a head to its chin, in metres.
const FACE: f32 = 0.55;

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

fn write_on(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, task: &Task, s: &Sizes, across: f32) {
    let (from, to) = (book.from(), book.to());
    match task {
        Task::Write { word } => {
            p.spawn((Told::Title, label(ask_for(book), &fonts.bold, s.title, SEA)));
            p.spawn(label(word.text().get(from), &fonts.bold, s.word, INK));
            if let Some(hint) = word.hint {
                p.spawn(label(tr(book, &hint_key(hint)), &fonts.text, s.hint, QUIET));
            }
            let row = Node { margin: UiRect::vertical(px(s.air)), ..default() };
            p.spawn((row, Pickable::IGNORE)).with_children(|p| gap(p, fonts, s.line.min(across), s.typed, s.high));
            told(p, fonts, s.typed, s.note);
        }
        Task::Fill { text, before, after, .. } => {
            p.spawn((Told::Title, label(title_of(text, to), &fonts.bold, s.title, SEA)));
            let row = Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(WORDS),
                row_gap: px(s.between),
                align_items: AlignItems::Baseline,
                margin: UiRect::vertical(px((s.air - 2.0).max(1.0))),
                ..default()
            };
            p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                let (words, near) = before.rsplit_once(' ').map_or(("", before.as_str()), |(a, b)| (a, b));
                let (close, rest) = after.split_once(' ').unwrap_or((after, ""));
                for w in words.split_whitespace() {
                    p.spawn(label(w, &fonts.bold, s.large, INK));
                }
                // Signs stay at the gap that they belong to.
                p.spawn((Node { align_items: AlignItems::Baseline, ..default() }, Pickable::IGNORE)).with_children(
                    |p| {
                        if !near.is_empty() {
                            p.spawn(label(near, &fonts.bold, s.large, INK));
                        }
                        gap(p, fonts, HOLE, s.hole, s.high);
                        if !close.is_empty() {
                            p.spawn(label(close, &fonts.bold, s.large, INK));
                        }
                    },
                );
                for w in rest.split_whitespace() {
                    p.spawn(label(w, &fonts.bold, s.large, INK));
                }
            });
            p.spawn((Told::Meaning, label(meaning_of(text, from), &fonts.text, s.below, QUIET)));
            // A whole sentence, as large as the one above.
            told(p, fonts, s.large, s.note);
        }
        Task::Notice { notice, options, .. } => {
            if notice.heard {
                // What cannot be heard is read.
                let silent = !(book.save.settings.voices && heard(to, &notice.id));
                let node = if silent { Node::default() } else { hidden() };
                p.spawn((Told::Heard, node, label(notice.text.get(to), &fonts.bold, s.read, INK)));
            } else {
                let text = notice.text.get(to);
                p.spawn(label(text, &fonts.bold, s.notice(text), INK));
                p.spawn((
                    BackgroundColor(INK.with_alpha(0.14)),
                    Node { height: px(1.5), margin: UiRect::vertical(px(4)), ..default() },
                    Pickable::IGNORE,
                ));
            }
            p.spawn(label(notice.ask.get(from), &fonts.bold, s.read, SEA));
            to_choose(p, fonts, options.iter().map(|o| o.get(from).to_string()), s);
        }
        Task::Sentence { line } => {
            p.spawn((Told::Title, label(ask_line(book), &fonts.bold, s.title, SEA)));
            p.spawn(label(line.text().get(from), &fonts.bold, s.ask, INK));
            field(p, fonts, s.whole, typed_rows(line, to, s.whole, across));
            told(p, fonts, s.right, s.note);
        }
        Task::Reply { reply, options, .. } => {
            let silent = !(book.save.settings.voices && heard(to, &reply.hear));
            let node = if silent { Node::default() } else { hidden() };
            let text = a1().line(&reply.hear).map_or(String::new(), |l| l.text().get(to).into());
            p.spawn((Told::Heard, node, label(text, &fonts.bold, s.read, INK)));
            p.spawn(label(tr(book, "reply.ask"), &fonts.bold, s.read, SEA));
            to_choose(p, fonts, options.iter().map(|o| o.text().get(to).to_string()), s);
        }
        _ => {}
    }
}

/// The answers to choose from, one below the other.
fn to_choose(p: &mut ChildSpawnerCommands, fonts: &Fonts, options: impl Iterator<Item = String>, s: &Sizes) {
    for (i, o) in options.enumerate() {
        p.spawn((
            (Choice(i), Item, ByColour),
            Tap::default(),
            UiTransform::default(),
            BackgroundColor(INK.with_alpha(0.07)),
            BorderColor::all(INK.with_alpha(0.16)),
            Node {
                min_height: px(s.choice),
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(16), px(s.pad)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(16)),
                ..default()
            },
        ))
        .with_child(label(o, &fonts.bold, s.read, INK));
    }
}

fn hidden() -> Node {
    Node { display: Display::None, ..default() }
}

/// Room for what is told afterwards.
fn told(p: &mut ChildSpawnerCommands, fonts: &Fonts, size: f32, note: f32) {
    p.spawn((Told::Note, hidden(), label("", &fonts.bold, note, SEA)));
    p.spawn((Told::Right, hidden(), label("", &fonts.bold, size, SEA)));
}

/// The name of the letter that a sentence belongs to.
fn title_of(text: &content::Text, to: Lang) -> &'static str {
    let mut all = a1().units.iter().map(|u| &u.letter).chain(&a1().exam.letters);
    all.find(|l| l.lines.iter().any(|l| std::ptr::eq(l, text))).map_or("", |l| l.title.get(to))
}

/// A sentence with a gap in the language of the player, without one.
fn meaning_of(text: &content::Text, from: Lang) -> String {
    content::blank(text, from).map_or(String::new(), |(a, b, c)| format!("{a}{}{c}", b[0]))
}

fn hint_key(hint: Hint) -> String {
    format!("hint.{hint:?}").to_lowercase()
}

fn ask_line(book: &Book) -> String {
    tr(book, "line.type").replace("{lang}", keyboard::lang_name(book))
}

fn ask_for(book: &Book) -> String {
    tr(book, "word.type").replace("{lang}", keyboard::lang_name(book))
}

/// How wide a sheet is with its rolls. Held sideways a phone leaves it so much.
fn sheet_width(wide: bool, low: bool, broad: f32) -> f32 {
    match wide {
        _ if low => broad - 8.0,
        true => 540.0,
        false => 364.0,
    }
}

/// How many rows the longest wording needs that is right, with some letters more.
fn typed_rows(line: &Line, to: Lang, size: f32, across: f32) -> f32 {
    let text = line.text();
    let most = text.all(to).map(|t| labels::long(t, size)).fold(0.0, f32::max);
    // A row ends with a word, so it is never quite full.
    ((most + 3.0 * size) * 1.12 / (across - 12.0)).ceil().max(1.0)
}

/// Where a whole sentence is typed. It goes on in the next row, so that all of it is seen.
fn field(p: &mut ChildSpawnerCommands, fonts: &Fonts, size: f32, rows: f32) {
    let node = Node {
        width: percent(100),
        min_height: px(rows * size * 1.2 + 9.0),
        margin: UiRect::vertical(px(4)),
        padding: UiRect::axes(px(5), px(2)),
        border: UiRect::bottom(px(3)),
        ..default()
    };
    p.spawn((Under, BorderColor::all(SEA), node, Pickable::IGNORE)).with_children(|p| {
        p.spawn(label("", &fonts.bold, size, INK)).with_children(|p| {
            for ink in [Ink::Sure, Ink::Rest] {
                p.spawn((ink, TextSpan::default(), ui::font(&fonts.bold, size), TextColor(INK)));
            }
            // The place of the next letter.
            p.spawn((Bar, TextSpan::new("|"), ui::font(&fonts.bold, size), TextColor(SEA)));
        });
    });
}

/// Where the player writes: letters, the place of the next one, and a line below. Of what is longer the end is seen.
fn gap(p: &mut ChildSpawnerCommands, fonts: &Fonts, least: f32, size: f32, high: f32) {
    p.spawn((
        Under,
        BorderColor::all(SEA),
        Node {
            min_width: px(least),
            max_width: percent(100),
            min_height: px(high),
            justify_content: JustifyContent::End,
            overflow: Overflow::clip_x(),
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
                height: px((high - 12.0).max(16.0)),
                margin: UiRect::left(px(1.5)),
                align_self: AlignSelf::Center,
                ..default()
            },
            Pickable::IGNORE,
        ));
        // It takes the room that is left, so that what is short begins at the left.
        p.spawn((Node { flex_grow: 1.0, ..default() }, Pickable::IGNORE));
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
    // The longest that somebody writes is a sentence in the exam.
    const MOST: usize = 60;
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
    let count = match running.task() {
        Some(Task::Notice { options, .. }) => options.len(),
        Some(Task::Reply { options, .. }) => options.len(),
        _ => return,
    };
    if !running.is_open() {
        return;
    }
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
    let answer = match running.task() {
        Some(task) if sheet.tells == Tells::Least => missing(task, answer),
        _ => answer,
    };
    let shows_answer = matches!(out.mark, Mark::Wrong | Mark::Noted) && matches!(on.answer, Answer::Type(_));
    for (part, mut node, mut text) in &mut parts {
        let (show, new) = match part {
            Told::Heard => (true, None),
            Told::Right => (shows_answer, Some(answer)),
            Told::Note => (!note.is_empty(), Some(note.as_str())),
            // Above the keys of a phone there is no room for both, and the meaning has been read.
            Told::Meaning if sheet.tells != Tells::All => (!shows_answer && note.is_empty(), None),
            Told::Meaning => {
                let room = if running.shape > SHORT { note.is_empty() } else { true };
                (running.shape > 1.2 || !shows_answer && room, None)
            }
            Told::Title => (sheet.tells != Tells::Least || !shows_answer && note.is_empty(), None),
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

/// Of a sentence with a gap only what is missing there.
fn missing<'a>(task: &Task, whole: &'a str) -> &'a str {
    let Task::Fill { before, after, .. } = task else { return whole };
    whole.strip_prefix(before.as_str()).and_then(|w| w.strip_suffix(after.as_str())).unwrap_or(whole)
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
    mut lines: Query<&mut BorderColor, (With<Under>, Without<Choice>)>,
    mut options: Query<(&Choice, &mut BackgroundColor, &mut BorderColor, &Children), Without<Caret>>,
    mut spans: Query<(&Ink, &mut TextSpan, &mut TextColor), Without<Text>>,
    mut bars: Query<&mut TextColor, (With<Bar>, Without<Ink>)>,
    mut letters: Query<&mut TextColor, (Without<Ink>, Without<Bar>)>,
) {
    let end = sheet.text.char_indices().nth(sheet.sure).map_or(sheet.text.len(), |c| c.0);
    let (sure, rest) = sheet.text.split_at(end);
    let all = texts.iter_mut().map(|(p, t, c)| (p, t.map_unchanged(|t| &mut t.0), c));
    let all = all.chain(spans.iter_mut().map(|(p, t, c)| (p, t.map_unchanged(|t| &mut t.0), c)));
    for (part, mut text, mut colour) in all {
        let new = if *part == Ink::Sure { sure } else { rest };
        // Without any letter the gap would not stand on the line of the words beside it.
        let new = if *part == Ink::Rest && sheet.text.is_empty() { " " } else { new };
        if *text != new {
            *text = new.into();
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
    bars.iter_mut().for_each(|mut c| _ = c.set_if_neq(TextColor(if blink { SEA } else { Color::NONE })));
    let line = match sheet.told {
        Some(false) => CORAL,
        _ => SEA,
    };
    lines.iter_mut().for_each(|mut l| _ = l.set_if_neq(BorderColor::all(line)));
    let Some(Task::Notice { right, .. } | Task::Reply { right, .. }) = running.task() else { return };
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
                let on = choices.iter().find(|c| c.1.0 == n).map(|c| Press::node(c.0));
                hands::answer(&mut commands, &args, on, Answer::Choose(n));
            }
            return;
        }
        Some(Task::Reply { right, options, .. }) => {
            if running.t > 2.2 {
                let n = if running.errs() { (right + 1) % options.len() } else { *right };
                let on = choices.iter().find(|c| c.1.0 == n).map(|c| Press::node(c.0));
                hands::answer(&mut commands, &args, on, Answer::Choose(n));
            }
            return;
        }
        Some(Task::Write { word }) => word.text().get(book.to()).chars().collect(),
        Some(Task::Sentence { line }) => line.text().get(book.to()).chars().collect(),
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
    use falatide_core::{Direction, content::Who};

    /// The next task is laid out before the sheet is left. What it shows by itself is not said in a bubble too.
    #[test]
    fn a_sheet_that_goes_leaves_the_next_task_alone() {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin).init_state::<Exercise>().init_resource::<Running>();
        app.add_plugins(LetterPlugin);
        let mut to = |exercise, own_ask| {
            app.world_mut().resource_mut::<NextState<Exercise>>().set(exercise);
            app.world_mut().resource_mut::<Running>().own_ask = own_ask;
            app.world_mut().run_schedule(StateTransition);
            app.world().resource::<Running>().own_ask
        };
        assert!(to(Exercise::Letter, true));
        assert!(to(Exercise::Echo, true));
        assert!(!to(Exercise::Causeway, false));
    }

    /// On every upright phone, with whoever stands there, before and after an answer.
    #[test]
    fn no_sheet_covers_a_face_or_a_key() {
        let phones =
            [(845.0, 59.0, 34.0), (845.0, 43.0, 26.0), (845.0, 0.0, 0.0), (693.0, 26.0, 26.0), (693.0, 0.0, 0.0)];
        let people = [
            (Who::Lia, None),
            (Who::Lia, Some(Who::Marta)),
            (Who::Marta, Some(Who::Lia)),
            (Who::Bruno, Some(Who::Lia)),
            (Who::Marta, Some(Who::Teo)),
        ];
        let mut bad = Vec::new();
        let (mut small, mut count) = ([0, 0], [[0; 2]; 2]);
        for direction in Direction::all().filter(|d| !d.is_contrast()) {
            let mut book = Book::open(&crate::args::Args { auto: true, ..default() });
            (book.save.settings.from, book.save.settings.to) = (direction.from(), direction.to());
            // Only the first three units are at the harbour.
            let tasks = a1().units.iter().enumerate().flat_map(|(n, unit)| {
                let fills = unit.letter.lines.iter().filter_map(|text| {
                    let (before, answers, after) = content::blank(text, direction.to())?;
                    Some(Task::Fill { text, before, answers, after })
                });
                let notices = unit.notices.iter().map(|notice| {
                    let options = [&notice.right].into_iter().chain(&notice.wrong).collect();
                    Task::Notice { notice, options, right: 0 }
                });
                let words = unit.words.iter().step_by(9).map(|word| Task::Write { word });
                fills.chain(notices).chain(words).map(move |t| (n, t)).collect::<Vec<_>>()
            });
            // The exam is at the harbour.
            let own = |id: &String| a1().line(id).unwrap();
            let replies = a1().exam.replies.iter().map(|reply| {
                let options = [&reply.right].into_iter().chain(&reply.wrong).map(own).collect();
                (0, Task::Reply { reply, options, right: 0 })
            });
            let typed = a1().lines().filter(|l| l.can.iter().any(|c| c.starts_with('W')));
            let tasks = tasks.chain(replies).chain(typed.map(|line| (0, Task::Sentence { line })));
            for (unit, task) in tasks {
                for (tall_, over, under) in phones {
                    let screen = Vec2::new(390.0, tall_);
                    let (short, writes) = (tall_ < 760.0, super::writes(&task));
                    let up = if short || writes { 54.0 } else { 0.0 };
                    let bottom = tall_ - under - if writes { keyboard::height(true) + 46.0 } else { 122.0 };
                    let needs = [false, true].map(|small| high(&book, &task, (short, small)));
                    for place in ["harbour", "market"] {
                        let here = Here::at(place);
                        for (first, second) in people {
                            // Who types a sentence in the exam is alone with Lia.
                            if matches!(task, Task::Sentence { .. }) && (first, second) != (Who::Lia, None) {
                                continue;
                            }
                            let roles = Roles { first, second, voice: second.or(Some(first)) };
                            let shot = here.shot("talk")[0];
                            let u = above(
                                &here,
                                roles,
                                shot,
                                (screen, over),
                                (over + 272.0 - up, bottom),
                                needs,
                                over + 150.0 - up,
                            );
                            small[usize::from(u.small)] += 1;
                            let (second, who) = roles.taker();
                            let crown =
                                |(second, who)| here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
                            let seen = shot.put(crown((second, who)), u.spot, u.deep, screen.x / tall_);
                            let at = |p: Vec3| (1.0 - seen.sees(p, screen.x / tall_).unwrap().y) / 2.0 * tall_;
                            let sheet = (u.top + bottom - needs[usize::from(u.small)]) / 2.0;
                            for p in roles.all() {
                                let (from, to) = (at(crown(p)), at(crown(p) - Vec3::Y * FACE));
                                if from < over + 10.0 || to > sheet {
                                    let own = usize::from(p == roles.taker());
                                    count[usize::from(tall_ < 760.0)][own] += 1;
                                    if tall_ < 760.0 || own == 0 && place == "harbour" && unit > 2 {
                                        continue;
                                    }
                                    bad.push(format!(
                                        "{tall_} {over} {place} {first:?} {second} {p:?}: {from:.0} to {to:.0}, sheet {sheet:.0} deep {} needs {needs:.0?} {:?}",
                                        u.deep,
                                        task.keys()
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        println!(
            "{small:?} with letters as they are and small; covered on long and short phones, others and own: {count:?}"
        );
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad[..bad.len().min(25)].join("\n"));
    }

    #[test]
    fn what_was_right_stays() {
        assert_eq!(same("o bargo", "o bar"), 5);
        assert_eq!(same("O BARGO", "o bar"), 5);
        assert_eq!(same("a", "o bar"), 0);
        assert_eq!(same("ol\u{e1}", "ol\u{e1} e"), 3);
    }

    /// Every sentence that an exam lets somebody type, with its longest wording typed and what is right below it.
    #[test]
    fn a_whole_sentence_is_seen_while_it_is_typed() {
        use falatide_core::{path::stops, progress::Journey, rng::Rng, round::Maker};
        let (mut bad, mut count) = (Vec::new(), 0);
        for (screen, free) in crate::laid::SCREENS {
            let mut app = crate::laid::app(screen, free);
            for direction in Direction::all() {
                let (from, to) = (direction.from(), direction.to());
                let args = crate::args::Args { auto: true, from: Some(from), to: Some(to), ..default() };
                let (book, blank) = (Book::open(&args), Journey::default());
                let all = stops(a1(), direction);
                let mut lines: Vec<&'static Line> = Vec::new();
                for seed in 0..12 {
                    let (now, rng) = (crate::book::now(), Rng::new(seed));
                    let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now, rng };
                    for task in maker.exam().tasks {
                        if let Task::Sentence { line } = task
                            && !lines.iter().any(|l| l.id == line.id)
                        {
                            lines.push(line);
                        }
                    }
                }
                assert!(lines.len() > 5, "{}", direction.key());
                // The three longest are enough.
                let long = |l: &&Line| {
                    l.text().all(to).map(|t| t.chars().count()).max().unwrap() + l.text().get(from).chars().count()
                };
                lines.sort_by_key(|l| std::cmp::Reverse(long(l)));
                let (wide, low, short) = (screen.x > screen.y * 1.2, is_low(screen), screen.y < 760.0);
                for line in lines.into_iter().take(3) {
                    let task = Task::Sentence { line };
                    // With all the keys on the screen, and on a wide one also with those of a computer.
                    for (beside, small) in [(wide && low, false), (false, false), (false, true)] {
                        if small && wide {
                            continue;
                        }
                        let broad = screen.x - free.left - free.right;
                        let broad = (broad - if beside { keyboard::BESIDE + 24.0 } else { BUTTONS }).min(530.0);
                        let whole = sheet_width(wide, low, broad);
                        let sizes = if beside {
                            let (here, roles) =
                                (Here::at("harbour"), Roles { first: Who::Lia, second: None, voice: None });
                            below(&here, roles, here.shot("talk")[1], (screen, free), whole, &book, &task).sizes
                        } else {
                            Sizes::of(short, small)
                        };
                        let (across, gap, edge) = (sizes.across(whole), sizes.gap, sizes.edge);
                        let fonts = Fonts { bold: default(), text: default() };
                        let node = Node {
                            position_type: PositionType::Absolute,
                            width: px(across),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(gap),
                            ..default()
                        };
                        let sheet = app.world_mut().spawn(node).id();
                        app.world_mut()
                            .commands()
                            .entity(sheet)
                            .with_children(|p| write_on(p, &fonts, &book, &task, &sizes, across));
                        app.update();
                        let text = line.text();
                        let typed = text.all(to).max_by_key(|t| t.chars().count()).unwrap().to_string();
                        let world = app.world_mut();
                        for (ink, mut span) in world.query::<(&Ink, &mut TextSpan)>().iter_mut(world) {
                            if *ink == Ink::Rest {
                                span.0.clone_from(&typed);
                            }
                        }
                        for (told, mut t, mut n) in world.query::<(&Told, &mut Text, &mut Node)>().iter_mut(world) {
                            if *told == Told::Right {
                                (t.0, n.display) = (text.get(to).into(), Display::Flex);
                            }
                        }
                        world.query::<&mut Text>().iter_mut(world).for_each(|mut t| t.set_changed());
                        (0..2).for_each(|_| app.update());
                        let all = crate::laid::rect(&app, sheet);
                        let high = all.height() + 2.0 * edge + 34.0;
                        // On an upright phone the sheet gets what it says it needs, and else down to the row of the part.
                        let room = match () {
                            () if !wide => super::high(&book, &task, (short, small)),
                            () => screen.y - free.top - free.bottom - if low { 10.0 } else { 70.0 } - 52.0,
                        };
                        let world = app.world_mut();
                        let texts: Vec<Entity> = world.query_filtered::<Entity, With<Text>>().iter(world).collect();
                        let most = texts.into_iter().map(|e| crate::laid::rect(&app, e).max.x).fold(0.0, f32::max);
                        count += 1;
                        if high > room + 1.0 || most > all.max.x + 1.0 {
                            bad.push(format!(
                                "{screen} {} {} beside {beside} small {small}: {high:.0} of {room:.0}, to {most:.0} of {:.0}, {typed}",
                                free.top,
                                direction.key(),
                                all.max.x
                            ));
                        }
                        crate::laid::clear(&mut app);
                    }
                }
            }
        }
        println!("{count} sheets");
        let some: Vec<_> = bad.iter().step_by(bad.len() / 40 + 1).cloned().collect();
        assert!(bad.is_empty(), "{}\n{}", bad.len(), some.join("\n"));
    }

    /// Beside the keys a sheet has only the room above the faces: with the longest that is typed there, and with what is told
    /// after it. Every gap, every third word and every sentence of the exam, on every phone held sideways.
    #[test]
    fn a_sheet_beside_the_keys_ends_above_the_faces() {
        let (mut bad, mut count, mut says) = (Vec::new(), 0, Vec::new());
        let small = (Vec2::new(640.0, 360.0), Insets::default());
        for (screen, free) in crate::laid::SCREENS.into_iter().chain([small]).filter(|s| is_low(s.0)) {
            let mut app = crate::laid::app(screen, free);
            let whole =
                sheet_width(true, true, (screen.x - free.left - free.right - keyboard::BESIDE - 24.0).min(530.0));
            let (mut lowest, mut used, mut least, mut alone) = ([0.0_f32; 4], [0; 3], 0, 0);
            for direction in Direction::all() {
                let (from, to) = (direction.from(), direction.to());
                let args = crate::args::Args { auto: true, from: Some(from), to: Some(to), ..default() };
                let book = Book::open(&args);
                let units = a1().units.iter().map(|u| (Some(u), &u.letter));
                let letters = units.chain(a1().exam.letters.iter().map(|l| (None, l)));
                let fills = letters.flat_map(|(_, l)| &l.lines).filter_map(|text| {
                    let (before, answers, after) = content::blank(text, to)?;
                    Some(Task::Fill { text, before, answers, after })
                });
                let words = a1().units.iter().flat_map(|u| &u.words).step_by(3).map(|word| Task::Write { word });
                let typed = a1().lines().filter(|l| l.can.iter().any(|c| c.starts_with('W')));
                for (i, task) in fills.chain(words).chain(typed.map(|line| Task::Sentence { line })).enumerate() {
                    let (typed, right) = match &task {
                        Task::Write { word } => (word.text().get(to).to_string(), word.text().get(to).to_string()),
                        Task::Sentence { line } => {
                            let text = line.text();
                            let typed = text.all(to).max_by_key(|t| t.chars().count()).unwrap().to_string();
                            (typed, text.get(to).to_string())
                        }
                        Task::Fill { before, answers, after, .. } => {
                            (answers[0].clone(), format!("{before}{}{after}", answers[0]))
                        }
                        _ => unreachable!(),
                    };
                    let place = ["harbour", "market"][i % 2];
                    let here = Here::at(place);
                    let people = [
                        (Who::Lia, None),
                        (Who::Lia, Some(Who::Marta)),
                        (Who::Bruno, Some(Who::Lia)),
                        (Who::Marta, Some(Who::Teo)),
                    ];
                    let (first, second) =
                        if matches!(task, Task::Sentence { .. }) { people[0] } else { people[i / 2 % 4] };
                    let roles = Roles { first, second, voice: second.or(Some(first)) };
                    let shot = here.shot("talk")[1];
                    let own = below(&here, roles, shot, (screen, free), whole, &book, &task);
                    let (sizes, across) = (own.sizes, own.sizes.across(whole));
                    let most = needs(&book, &task, &sizes, across).into_iter().find(|n| n.1 == own.tells).unwrap().0;
                    let most = free.top + TOP + most;
                    used[Sizes::BESIDE.iter().position(|s| s.gap == sizes.gap).unwrap()] += 1;
                    least += usize::from(own.tells == Tells::Least);
                    // The face of the one who speaks is seen, and nobody else's is covered where that is possible.
                    let crown = |(second, who)| here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
                    let seen = shot.put(crown(roles.taker()), own.spot, own.deep, screen.x / screen.y);
                    let at = |p: Vec3| (1.0 - seen.sees(p, screen.x / screen.y).unwrap().y) / 2.0 * screen.y;
                    let (from_, chin) = (at(crown(roles.taker())), at(crown(roles.taker()) - Vec3::Y * FACE));
                    alone += usize::from(roles.all().into_iter().any(|p| at(crown(p)) < most));
                    let name =
                        || format!("{screen} {} {place} {first:?} {second:?} {typed} / {right}", direction.key());
                    if from_ < most || chin > screen.y - free.bottom - 40.0 {
                        bad.push((from_, format!("{}: face {from_:.0} to {chin:.0}, sheet {:.0}", name(), most)));
                    }

                    let fonts = Fonts { bold: default(), text: default() };
                    let node = Node {
                        position_type: PositionType::Absolute,
                        width: px(across),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(sizes.gap),
                        ..default()
                    };
                    let sheet = app.world_mut().spawn(node).id();
                    let mut commands = app.world_mut().commands();
                    commands.entity(sheet).with_children(|p| write_on(p, &fonts, &book, &task, &sizes, across));
                    app.update();
                    // Open, after a near miss, and with what is right, also with a note.
                    let near = format!("{} {}", tr(&book, "note.typo"), tr(&book, "try.second"));
                    let accents = tr(&book, "accents").to_string();
                    let kinds =
                        [(None, None), (Some(&near), None), (None, Some(&right)), (Some(&accents), Some(&right))];
                    for (n, (note, answer)) in kinds.into_iter().enumerate() {
                        let world = app.world_mut();
                        for (ink, mut text) in world.query::<(&Ink, &mut Text)>().iter_mut(world) {
                            if *ink == Ink::Rest {
                                // It stays in one row.
                                text.0 = typed.replace(' ', "\u{a0}");
                            }
                        }
                        for (ink, mut span) in world.query::<(&Ink, &mut TextSpan)>().iter_mut(world) {
                            if *ink == Ink::Rest {
                                span.0.clone_from(&typed);
                            }
                        }
                        for (part, mut t, mut node) in world.query::<(&Told, &mut Text, &mut Node)>().iter_mut(world) {
                            let new = match part {
                                Told::Note => note.cloned(),
                                Told::Right if own.tells == Tells::Least => answer.map(|a| missing(&task, a).into()),
                                Told::Right => answer.cloned(),
                                _ => None,
                            };
                            let stays = match part {
                                Told::Meaning => n == 0 || own.tells == Tells::All,
                                Told::Title => n == 0 || own.tells != Tells::Least,
                                _ => false,
                            };
                            let show = new.is_some() || stays;
                            node.display = if show { Display::Flex } else { Display::None };
                            new.into_iter().for_each(|new| t.0 = new);
                        }
                        world.query::<&mut Text>().iter_mut(world).for_each(|mut t| t.set_changed());
                        (0..2).for_each(|_| app.update());
                        let all = crate::laid::rect(&app, sheet);
                        let ends = free.top + TOP + all.height() + 2.0 * sizes.edge + ROLLS;
                        let world = app.world_mut();
                        let parts: Vec<Entity> =
                            world.query_filtered::<Entity, Or<(With<Under>, With<Told>)>>().iter(world).collect();
                        let right = parts.into_iter().map(|e| crate::laid::rect(&app, e).max.x).fold(0.0, f32::max);
                        count += 1;
                        lowest[n] = lowest[n].max(ends);
                        if ends > most + 1.0 || right > all.max.x + 1.0 {
                            let to = format!("{ends:.0} of {:.0}, {right:.0} of {:.0}", most, all.max.x);
                            bad.push((ends, format!("{} {n}: {to}", name())));
                        }
                    }
                    crate::laid::clear(&mut app);
                }
            }
            says.push(format!(
                "{screen} {whole:.0}: ends {lowest:.0?}, sizes {used:?}, least told {least}, another covered {alone}"
            ));
        }
        // Letters of another size would be made while somebody plays.
        let others = [(false, false), (true, false), (true, true)].map(|(a, b)| Sizes::of(a, b));
        for s in Sizes::BESIDE.into_iter().chain(Sizes::CHOOSE).chain(others) {
            let bold = [s.title, s.word, s.typed, s.large, s.hole, s.ask, s.whole, s.right, s.note, s.read];
            assert!(bold.iter().all(|b| crate::letters::is_ready(*b, Some(true))), "{bold:?}");
            assert!([s.hint, s.below].iter().all(|b| crate::letters::is_ready(*b, Some(false))), "{s:?}");
        }
        println!("{count} sheets\n{}", says.join("\n"));
        bad.sort_by(|a, b| b.0.total_cmp(&a.0));
        let some: Vec<_> = bad.iter().step_by(bad.len() / 40 + 1).map(|b| b.1.clone()).collect();
        assert!(bad.is_empty(), "{}\n{}", bad.len(), some.join("\n"));
    }

    /// Every notice and every reply, with what was heard, on every phone held sideways: the last answer is on the screen too.
    #[test]
    fn every_answer_is_on_a_low_screen() {
        let (mut bad, mut says) = (Vec::new(), Vec::new());
        let small = (Vec2::new(640.0, 360.0), Insets::default());
        for (screen, free) in crate::laid::SCREENS.into_iter().chain([small]).filter(|s| is_low(s.0)) {
            let mut app = crate::laid::app(screen, free);
            let whole = sheet_width(true, true, (screen.x - free.left - free.right - BUTTONS).min(530.0));
            let room = screen.y - free.top - free.bottom - TOP;
            let (mut most, mut used) = (0.0_f32, [0; 3]);
            for direction in Direction::all() {
                let (from, to) = (direction.from(), direction.to());
                let args = crate::args::Args { auto: true, from: Some(from), to: Some(to), ..default() };
                let book = Book::open(&args);
                let notices = a1().units.iter().flat_map(|u| &u.notices).map(|notice| {
                    let options = [&notice.right].into_iter().chain(&notice.wrong).collect();
                    Task::Notice { notice, options, right: 0 }
                });
                let own = |id: &String| a1().line(id).unwrap();
                let replies = a1().exam.replies.iter().map(|reply| {
                    let options = [&reply.right].into_iter().chain(&reply.wrong).map(own).collect();
                    Task::Reply { reply, options, right: 0 }
                });
                for task in notices.chain(replies).chain(crate::laid::exam(direction).1) {
                    if !matches!(task, Task::Notice { .. } | Task::Reply { .. }) {
                        continue;
                    }
                    let sizes = to_read(&book, &task, whole, room);
                    used[Sizes::CHOOSE.iter().position(|s| (s.gap, s.edge) == (sizes.gap, sizes.edge)).unwrap()] += 1;
                    let across = sizes.across(whole);
                    let fonts = Fonts { bold: default(), text: default() };
                    let node = Node {
                        position_type: PositionType::Absolute,
                        width: px(across),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(sizes.gap),
                        ..default()
                    };
                    let sheet = app.world_mut().spawn(node).id();
                    let mut commands = app.world_mut().commands();
                    commands.entity(sheet).with_children(|p| write_on(p, &fonts, &book, &task, &sizes, across));
                    app.update();
                    let world = app.world_mut();
                    for (told, mut node) in world.query::<(&Told, &mut Node)>().iter_mut(world) {
                        if *told == Told::Heard {
                            node.display = Display::Flex;
                        }
                    }
                    world.query::<&mut Text>().iter_mut(world).for_each(|mut t| t.set_changed());
                    (0..2).for_each(|_| app.update());
                    let high = crate::laid::rect(&app, sheet).height() + 2.0 * sizes.edge + ROLLS;
                    most = most.max(high);
                    if high > room {
                        bad.push(format!("{screen} {}: {high:.0} of {room:.0}, {:?}", direction.key(), task.keys()));
                    }
                    crate::laid::clear(&mut app);
                }
            }
            says.push(format!("{screen} {whole:.0}: {most:.0} of {room:.0}, sizes {used:?}"));
        }
        println!("{}", says.join("\n"));
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad[..bad.len().min(25)].join("\n"));
    }

    /// Every question with answers to choose from, in every exam: a finger on the screen, where the answer is drawn, gives
    /// this answer.
    #[test]
    fn a_finger_on_an_answer_gives_it() {
        let mut kinds = [0; 2];
        for (screen, free) in [crate::laid::SCREENS[0], (Vec2::new(611.0, 390.0), Insets::default())] {
            let mut app = crate::laid::app(screen, free);
            crate::laid::with_fingers(&mut app);
            app.init_resource::<Sheet>().add_systems(Update, choose);
            for direction in Direction::all() {
                let (book, tasks) = crate::laid::exam(direction);
                for task in tasks.into_iter().filter(|t| matches!(t, Task::Notice { .. } | Task::Reply { .. })) {
                    kinds[usize::from(matches!(task, Task::Reply { .. }))] += 1;
                    let fonts = Fonts { bold: default(), text: default() };
                    let across = 300.0;
                    let node = Node { width: px(across), flex_direction: FlexDirection::Column, ..default() };
                    let sheet = app.world_mut().spawn(node).id();
                    let mut commands = app.world_mut().commands();
                    let sizes = Sizes::of(screen.y < 760.0, false);
                    commands.entity(sheet).with_children(|p| write_on(p, &fonts, &book, &task, &sizes, across));
                    app.insert_resource(crate::laid::asks(&task, Exercise::Letter));
                    (0..2).for_each(|_| app.update());
                    let world = app.world_mut();
                    let mut options: Vec<(usize, Entity)> =
                        world.query::<(Entity, &Choice)>().iter(world).map(|(e, c)| (c.0, e)).collect();
                    options.sort();
                    assert_eq!(options.len(), 3);
                    for (n, e) in options {
                        let at = crate::laid::rect(&app, e).center();
                        let given = crate::laid::finger(&mut app, at);
                        assert_eq!(given, [Answer::Choose(n)], "{} {:?}", direction.key(), task.keys());
                    }
                    crate::laid::clear(&mut app);
                }
            }
        }
        assert!(kinds.iter().all(|n| *n > 60), "{kinds:?}");
    }

    /// Every gap and every sentence of every exam can be written with a finger on the keys of the screen, letter by letter,
    /// and handed in there.
    #[test]
    fn a_finger_writes_every_answer_of_the_exam() {
        let mut count = 0;
        for (n, (screen, how)) in
            [(Vec2::new(390.0, 845.0), Keyboard::Upright), (Vec2::new(845.0, 390.0), Keyboard::Right)]
                .into_iter()
                .enumerate()
        {
            for direction in Direction::all() {
                let (book, tasks) = crate::laid::exam(direction);
                let mut app = crate::laid::app(screen, Insets::default());
                crate::laid::with_fingers(&mut app);
                app.add_plugins(keyboard::KeyboardPlugin).add_observer(typed);
                app.init_resource::<Sheet>().init_resource::<crate::focus::Focus>();
                app.add_message::<Effect>().add_message::<bevy::input::keyboard::KeyboardInput>();
                app.insert_resource(crate::args::Args::default());
                let fonts = Fonts { bold: default(), text: default() };
                keyboard::spawn(&mut app.world_mut().commands(), &fonts, &book, how, false, (0.0, 0.0), screen);
                app.insert_resource(book).insert_resource(fonts);
                let writes = |t: &Task| match t {
                    Task::Write { word } => Some(word.text().get(direction.to()).to_string()),
                    Task::Fill { answers, .. } => Some(answers[0].clone()),
                    Task::Sentence { line } => Some(line.text().get(direction.to()).to_string()),
                    _ => None,
                };
                let all: Vec<(Task, String)> = tasks.into_iter().filter_map(|t| writes(&t).map(|w| (t, w))).collect();
                assert!(all.len() >= 10, "{}", direction.key());
                for (task, text) in all.iter().step_by(1 + n) {
                    app.insert_resource(Sheet::default()).insert_resource(crate::laid::asks(task, Exercise::Letter));
                    (0..2).for_each(|_| app.update());
                    let fits = |c: &char| c.is_alphabetic() || matches!(c, ' ' | '-' | '\'');
                    let text: String = text.to_lowercase().chars().filter(fits).collect();
                    for b in text.chars().map(Board::Letter).chain([Board::Ready]) {
                        let world = app.world_mut();
                        let key = world.query::<(Entity, &Board)>().iter(world).find(|k| *k.1 == b).map(|k| k.0);
                        let key = key.unwrap_or_else(|| panic!("{}: no key {b:?} for {text:?}", direction.key()));
                        let at = crate::laid::rect(&app, key).center();
                        let given = crate::laid::finger(&mut app, at);
                        let want = if b == Board::Ready { vec![Answer::Type(text.trim().into())] } else { Vec::new() };
                        assert_eq!(given, want, "{} {b:?}", direction.key());
                    }
                    count += 1;
                }
            }
        }
        assert!(count > 180, "{count}");
    }
}
