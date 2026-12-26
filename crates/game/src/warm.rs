// SPDX-License-Identifier: Apache-2.0
//! What is drawn for the first time costs a phone up to four pictures: a shader to prepare, letters to draw. So
//! all of it is shown once behind the title page, too small to see, and a little in each picture.

use crate::{
    camera::Eye,
    paint::Paints,
    stage::{Built, Kind, Models, tree},
    ui::{Fonts, INK, label},
};
use bevy::{
    gltf::{Gltf, GltfMesh, GltfNode},
    prelude::*,
};

/// Every size of letters in the game, bold and plain. A new size is a new texture, so there are few.
pub const BOLD: [f32; 5] = [34.0, 25.0, 21.0, 18.0, 15.0];
pub const PLAIN: [f32; 3] = [19.0, 17.0, 15.0];
const LETTERS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789\
    \u{e1}\u{e0}\u{e2}\u{e3}\u{e7}\u{e9}\u{ea}\u{ed}\u{f3}\u{f4}\u{f5}\u{fa}\u{fc}\u{f1}\u{c1}\u{c0}\u{c9}\u{ca}\u{cd}\u{d3}\u{da}\u{d1}\
    .,:;!?\u{bf}\u{a1}'\u{2019}\"\u{ab}\u{bb}()-+/%\u{b7}\u{203a}\u{20ac}\u{2026}";
/// Letters for one picture.
const FEW: usize = 6;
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

pub struct WarmPlugin;

impl Plugin for WarmPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Done>()
            .add_systems(Startup, paper)
            .add_systems(Update, (show.run_if(resource_added::<Built>), write.run_if(resource_exists::<Built>)));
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
        let bottle = gltfs.get(&models.parts).and_then(|g| g.named_nodes.get("bottle")).and_then(|h| nodes.get(h));
        if let Some(b) = bottle {
            p.spawn((Small, at, Visibility::default()))
                .with_children(|c| tree(c, b, Kind::Alive, &paints, &nodes, &meshes));
        }
    });
    let hidden = Node { position_type: PositionType::Absolute, ..default() };
    commands.spawn((Letters, hidden, Visibility::Hidden, Text::default(), TextFont::default(), Pickable::IGNORE));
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
    small: Query<Entity, With<Small>>,
    letters: Query<Entity, With<Letters>>,
) {
    done.pictures = done.pictures.saturating_add(1);
    if done.pictures == STAY {
        small.iter().for_each(|e| commands.entity(e).despawn());
    }
    let Ok(e) = letters.single() else { return };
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
        assert!(all.len() < 200, "{} pictures", all.len());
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
