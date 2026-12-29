// SPDX-License-Identifier: Apache-2.0
//! The small design system of the interface.

use crate::insets::Insets;
use crate::labels::is_low;
use bevy::{
    ecs::system::SystemParam,
    input::touch::{TouchInput, TouchPhase},
    prelude::*,
    text::FontSource,
    ui::UiScale,
    window::{PrimaryWindow, WindowEvent},
};
use std::collections::VecDeque;

pub const INK: Color = Color::srgb(0.106, 0.137, 0.314);
pub const PAPER: Color = Color::srgb(1.0, 0.984, 0.949);
pub const CORAL: Color = Color::srgb(1.0, 0.420, 0.290);
pub const SUN: Color = Color::srgb(1.0, 0.761, 0.278);
pub const SEA: Color = Color::srgb(0.055, 0.490, 0.475);
pub const QUIET: Color = Color::srgb(0.36, 0.39, 0.52);

/// How well a colour can be told from another one, 1 to 21, as in the guidelines for the web.
pub fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (a.to_linear().luminance() + 0.05, b.to_linear().luminance() + 0.05);
    a.max(b) / a.min(b)
}

/// The colour for letters on a ground: dark or light, whichever is easier to read.
pub fn on(ground: Color) -> Color {
    if contrast(ground, INK) > contrast(ground, PAPER) { INK } else { PAPER }
}

#[derive(Resource, Clone)]
pub struct Fonts {
    pub bold: Handle<Font>,
    pub text: Handle<Font>,
}

/// Slides and fades in, or out and away.
#[derive(Component, Clone, Copy)]
pub struct Moves {
    pub from: Vec2,
    pub t: f32,
    pub wait: f32,
    pub leaving: bool,
}

impl Moves {
    pub fn up(wait: f32) -> Self {
        Self { from: Vec2::new(0.0, 26.0), t: 0.0, wait, leaving: false }
    }
}

/// Things that arrive start with no size, or they would flash once before their first move.
pub fn unseen() -> UiTransform {
    UiTransform { scale: Vec2::ZERO, ..default() }
}

/// Can be pressed. `hit` is on for one frame, and the button gives way under the finger.
#[derive(Component, Clone, Copy, Default)]
pub struct Tap {
    pub hit: bool,
    deep: f32,
}

/// The finger or mouse that came down in this frame, in logical pixels.
pub fn press(w: &Window, mouse: &ButtonInput<MouseButton>, touches: &Touches) -> Option<Vec2> {
    let mouse = mouse.just_pressed(MouseButton::Left).then(|| w.cursor_position()).flatten();
    touches.iter_just_pressed().map(|t| t.position()).next().or(mouse)
}

/// Presses in their order. When a picture takes long there may be two of them in it, and both count, one picture after the
/// other.
#[derive(SystemParam)]
pub struct Presses<'w, 's> {
    news: MessageReader<'w, 's, WindowEvent>,
    fingers: MessageReader<'w, 's, TouchInput>,
    cursor: Local<'s, Option<Vec2>>,
    wait: Local<'s, VecDeque<Vec2>>,
}

impl Presses<'_, '_> {
    fn next(&mut self, w: &Window) -> Option<Vec2> {
        /// More than that is no playing.
        const MOST: usize = 4;
        for news in self.news.read() {
            match news {
                WindowEvent::CursorMoved(m) => *self.cursor = Some(m.position),
                WindowEvent::MouseButtonInput(b) if b.button == MouseButton::Left && b.state.is_pressed() => {
                    self.wait.extend(self.cursor.or(w.cursor_position()));
                }
                _ => {}
            }
        }
        self.wait.extend(self.fingers.read().filter(|t| t.phase == TouchPhase::Started).map(|t| t.position));
        self.wait.truncate(MOST);
        self.wait.pop_front()
    }
}

