// SPDX-License-Identifier: Apache-2.0
//! Small pictures for people who cannot read yet: one for each kind of round, and signs for buttons. They are
//! painted once at the start, from a few soft shapes each.

use crate::ui::{CORAL, INK, PAPER, SEA, SUN};
use bevy::{
    asset::RenderAssetUsages,
    platform::cell::SyncCell,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::AsyncComputeTaskPool,
};
use falatide_core::path::Game;
use std::{
    collections::HashMap,
    path::Path,
    sync::mpsc::{Receiver, Sender, channel},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    Bottle,
    Lens,
    Bell,
    Crab,
    Stones,
    Bubble,
    Shell,
    Letter,
    Lighthouse,
    Tide,
    Medal,
    Snail,
    Arrow,
    Table,
    Planks,
    Heart,
}

const ALL: [Picture; 16] = [
    Picture::Bottle,
    Picture::Lens,
    Picture::Bell,
    Picture::Crab,
    Picture::Stones,
    Picture::Bubble,
    Picture::Shell,
    Picture::Letter,
    Picture::Lighthouse,
    Picture::Tide,
    Picture::Medal,
    Picture::Snail,
    Picture::Arrow,
    Picture::Table,
    Picture::Planks,
    Picture::Heart,
];

/// The picture of a game, by the water of the harbour or on land.
pub fn of(game: Game, water: bool) -> Picture {
    match game {
        Game::Catch if water => Picture::Bottle,
        Game::Catch => Picture::Table,
        Game::Lookout => Picture::Lens,
        Game::Counter => Picture::Bell,
        Game::Odd => Picture::Crab,
        Game::Causeway if water => Picture::Stones,
        Game::Causeway => Picture::Planks,
        Game::Talk => Picture::Bubble,
        Game::Echo => Picture::Shell,
        Game::Letter => Picture::Letter,
        Game::Checkpoint => Picture::Lighthouse,
        Game::HighTide if water => Picture::Tide,
        Game::HighTide => Picture::Heart,
        Game::Exam => Picture::Medal,
    }
}

const WOOD: Color = Color::srgb(0.76, 0.53, 0.32);
const GLASS: Color = Color::srgb(0.55, 0.84, 0.80);
const WATER: Color = Color::srgb(0.25, 0.65, 0.70);
const STONE: Color = Color::srgb(0.68, 0.65, 0.60);
const GOLD: Color = Color::srgb(0.90, 0.60, 0.16);
const ROSE: Color = Color::srgb(1.0, 0.66, 0.56);

/// Pixels to a side. Enough for the largest one on a sharp phone.
const SIZE: usize = 128;

/// From -1 to 1 across the picture, downwards as on the screen.
enum Shape {
    Oval(Vec2, Vec2, f32),
    /// Middle, half its size, how round the corners are, and its turn.
    Block(Vec2, Vec2, f32, f32),
    Line(Vec<Vec2>, f32),
}

impl Shape {
    /// How far a point is outside.
    fn away(&self, p: Vec2) -> f32 {
        let own = |at: Vec2, turn: f32| Vec2::from_angle(-turn).rotate(p - at);
        match self {
            Shape::Oval(at, half, turn) => {
                let q = own(*at, *turn);
                let (a, b) = ((q / half).length(), (q / (half * half)).length());
                if b < 1e-4 { -half.min_element() } else { a * (a - 1.0) / b }
            }
            Shape::Block(at, half, round, turn) => {
                let q = own(*at, *turn).abs() - *half + *round;
                q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - round
            }
            Shape::Line(all, wide) => {
                let part = |w: &[Vec2]| {
                    let (a, b) = (p - w[0], w[1] - w[0]);
                    (a - b * (a.dot(b) / b.length_squared()).clamp(0.0, 1.0)).length()
                };
                all.windows(2).map(part).fold(f32::MAX, f32::min) - wide / 2.0
            }
        }
    }
}

/// Shapes in the order in which they are painted, all turned round the middle.
struct Easel {
    turn: f32,
    all: Vec<(Shape, Color)>,
}

