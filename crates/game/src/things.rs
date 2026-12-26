// SPDX-License-Identifier: Apache-2.0
//! The things that words stand for: one file for each chapter, taken when a round needs it. They have
//! weight: they fly in an arc, land with a sound, and give way a little.

use crate::{
    frame::{Met, OfTask, Scene},
    paint::{Paint, Paints},
    stage::{Here, Kind, Local, Models, Shadow, chapter, spring, tree},
    ui::{CORAL, PAPER, SEA, SUN},
    voice::Effect,
};
use bevy::{
    ecs::system::SystemParam,
    gltf::{Gltf, GltfMesh, GltfNode},
    prelude::*,
};
use falatide_core::content::a1;
use std::collections::HashMap;

#[derive(Resource, Default)]
pub struct Things {
    /// By chapter from 1.
    files: HashMap<usize, Handle<Gltf>>,
    /// Tray, stones, cards and what else the exercises need.
    pieces: Handle<Gltf>,
}

/// The chapter of a word, from 1.
fn file(id: &str) -> Option<usize> {
    let unit = a1().units.iter().find(|u| u.words.iter().any(|w| w.id == id))?;
    Some(chapter(&unit.id) + 1)
}

impl Things {
    /// Holds the files with these words, and no others.
    pub fn fetch<'a>(&mut self, server: &AssetServer, words: impl IntoIterator<Item = &'a str>) {
        let all: Vec<usize> = words.into_iter().filter_map(file).collect();
        self.files.retain(|n, _| all.contains(n));
        for n in all {
            self.files.entry(n).or_insert_with(|| server.load(format!("models/things-{n}.glb")));
        }
    }

    pub fn ready(&self, server: &AssetServer) -> bool {
        self.files
            .values()
            .chain([&self.pieces])
            .all(|h| server.is_loaded_with_dependencies(h) || server.load_state(h).is_failed())
    }
}

/// Simple shapes for what has no model.
#[derive(Resource)]
pub struct Blocks {
    boxes: [Handle<Mesh>; 4],
    tray: Handle<Mesh>,
    card: Handle<Mesh>,
    plank: Handle<Mesh>,
    bell: Handle<Mesh>,
}

/// A mesh in one colour, as our material wants it.
pub fn painted(mesh: impl Into<Mesh>, colour: Color) -> Mesh {
    let mesh = mesh.into();
    let (c, count) = (colour.to_linear(), mesh.count_vertices());
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[c.red, c.green, c.blue, 1.0]; count])
        .with_removed_attribute(Mesh::ATTRIBUTE_UV_0)
}

impl FromWorld for Blocks {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mut add = |x: f32, y: f32, z: f32, colour: Color| {
            let mesh = Cuboid::new(x, y, z).mesh().build().translated_by(Vec3::Y * y / 2.0);
            meshes.add(painted(mesh, colour))
        };
        let wood = Color::srgb(0.66, 0.44, 0.25);
        Blocks {
            boxes: [CORAL, SUN, SEA, Color::srgb(0.48, 0.24, 0.43)].map(|c| add(0.24, 0.24, 0.24, c)),
            tray: add(0.72, 0.035, 0.46, wood),
            card: add(0.30, 0.02, 0.20, PAPER),
            plank: add(0.62, 0.04, 0.20, wood),
            bell: {
                // Half a ball on a plate, with a button to press.
                let mut whole = painted(Sphere::new(0.085).mesh().uv(20, 12).translated_by(Vec3::Y * 0.014), SUN);
                let plate = Cylinder::new(0.10, 0.018).mesh().resolution(20).build().translated_by(Vec3::Y * 0.009);
                let button = Sphere::new(0.018).mesh().uv(10, 6).translated_by(Vec3::Y * 0.104);
                for part in [painted(plate, wood), painted(button, PAPER)] {
                    if let Err(e) = whole.merge(&part) {
                        warn!("the bell is not whole: {e}");
                    }
                }
                meshes.add(whole)
            },
        }
    }
}

/// Everything needed to put a thing into the world.
#[derive(SystemParam)]
pub struct Toys<'w> {
    things: Res<'w, Things>,
    models: Res<'w, Models>,
    gltfs: Res<'w, Assets<Gltf>>,
    nodes: Res<'w, Assets<GltfNode>>,
    meshes: Res<'w, Assets<GltfMesh>>,
    paints: Res<'w, Paints>,
    blocks: Res<'w, Blocks>,
    shadow: Res<'w, Shadow>,
}