pub fn touch(
    time: Res<Time>,
    mut presses: Presses,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut all: Query<(
        Entity,
        &mut Tap,
        &ComputedNode,
        &UiGlobalTransform,
        &mut UiTransform,
        Option<&Moves>,
        &InheritedVisibility,
    )>,
) {
    let Ok(w) = windows.single() else { return };
    let point = presses.next(w).or_else(|| press(w, &mouse, &touches)).map(|p| p * w.scale_factor());
    let ready = |m: Option<&Moves>| m.is_none_or(|m| m.wait <= 0.0 && !m.leaving && m.t > 0.3);
    // Who presses beside everything means the nearest small one.
    let near = point.and_then(|p| {
        let there = all.iter().filter(|t| ready(t.5) && t.6.get());
        let own: Vec<(Entity, Rect)> = there
            .map(|(e, _, node, place, ..)| {
                (e, Rect::from_center_size(place.translation, place.transform_vector2(node.size()).abs()))
            })
            .collect();
        nearest(&own, p, w.scale_factor())
    });
    for (e, mut tap, node, place, mut shape, moves, _) in &mut all {
        tap.hit = ready(moves) && point.is_some_and(|p| node.contains_point(*place, p)) || near == Some(e);
        if tap.hit {
            tap.deep = 1.0;
        }
        if tap.deep > 0.0 {
            tap.deep = (tap.deep - time.delta_secs() * 5.0).max(0.0);
            if moves.is_none_or(|m| m.t >= 1.0) {
                shape.scale = Vec2::splat(1.0 - tap.deep * 0.08);
            }
        }
    }
}

/// What is smaller than a fingertip can be pressed a little beside it too, up to the size of one. Neighbours share the
/// gap between them, and what lies under the finger always comes first.
fn nearest(all: &[(Entity, Rect)], p: Vec2, scale: f32) -> Option<Entity> {
    if all.iter().any(|(_, r)| r.contains(p)) {
        return None;
    }
    let beside = |r: &Rect| (r.min - p).max(p - r.max).max(Vec2::ZERO);
    // Something that has shrunk to nothing is not there.
    let small = all.iter().filter(|(_, r)| r.size().min_element() > 8.0 * scale);
    small
        .filter(|(_, r)| beside(r).cmple((Vec2::splat(FINGER * scale) - r.size()).max(Vec2::ZERO) / 2.0).all())
        .min_by(|a, b| beside(&a.1).length().total_cmp(&beside(&b.1).length()))
        .map(|t| t.0)
}

/// Points that a fingertip needs.
pub const FINGER: f32 = 44.0;

impl Tap {
    /// By a key.
    pub fn press(&mut self) {
        (self.hit, self.deep) = (true, 1.0);
    }
}

/// It is known what a finger or the mouse has pressed.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pressed;

/// Keeps clear of holes and bars: the inner screen.
#[derive(Component)]
pub struct Free;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, load)
            .add_systems(PreUpdate, touch.in_set(Pressed).after(bevy::input::InputSystems))
            .add_systems(Update, (scale, free, fit, moves));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Fonts {
        bold: server.load("fonts/falatide-bold.ttf"),
        text: server.load("fonts/falatide-text.ttf"),
    });
}

/// One unit is a 390th of the shorter side of a phone, and grows more slowly on big screens.
/// What gives pages their place on a screen, for tests.
#[cfg(test)]
pub fn pages(app: &mut App) {
    app.add_systems(Update, (free, fit));
}

fn scale(windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>, mut ui: ResMut<UiScale>) {
    let Ok(w) = windows.single() else { return };
    let short = w.width().min(w.height());
    let k = if short < 600.0 { short / 390.0 } else { (short / 820.0).max(1.0) };
    if (ui.0 - k).abs() > 0.001 {
        ui.0 = k;
    }
}

fn free(
    insets: Res<Insets>,
    ui: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut all: Query<&mut Node, With<Free>>,
) {
    let Ok(w) = windows.single() else { return };
    let k = 1.0 / (w.scale_factor() * ui.0);
    let want = UiRect::new(px(insets.left * k), px(insets.right * k), px(insets.top * k), px(insets.bottom * k));
    for mut n in &mut all {
        if n.padding != want {
            n.padding = want;
        }
    }
}

/// A node with another layout on wide screens.
#[derive(Component, Clone)]
pub struct Fits {
    pub tall: Node,
    pub wide: Node,
    /// On a phone held sideways, if not as on every wide screen.
    pub low: Option<Node>,
}