impl Easel {
    fn oval(&mut self, c: Color, x: f32, y: f32, w: f32, h: f32, turn: f32) {
        self.all.push((Shape::Oval(Vec2::new(x, y), Vec2::new(w, h), turn), c));
    }

    fn block(&mut self, c: Color, x: f32, y: f32, w: f32, h: f32, round: f32) {
        self.all.push((Shape::Block(Vec2::new(x, y), Vec2::new(w, h), round, 0.0), c));
    }

    fn line(&mut self, c: Color, wide: f32, all: &[(f32, f32)]) {
        self.all.push((Shape::Line(all.iter().map(|p| Vec2::from(*p)).collect(), wide), c));
    }

    /// A part of a circle, from one angle to another.
    fn arc(&mut self, c: Color, wide: f32, at: (f32, f32), r: f32, from: f32, to: f32) {
        let point = |i: usize| Vec2::from(at) + Vec2::from_angle(from + (to - from) * i as f32 / 12.0) * r;
        self.all.push((Shape::Line((0..=12).map(point).collect(), wide), c));
    }

    fn paint(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(SIZE * SIZE * 4);
        for i in 0..SIZE * SIZE {
            let p = (Vec2::new((i % SIZE) as f32, (i / SIZE) as f32) + 0.5) / SIZE as f32 * 2.0 - 1.0;
            let p = Vec2::from_angle(-self.turn).rotate(p);
            let mut c = Vec4::ZERO;
            for (shape, colour) in &self.all {
                let new = colour.to_srgba();
                let a = (0.5 - shape.away(p) * SIZE as f32 / 2.0).clamp(0.0, 1.0) * new.alpha;
                let whole = a + c.w * (1.0 - a);
                if whole > 0.0 {
                    let mix = (Vec3::new(new.red, new.green, new.blue) * a + c.xyz() * c.w * (1.0 - a)) / whole;
                    c = mix.extend(whole);
                }
            }
            out.extend((c * 255.0).to_array().map(|v| v.round() as u8));
        }
        out
    }
}

/// The tide took the colour of what cannot be played yet.
fn pale(all: &[u8]) -> Vec<u8> {
    let one = |c: &[u8]| {
        let grey = (c[0] as f32 * 0.30 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11) * 0.55 + 84.0;
        [grey as u8, grey as u8, grey as u8, c[3]]
    };
    all.chunks(4).flat_map(one).collect()
}

