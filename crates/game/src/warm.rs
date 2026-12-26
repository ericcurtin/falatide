// SPDX-License-Identifier: Apache-2.0
//! What is drawn for the first time costs a phone up to four pictures: a shader to prepare, letters to draw. So
//! all of it is shown once behind the title page, too small to see, and a little in each picture.

use crate::{
    camera::Eye,
    paint::{Paint, Paints},
    stage::{Built, Kind, Models, tree},
    ui::{Fonts, INK, label},
};
use bevy::{
    gltf::{Gltf, GltfMesh, GltfNode},
    prelude::*,
    render::{
        Render, RenderApp,
        render_resource::{CachedPipeline, CachedPipelineState, PipelineCache},
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::Relaxed},
};

/// Every size of letters in the game, bold and plain. A new size is a new texture, so there are few.
pub const BOLD: [f32; 5] = [34.0, 25.0, 21.0, 18.0, 15.0];
pub const PLAIN: [f32; 3] = [19.0, 17.0, 15.0];
const LETTERS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789\
    \u{e1}\u{e0}\u{e2}\u{e3}\u{e7}\u{e9}\u{ea}\u{ed}\u{f3}\u{f4}\u{f5}\u{fa}\u{fc}\u{f1}\u{c1}\u{c0}\u{c9}\u{ca}\u{cd}\u{d3}\u{da}\u{d1}\
    .,:;!?\u{bf}\u{a1}'\u{2019}\"\u{ab}\u{bb}()-+/%\u{b7}\u{203a}\u{20ac}\u{2026}";
/// Letters for one picture. Each picture with new letters sends their whole texture to the card again, so they come in
/// few portions.
const FEW: usize = 128;
/// Pictures in which the small things stay before the eye. Shaders are prepared beside the game and need a while.
const STAY: u32 = 90;

/// Pieces of coloured paper, made once.
#[derive(Resource)]
pub struct Paper(pub [Handle<Mesh>; 4]);

#[derive(Component)]
struct Small;

#[derive(Component)]
struct Letters;

#[derive(Resource, Default)]
struct Done {
    pictures: u32,
    letters: usize,
}

/// How many shaders there are and how many of them are ready, in one number that changes while they are
/// prepared. Some that the engine asks for are never ready, so nobody can wait for all.
#[derive(Resource, Clone, Default)]
pub struct Shaders(Arc<AtomicUsize>);

impl Shaders {
    /// Whether nothing has happened to them since the last time, which is told by the number kept here.
    pub fn rest(&self, last: &mut usize) -> bool {
        let now = self.0.load(Relaxed);
        std::mem::replace(last, now) == now
    }
}

/// The mist has lifted. Before that no picture counts as late.
#[derive(Resource)]
pub struct Lifted;

/// Mist over the world until all of it is there, so that nobody sees a town without houses.
#[derive(Component)]
struct Mist {
    /// Seconds in which nothing was missing and nothing changed.
    calm: f32,
    shaders: usize,
    /// Seconds since the start.
    age: f32,
    left: f32,
}

/// The colour of the grey sky.
const GREY: Color = Color::srgb(0.70, 0.71, 0.72);
/// A phone prepares a shader in less time than this.
const CALM: f32 = 0.35;
/// It lifts then even if something never arrives.
const LONGEST: f32 = 8.0;

pub struct WarmPlugin;

impl Plugin for WarmPlugin {
    fn build(&self, app: &mut App) {
        let shaders = Shaders::default();
        app.insert_resource(shaders.clone())
            .init_resource::<Done>()
            .add_systems(Startup, (paper, cover))
            .add_systems(Update, lift)
            .add_systems(Update, (show.run_if(resource_added::<Built>), write));
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            let count = |all: Res<Shaders>, cache: Res<PipelineCache>| {
                let ready = |p: &&CachedPipeline| matches!(p.state, CachedPipelineState::Ok(_));
                all.0.store(cache.pipelines().count() * 1000 + cache.pipelines().filter(ready).count(), Relaxed);
            };
            render.insert_resource(shaders).add_systems(Render, count);
        }
    }
}

fn paper(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    use crate::ui::{CORAL, PAPER, SEA, SUN};
    commands.insert_resource(Paper([CORAL, SUN, SEA, PAPER].map(|c| {
        let c = c.to_linear();
        let mesh = Cuboid::new(0.055, 0.008, 0.035).mesh().build();
        let count = mesh.count_vertices();
        meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[c.red, c.green, c.blue, 1.0]; count]))
    })));
}

fn cover(mut commands: Commands) {
    let hidden = Node { position_type: PositionType::Absolute, ..default() };
    commands.spawn((Letters, hidden, Visibility::Hidden, Text::default(), TextFont::default(), Pickable::IGNORE));
    commands.spawn((
        Mist { calm: 0.0, shaders: 0, age: 0.0, left: 1.0 },
        BackgroundColor(GREY),
        // Over the world and under every word.
        GlobalZIndex(i32::MIN + 1),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        Pickable::IGNORE,
    ));
}