fn fit(
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Res<UiScale>,
    mut all: Query<(&Fits, &mut Node)>,
    mut was: Local<(bool, bool)>,
) {
    let Ok(w) = windows.single() else { return };
    let wide = w.width() > w.height() * 1.2;
    let low = is_low(w.size() / ui.0);
    let turned = std::mem::replace(&mut *was, (wide, low)) != (wide, low);
    for (f, mut n) in &mut all {
        let want = match &f.low {
            Some(own) if low => own,
            _ if wide => &f.wide,
            _ => &f.tall,
        };
        if turned || *n != *want {
            *n = want.clone();
        }
    }
}

fn moves(mut commands: Commands, time: Res<Time>, mut all: Query<(Entity, &mut Moves, &mut UiTransform)>) {
    for (e, mut m, mut place) in &mut all {
        if m.wait > 0.0 {
            m.wait -= time.delta_secs();
            place.scale = Vec2::ZERO;
            continue;
        }
        if m.t >= 1.0 {
            if m.leaving {
                commands.entity(e).despawn();
            }
            continue;
        }
        m.t = (m.t + time.delta_secs() * if m.leaving { 5.5 } else { 2.6 }).min(1.0);
        let k = if m.leaving { 1.0 - m.t * m.t } else { crate::stage::spring(m.t) };
        let off = m.from * (1.0 - k.min(1.0));
        place.translation = Val2::px(off.x, off.y);
        place.scale = Vec2::splat(if m.leaving { k.max(0.0) } else { 0.86 + 0.14 * k });
    }
}

pub fn font(f: &Handle<Font>, size: f32) -> TextFont {
    TextFont { font: FontSource::Handle(f.clone()), font_size: FontSize::Px(size), ..default() }
}

/// Keeps words such as "cor-de-rosa" on one line. The font has no hyphen that never breaks, so a joiner that nobody sees
/// follows each. A short word at the end takes the one before it along, so that it never stands alone on a line: with a
/// space and a joiner, for a line may still end at the usual space that never breaks.
pub fn whole(text: &str) -> String {
    const SHORT: usize = 8;
    let mut out = String::with_capacity(text.len() + 8);
    let last = text.rfind(' ').filter(|i| {
        let (before, end) = (&text[..*i], text[*i + 1..].chars().count());
        // Two words that are long together may need a line each.
        let near = before.rsplit(' ').next().unwrap_or(before).chars().count();
        before.contains(' ') && end <= SHORT && end + near <= 2 * SHORT
    });
    let text = &last.map_or(text.to_string(), |i| format!("{}\u{2005}\u{2060}{}", &text[..i], &text[i + 1..]));
    let mut all = text.chars().peekable();
    while let Some(c) = all.next() {
        out.push(c);
        if c == '-' && all.peek().is_some_and(|n| n.is_alphanumeric()) {
            out.push('\u{2060}');
        }
    }
    out
}

pub fn label(text: impl Into<String>, f: &Handle<Font>, size: f32, colour: Color) -> impl Bundle {
    (Text::new(text), font(f, size), TextColor(colour), Pickable::IGNORE)
}

