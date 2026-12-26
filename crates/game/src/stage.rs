// SPDX-License-Identifier: Apache-2.0
//! Puts the models of a place into the world and gives them our own material.

use crate::{
    camera::{Eye, PHONE},
    paint::{self, Colour, Glass, Paint, Paints, Shade, Sky, Water},
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    gltf::{Gltf, GltfMaterialName},
    prelude::*,
    world_serialization::WorldAssetRoot,
};

/// Where the crab sits.
const NIPPER: Vec3 = Vec3::new(0.7, 0.535, -0.13);

/// Which material the parts of a model get.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Place,
    Thing,
    Alive,
}

/// Something that comes back when the colour does: at what share, and how far it has come.
#[derive(Component, Clone, Copy, Debug)]
pub struct Returns {
    pub at: f32,
    pub grown: f32,
}

/// Small movements that never stop.
#[derive(Component, Clone, Copy, Debug)]
pub enum Sways {
    /// Rocks on the water: height, turn, pace.
    Float(f32, f32, f32),
    /// Swings in the wind around its own Z.
    Wind(f32, f32),
}

#[derive(Component, Clone, Copy)]
pub struct Rest(pub Transform);

/// Models of the place, held so that they stay.
#[derive(Resource)]
pub struct Models {
    pub place: Handle<Gltf>,
    pub parts: Handle<Gltf>,
    pub person: Handle<Gltf>,
}

/// Everything is there and the place is built.
#[derive(Resource)]
pub struct Built;

#[derive(Component)]
struct Dome;

pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(Update, (build.run_if(not(resource_exists::<Built>)), dress, grow, sway))
            .add_systems(PostUpdate, follow.before(TransformSystems::Propagate));
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut paints: ResMut<Assets<Paint>>,
    mut waters: ResMut<Assets<Water>>,
    mut skies: ResMut<Assets<Sky>>,
    mut glasses: ResMut<Assets<Glass>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let all = paint::make(&server, &mut paints, &mut waters, &mut skies, &mut glasses, "harbour");
    let dome = Sphere::new(60.0).mesh().uv(24, 12);
    commands.spawn((
        Dome,
        Mesh3d(meshes.add(dome.with_inverted_winding().unwrap_or_else(|_| Sphere::new(60.0).mesh().build()))),
        MeshMaterial3d(all.sky.clone()),
        NoFrustumCulling,
        Transform::default(),
    ));
    commands.insert_resource(all);
    commands.insert_resource(Models {
        place: server.load("models/harbour.glb"),
        parts: server.load("models/harbour-parts.glb"),
        person: server.load(model("lia")),
    });
}

/// The file of a person. Computers take the finer one when it is there.
fn model(name: &str) -> String {
    let fine = format!("models/{name}-fine.glb");
    if !PHONE && std::path::Path::new(&crate::assets()).join(&fine).is_file() {
        return fine;
    }
    format!("models/{name}.glb")
}

/// When a part comes back, and how it moves.
fn habit(name: &str) -> (Option<f32>, Option<Sways>) {
    let part = name.split(['-', '.']).next().unwrap_or(name);
    match part {
        "boat" => (None, Some(Sways::Float(0.030, 0.035, 0.8))),
        "crab" => (None, Some(Sways::Float(0.006, 0.05, 2.2))),
        "buoy" => (None, Some(Sways::Float(0.045, 0.12, 1.3))),
        "sign" => (Some(0.25), Some(Sways::Wind(0.05, 1.1))),
        "awning" => (Some(0.35), None),
        "flag" => (Some(0.45), Some(Sways::Wind(0.10, 2.3))),
        "laundry" => (Some(0.55), Some(Sways::Wind(0.06, 1.7))),
        "bunting" => (Some(0.70), Some(Sways::Wind(0.03, 1.4))),
        "gull" | "gulls" => (Some(0.60), Some(Sways::Float(0.10, 0.10, 0.7))),
        "smoke" => (Some(0.80), Some(Sways::Float(0.05, 0.05, 0.5))),
        _ => (None, None),
    }
}

fn build(
    mut commands: Commands,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<bevy::gltf::GltfNode>>,
    meshes: Res<Assets<bevy::gltf::GltfMesh>>,
    paints: Res<Paints>,
    server: Res<AssetServer>,
    mut shapes: ResMut<Assets<Mesh>>,
    mut shades: ResMut<Assets<Shade>>,
) {
    let ready = |h: &Handle<Gltf>| server.is_loaded_with_dependencies(h);
    if !ready(&models.place) || !ready(&models.parts) || !ready(&models.person) {
        return;
    }
    let (Some(place), Some(parts)) = (gltfs.get(&models.place), gltfs.get(&models.parts)) else { return };
    let mut put = |name: &str, node: &bevy::gltf::GltfNode, kind: Kind| {
        let mut e =
            commands.spawn((Name::new(name.to_string()), node.transform, Rest(node.transform), Visibility::default()));
        let (back, sways) = habit(name);
        if kind == Kind::Thing {
            back.map(|at| e.insert(Returns { at, grown: 0.0 }));
            sways.map(|s| e.insert(s));
        }
        // Things that only serve as patterns are taken from the file when they are needed.
        if kind == Kind::Thing && ["bottle", "crate", "shell"].iter().any(|n| name.starts_with(n)) {
            e.despawn();
            return;
        }
        e.with_children(|c| tree(c, node, kind, &paints, &nodes, &meshes));
    };
    for (name, h) in &place.named_nodes {
        if let Some(n) = nodes.get(h).filter(|n| n.mesh.is_some()) {
            put(name, n, Kind::Place);
        }
    }
    let children: Vec<_> =
        parts.nodes.iter().filter_map(|h| nodes.get(h)).flat_map(|n| n.children.iter().map(Handle::id)).collect();
    for (name, h) in parts.named_nodes.iter().filter(|(_, h)| !children.contains(&h.id())) {
        if let Some(n) = nodes.get(h) {
            put(name, n, Kind::Thing);
        }
    }
    // Longer towards the right and the back, away from the sun.
    let sheet = shapes.add(Plane3d::default().mesh().size(1.0, 1.0).build());
    let dark = shades.add(Shade { look: Vec4::splat(0.75) });
    for (at, wide, deep) in [(crate::person::PLACE, 0.62, 0.46), (NIPPER, 0.86, 0.50)] {
        commands.spawn((
            Mesh3d(sheet.clone()),
            MeshMaterial3d(dark.clone()),
            Transform::from_translation(at + Vec3::new(0.05, 0.022, -0.03)).with_scale(Vec3::new(wide, 1.0, deep)),
        ));
    }
    commands.insert_resource(Built);
}

