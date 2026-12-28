// SPDX-License-Identifier: Apache-2.0
//! The keyboard of the game, for upright screens: large keys, the accents of the language that is learned in a
//! row of their own and under a long press. Real keys work too, and on the wide screens of computers only the accents
//! are shown. Whoever touches a wide screen gets all the keys, in the middle or, on a low one, at the right.

use crate::{
    book::Book,
    faults::Covers,
    focus::{Focus, Passed},
    frame::{OfTask, paper_button, tr},
    ui::{Fonts, INK, PAPER, SEA, SUN, Tap, label},
};
use bevy::{
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    window::PrimaryWindow,
};
use falatide_core::Lang;

/// What a key does.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    Letter(char),
    Back,
    Help,
    Ready,
    /// All the letters, for whoever has no real ones.
    All,
}

/// A key was pressed, on the screen or a real one.
#[derive(Event, Clone, Copy, Debug)]
pub struct Typed(pub Board);

/// The keys are on the screen.
#[derive(Component)]
struct Keys;

/// Other forms of a letter, above it for as long as it is held.
#[derive(Component)]
struct More;

#[derive(Component)]
pub struct Form(pub char);

/// The key under the finger, and for how long.
#[derive(Resource, Default)]
struct Held {
    key: Option<(Entity, Board)>,
    t: f32,
    /// Forms are shown, or letters are being taken back one after the other.
    long: bool,
}

const ROW: f32 = 48.0;
const GAP: f32 = 6.0;
/// How wide a key of the accents is where there is room.
const STRIP: f32 = 40.0;
/// Free below the keys: the row of dots, and the arrow that leads out, which no finger on a key may touch.
const FOOT: f32 = 50.0;
/// Seconds until a press is a long one.
const LONG: f32 = 0.34;

pub struct KeyboardPlugin;

impl Plugin for KeyboardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Held>()
            .insert_resource(Fingers(cfg!(any(target_os = "android", target_os = "ios"))))
            .add_systems(PreUpdate, fingers.after(InputSystems));
        app.add_systems(Update, (press, hold, real).chain().run_if(any_with_component::<Keys>));
    }
}

/// Somebody plays with the fingers, so there may be no real keys.
#[derive(Resource)]
pub struct Fingers(pub bool);

fn fingers(touches: Res<Touches>, args: Res<crate::args::Args>, mut by: ResMut<Fingers>) {
    if !by.0 && (touches.any_just_pressed() || args.holes.is_some()) {
        by.0 = true;
    }
}

/// Where the keys are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyboard {
    /// All of them, as wide as an upright screen.
    Upright,
    /// All of them, in the middle of a wide screen.
    Middle,
    /// All of them, at the right of a low screen.
    Right,
    /// The accents only, in one row.
    Strip,
}

/// How wide all the keys are beside something else.
pub const BESIDE: f32 = 392.0;

/// How high it is, with the room for the accents.
pub fn height(all: bool) -> f32 {
    if all { 5.0 * (ROW + GAP) + 4.0 + FOOT - 40.0 } else { 0.0 }
}

pub fn lang_name(book: &Book) -> &'static str {
    tr(book, &format!("lang.{}", book.to().key()))
}

/// Letters with accents, and signs that belong to words.
fn accents(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "'-",
        Lang::Pt | Lang::Br => "\u{e1}\u{e0}\u{e2}\u{e3}\u{e7}\u{e9}\u{ea}\u{ed}\u{f3}\u{f4}\u{f5}\u{fa}-",
        Lang::Es => "\u{e1}\u{e9}\u{ed}\u{f3}\u{fa}\u{fc}\u{f1}",
    }
}

/// The other forms of a letter in a language.
pub fn forms(c: char, lang: Lang) -> Vec<char> {
    let all = match c {
        'a' => "\u{e1}\u{e0}\u{e2}\u{e3}",
        'c' => "\u{e7}",
        'e' => "\u{e9}\u{ea}",
        'i' => "\u{ed}",
        'n' => "\u{f1}",
        'o' => "\u{f3}\u{f4}\u{f5}",
        'u' => "\u{fa}\u{fc}",
        _ => "",
    };
    all.chars().filter(|f| accents(lang).contains(*f)).collect()
}