fn draw(what: Picture) -> Easel {
    let mut e = Easel { turn: 0.0, all: vec![] };
    let shine = Color::WHITE.with_alpha(0.7);
    match what {
        Picture::Bottle => {
            e.turn = 0.65;
            e.block(WOOD, 0.0, -0.80, 0.11, 0.14, 0.04);
            e.block(GLASS, 0.0, -0.48, 0.15, 0.26, 0.06);
            e.block(SEA, 0.0, -0.66, 0.19, 0.06, 0.05);
            e.block(GLASS, 0.0, 0.22, 0.38, 0.62, 0.30);
            e.block(PAPER, 0.03, 0.24, 0.18, 0.40, 0.04);
            e.block(CORAL, 0.03, 0.24, 0.19, 0.07, 0.02);
            e.line(shine, 0.07, &[(-0.26, -0.05), (-0.26, 0.45)]);
        }
        Picture::Lens => {
            e.line(WOOD, 0.24, &[(0.32, 0.32), (0.76, 0.76)]);
            e.oval(GOLD, -0.16, -0.16, 0.66, 0.66, 0.0);
            e.oval(Color::srgb(0.80, 0.93, 0.95), -0.16, -0.16, 0.51, 0.51, 0.0);
            e.oval(CORAL, -0.26, -0.08, 0.21, 0.24, 0.0);
            e.oval(CORAL, -0.06, -0.08, 0.21, 0.24, 0.0);
            e.line(WOOD, 0.06, &[(-0.16, -0.24), (-0.12, -0.42)]);
            e.oval(SEA, 0.02, -0.40, 0.13, 0.07, -0.4);
            e.arc(shine, 0.07, (-0.16, -0.16), 0.40, 3.4, 4.3);
        }
        Picture::Bell => {
            e.block(WOOD, 0.0, 0.66, 0.88, 0.11, 0.10);
            e.oval(GOLD, 0.0, -0.34, 0.12, 0.12, 0.0);
            e.block(SUN, 0.0, 0.12, 0.54, 0.40, 0.38);
            e.block(SUN, 0.0, 0.32, 0.54, 0.16, 0.05);
            e.block(GOLD, 0.0, 0.48, 0.66, 0.08, 0.07);
            e.arc(shine, 0.08, (0.0, 0.14), 0.36, 3.4, 4.2);
            for x in [-1.0, 1.0] {
                e.line(CORAL, 0.09, &[(x * 0.58, -0.36), (x * 0.74, -0.54)]);
                e.line(CORAL, 0.09, &[(x * 0.72, -0.10), (x * 0.92, -0.18)]);
            }
        }
        Picture::Crab => {
            let dark = Color::srgb(0.85, 0.29, 0.18);
            for x in [-1.0, 1.0] {
                e.line(dark, 0.10, &[(x * 0.40, 0.34), (x * 0.70, 0.40), (x * 0.82, 0.64)]);
                e.line(dark, 0.10, &[(x * 0.30, 0.44), (x * 0.52, 0.56), (x * 0.58, 0.80)]);
                e.line(dark, 0.13, &[(x * 0.44, 0.14), (x * 0.72, 0.02), (x * 0.70, -0.20)]);
                e.oval(CORAL, x * 0.60, -0.38, 0.12, 0.23, x * 0.35);
                e.oval(CORAL, x * 0.83, -0.36, 0.10, 0.21, -x * 0.20);
                e.line(CORAL, 0.09, &[(x * 0.17, 0.0), (x * 0.19, -0.26)]);
            }
            e.oval(CORAL, 0.0, 0.24, 0.56, 0.36, 0.0);
            for x in [-0.19, 0.19] {
                e.oval(Color::WHITE, x, -0.32, 0.15, 0.16, 0.0);
                e.oval(INK, x * 0.85, -0.30, 0.075, 0.085, 0.0);
            }
            e.arc(INK, 0.06, (0.0, 0.18), 0.20, 0.5, 2.64);
        }
        Picture::Stones => {
            e.block(Color::srgb(0.62, 0.87, 0.89), 0.0, 0.40, 0.92, 0.50, 0.26);
            for (x, y) in [(-0.56, 0.62), (0.0, 0.40), (0.56, 0.18)] {
                e.oval(Color::srgb(0.36, 0.35, 0.36), x, y + 0.08, 0.26, 0.15, 0.0);
                e.oval(STONE, x, y, 0.26, 0.14, 0.0);
            }
            // The leaps of whoever comes over.
            for (x, y) in [(-0.56, 0.26), (-0.32, -0.12), (0.0, 0.02), (0.28, -0.36), (0.56, -0.20)] {
                e.oval(CORAL, x, y, 0.09, 0.09, 0.0);
            }
        }
        Picture::Bubble => {
            e.line(SEA, 0.24, &[(-0.40, 0.30), (-0.56, 0.70)]);
            e.block(SEA, 0.0, -0.10, 0.84, 0.56, 0.36);
            for x in [-0.38, 0.0, 0.38] {
                e.oval(PAPER, x, -0.10, 0.12, 0.12, 0.0);
            }
        }
        Picture::Shell => {
            // A scallop: ribs that open like a fan.
            for i in [-2.0f32, 2.0, -1.0, 1.0, 0.0] {
                let turn = i * 0.33;
                let c = if i as i32 % 2 == 0 { CORAL } else { ROSE };
                let at = Vec2::new(0.0, 0.62) + Vec2::from_angle(turn).rotate(Vec2::new(0.0, -0.64));
                e.oval(c, at.x, at.y, 0.25, 0.62, turn);
                let rib = |k: f32| (at + Vec2::from_angle(turn).rotate(Vec2::new(0.0, k))).into();
                e.line(PAPER.with_alpha(0.75), 0.05, &[rib(-0.36), rib(0.36)]);
            }
            e.block(CORAL, 0.0, 0.66, 0.36, 0.14, 0.10);
        }
        Picture::Letter => {
            e.turn = -0.12;
            e.block(Color::srgb(0.80, 0.70, 0.52), -0.10, 0.02, 0.62, 0.80, 0.09);
            e.block(PAPER, -0.10, 0.0, 0.58, 0.76, 0.07);
            for (y, x) in [(-0.44, 0.26), (-0.18, 0.18), (0.08, 0.02)] {
                e.line(INK, 0.09, &[(-0.48, y), (x, y)]);
            }
            e.line(SUN, 0.20, &[(0.24, 0.26), (0.66, -0.36)]);
            e.line(CORAL, 0.20, &[(0.66, -0.36), (0.74, -0.48)]);
            e.line(INK, 0.09, &[(0.10, 0.46), (0.17, 0.36)]);
        }
        Picture::Lighthouse => {
            e.block(STONE, 0.0, 0.80, 0.62, 0.13, 0.10);
            e.line(SUN.with_alpha(0.75), 0.16, &[(-0.30, -0.50), (-0.86, -0.62)]);
            e.line(SUN.with_alpha(0.75), 0.16, &[(0.30, -0.50), (0.86, -0.62)]);
            for (i, y) in [-0.16, 0.12, 0.40, 0.66].into_iter().enumerate() {
                let c = if i % 2 == 0 { CORAL } else { PAPER };
                e.block(c, 0.0, y, 0.22 + 0.05 * i as f32, 0.15, 0.02);
            }
            e.block(INK, 0.0, -0.32, 0.30, 0.05, 0.03);
            e.block(SUN, 0.0, -0.50, 0.17, 0.15, 0.03);
            e.oval(CORAL, 0.0, -0.68, 0.25, 0.15, 0.0);
        }
        Picture::Tide => {
            for (y, c) in [(-0.18, GLASS), (0.14, WATER), (0.46, SEA)] {
                e.block(c, 0.0, y + 0.26, 0.90, 0.20, 0.10);
                for x in [-0.68, -0.23, 0.23, 0.68] {
                    e.oval(c, x, y + 0.06, 0.25, 0.17, 0.0);
                }
            }
            e.line(CORAL, 0.15, &[(0.0, -0.86), (0.0, -0.40)]);
            e.line(CORAL, 0.15, &[(-0.20, -0.62), (0.0, -0.86), (0.20, -0.62)]);
        }
        // A word that is glad to be back.
        Picture::Heart => {
            e.line(SEA, 0.24, &[(-0.40, 0.34), (-0.56, 0.74)]);
            e.block(SEA, 0.0, -0.10, 0.84, 0.62, 0.36);
            e.oval(PAPER, -0.17, -0.22, 0.21, 0.21, 0.0);
            e.oval(PAPER, 0.17, -0.22, 0.21, 0.21, 0.0);
            for x in [-0.10, 0.0, 0.10] {
                e.line(PAPER, 0.34, &[(x * 1.7, -0.14), (0.0, 0.08)]);
            }
            e.line(PAPER, 0.12, &[(-0.30, -0.10), (0.0, 0.26), (0.30, -0.10)]);
        }
        Picture::Medal => {
            e.line(CORAL, 0.26, &[(-0.20, 0.20), (-0.36, 0.82)]);
            e.line(CORAL, 0.26, &[(0.20, 0.20), (0.36, 0.82)]);
            e.oval(GOLD, 0.0, -0.20, 0.62, 0.62, 0.0);
            e.oval(SUN, 0.0, -0.20, 0.48, 0.48, 0.0);
            e.line(PAPER, 0.15, &[(-0.22, -0.20), (-0.04, 0.0), (0.24, -0.38)]);
        }
        Picture::Snail => {
            e.line(GOLD, 0.24, &[(-0.70, 0.02), (-0.62, 0.52), (0.10, 0.58), (0.80, 0.60)]);
            e.oval(GOLD, -0.68, -0.02, 0.19, 0.19, 0.0);
            for x in [-0.80, -0.56] {
                e.line(GOLD, 0.07, &[(-0.68, -0.04), (x, -0.42)]);
                e.oval(INK, x, -0.44, 0.075, 0.075, 0.0);
            }
            e.oval(CORAL, 0.16, 0.02, 0.50, 0.50, 0.0);
            let spiral: Vec<(f32, f32)> = (0..=26)
                .map(|i| {
                    let p = Vec2::from_angle(i as f32 * 0.42 + 1.2) * (0.03 + i as f32 * 0.0135);
                    (0.16 + p.x, 0.02 + p.y)
                })
                .collect();
            e.line(PAPER, 0.09, &spiral);
        }
        Picture::Table => {
            for x in [-0.62, 0.62] {
                e.line(WOOD, 0.14, &[(x, 0.40), (x, 0.84)]);
            }
            e.block(WOOD, 0.0, 0.34, 0.90, 0.11, 0.08);
            e.oval(CORAL, -0.42, -0.02, 0.24, 0.26, 0.0);
            e.line(WOOD, 0.07, &[(-0.42, -0.22), (-0.38, -0.42)]);
            e.oval(SEA, -0.24, -0.38, 0.13, 0.07, -0.4);
            e.oval(SUN, 0.64, 0.02, 0.17, 0.16, 0.0);
            e.oval(PAPER, 0.64, 0.02, 0.09, 0.08, 0.0);
            e.block(SUN, 0.34, 0.0, 0.26, 0.24, 0.10);
            for x in [0.24, 0.44] {
                e.line(STONE, 0.07, &[(x, -0.36), (x + 0.06, -0.50), (x, -0.64)]);
            }
        }
        Picture::Planks => {
            for (x, y, w) in
                [(-0.38, -0.50, 0.46), (0.52, -0.50, 0.34), (-0.52, 0.02, 0.34), (0.38, 0.02, 0.46), (0.0, 0.54, 0.56)]
            {
                e.block(Color::srgb(0.60, 0.40, 0.23), x, y + 0.05, w, 0.19, 0.06);
                e.block(WOOD, x, y, w, 0.19, 0.06);
                e.line(PAPER, 0.09, &[(x - w * 0.55, y), (x + w * 0.55, y)]);
            }
        }
        Picture::Arrow => e.line(INK, 0.30, &[(-0.22, -0.50), (0.28, 0.0), (-0.22, 0.50)]),
    }
    e
}