/// The meshes of a node and of everything below it.
pub fn tree(
    c: &mut ChildSpawnerCommands,
    node: &bevy::gltf::GltfNode,
    kind: Kind,
    paints: &Paints,
    nodes: &Assets<bevy::gltf::GltfNode>,
    meshes: &Assets<bevy::gltf::GltfMesh>,
) {
    for p in node.mesh.as_ref().and_then(|m| meshes.get(m)).into_iter().flat_map(|m| &m.primitives) {
        let mut e = c.spawn(Mesh3d(p.mesh.clone()));
        match kind {
            _ if node.name.starts_with("water") => e.insert(MeshMaterial3d(paints.water.clone())),
            _ if node.name.starts_with("bottle-glass") => e.insert(MeshMaterial3d(paints.glass.clone())),
            Kind::Place => e.insert(MeshMaterial3d(paints.place.clone())),
            Kind::Thing => e.insert(MeshMaterial3d(paints.things.clone())),
            Kind::Alive => e.insert(MeshMaterial3d(paints.alive.clone())),
        };
    }
    for n in node.children.iter().filter_map(|h| nodes.get(h)) {
        c.spawn((n.transform, Visibility::default())).with_children(|c| tree(c, n, kind, paints, nodes, meshes));
    }
}

/// People come as whole scenes with bones. Their parts get our material as they arrive.
fn dress(mut commands: Commands, paints: Option<Res<Paints>>, new: Query<Entity, Added<GltfMaterialName>>) {
    let Some(paints) = paints else { return };
    for e in &new {
        commands
            .entity(e)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((MeshMaterial3d(paints.alive.clone()), NoFrustumCulling));
    }
}

pub fn person(models: &Models, gltfs: &Assets<Gltf>) -> Option<WorldAssetRoot> {
    gltfs.get(&models.person)?.default_scene.clone().map(WorldAssetRoot)
}

/// Things spring back into place once the colour has come far enough.
fn grow(time: Res<Time>, colour: Res<Colour>, mut all: Query<(&mut Returns, &mut Transform, &mut Visibility, &Rest)>) {
    let share = colour.share();
    for (mut r, mut place, mut seen, rest) in &mut all {
        let want = if share >= r.at { 1.0 } else { 0.0 };
        if r.grown == want && r.grown > 0.0 {
            continue;
        }
        r.grown = if want > 0.0 { (r.grown + time.delta_secs() * 1.6).min(1.0) } else { 0.0 };
        let see = if r.grown > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
        seen.set_if_neq(see);
        place.scale = rest.0.scale * spring(r.grown).max(0.001);
    }
}

/// From 0 to 1 with a little too much on the way.
pub fn spring(t: f32) -> f32 {
    if t >= 1.0 { 1.0 } else { 1.0 - (-6.5 * t).exp() * (t * 11.0).cos() * (1.0 - t) }
}

fn sway(time: Res<Time>, mut all: Query<(&Sways, &Rest, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (s, rest, mut place) in &mut all {
        // Neighbours do not move together.
        let own = rest.0.translation.x * 2.1 + rest.0.translation.z;
        match *s {
            Sways::Float(up, turn, pace) => {
                place.translation.y = rest.0.translation.y + (t * pace + own).sin() * up;
                place.rotation = rest.0.rotation
                    * Quat::from_rotation_z((t * pace * 0.83 + own).sin() * turn)
                    * Quat::from_rotation_x((t * pace * 0.61 + own * 1.7).cos() * turn * 0.6);
            }
            Sways::Wind(turn, pace) => {
                let gust = (t * pace + own).sin() + (t * pace * 2.3 + own).sin() * 0.35;
                place.rotation = rest.0.rotation * Quat::from_rotation_x(gust * turn);
            }
        }
    }
}

fn follow(eye: Query<&Transform, (With<Eye>, Without<Dome>)>, mut dome: Query<&mut Transform, With<Dome>>) {
    if let (Ok(eye), Ok(mut dome)) = (eye.single(), dome.single_mut()) {
        dome.translation = eye.translation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spring_starts_at_nothing_and_ends_in_place() {
        assert!(spring(0.0).abs() < 1e-6 && spring(1.0) == 1.0);
        let most = (0..100).map(|i| spring(i as f32 / 100.0)).fold(0.0, f32::max);
        assert!((1.02..1.4).contains(&most), "{most}");
    }
}