pub fn spawn(
    commands: &mut Commands,
    fonts: &Fonts,
    book: &Book,
    how: Keyboard,
    help: bool,
    (under, right): (f32, f32),
    screen: Vec2,
) {
    let (all, upright) = (how != Keyboard::Strip, how == Keyboard::Upright);
    let place = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(0),
        bottom: px(if all { 0.0 } else { under + 44.0 }),
        justify_content: if how == Keyboard::Right { JustifyContent::End } else { JustifyContent::Center },
        ..default()
    };
    // The keys lie on wood: a board as wide as a phone, or a strip at the lower edge.
    let board = Node {
        width: match how {
            Keyboard::Upright => percent(100),
            Keyboard::Strip => Val::Auto,
            // Its wood goes on below a camera hole.
            Keyboard::Right => px(BESIDE + right),
            Keyboard::Middle => px(BESIDE),
        },
        flex_direction: if all { FlexDirection::Column } else { FlexDirection::Row },
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(GAP),
        column_gap: px(GAP * 1.5),
        padding: if all {
            UiRect::new(
                px(0),
                px(if how == Keyboard::Right { right } else { 0.0 }),
                px(9),
                px(under + if upright { FOOT } else { 10.0 }),
            )
        } else {
            UiRect::all(px(9))
        },
        border: UiRect::top(px(3)),
        border_radius: if all { BorderRadius::top(px(18)) } else { BorderRadius::all(px(18)) },
        ..default()
    };
    let wood = |k: f32| Color::srgb(0.72 * k, 0.50 * k, 0.31 * k);
    let grain = LinearGradient::to_bottom(vec![
        ColorStop::percent(wood(1.06), 0.0),
        ColorStop::percent(wood(0.97), 40.0),
        ColorStop::percent(wood(1.02), 62.0),
        ColorStop::percent(wood(0.84), 100.0),
    ]);
    let row = || Node { column_gap: px(5), justify_content: JustifyContent::Center, ..default() };
    let lang = book.to();
    commands.spawn((OfTask, Keys, place, GlobalZIndex(-1), Pickable::IGNORE)).with_children(|p| {
        let wood = (
            BackgroundGradient(vec![grain.into()]),
            BorderColor::all(wood(1.25)),
            BoxShadow::new(Color::srgba(0.07, 0.09, 0.22, 0.35), px(0), px(-2), px(0), px(12)),
        );
        p.spawn((wood, board, Covers("keys"), Pickable::IGNORE)).with_children(|p| {
            if !all && help {
                key(p, fonts, Board::Help, 48.0, false);
            }
            if !all {
                key(p, fonts, Board::All, 54.0, false);
            }
            let extra: Vec<char> = accents(lang).chars().filter(|c| !all || *c != '-').collect();
            // English has no accents, and its signs are in the last row.
            if !all || extra.len() > 2 {
                let wide = if all {
                    (376.0 - 5.0 * (extra.len() - 1) as f32) / extra.len() as f32
                } else {
                    STRIP.min((screen.x - 292.0) / extra.len() as f32 - 5.0)
                };
                p.spawn((row(), Pickable::IGNORE)).with_children(|p| {
                    extra.iter().for_each(|c| key(p, fonts, Board::Letter(*c), wide.min(44.0), true));
                });
            }
            if all {
                for (i, line) in ["qwertyuiop", "asdfghjkl", "zxcvbnm"].into_iter().enumerate() {
                    p.spawn((row(), Pickable::IGNORE)).with_children(|p| {
                        line.chars().for_each(|c| key(p, fonts, Board::Letter(c), 33.0, false));
                        if i == 2 {
                            key(p, fonts, Board::Back, 52.0, false);
                        }
                    });
                }
            }
            p.spawn((row(), Pickable::IGNORE)).with_children(|p| {
                if all && help {
                    key(p, fonts, Board::Help, 48.0, false);
                }
                if all {
                    key(p, fonts, Board::Letter('-'), 36.0, false);
                    if lang == Lang::En {
                        key(p, fonts, Board::Letter('\''), 36.0, false);
                    }
                    let more = if help { 0.0 } else { 53.0 };
                    key(p, fonts, Board::Letter(' '), more + if lang == Lang::En { 108.0 } else { 149.0 }, false);
                }
                word(p, fonts, tr(book, "check"));
            });
        });
    });
}