/// Every picture, in its colours and as the tide left it.
#[derive(Resource)]
pub struct Pictures(Vec<[Handle<Image>; 2]>);

/// The pictures that are still being painted. That takes a third of a second on a phone, so it is done beside the game, and
/// the mist waits for them.
#[derive(Resource)]
pub struct Wet {
    left: usize,
    come: SyncCell<Receiver<(Handle<Image>, Vec<u8>)>>,
}

impl FromWorld for Pictures {
    fn from_world(world: &mut World) -> Self {
        let images = world.resource::<Assets<Image>>();
        let all = ALL.map(|_| [images.reserve_handle(), images.reserve_handle()]).to_vec();
        let (send, come) = channel();
        // Two halves for the two threads that have time.
        for half in 0..2 {
            let (send, mine) = (send.clone(), all.clone());
            let paint = async move {
                for (what, [bright, grey]) in ALL.into_iter().zip(mine).skip(half).step_by(2) {
                    let own = draw(what).paint();
                    let _ = send.send((grey, pale(&own)));
                    let _ = send.send((bright, own));
                }
            };
            AsyncComputeTaskPool::get_or_init(Default::default).spawn(paint).detach();
        }
        world.insert_resource(Wet { left: 2 * all.len(), come: SyncCell::new(come) });
        Pictures(all)
    }
}

