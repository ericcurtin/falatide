// SPDX-License-Identifier: Apache-2.0
//! What was won, set into the face of the quay: six places in a row for the language that is learned, or the plate of a course
//! between the two kinds of Portuguese. What is still ahead is cut into the stone. From the title it leads to the wall of badges.

use crate::{
    arrival::Asking,
    book::Book,
    camera::{Eye, on_screen},
    frame::Scene,
    glazed::{frame, only_drawn},
    paint::Colour,
    stage::{Here, Local as OfPlace},
    ui::{self, FINGER, Tap},
    voice::Effect,
    wall::Visit,
    warm::Lifted,
};
use bevy::{
    asset::embedded_asset, prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef, window::PrimaryWindow,
};
use falatide_core::{Direction, Lang, badges::Badge, level::Level, progress::Save};
use std::path::Path;

/// Eight across: A1 to C2 and the two plates. Above they are glazed, and below cut into stone. The height is in alpha.
const PICTURE: &str = "signs/quay-tiles.png";
/// Metres of a tile, between two, and of the stone around them. The shader has the same numbers.
const TILE: f32 = 0.29;
const GAP: f32 = 0.012;
const RIM: f32 = 0.016;
/// The lower left corner of the first tile, and how far the stone comes out: before the blocks and behind the capstones.
const CORNER: Vec2 = Vec2::new(-0.866, 0.052);
const FRONT: f32 = 0.045;
const DEEP: f32 = 0.10;
/// The piece of the harbour that the quay belongs to.
const PIECE: usize = 2;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Stone {
    /// From where the colour of the quay spreads, and how far it has come.
    #[uniform(0)]
    wave: Vec4,
    #[uniform(0)]
    circle: Vec4,
    /// The bits of what is won; 0 for a row, 1 and 2 for the plates; lamps; dusk.
    #[uniform(0)]
    look: Vec4,
    /// The colour around what is won.
    #[uniform(0)]
    edge: Vec4,
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
}

impl Material for Stone {
    fn fragment_shader() -> ShaderRef {
        "embedded://falatide_game/shaders/quay.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// What is in the quay: the plate of a direction or the row of a language, and the bits of what is won.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct Shows {
    of: Badge,
    won: u8,
}

impl Shows {
    fn of(save: &Save, direction: Direction) -> Self {
        // A new one is set into the wall of badges first.
        let has = |badge| save.badge(badge).is_some_and(|won| won.shown);
        let all = Level::ALL.map(|level| Badge::of(direction, level));
        let bits = all.into_iter().enumerate().filter(|(_, b)| has(*b)).fold(0, |bits, (n, _)| bits | 1 << n);
        Shows { of: all[0], won: bits }
    }

    /// The middle of what is seen, and its half size.
    fn spot(self) -> (Vec2, Vec2) {
        let row = Vec2::new(6.0 * TILE + 5.0 * GAP, TILE);
        let half = match self.of {
            Badge::Level(..) => row / 2.0 + RIM,
            Badge::Between(_) => Vec2::splat(TILE * 0.47),
        };
        (CORNER + row / 2.0, half)
    }

    fn stone(self) -> Mesh {
        let (_, half) = self.spot();
        match self.of {
            Badge::Level(..) => Cuboid::new(half.x * 2.0, half.y * 2.0, DEEP).into(),
            Badge::Between(_) => Cylinder::new(half.x, DEEP)
                .mesh()
                .resolution(48)
                .build()
                .rotated_by(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        }
    }

    fn look(self) -> (f32, f32) {
        let kind = match self.of {
            Badge::Level(..) => 0.0,
            Badge::Between(_) if self.of.to() == Lang::Br => 1.0,
            Badge::Between(_) => 2.0,
        };
        (f32::from(self.won), kind)
    }
}

pub struct QuayPlugin;

impl Plugin for QuayPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/quay.wesl");
        app.add_plugins(MaterialPlugin::<Stone>::default())
            .add_systems(PostUpdate, (set, light).chain().run_if(resource_exists::<Here>))
            .add_systems(Update, leads.run_if(in_state(Scene::Arrival)).run_if(resource_exists::<Lifted>));
    }
}

/// The harbour has one stone, for what is learned now.
fn set(
    mut commands: Commands,
    (here, book): (Res<Here>, Res<Book>),
    old: Query<(Entity, &Shows)>,
    place: Query<(), (With<OfPlace>, Without<Shows>)>,
    server: Res<AssetServer>,
    (mut stones, mut shapes): (ResMut<Assets<Stone>>, ResMut<Assets<Mesh>>),
) {
    // It comes and goes with the rest of the place.
    let want = (here.shown == "harbour" && !place.is_empty()).then(|| Shows::of(&book.save, book.direction()));
    if old.iter().next().map(|o| *o.1) == want {
        return;
    }
    old.iter().for_each(|(e, _)| commands.entity(e).despawn());
    // Phones cannot look into their package.
    let there = cfg!(target_os = "android") || Path::new(&crate::assets()).join(PICTURE).is_file();
    let Some(shows) = want.filter(|_| there) else { return };
    let (won, kind) = shows.look();
    let stone = Stone {
        wave: Vec4::ZERO,
        circle: Vec4::ZERO,
        look: Vec4::new(won, kind, 0.0, 0.0),
        edge: frame(shows.of.to()).to_linear().to_vec4(),
        picture: Some(server.load_builder().with_settings(only_drawn).load(PICTURE)),
    };
    commands.spawn((
        OfPlace,
        Name::new("quay-tiles"),
        shows,
        Mesh3d(shapes.add(shows.stone())),
        MeshMaterial3d(stones.add(stone)),
        Transform::from_translation(shows.spot().0.extend(FRONT - DEEP / 2.0)),
    ));
}