fn plain(wide: f32) -> Node {
    Node {
        width: px(wide),
        height: px(ROW),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(12)),
        ..default()
    }
}

fn key(p: &mut ChildSpawnerCommands, fonts: &Fonts, board: Board, wide: f32, accent: bool) {
    let back = if accent { Color::srgb(0.86, 0.945, 0.93) } else { PAPER };
    let mut e = p.spawn((board, Tap::default(), UiTransform::default(), paper_button(back), plain(wide)));
    e.insert(BoxShadow::new(Color::srgba(0.07, 0.09, 0.22, 0.28), px(0), px(3), px(0), px(5)));
    if !matches!(board, Board::Help | Board::All) {
        e.insert(Passed);
    }
    match board {
        Board::Letter(' ') => {
            // The long bar that everybody knows.
            let bar =
                Node { width: px(wide * 0.45), height: px(4), border_radius: BorderRadius::all(px(2)), ..default() };
            e.with_child((BackgroundColor(INK.with_alpha(0.35)), bar, Pickable::IGNORE));
        }
        Board::Letter(c) => _ = e.with_child(label(c, &fonts.bold, 21.0, INK)),
        Board::Help => _ = e.with_child(label("?", &fonts.bold, 21.0, SEA)),
        Board::All => _ = e.with_child(label("abc", &fonts.bold, 18.0, SEA)),
        Board::Back => {
            e.with_children(|p| {
                let bar = |wide: f32| Node {
                    position_type: PositionType::Absolute,
                    width: px(wide),
                    height: px(3),
                    border_radius: BorderRadius::all(px(1.5)),
                    ..default()
                };
                let at = |x: f32, y: f32, turn: f32| UiTransform {
                    translation: Val2::px(x, y),
                    rotation: Rot2::radians(turn),
                    ..default()
                };
                p.spawn((BackgroundColor(INK), bar(20.0), at(0.0, 0.0, 0.0), Pickable::IGNORE));
                p.spawn((BackgroundColor(INK), bar(11.0), at(-6.3, -3.6, -0.785), Pickable::IGNORE));
                p.spawn((BackgroundColor(INK), bar(11.0), at(-6.3, 3.6, 0.785), Pickable::IGNORE));
            });
        }
        Board::Ready => {}
    }
}

/// The key that says it is done.
fn word(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str) {
    let node = Node { width: Val::Auto, min_width: px(128), padding: UiRect::horizontal(px(18)), ..plain(0.0) };
    p.spawn(((Board::Ready, Passed), Tap::default(), UiTransform::default(), paper_button(SUN), node))
        .with_child((label(text, &fonts.bold, 18.0, INK), TextLayout::no_wrap()));
}

fn press(mut commands: Commands, mut held: ResMut<Held>, keys: Query<(Entity, &Board, &Tap)>) {
    if let Some((e, b, _)) = keys.iter().find(|k| k.2.hit) {
        *held = Held { key: Some((e, *b)), ..default() };
        commands.trigger(Typed(*b));
    }
}