impl Toys<'_> {
    fn node(&self, file: Option<&Handle<Gltf>>, name: &str) -> Option<&GltfNode> {
        self.nodes.get(self.gltfs.get(file?)?.named_nodes.get(name)?)
    }

    /// The thing that a word stands for. It goes with the place.
    pub fn word<'a>(&self, commands: &'a mut Commands, id: &str, at: Transform) -> EntityCommands<'a> {
        let node = file(id).and_then(|n| self.node(self.things.files.get(&n), id));
        self.put(commands, node, id, at)
    }

    /// Something that the exercises need, such as `tray` or `card`.
    pub fn piece<'a>(&self, commands: &'a mut Commands, name: &str, at: Transform) -> EntityCommands<'a> {
        let node = self.node(Some(&self.things.pieces), name).or_else(|| self.node(Some(&self.models.props), name));
        self.put(commands, node, name, at)
    }

    /// Many copies of a piece as one mesh, which is drawn at once.
    pub fn joined(&self, all: &Assets<Mesh>, name: &str, at: impl Iterator<Item = Transform>) -> Option<Mesh> {
        let own = || {
            let node = self.node(Some(&self.things.pieces), name)?;
            all.get(&self.meshes.get(node.mesh.as_ref()?)?.primitives.first()?.mesh)
        };
        let one = own().or_else(|| all.get(&self.blocks.plank))?;
        let mut copies = at.map(|t| one.clone().transformed_by(t));
        let mut whole = copies.next()?;
        for copy in copies {
            if let Err(e) = whole.merge(&copy) {
                warn!("{name} is not whole: {e}");
            }
        }
        Some(whole)
    }

    /// The paint of what is in play.
    pub fn paint(&self) -> Handle<Paint> {
        self.paints.alive.clone()
    }

    /// The soft shadow of a thing, to be put below it.
    pub fn shadow(&self) -> impl Bundle + use<> {
        self.shadow.under(0.40, 0.34)
    }

    fn put<'a>(
        &self,
        commands: &'a mut Commands,
        node: Option<&GltfNode>,
        name: &str,
        at: Transform,
    ) -> EntityCommands<'a> {
        let mut e = commands.spawn((Local, Name::new(name.to_string()), at, Visibility::default()));
        if let Some(node) = node {
            e.with_children(|c| tree(c, node, Kind::Alive, &self.paints, &self.nodes, &self.meshes));
        } else {
            let b = &self.blocks;
            let mesh = match name {
                "tray" => &b.tray,
                "card" => &b.card,
                "plank" => &b.plank,
                "bell" => &b.bell,
                _ => &b.boxes[name.bytes().map(usize::from).sum::<usize>() % b.boxes.len()],
            };
            e.with_child((Mesh3d(mesh.clone()), MeshMaterial3d(self.paints.alive.clone())));
        }
        e
    }
}

/// On its way in an arc, to stay there or to disappear.
#[derive(Component, Clone, Copy, Debug)]
pub struct Flies {
    pub from: Transform,
    pub to: Transform,
    pub wait: f32,
    pub long: f32,
    /// How high the arc is.
    pub high: f32,
    /// Whole turns on the way.
    pub turns: f32,
    /// Is taken away at the end.
    pub gone: bool,
    /// Seconds on the way.
    pub t: f32,
}

impl Flies {
    pub fn new(from: Transform, to: Transform) -> Self {
        Flies { from, to, wait: 0.0, long: 0.5, high: 0.45, turns: 0.0, gone: false, t: 0.0 }
    }

    /// Pops up a little above its place and falls on it. From higher up it would pass before the faces behind.
    pub fn down(to: Transform, wait: f32) -> Self {
        let from = to.with_translation(to.translation + Vec3::Y * 0.22).with_scale(to.scale * 0.05);
        Flies { wait, long: 0.34, high: 0.0, ..Flies::new(from, to) }
    }

    /// Too small to be seen while it waits.
    fn waits(&self) -> Option<Transform> {
        (self.wait > 0.0).then_some(Transform { scale: Vec3::splat(0.001), ..self.from })
    }

    fn at(&self) -> Transform {
        let k = (self.t / self.long).clamp(0.0, 1.0);
        // What falls gets faster.
        let k = if self.high > 0.0 { k * k * (3.0 - 2.0 * k) } else { k * k };
        let mut out = Transform {
            translation: self.from.translation.lerp(self.to.translation, k),
            rotation: self.from.rotation.slerp(self.to.rotation, k),
            scale: self.from.scale.lerp(self.to.scale, k),
        };
        out.translation.y += (k * std::f32::consts::PI).sin() * self.high;
        out.rotation *= Quat::from_rotation_y(k * self.turns * std::f32::consts::TAU);
        out
    }
}

/// Gives way under its own weight, or under a finger, and comes back.
#[derive(Component, Clone, Copy, Debug)]
pub struct Bounce {
    pub scale: Vec3,
    pub strength: f32,
    t: f32,
}

impl Bounce {
    pub fn new(scale: Vec3, strength: f32) -> Self {
        Bounce { scale, strength, t: 0.0 }
    }

    fn at(&self) -> Vec3 {
        let k = 1.0 - spring(self.t.min(1.0));
        self.scale * (Vec3::ONE + Vec3::new(0.5, -1.0, 0.5) * k * self.strength)
    }
}

pub struct ThingsPlugin;

