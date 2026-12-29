// SPDX-License-Identifier: Apache-2.0
//! Painted tiles in a page: the wall with its frame, plaster with the drawing of what is still ahead, and what is won: glazed
//! tiles and plates with thickness, relief and light. Where a page puts them and how they move is its own.
//!
//! The pictures are only in memory as long as one of these is there.

use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::ImageLoaderSettings,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use falatide_core::{Lang, level::Level};
use std::path::Path;

/// How wide the frame is around a wall and around a single tile, in tiles.
pub const EDGE: f32 = 0.17;
const NARROW: f32 = 0.13;
/// So much room is around a tile for when it turns, in tiles.
const AROUND: f32 = 0.10;

/// How large a wall is, in tiles: two across and three up, and the frame.
pub const WALL: Vec2 = Vec2::new(2.0 + 2.0 * EDGE, 3.0 + 2.0 * EDGE);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// There is no course for it so far. Its drawing is faint.
    None,
    /// It can be won.
    Ahead,
    Won,
}

/// Something of glaze or plaster. It is drawn as soon as its pictures are there, and is empty until then.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum Glazed {
    /// A wall for a language, with the state of each tile from A1 to C2. What is won still needs its `tile`.
    Wall(Lang, [State; 6]),
    /// One tile that is won.
    Tile(Level),
    /// One tile with a frame around it, in any state, for small sizes.
    Small(Lang, Level, State),
    /// What is won in a course between the two kinds of Portuguese, by the language that is learned.
    Plate(Lang, State),
}

/// How a tile or a plate is turned, around the axis across and the one upwards, in radians, and how far the light has run over it,
/// from 0 to 1.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Turn {
    pub by: Vec2,
    pub light: f32,
}

fn square(size: Vec2) -> Node {
    Node { width: px(size.x), height: px(size.y), flex_shrink: 0.0, ..default() }
}

/// The wall of a language with tiles of this size. It is `WALL * size` large. Tiles are its children.
pub fn wall(to: Lang, states: [State; 6], size: f32) -> impl Bundle {
    (Glazed::Wall(to, states), square(WALL * size), Pickable::IGNORE)
}

/// A tile that is won, in its place in a wall with tiles of this size.
pub fn tile(level: Level, size: f32) -> impl Bundle {
    let at = (spot(level) - AROUND) * size;
    let node = Node { position_type: PositionType::Absolute, left: px(at.x), top: px(at.y), ..square(around(size)) };
    (Glazed::Tile(level), Turn::default(), node, Pickable::IGNORE)
}

/// One tile with its frame, `size` large in all.
pub fn small(to: Lang, level: Level, state: State, size: f32) -> impl Bundle {
    (Glazed::Small(to, level, state), square(Vec2::splat(size)), Pickable::IGNORE)
}

/// A plate, `size` large. Around it is the room it needs to turn, so its node is larger.
pub fn plate(to: Lang, state: State, size: f32) -> impl Bundle {
    (Glazed::Plate(to, state), Turn::default(), square(around(size)), Pickable::IGNORE)
}

/// How large the node of a tile or a plate is, with the room it needs to turn.
pub fn around(size: f32) -> Vec2 {
    Vec2::splat(size * (1.0 + 2.0 * AROUND))
}

/// The upper left corner of a tile in a wall, in tiles.
pub fn spot(level: Level) -> Vec2 {
    let n = level as usize;
    Vec2::new((n % 2) as f32, 2.0 - (n / 2) as f32) + EDGE
}

/// The colour of the frame for each language learned. Its pattern says it too, and its name always stands beside it.
pub fn frame(to: Lang) -> Color {
    match to {
        Lang::Pt => Color::srgb_u8(0x24, 0x50, 0xB8),
        Lang::Br => Color::srgb_u8(0x14, 0x8A, 0x5B),
        Lang::Es => Color::srgb_u8(0xD9, 0x48, 0x2F),
        Lang::En => Color::srgb_u8(0x6A, 0x3C, 0x86),
    }
}

/// The frame with the numbers for the light.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Glaze {
    #[uniform(0)]
    kind: Vec4,
    #[uniform(0)]
    turn: Vec4,
    #[uniform(0)]
    paint: Vec4,
    #[uniform(0)]
    states: [Vec4; 2],
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
    #[texture(3)]
    lines: Option<Handle<Image>>,
    #[texture(4)]
    frames: Option<Handle<Image>>,
}

impl Glaze {
    /// Whether all of its pictures have come.
    pub fn is_there(&self, server: &AssetServer) -> bool {
        [&self.picture, &self.lines, &self.frames].into_iter().flatten().all(|h| server.is_loaded(h))
    }
}

impl UiMaterial for Glaze {
    fn fragment_shader() -> ShaderRef {
        "embedded://falatide_game/shaders/glazed.wesl".into()
    }
}

impl Glazed {
    /// The pictures it needs: its own, the drawings, the patterns.
    fn files(self) -> [Option<String>; 3] {
        let (lines, frames) = (Some("signs/badge-lines.png".into()), Some("signs/badge-frames.png".into()));
        match self {
            Glazed::Wall(..) => [None, lines, frames],
            Glazed::Tile(level) => [Some(format!("signs/badge-{level:?}.png").to_lowercase()), None, None],
            Glazed::Small(_, _, State::Won) => [Some("signs/badge-small.png".into()), lines, frames],
            Glazed::Small(..) => [None, lines, frames],
            Glazed::Plate(to, State::Won) => [Some(format!("signs/badge-knot-{}.png", to.key())), None, None],
            Glazed::Plate(..) => [None, lines, None],
        }
    }