/// A long press shows the other forms of a letter, or takes back one letter after the other.
fn hold(
    mut commands: Commands,
    time: Res<Time>,
    book: Res<Book>,
    fonts: Res<Fonts>,
    mut held: ResMut<Held>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    more: Query<Entity, With<More>>,
    mut all: Query<(&Form, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor)>,
) {
    let Some((e, board)) = held.key else { return };
    let Ok(w) = windows.single() else { return };
    let finger = touches.iter().next().map(|t| t.position());
    let left = touches.iter_just_released().next().map(|t| t.position());
    let by_mouse =
        w.cursor_position().filter(|_| mouse.pressed(MouseButton::Left) || mouse.just_released(MouseButton::Left));
    let at = finger.or(left).or(by_mouse).map(|p| p * w.scale_factor());
    let on = at.and_then(|p| {
        // The finger hides the key, so a little above and below counts as well.
        let near = |n: &ComputedNode, g: &UiGlobalTransform| {
            let own = n.size() / 2.0;
            let off = (p - g.translation).abs();
            off.x <= own.x && off.y <= own.y * 2.6
        };
        all.iter().find(|f| near(f.1, f.2)).map(|f| f.0.0)
    });
    if finger.is_none() && !mouse.pressed(MouseButton::Left) {
        if let (Some(c), true) = (on, held.long) {
            commands.trigger(Typed(Board::Back));
            commands.trigger(Typed(Board::Letter(c)));
        }
        more.iter().for_each(|e| commands.entity(e).despawn());
        *held = Held::default();
        return;
    }
    for (f, _, _, mut back) in &mut all {
        back.set_if_neq(BackgroundColor(if on == Some(f.0) { SUN } else { PAPER }));
    }
    held.t += time.delta_secs();
    if held.t < LONG {
        return;
    }
    match board {
        Board::Back => {
            held.t -= 0.08;
            commands.trigger(Typed(Board::Back));
        }
        Board::Letter(c) if !held.long => {
            held.long = true;
            let forms = forms(c, book.to());
            if forms.is_empty() {
                return;
            }
            let wide = forms.len() as f32 * 42.0 + 8.0;
            // Letters at the edge of the screen show theirs further in.
            let aside = match c {
                'a' => 0.0,
                'o' => 33.0 - wide,
                _ => (33.0 - wide) / 2.0,
            };
            let node = Node {
                position_type: PositionType::Absolute,
                left: px(aside),
                bottom: px(ROW + 8.0),
                width: px(wide),
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(4)),
                border_radius: BorderRadius::all(px(15)),
                ..default()
            };
            commands.entity(e).with_children(|p| {
                p.spawn((More, crate::ui::paper(PAPER), node, GlobalZIndex(9))).with_children(|p| {
                    for f in forms {
                        p.spawn((Form(f), BackgroundColor(PAPER), plain(42.0), Pickable::IGNORE)).with_child(label(
                            f,
                            &fonts.bold,
                            25.0,
                            INK,
                        ));
                    }
                });
            });
        }
        _ => {}
    }
}

/// The keys of a computer.
fn real(
    mut commands: Commands,
    mut news: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<Focus>,
) {
    let command = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::SuperLeft]);
    for k in news.read().filter(|k| k.state == ButtonState::Pressed && !command) {
        match &k.logical_key {
            // These press what has the keys.
            Key::Enter | Key::Space if focus.on.is_some() => {}
            Key::Backspace => commands.trigger(Typed(Board::Back)),
            Key::Enter => commands.trigger(Typed(Board::Ready)),
            Key::Space => commands.trigger(Typed(Board::Letter(' '))),
            // What dead keys and others make of it comes as text.
            Key::Character(own) => {
                let text = k.text.as_ref().unwrap_or(own);
                let fits = |c: &char| c.is_alphabetic() || matches!(c, '-' | '\'' | '\u{2019}');
                text.chars().filter(fits).for_each(|c| commands.trigger(Typed(Board::Letter(c))));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::content::a1;

    #[test]
    fn every_answer_can_be_typed() {
        let letters = "abcdefghijklmnopqrstuvwxyz -'";
        for w in a1().words() {
            for lang in Lang::ALL {
                let can = |c: char| letters.contains(c) || accents(lang).contains(c) || !c.is_alphanumeric();
                let text = w.text();
                let text = text.get(lang).to_lowercase();
                assert!(text.chars().all(can), "{lang:?} {text}");
            }
        }
    }

    #[test]
    fn accents_hide_under_their_letters() {
        assert_eq!(forms('a', Lang::Pt).len(), 4);
        assert_eq!(forms('a', Lang::Es), ['\u{e1}']);
        assert!(forms('a', Lang::En).is_empty() && forms('b', Lang::Pt).is_empty());
        // None is only in the row.
        for lang in [Lang::Pt, Lang::Br, Lang::Es] {
            let under: Vec<char> = ('a'..='z').flat_map(|c| forms(c, lang)).collect();
            assert!(accents(lang).chars().filter(|c| *c != '-').all(|c| under.contains(&c)), "{lang:?}");
        }
    }
}