/// A raised piece of paper. Its node says how round the corners are.
pub fn paper(colour: Color) -> impl Bundle {
    (
        BackgroundColor(colour),
        BoxShadow::new(Color::srgba(0.07, 0.09, 0.22, 0.26), px(0), px(5), px(-1), px(14)),
        Pickable::IGNORE,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_beside_a_small_button_means_it() {
        let mut world = World::new();
        let mut at = |x: f32, y: f32, wide: f32, high: f32| {
            (world.spawn_empty().id(), Rect::from_center_size(Vec2::new(x, y), Vec2::new(wide, high)))
        };
        // Two rows of stones, two narrow keys, and a large button.
        let all = [
            at(100.0, 100.0, 80.0, 30.0),
            at(100.0, 136.0, 80.0, 30.0),
            at(200.0, 300.0, 26.0, 48.0),
            at(231.0, 300.0, 26.0, 48.0),
            at(100.0, 400.0, 150.0, 56.0),
        ];
        let is = |x: f32, y: f32, n: Option<usize>| {
            assert_eq!(nearest(&all, Vec2::new(x, y), 1.0), n.map(|n| all[n].0), "{x} {y}");
        };
        is(100.0, 100.0, None);
        is(100.0, 117.0, Some(0));
        is(100.0, 119.5, Some(1));
        is(100.0, 79.0, Some(0));
        is(100.0, 77.0, None);
        is(214.0, 300.0, Some(2));
        is(217.0, 300.0, Some(3));
        is(190.0 - 11.0, 300.0, Some(2));
        is(100.0, 369.0, None);
    }

    /// So much is asked for letters of any size, and less only for very large ones.
    const LEAST: f32 = 4.5;

    #[test]
    fn letters_can_be_read_on_every_ground() {
        for ground in [PAPER, CORAL, SUN, SEA, INK, QUIET, crate::way::DONE, crate::way::OPEN, crate::way::LOCKED] {
            assert!(contrast(ground, on(ground)) >= LEAST, "{ground:?}: {}", contrast(ground, on(ground)));
        }
        for ink in [INK, QUIET, SEA] {
            assert!(contrast(PAPER, ink) >= LEAST, "{ink:?} on paper: {}", contrast(PAPER, ink));
        }
        for n in 0..4 {
            let (paint, ink) = (crate::boards::PAINT[n], crate::boards::ink(n));
            // The sun makes a board up to 1.8 times as light as its paint, and the evening leaves it as it is.
            for light in [1.0, 1.4, 1.8] {
                let c = paint.to_linear();
                let seen = LinearRgba::rgb(c.red * light, c.green * light, c.blue * light).into();
                assert!(contrast(seen, ink) >= LEAST, "board {n} at {light}: {}", contrast(seen, ink));
            }
        }
    }

    /// Cream letters on coral or yellow, or coral ones on paper, cannot be read.
    #[test]
    fn nobody_writes_in_colours_that_cannot_be_read() {
        let all = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap();
        for file in all.map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "rs")) {
            let text = std::fs::read_to_string(&file).unwrap();
            for bad in [["CORAL,", "PAPER)"].join(" "), ["SUN,", "PAPER)"].join(" ")] {
                let found = text.lines().find(|l| l.contains(&bad));
                assert!(found.is_none(), "{file:?}: {found:?}");
            }
        }
    }

    /// On a very busy phone two presses come in one picture. Both count, in their order.
    #[test]
    fn two_presses_in_one_picture_are_two() {
        use bevy::{input::ButtonState, input::mouse::MouseButtonInput, window::CursorMoved};
        #[derive(Resource, Default)]
        struct Hit(Vec<usize>);
        #[derive(Component)]
        struct Number(usize);
        for mouse in [false, true] {
            let mut app = crate::laid::app(Vec2::new(390.0, 845.0), Insets::default());
            crate::laid::with_fingers(&mut app);
            app.init_resource::<Hit>().add_systems(Update, |all: Query<(&Number, &Tap)>, mut hit: ResMut<Hit>| {
                hit.0.extend(all.iter().filter(|t| t.1.hit).map(|t| t.0.0));
            });
            for n in 0..3 {
                let position_type = PositionType::Absolute;
                let node =
                    Node { position_type, left: px(100 * n), top: px(100), width: px(80), height: px(60), ..default() };
                app.world_mut().spawn((Number(n as usize), Tap::default(), UiTransform::default(), node));
            }
            (0..2).for_each(|_| app.update());
            let world = app.world_mut();
            let window = world.query_filtered::<Entity, With<PrimaryWindow>>().single(world).unwrap();
            for (id, x) in [(1, 240.0), (2, 40.0)] {
                let position = Vec2::new(x, 130.0);
                if mouse {
                    let world = app.world_mut();
                    world.write_message(WindowEvent::from(CursorMoved { window, position, delta: None }));
                    let (button, state) = (MouseButton::Left, ButtonState::Pressed);
                    world.write_message(WindowEvent::from(MouseButtonInput { button, state, window }));
                } else {
                    let phase = TouchPhase::Started;
                    app.world_mut().write_message(TouchInput { phase, position, window, force: None, id });
                }
            }
            (0..4).for_each(|_| app.update());
            assert_eq!(app.world().resource::<Hit>().0, [2, 0], "mouse: {mouse}");
        }
    }
}