#[cfg(test)]
impl Pictures {
    /// Without any paint, for tests that only lay pages out.
    pub fn blank() -> Self {
        Pictures(ALL.map(|_| [default(), default()]).to_vec())
    }
}

/// Hangs up what is dry.
pub fn hang(mut commands: Commands, mut wet: ResMut<Wet>, mut images: ResMut<Assets<Image>>) {
    let come: Vec<_> = wet.come.get().try_iter().collect();
    wet.left -= come.len();
    for (handle, data) in come {
        let size = Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 };
        // Only the graphics card keeps it.
        let (kept, form) = (RenderAssetUsages::RENDER_WORLD, TextureFormat::Rgba8UnormSrgb);
        let _ = images.insert(&handle, Image::new(size, TextureDimension::D2, data, form, kept));
    }
    if wet.left == 0 {
        commands.remove_resource::<Wet>();
    }
}

impl Pictures {
    /// A picture of this width in the interface.
    pub fn show(&self, what: Picture, pale: bool, size: f32) -> impl Bundle + use<> {
        (
            ImageNode::new(self.0[what as usize][usize::from(pale)].clone()),
            Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() },
            Pickable::IGNORE,
        )
    }
}

/// The signs of the pieces, one picture for each place with all of them: 6 across, 4 down. They are read when somebody
/// comes to the place or turns to its page. Without a file both are empty, and what is played is shown instead.
#[derive(Resource, Default)]
pub struct Signs(HashMap<&'static str, [Option<Handle<Image>>; 2]>);

impl Signs {
    /// Asks for the signs of a place.
    pub fn fetch(&mut self, server: &AssetServer, place: &'static str) {
        let file = format!("signs/{place}.png");
        // Phones cannot look into their package.
        let there = || cfg!(target_os = "android") || Path::new(&crate::assets()).join(&file).is_file();
        self.0.entry(place).or_insert_with(|| [there().then(|| server.load(file.clone())), None]);
    }

    /// Lets go of all others: the two sheets of a place take 4 MB.
    pub fn keep(&mut self, place: &str) {
        self.0.retain(|p, _| *p == place);
    }

    /// Whether it is certain that there are none for this place. Until then they may still come.
    pub fn none(&self, place: &str) -> bool {
        self.0.get(place).is_some_and(|s| s.iter().all(Option::is_none))
    }

    #[cfg(test)]
    pub fn sheets(&self, place: &str) -> Option<&[Option<Handle<Image>>; 2]> {
        self.0.get(place)
    }

    #[cfg(test)]
    pub fn come(&mut self, place: &'static str, both: [Option<Handle<Image>>; 2]) {
        self.0.insert(place, both);
    }

    /// The sign of a piece, by its number from 1, or nothing where there are none.
    pub fn show(&self, place: &str, piece: usize, pale: bool, size: f32) -> Option<impl Bundle + use<>> {
        let sheet = self.0.get(place).filter(|s| s[1].is_some())?[usize::from(pale)].clone()?;
        let image = ImageNode { rect: Some(spot(piece)), ..ImageNode::new(sheet) };
        Some((image, Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() }, Pickable::IGNORE))
    }
}