impl Plugin for ThingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Things>()
            .init_resource::<Blocks>()
            .add_systems(Startup, |server: Res<AssetServer>, mut all: ResMut<Things>| {
                all.pieces = server.load("models/pieces.glb");
            })
            .add_observer(met)
            .add_observer(set_out)
            .add_systems(Update, (fly, bounce, turn).chain());
    }
}

/// Goes round slowly, to be seen from all sides.
#[derive(Component)]
struct Turns;

/// A new word that stands for a thing comes with it, beside the one who says it.
fn met(on: On<Met>, mut commands: Commands, here: Res<Here>, toys: Toys) {
    if !on.0.drawn {
        return;
    }
    let at = here.show();
    let to = Transform::from_translation(at).with_scale(Vec3::splat(1.35));
    let from = to.with_translation(at - Vec3::Y * 0.3).with_scale(Vec3::splat(0.01));
    let flight = Flies { wait: 0.35, long: 0.3, high: 0.3, ..Flies::new(from, to) };
    toys.word(&mut commands, &on.0.id, from).insert((OfTask, Turns, flight));
}

fn turn(time: Res<Time>, mut all: Query<&mut Transform, With<Turns>>) {
    all.iter_mut().for_each(|mut t| t.rotate_y(time.delta_secs() * 1.1));
}

/// Whatever flies is at its start from the first picture on, or it would flash once where it ends.
fn set_out(on: On<Insert<Flies>>, mut all: Query<(&Flies, &mut Transform)>) {
    if let Ok((f, mut place)) = all.get_mut(on.event_target()) {
        *place = f.waits().unwrap_or(f.from);
    }
}

fn fly(
    mut commands: Commands,
    time: Res<Time>,
    scene: Res<State<Scene>>,
    mut effects: MessageWriter<Effect>,
    mut all: Query<(Entity, &mut Flies, &mut Transform)>,
) {
    for (e, mut f, mut place) in &mut all {
        if let Some(hidden) = f.waits() {
            f.wait -= time.delta_secs();
            place.set_if_neq(hidden);
            continue;
        }
        f.t += time.delta_secs();
        *place = f.at();
        if f.t < f.long {
            continue;
        }
        if f.gone {
            commands.entity(e).despawn();
            continue;
        }
        *place = f.to;
        commands.entity(e).remove::<Flies>().insert(Bounce::new(f.to.scale, 0.30));
        if *scene.get() == Scene::Round {
            effects.write(Effect::Land);
        }
    }
}

fn bounce(
    mut commands: Commands,
    time: Res<Time>,
    mut all: Query<(Entity, &mut Bounce, &mut Transform), Without<Flies>>,
) {
    for (e, mut b, mut place) in &mut all {
        b.t += time.delta_secs() * 2.2;
        place.scale = b.at();
        if b.t >= 1.0 {
            place.scale = b.scale;
            commands.entity(e).remove::<Bounce>();
        }
    }
}

/// Whether the package has the things of the course. Without them only the bottles can be played.
pub fn are_there() -> bool {
    if cfg!(test) {
        // The rules of a round are the same without a picture.
        return true;
    }
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| {
        const FILE: &str = "models/things-1.glb";
        #[cfg(target_os = "android")]
        {
            let name = std::ffi::CString::new(FILE).unwrap_or_default();
            bevy::android::ANDROID_APP.get().is_some_and(|app| app.asset_manager().open(&name).is_some())
        }
        #[cfg(not(target_os = "android"))]
        std::path::Path::new(&crate::assets()).join(FILE).is_file()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_seen_at_its_end_before_it_has_flown() {
        let mut world = World::new();
        world.add_observer(set_out);
        let to = Transform::from_xyz(1.0, 2.0, 3.0);
        for wait in [0.0, 0.5] {
            let e = world.spawn((to, Flies::down(to, wait))).id();
            let at = world.get::<Transform>(e).unwrap();
            assert!(at.translation.y > 2.1 && (wait == 0.0 || at.scale.x < 0.01), "{at:?}");
        }
    }

    #[test]
    fn what_flies_arrives_where_it_should() {
        let to = Transform::from_xyz(1.0, 0.0, 2.0);
        let mut f = Flies { turns: 1.0, ..Flies::new(Transform::default(), to) };
        assert_eq!(f.at().translation, Vec3::ZERO);
        f.t = f.long / 2.0;
        assert!(f.at().translation.y > 0.4);
        f.t = f.long;
        assert!((f.at().translation - to.translation).length() < 1e-4);
        let mut down = Flies::down(to, 0.2);
        down.t = down.long / 2.0;
        assert!((0.12..0.22).contains(&down.at().translation.y), "slow at first");
    }

    #[test]
    fn a_landing_flattens_and_comes_back() {
        let mut b = Bounce::new(Vec3::ONE, 0.3);
        assert!(b.at().y < 0.75 && b.at().x > 1.1);
        b.t = 1.0;
        assert_eq!(b.at(), Vec3::ONE);
    }
}