/// It has the colour of the quay, its evening and its lamps. The card is told only what is new.
fn light(colour: Res<Colour>, all: Query<&MeshMaterial3d<Stone>, With<Shows>>, mut stones: ResMut<Assets<Stone>>) {
    for h in &all {
        let Some(now) = stones.get(h) else { continue };
        let look = Vec4::new(now.look.x, now.look.y, colour.lamps, colour.dusk);
        let new = [colour.wave(PIECE), colour.circle(), look];
        let old = [now.wave, now.circle, now.look];
        if old.iter().zip(&new).any(|(a, b)| (*a - *b).abs().max_element() > 0.002)
            && let Some(mut s) = stones.get_mut(h)
        {
            [s.wave, s.circle, s.look] = new;
        }
    }
}

/// Whether a press at a point means something that is seen in `own`: as high as a fingertip, though never where a button is.
fn means(own: Rect, at: Vec2) -> bool {
    let more = ((Vec2::splat(FINGER) - own.size()) / 2.0).max(Vec2::ZERO);
    Rect::from_corners(own.min - more, own.max + more).contains(at)
}

fn leads(
    mut commands: Commands,
    (asking, book): (Res<Asking>, Res<Book>),
    windows: Query<&Window, With<PrimaryWindow>>,
    (mouse, touches): (Res<ButtonInput<MouseButton>>, Res<Touches>),
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    stone: Query<&Shows>,
    buttons: Query<&Tap>,
    mut effects: MessageWriter<Effect>,
) {
    let (Ok(w), Ok(eye), Ok(shows)) = (windows.single(), eye.single(), stone.single()) else { return };
    let Some(at) = ui::press(w, &mouse, &touches) else { return };
    if *asking != Asking::Nothing || !book.save.started || buttons.iter().any(|b| b.hit) {
        return;
    }
    let (middle, half) = shows.spot();
    let corners = [-half, half].map(|h| on_screen((middle + h).extend(FRONT), eye, w.size()));
    if let [Some(a), Some(b)] = corners
        && means(Rect::from_corners(a, b), at)
    {
        effects.write(Effect::Tap);
        commands.trigger(Visit(Scene::Arrival));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::progress::Now;

    #[test]
    fn it_shows_what_was_won_in_the_language_learned() {
        let mut save = Save::default();
        let to = |from, to| Direction::new(from, to).unwrap();
        assert_eq!(Shows::of(&save, Direction::DEFAULT).look(), (0.0, 0.0));
        save.journey_mut().exam = Some(90);
        save.settle_badges(Now { secs: 0, day: 1 });
        let (new, _) = save.badge_to_show().unwrap();
        assert_eq!(Shows::of(&save, Direction::DEFAULT).won, 0, "the wall of badges has it first");
        save.badge_shown(new);
        assert_eq!(Shows::of(&save, Direction::DEFAULT).won, 1);
        assert_eq!(Shows::of(&save, to(Lang::Es, Lang::Pt)).won, 1, "whatever language one speaks");
        assert_eq!(Shows::of(&save, to(Lang::En, Lang::Es)).won, 0);
        assert_eq!(Shows::of(&save, to(Lang::Pt, Lang::Br)).look(), (0.0, 1.0));
        assert_eq!(Shows::of(&save, to(Lang::Br, Lang::Pt)).look(), (0.0, 2.0));
    }

    #[test]
    fn it_belongs_to_the_quay_and_has_room_in_it() {
        let piece = &crate::pieces::of("harbour")[PIECE - 1];
        assert_eq!(piece.begins, ["crab"], "the crab sits on the quay");
        for direction in [Direction::DEFAULT, Direction::new(Lang::Br, Lang::Pt).unwrap()] {
            let (middle, half) = Shows::of(&Save::default(), direction).spot();
            // Between the water and the capstones, left of the boat and right of the hut.
            assert!(middle.y - half.y > 0.03 && middle.y + half.y < 0.37);
            assert!(middle.x - half.x > -0.9 && middle.x + half.x < 1.0);
        }
    }

    #[test]
    fn a_finger_finds_it() {
        let own = Rect::new(100.0, 500.0, 260.0, 526.0);
        assert!(means(own, Vec2::new(101.0, 513.0)) && means(own, Vec2::new(180.0, 534.0)));
        assert!(!means(own, Vec2::new(180.0, 536.0)) && !means(own, Vec2::new(90.0, 513.0)));
    }
}