/// Room for a sign, empty until its sheet is there.
#[derive(Component, Clone, Copy)]
pub struct Room {
    pub place: &'static str,
    pub piece: usize,
    pub pale: bool,
    pub size: f32,
}

impl Room {
    pub fn empty(self) -> impl Bundle {
        let node = Node { width: px(self.size), height: px(self.size), flex_shrink: 0.0, ..default() };
        (self, node, Pickable::IGNORE)
    }
}

/// Puts the signs into their rooms.
pub fn settle(mut commands: Commands, signs: Res<Signs>, rooms: Query<(Entity, &Room)>) {
    for (e, r) in &rooms {
        if let Some(sign) = signs.show(r.place, r.piece, r.pale, r.size) {
            commands.entity(e).insert(sign).remove::<Room>();
        }
    }
}

/// Where a sign is on its sheet.
fn spot(piece: usize) -> Rect {
    const SIDE: f32 = 144.0;
    let (across, down) = ((piece - 1) % 6, (piece - 1) / 6);
    let from = Vec2::new(across as f32, down as f32) * SIDE;
    Rect::from_corners(from, from + SIDE)
}

type Grey = (&'static str, Image);

/// Makes the grey ones as soon as the others are there, beside the game: it takes longer than a picture.
pub fn grey(
    server: Res<AssetServer>,
    mut signs: ResMut<Signs>,
    mut images: ResMut<Assets<Image>>,
    mut asked: Local<Vec<&'static str>>,
    mut line: Local<Option<(Sender<Grey>, SyncCell<Receiver<Grey>>)>>,
) {
    let (send, get) = line.get_or_insert_with(|| {
        let (send, get) = channel();
        (send, SyncCell::new(get))
    });
    asked.retain(|p| signs.0.contains_key(p));
    // A file that cannot be read is like none.
    let waiting = signs.0.values().any(|s| s[0].is_some() && s[1].is_none());
    if waiting {
        let lost = |h: &Handle<Image>| {
            let odd = |i: &Image| i.texture_descriptor.format != TextureFormat::Rgba8UnormSrgb;
            server.load_state(h).is_failed() || images.get(h).is_some_and(odd)
        };
        signs.0.values_mut().for_each(|s| _ = s[0].take_if(|h| lost(h)));
    }
    let come = |both: &[Option<Handle<Image>>; 2]| both[0].as_ref().is_some_and(|h| images.contains(h));
    let new = signs.0.iter().filter(|(place, both)| !asked.contains(place) && come(both));
    let places: Vec<&'static str> = new.map(|(place, _)| *place).collect();
    for place in places {
        asked.push(place);
        let Some(mut grey) = signs.0[place][0].as_ref().and_then(|h| images.get(h)).cloned() else { continue };
        let send = send.clone();
        AsyncComputeTaskPool::get()
            .spawn(async move {
                if grey.texture_descriptor.format == TextureFormat::Rgba8UnormSrgb
                    && let Some(data) = grey.data.as_mut()
                {
                    *data = pale(data);
                    grey.asset_usage = RenderAssetUsages::RENDER_WORLD;
                    let _ = send.send((place, grey));
                }
            })
            .detach();
    }
    for (place, grey) in get.get().try_iter() {
        if let Some(both) = signs.0.get_mut(place) {
            // The card has the coloured one, and nobody else needs it any more.
            if let Some(mut own) = both[0].as_ref().and_then(|h| images.get_mut(h)) {
                own.asset_usage = RenderAssetUsages::RENDER_WORLD;
            }
            both[1] = Some(images.add(grey));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_has_its_place_on_the_sheet() {
        assert_eq!(spot(1), Rect::new(0.0, 0.0, 144.0, 144.0));
        assert_eq!(spot(7), Rect::new(0.0, 144.0, 144.0, 288.0));
        assert_eq!(spot(24), Rect::new(720.0, 432.0, 864.0, 576.0));
    }

    #[test]
    fn a_room_is_empty_until_its_sign_is_there() {
        let mut app = App::new();
        app.init_resource::<Signs>().add_systems(Update, settle);
        let e = app.world_mut().spawn(Room { place: "cafe", piece: 7, pale: true, size: 54.0 }.empty()).id();
        let seen = |app: &mut App, both: [Option<Handle<Image>>; 2]| {
            app.world_mut().resource_mut::<Signs>().come("cafe", both);
            app.update();
            (app.world().resource::<Signs>().none("cafe"), app.world().get::<ImageNode>(e).and_then(|i| i.rect))
        };
        app.update();
        assert!(!app.world().resource::<Signs>().none("cafe"), "nobody has asked yet");
        let sheet = Some(Handle::default());
        assert_eq!(seen(&mut app, [sheet.clone(), None]), (false, None), "on its way");
        assert_eq!(seen(&mut app, [None, None]), (true, None), "there are none");
        assert_eq!(seen(&mut app, [sheet.clone(), sheet]), (false, Some(spot(7))));
        assert!(app.world().get::<Room>(e).is_none());
    }

    #[test]
    fn every_picture_is_whole_and_unlike_the_others() {
        let all = ALL.map(|p| draw(p).paint());
        for (i, a) in all.iter().enumerate() {
            assert_eq!(ALL[i] as usize, i);
            let filled = a.chunks(4).filter(|p| p[3] > 128).count() as f32 / (SIZE * SIZE) as f32;
            assert!((0.1..0.9).contains(&filled), "{:?} fills {filled}", ALL[i]);
            // Nothing is cut off at the edge.
            let edge =
                |k: usize| k.is_multiple_of(SIZE) || k % SIZE == SIZE - 1 || k / SIZE == 0 || k / SIZE == SIZE - 1;
            assert!(a.chunks(4).enumerate().all(|(k, p)| !edge(k) || p[3] == 0), "{:?} is cut", ALL[i]);
            assert!(all[..i].iter().all(|b| b != a));
        }
    }
}
