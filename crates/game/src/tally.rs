// SPDX-License-Identifier: Apache-2.0
//! What a picture costs, in numbers that are the same on every machine: with `--pace` it prints for each scene
//! and exercise how many meshes, triangles, bones and nodes are drawn, and what changes from picture to picture.

use crate::{
    args::Args,
    frame::{Exercise, Scene},
};
use bevy::{
    camera::visibility::ViewVisibility,
    mesh::{morph::MorphWeights, skinning::SkinnedMesh},
    pbr::MeshMaterial3d,
    prelude::*,
};

use crate::paint::{Glass, Shade};

/// Sums over the pictures of one scene or exercise.
#[derive(Default)]
struct Sums {
    at: Option<(Scene, Exercise)>,
    pictures: f32,
    meshes: f32,
    different: f32,
    triangles: f32,
    clear: f32,
    skinned: f32,
    faces: f32,
    nodes: f32,
    laid_out: f32,
    texts: f32,
    moved: f32,
    most: (usize, usize),
}

pub struct TallyPlugin;

impl Plugin for TallyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, count.run_if(|args: Res<Args>| args.pace));
    }
}

fn count(
    scene: Res<State<Scene>>,
    exercise: Res<State<Exercise>>,
    meshes: Res<Assets<Mesh>>,
    seen: Query<(&Mesh3d, &ViewVisibility, Has<SkinnedMesh>)>,
    clear: Query<&ViewVisibility, Or<(With<MeshMaterial3d<Glass>>, With<MeshMaterial3d<Shade>>)>>,
    faces: Query<(), Changed<MorphWeights>>,
    nodes: Query<&InheritedVisibility, With<Node>>,
    laid_out: Query<(), Or<(Changed<Node>, Changed<Text>, Changed<TextFont>)>>,
    texts: Query<(), Changed<Text>>,
    moved: Query<(), Changed<GlobalTransform>>,
    mut sums: Local<Sums>,
) {
    let at = (*scene.get(), *exercise.get());
    let s = &mut *sums;
    if s.at != Some(at) || s.pictures >= 600.0 {
        if let Some(at) = s.at.filter(|_| s.pictures > 20.0) {
            let each = |v: f32| v / s.pictures;
            info!(
                "tally {at:?}: {:.0} meshes ({:.0} different, {:.0} see-through, {:.1} skinned), {:.1} thousand \
                 triangles, at most {} and {:.1}; {:.0} nodes, each picture lays out {:.2}, writes {:.2} texts, moves \
                 {:.0} places and {:.1} faces; {:.0} pictures",
                each(s.meshes),
                each(s.different),
                each(s.clear),
                each(s.skinned),
                each(s.triangles) / 1000.0,
                s.most.0,
                s.most.1 as f32 / 1000.0,
                each(s.nodes),
                each(s.laid_out),
                each(s.texts),
                each(s.moved),
                each(s.faces),
                s.pictures
            );
        }
        *s = Sums { at: Some(at), ..default() };
    }
    let (mut n, mut triangles, mut skinned) = (0, 0, 0);
    let mut different = Vec::new();
    for (mesh, _, bones) in seen.iter().filter(|m| m.1.get()) {
        n += 1;
        skinned += usize::from(bones);
        different.push(mesh.id());
        let corners = meshes.get(mesh).and_then(|m| m.indices().map(|i| i.len()));
        triangles += corners.unwrap_or(0) / 3;
    }
    different.sort_unstable();
    different.dedup();
    s.pictures += 1.0;
    s.meshes += n as f32;
    s.different += different.len() as f32;
    s.triangles += triangles as f32;
    s.skinned += skinned as f32;
    s.clear += clear.iter().filter(|v| v.get()).count() as f32;
    s.faces += faces.iter().count() as f32;
    s.nodes += nodes.iter().filter(|v| v.get()).count() as f32;
    s.laid_out += laid_out.iter().count() as f32;
    s.texts += texts.iter().count() as f32;
    s.moved += moved.iter().count() as f32;
    s.most = (s.most.0.max(n), s.most.1.max(triangles));
}