fn lift(
    mut commands: Commands,
    time: Res<Time>,
    shaders: Res<Shaders>,
    built: Option<Res<Built>>,
    paints: Option<Res<Paints>>,
    all: Res<Assets<Paint>>,
    server: Res<AssetServer>,
    letters: Query<(), With<Letters>>,
    mut mist: Query<(Entity, &mut Mist, &mut BackgroundColor)>,
) {
    let Ok((e, mut m, mut colour)) = mist.single_mut() else { return };
    m.age += time.delta_secs();
    let light = paints.and_then(|p| {
        let place = all.get(&p.place)?;
        Some([&place.light, &place.lamps].into_iter().flatten().all(|h| server.is_loaded(h)))
    });
    let there = built.is_some() && letters.is_empty() && light == Some(true);
    let same = shaders.rest(&mut m.shaders);
    if m.left == 1.0 {
        eprintln!(
            "MIST {:.2} built {} letters {} light {light:?} shaders {}",
            m.age,
            built.is_some(),
            letters.is_empty(),
            m.shaders
        );
    }
    m.calm = if there && same { m.calm + time.delta_secs().min(0.1) } else { 0.0 };
    if m.calm < CALM && m.age < LONGEST && m.left == 1.0 {
        return;
    }
    // Long pictures while it lifts must not make it jump.
    m.left -= time.delta_secs().min(0.05) * 1.6;
    if m.left <= 0.0 {
        commands.insert_resource(Lifted);
        commands.entity(e).despawn();
    } else {
        colour.0 = GREY.with_alpha(m.left * m.left * (3.0 - 2.0 * m.left));
    }
}

/// One of everything that comes later, before the eye.
fn show(
    mut commands: Commands,
    eye: Query<Entity, With<Eye>>,
    paper: Res<Paper>,
    paints: Res<Paints>,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    meshes: Res<Assets<GltfMesh>>,
) {
    let Ok(eye) = eye.single() else { return };
    let at = Transform::from_xyz(0.0, 0.0, -3.0).with_scale(Vec3::splat(0.001));
    commands.entity(eye).with_children(|p| {
        p.spawn((Small, Mesh3d(paper.0[0].clone()), MeshMaterial3d(paints.alive.clone()), at));
        let bottle = gltfs.get(&models.props).and_then(|g| g.named_nodes.get("bottle")).and_then(|h| nodes.get(h));
        if let Some(b) = bottle {
            p.spawn((Small, at, Visibility::default()))
                .with_children(|c| tree(c, b, Kind::Alive, &paints, &nodes, &meshes));
        }
    });
    // The water in the large button of a round is drawn in a way of its own.
    let water = LinearGradient::to_top(vec![ColorStop::percent(GREY, 50.0), ColorStop::percent(GREY, 50.0)]);
    let dot = Node { position_type: PositionType::Absolute, width: px(1), height: px(1), ..default() };
    commands.spawn((Small, BackgroundGradient(vec![water.into()]), dot, GlobalZIndex(i32::MIN + 1), Pickable::IGNORE));
}

/// Which letters come at a step, in which size, and whether they are bold.
fn portion(step: usize) -> Option<(String, f32, bool)> {
    let each = LETTERS.chars().count().div_ceil(FEW);
    let bold = step / each < BOLD.len();
    let size = *BOLD.iter().chain(&PLAIN).nth(step / each)?;
    Some((LETTERS.chars().skip(step % each * FEW).take(FEW).collect(), size, bold))
}

fn write(
    mut commands: Commands,
    mut done: ResMut<Done>,
    fonts: Res<Fonts>,
    server: Res<AssetServer>,
    small: Query<Entity, With<Small>>,
    letters: Query<Entity, With<Letters>>,
) {
    if !small.is_empty() {
        done.pictures += 1;
        if done.pictures == STAY {
            small.iter().for_each(|e| commands.entity(e).despawn());
        }
    }
    let Ok(e) = letters.single() else { return };
    if !server.is_loaded(&fonts.bold) || !server.is_loaded(&fonts.text) {
        return;
    }
    match portion(done.letters) {
        Some((text, size, bold)) => {
            commands.entity(e).insert(label(text, if bold { &fonts.bold } else { &fonts.text }, size, INK));
            done.letters += 1;
        }
        None => commands.entity(e).despawn(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_is_drawn_in_every_size() {
        let all: Vec<_> = (0..).map_while(portion).collect();
        for size in BOLD.iter().chain(&PLAIN) {
            let text: String = all.iter().filter(|(_, s, _)| s == size).map(|(t, ..)| t.as_str()).collect();
            assert!(LETTERS.chars().all(|c| text.contains(c)), "{size}");
        }
        assert!(all.len() < 12, "{} pictures", all.len());
    }

    #[test]
    fn the_course_needs_no_other_letters() {
        use falatide_core::{Lang, content::a1};
        for w in a1().words() {
            for l in Lang::ALL {
                let odd: String = w.text().get(l).chars().filter(|c| *c != ' ' && !LETTERS.contains(*c)).collect();
                assert!(odd.is_empty(), "{} {odd}", w.id);
            }
        }
    }
}