    fn glaze(self, [picture, lines, frames]: [Option<Handle<Image>>; 3]) -> Glaze {
        let mark = |s: State| match s {
            State::Ahead => 0.0,
            State::None => 1.0,
            State::Won => 2.0,
        };
        let paint = |to: Lang| {
            let row = match to {
                Lang::Pt => 0.0,
                Lang::Br => 1.0,
                Lang::Es => 2.0,
                Lang::En => 3.0,
            };
            frame(to).to_linear().to_vec3().extend(row)
        };
        let mut states = [Vec4::ZERO; 2];
        let (kind, edge, paint) = match self {
            Glazed::Wall(to, all) => {
                all.iter().enumerate().for_each(|(n, s)| states[n / 4][n % 4] = mark(*s));
                (Vec4::new(0.0, 0.0, 2.0, 3.0), EDGE, paint(to))
            }
            Glazed::Small(to, level, state) => {
                states[0].x = mark(state);
                states[1].z = level as usize as f32;
                (Vec4::new(0.0, 0.0, 1.0, 1.0), NARROW, paint(to))
            }
            Glazed::Tile(_) => (Vec4::new(1.0, AROUND, 0.0, 0.0), 0.0, Vec4::ZERO),
            Glazed::Plate(to, state) => {
                states[1].z = if to == Lang::Br { 6.0 } else { 7.0 };
                (Vec4::new(if state == State::Won { 2.0 } else { 3.0 }, AROUND, 0.0, 0.0), 0.0, Vec4::ZERO)
            }
        };
        Glaze { kind, turn: Vec4::new(0.0, 0.0, 0.0, edge), paint, states, picture, lines, frames }
    }
}

pub struct GlazedPlugin;

impl Plugin for GlazedPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/glazed.wesl");
        app.add_plugins(UiMaterialPlugin::<Glaze>::default()).add_systems(PostUpdate, (paint, turn).chain());
    }
}

/// Once the graphics card has a picture nobody else needs it.
pub fn only_drawn(s: &mut ImageLoaderSettings) {
    s.asset_usage = RenderAssetUsages::RENDER_WORLD;
}

fn paint(
    mut commands: Commands,
    new: Query<(Entity, &Glazed), Changed<Glazed>>,
    all: Query<(), With<Glazed>>,
    server: Res<AssetServer>,
    mut glazes: ResMut<Assets<Glaze>>,
    time: Res<Time>,
    mut kept: Local<(Vec<Handle<Image>>, f32)>,
) {
    for (e, what) in &new {
        // Phones cannot look into their package.
        let there = |file: &String| cfg!(target_os = "android") || Path::new(&crate::assets()).join(file).is_file();
        let files = what.files();
        if !files.iter().flatten().all(there) {
            continue;
        }
        let pictures = files.map(|f| f.map(|f| server.load_builder().with_settings(only_drawn).load::<Image>(f)));
        for picture in pictures.iter().flatten() {
            if !kept.0.contains(picture) {
                kept.0.push(picture.clone());
            }
        }
        commands.entity(e).insert(MaterialNode(glazes.add(what.glaze(pictures))));
    }
    // They stay for a moment after the last use, for a page that is laid out again.
    kept.1 = if all.is_empty() { kept.1 + time.delta_secs() } else { 0.0 };
    if kept.1 > 0.5 {
        kept.0.clear();
    }
}

fn turn(
    all: Query<(&Turn, &MaterialNode<Glaze>), Or<(Changed<Turn>, Added<MaterialNode<Glaze>>)>>,
    mut glazes: ResMut<Assets<Glaze>>,
) {
    for (turn, glaze) in &all {
        if let Some(mut glaze) = glazes.get_mut(&glaze.0) {
            let edge = glaze.turn.w;
            glaze.turn = turn.by.extend(turn.light).extend(edge);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_are_one_picture_with_the_first_ones_below() {
        assert_eq!(spot(Level::A1), Vec2::new(EDGE, 2.0 + EDGE));
        assert!((spot(Level::A2) - spot(Level::A1)).distance(Vec2::X) < 1e-5);
        assert!((spot(Level::B1) - spot(Level::A1)).distance(Vec2::NEG_Y) < 1e-5);
        assert_eq!(spot(Level::C2), Vec2::new(1.0 + EDGE, EDGE));
        for level in Level::ALL {
            let end = spot(level) + 1.0;
            assert!(end.x <= WALL.x - EDGE + 1e-5 && end.y <= WALL.y - EDGE + 1e-5, "{level:?}");
        }
    }

    #[test]
    fn only_what_is_won_loads_a_picture_of_its_own() {
        assert_eq!(Glazed::Wall(Lang::Pt, [State::Won; 6]).files()[0], None);
        assert_eq!(Glazed::Tile(Level::B2).files()[0].as_deref(), Some("signs/badge-b2.png"));
        assert_eq!(Glazed::Plate(Lang::Br, State::Ahead).files()[0], None);
        assert_eq!(Glazed::Plate(Lang::Br, State::Won).files()[0].as_deref(), Some("signs/badge-knot-br.png"));
    }
}
