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
    platform::collections::HashMap,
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
    /// How many triangles a mesh has, noted when it comes: later only the graphics card may know it.
    known: HashMap<AssetId<Mesh>, usize>,
    /// What was in the picture with the most meshes: names, how often, and thousands of triangles.
    list: Vec<(String, usize, usize)>,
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
    (meshes, mut news): (Res<Assets<Mesh>>, MessageReader<AssetEvent<Mesh>>),
    seen: Query<(Entity, &Mesh3d, &ViewVisibility, Has<SkinnedMesh>)>,
    (names, parents): (Query<&Name>, Query<&ChildOf>),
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
    for e in news.read() {
        match e {
            AssetEvent::Added { id } | AssetEvent::Modified { id } => {
                if let Some(Ok(corners)) = meshes.get(*id).map(|m| m.try_indices()) {
                    s.known.insert(*id, corners.len() / 3);
                }
            }
            AssetEvent::Removed { id } => _ = s.known.remove(id),
            _ => {}
        }
    }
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
            let mut all = std::mem::take(&mut s.list);
            all.sort_by_key(|l| std::cmp::Reverse((l.1.max(4), l.2)));
            let all: Vec<_> = all.iter().map(|(name, n, t)| format!("{name} {n}/{t}")).collect();
            info!("most {at:?}: {}", all.join(", "));
        }
        *s = Sums { at: Some(at), known: std::mem::take(&mut s.known), ..default() };
    }
    let (mut n, mut triangles, mut skinned) = (0, 0, 0);
    let mut different = Vec::new();
    for (_, mesh, _, bones) in seen.iter().filter(|m| m.2.get()) {
        n += 1;
        skinned += usize::from(bones);
        different.push(mesh.id());
        triangles += s.known.get(&mesh.id()).copied().unwrap_or(0);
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
    if n > s.most.0 {
        s.list.clear();
        for (e, mesh, ..) in seen.iter().filter(|m| m.2.get()) {
            let own = std::iter::once(e).chain(parents.iter_ancestors(e)).find_map(|e| names.get(e).ok());
            let name = own.map_or("nameless", |n| n.as_str());
            let count = s.known.get(&mesh.id()).copied().unwrap_or(0);
            match s.list.iter_mut().find(|l| l.0 == name) {
                Some(l) => (l.1, l.2) = (l.1 + 1, l.2 + count),
                None => s.list.push((name.to_string(), 1, count)),
            }
        }
    }
    s.most = (s.most.0.max(n), s.most.1.max(triangles));
}
