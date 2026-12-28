// SPDX-License-Identifier: Apache-2.0
//! The places of the town. One is there at a time: its models get our own material, and empty nodes in
//! them say where people stand, where things lie and where the eye looks from.

use crate::{
    args::Args,
    book::Book,
    camera::{Eye, Gaze, InTheWay, PHONE, Shot},
    frame::Scene,
    moves::{self, Oval, Rocking},
    paint::{self, Colour, Glass, Paint, Paints, Shade, Sky, Water},
    person::{Cast, Person, tall},
    pieces::{self, Begins},
    small,
    table::{NUNO, STEEP},
    things::Things,
    warm::{Calm, Shaders},
    way::opens_in,
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    gltf::{Gltf, GltfMaterialName, GltfMesh, GltfNode},
    prelude::*,
    window::PrimaryWindow,
};
use falatide_core::content::{Who, a1};
use std::{collections::HashMap, f32::consts::PI, sync::OnceLock};

/// One for every three units, in the order of the course.
pub const PLACES: [&str; 8] = ["harbour", "cafe", "market", "house", "station", "school", "townhall", "island"];

/// The place where a unit happens, by its number in [`PLACES`].
pub fn chapter(unit: &str) -> usize {
    // Asked in every picture, so the course is not searched for it.
    static ALL: OnceLock<HashMap<&str, usize>> = OnceLock::new();
    let all = ALL.get_or_init(|| a1().units.iter().enumerate().map(|(n, u)| (u.id.as_str(), n)).collect());
    (all.get(unit).copied().unwrap_or(0) / 3).min(PLACES.len() - 1)
}

/// Who is at home in a place. Lia comes along to all of them.
pub fn host(place: &str) -> Who {
    match place {
        "cafe" => Who::Bruno,
        "market" => Who::Teo,
        "house" => Who::Rosa,
        "station" => Who::Nuno,
        "school" => Who::Teo,
        "townhall" | "island" => Who::Marta,
        _ => Who::Lia,
    }
}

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
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum Sways {
    /// Rocks on the water: height, turn, pace.
    Float(f32, f32, f32),
    /// Swings in the wind around its own Z.
    Wind(f32, f32),
    /// Goes round, in turns for each second.
    Turn(f32),
    /// An arm that waves, about once a second, and rests in between.
    Wave(f32),
    /// The hand for the seconds of a clock: sixty steps to the round.
    Ticks,
    /// Flames: taller and lower, leaning a little.
    Flickers,
    /// Up and down the street on rails, with a stop at both ends.
    Rides,
    /// Round and round, on the water or in the air.
    Rounds(Oval),
    /// Leans to one side and the other, where it lies.
    Rocks(Rocking),
    /// Stands in the wind and leans to both sides: turn, pace.
    Leans(f32, f32),
    /// Breathes in its sleep.
    Breathes,
    /// A bird that pecks now and then, or a head in the grass that looks up, and how it is turned from +Z.
    Pecks(f32),
    LooksUp(f32),
    /// To and fro on the sea far away: metres to each side, and seconds.
    Glides(f32, f32),
    /// Water that falls all around: seconds for a turn.
    Runs(f32),
}

/// Smoke, water, flames: not there before its piece is won.
#[derive(Component)]
struct Airy;

#[derive(Component, Clone, Copy)]
pub struct Rest(pub Transform);

/// Belongs to the place and goes with it.
#[derive(Component)]
pub struct Local;

/// The crab. She is in every place when she is needed.
#[derive(Component)]
pub struct Nipper;

/// The bell of a counter that has one.
#[derive(Component)]
pub struct Bell;

/// Models of the place, held so that they stay.
#[derive(Resource)]
pub struct Models {
    pub place: Handle<Gltf>,
    pub parts: Handle<Gltf>,
    /// The bottle and the crab, which are not only at the harbour.
    pub props: Handle<Gltf>,
}

/// The first place is built.
#[derive(Resource)]
pub struct Built;

/// Where the player is, and where things are there.
#[derive(Resource, Clone, Debug)]
pub struct Here {
    /// The place that was asked for.
    pub place: &'static str,
    /// The one that is seen: the harbour stands in for a place whose files are missing.
    pub shown: &'static str,
    /// People stand behind the table, where they see what is done there. In a talk they stand beside it.
    pub behind: bool,
    /// Somebody who talks to the player. Behind a high counter they stand on something, or only a hat is seen.
    pub alone: Option<Who>,
    marks: HashMap<String, Transform>,
    shots: HashMap<String, [Shot; 2]>,
}

impl Here {
    pub fn at(place: &'static str) -> Self {
        let mut here =
            Here { place, shown: place, behind: true, alone: None, marks: HashMap::new(), shots: HashMap::new() };
        if place == "harbour" {
            here.harbour();
        }
        here
    }

    /// Rosa's house with the marks of its file, which tests do not have.
    #[cfg(test)]
    pub fn house() -> Self {
        let mut here = Here::at("house");
        for (name, at) in [
            ("spot-a", [-0.38, 0.03, 0.36]),
            ("spot-b", [0.52, 0.03, 0.32]),
            ("slot-1", [-0.63, 0.64, 0.97]),
            ("slot-2", [-0.21, 0.64, 0.97]),
            ("slot-3", [0.21, 0.64, 0.97]),
            ("slot-4", [0.63, 0.64, 0.97]),
            ("slot-5", [-0.63, 0.64, 1.39]),
            ("slot-6", [-0.21, 0.64, 1.39]),
            ("slot-7", [0.21, 0.64, 1.39]),
            ("slot-8", [0.63, 0.64, 1.39]),
            ("tray", [0.0, 0.64, 1.85]),
            ("find-1", [-0.95, 0.61, -2.38]),
            ("find-2", [0.08, 0.15, -1.4]),
            ("find-3", [1.62, 0.96, -2.7]),
            ("find-4", [-1.05, 2.98, -1.55]),
            ("find-5", [0.3, 2.485, -1.2]),
            ("find-6", [0.15, 4.62, -1.7]),
            ("find-7", [-0.9, 0.645, 1.4]),
            ("find-8", [-1.15, 0.16, -0.95]),
            ("find-9", [1.55, 0.14, -1.0]),
            ("find-10", [-0.75, 0.03, 2.75]),
        ] {
            here.marks.insert(name.into(), Transform::from_translation(at.into()).with_scale(Vec3::ZERO));
        }
        let wide = [
            Shot::new(Vec3::new(0.0, 2.9, -0.6), 11.9, 0.05, 0.10),
            Shot::new(Vec3::new(0.0, 2.7, -0.6), 12.0, 0.05, 0.10),
        ];
        here.shots.insert("wide".into(), wide);
        here
    }

    /// Its files carry no marks, so they are here.
    fn harbour(&mut self) {
        let at = |x: f32, y: f32, z: f32, turn: f32| {
            Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(turn + PI)).with_scale(Vec3::ZERO)
        };
        let mut mark = |name: &str, at: Transform| _ = self.marks.insert(name.into(), at);
        mark("spot-a", at(-0.45, 0.535, -0.36, 0.14));
        mark("spot-b", at(0.42, 0.535, -0.62, -0.20));
        mark("nipper", at(0.7, 0.535, -0.13, 0.0));
        for i in 0..8 {
            let (across, back) = ((i % 4) as f32 - 1.5, 1 - i / 4);
            mark(&format!("slot-{}", i + 1), at(across * 0.42, RAFT, 1.62 - back as f32 * 0.42, 0.0));
        }
        mark("tray", at(0.0, RAFT, 2.10, 0.0));
        let finds = [
            (2.30, 0.51, -1.40),
            (0.60, 0.51, -2.20),
            (1.90, 0.54, -0.20),
            (-0.75, 0.535, -1.75),
            (1.75, 0.515, -2.00),
            (0.10, 0.50, -1.20),
            (-0.10, 0.505, -0.80),
            (0.52, RAFT, 1.42),
            (0.0, RAFT, 1.80),
            (0.0, RAFT, 1.15),
        ];
        for (i, (x, y, z)) in finds.into_iter().enumerate() {
            mark(&format!("find-{}", i + 1), at(x, y, z, 0.0));
        }
        let mut shot = |name: &str, tall: Shot, wide: Shot| _ = self.shots.insert(name.into(), [tall, wide]);
        shot(
            "title",
            Shot::new(Vec3::new(0.0, 2.05, -0.6), 10.5, 0.05, 0.14),
            Shot::new(Vec3::new(-0.9, 1.35, -0.6), 9.2, 0.10, 0.12),
        );
        shot(
            "wide",
            Shot::new(Vec3::new(0.0, 0.62, 0.35), 5.4, 0.0, 0.34),
            Shot::new(Vec3::new(0.0, 0.70, 0.45), 6.4, 0.0, 0.34),
        );
        shot(
            "talk",
            Shot::new(Vec3::new(0.0, 0.55, -0.2), 4.6, 0.0, 0.20),
            Shot::new(Vec3::new(0.3, 0.85, -0.2), 4.6, 0.0, 0.16),
        );
        shot(
            "table",
            Shot::new(Vec3::new(0.0, 0.42, 0.95), 4.7, 0.0, 0.46),
            Shot::new(Vec3::new(0.0, 0.55, 0.95), 5.4, 0.0, 0.42),
        );
        shot(
            "end",
            Shot::new(Vec3::new(0.0, 1.6, -0.6), 9.8, -0.08, 0.12),
            Shot::new(Vec3::new(0.2, 1.45, -0.6), 10.0, -0.08, 0.10),
        );
    }

    pub fn mark(&self, name: &str) -> Option<Transform> {
        self.marks.get(name).copied()
    }

    /// How high a crate somebody needs, so that the table and what lies on it leave the face free.
    pub fn crate_for(&self, second: bool, who: Who) -> f32 {
        if !self.behind || self.has_water() {
            return 0.0;
        }
        // Boards are the highest. From a low eye they cover more of who stands behind them.
        const BOARD: f32 = 0.72;
        let at = self.spot(second).translation;
        // The flattest view of all that are used, see `table::shot`. What is in the upper half of the picture is seen
        // less steeply than its middle.
        let flat = self.steepest().unwrap_or(if host(self.place) == Who::Nuno { NUNO } else { STEEP[1] });
        let down = (flat - 0.27).max(0.0).tan() * (self.slot(0).z - at.z);
        let chin = tall(who) - if who == Who::Bruno { 0.66 } else { 0.56 };
        let lift = self.slot(0).y + (BOARD - down).max(0.44) - (at.y + chin);
        if lift > 0.05 { lift } else { 0.0 }
    }

    /// Where the feet of somebody are.
    pub fn stand(&self, second: bool, who: Who) -> Transform {
        let at = self.spot(second);
        at.with_translation(at.translation + Vec3::Y * self.crate_for(second, who))
    }

    /// The hands of somebody at a spot, held out to the player.
    pub fn hands(&self, second: bool, who: Who) -> Vec3 {
        let at = self.stand(second, who);
        at.translation + at.rotation * Vec3::new(0.0, tall(who) * 0.29, 0.40)
    }

    /// Where a new thing is shown: beside Lia, on the side where nobody else stands.
    pub fn show(&self) -> Vec3 {
        let second = host(self.place) != Who::Lia;
        let home = self.stand(second, Who::Lia).translation;
        let away = if second { (home.x - self.spot(!second).translation.x).signum() } else { 1.0 };
        home + Vec3::new(away * 0.44, tall(Who::Lia) * 0.60, 0.40)
    }

    /// How people are seen when they talk: near, with their heads and hands, and with what they show. A camera hole takes
    /// `top` of the screen.
    pub fn talk(&self, people: &[(bool, Who)], shown: Option<Vec3>, shape: f32, top: f32) -> [Shot; 2] {
        let shot = self.shot("talk")[usize::from(shape > 1.2)];
        if people.len() < 2 {
            return [shot; 2];
        }
        let parts = people.iter().flat_map(|(second, who)| {
            let at = self.stand(*second, *who).translation;
            [(-0.36, 1.0), (0.36, 1.0), (0.0, 0.35)].map(|(x, y)| at + Vec3::new(x, tall(*who) * y, 0.0))
        });
        let thing = shown.into_iter().flat_map(|p| [p - Vec3::X * 0.24, p + Vec3::X * 0.24]);
        [shot.fit(&parts.chain(thing).collect::<Vec<_>>(), shape, top); 2]
    }

    /// Where a person stands: the first or the second. People look along their own Z, marks against it.
    pub fn spot(&self, second: bool) -> Transform {
        let at = |second| self.mark(if second { "spot-b" } else { "spot-a" }).unwrap_or_default();
        let own = at(second);
        if self.behind && !self.has_water() {
            let (from, to) = (self.slot(0), self.slot(3));
            let is_behind = |p: Vec3| p.z < from.z - 0.25 && (from.x - 0.2..to.x + 0.2).contains(&p.x);
            if !is_behind(own.translation) {
                let first = at(false).translation;
                let middle = (from.x + to.x) / 2.0;
                let place = if is_behind(first) {
                    // Beside the one who is there already.
                    first + Vec3::new(if first.x > middle - 0.1 { -0.76 } else { 0.76 }, 0.0, 0.0)
                } else {
                    Vec3::new(middle + if second { -0.42 } else { 0.40 }, own.translation.y, from.z - 0.62)
                };
                return Transform::from_translation(place);
            }
        }
        let mut own = own.with_rotation(own.rotation * Quat::from_rotation_y(PI)).with_scale(Vec3::ONE);
        if let (false, false, Some(who)) = (second, self.behind, self.alone) {
            let counter = self.tray();
            let ahead = counter.z > own.translation.z + 0.3 && (counter.x - own.translation.x).abs() < 0.6;
            // The top behind the one where the tray stands may be higher still.
            let top = counter.y.max(self.slot(0).y);
            let shown = if top > 0.9 { 0.58 } else { 0.5 };
            let least = if ahead { top + 0.10 - tall(who) * (1.0 - shown) } else { f32::MIN };
            own.translation.y = own.translation.y.max(least);
        }
        own
    }

    /// Where the colour of a place comes from, always the same, so that what was won stays where it is.
    pub fn heart(&self) -> Vec3 {
        self.mark("spot-a").unwrap_or_default().translation + Vec3::Y * 0.6
    }

    /// Places on the table, from 0. There are eight.
    pub fn slot(&self, i: usize) -> Vec3 {
        let own = self.mark(&format!("slot-{}", i + 1)).map(|m| m.translation);
        let across = Vec3::new((i % 4) as f32 * 0.42 - 0.63, 0.8, if i < 4 { 0.8 } else { 1.18 });
        own.unwrap_or_else(|| self.mark("spot-a").unwrap_or_default().translation + across)
    }

    pub fn tray(&self) -> Vec3 {
        self.mark("tray").map_or_else(|| self.slot(5) + Vec3::Z * 0.4, |m| m.translation)
    }

    /// Spots all over the place, and how much larger than life things are there. 0 leaves that open.
    pub fn finds(&self) -> Vec<(Vec3, f32)> {
        (1..=10).filter_map(|i| self.mark(&format!("find-{i}"))).map(|m| (m.translation, m.scale.x)).collect()
    }

    /// Where the eye looks from, on an upright and on a wide screen.
    pub fn shot(&self, name: &str) -> [Shot; 2] {
        let other = || self.shots.get(if name == "table" { "talk" } else { "wide" });
        self.shots.get(name).or_else(other).copied().unwrap_or([Shot::new(Vec3::Y, 7.0, 0.0, 0.2); 2])
    }

    /// How steeply the eye may look down on the table where an awning or a ceiling hangs over it.
    pub fn steepest(&self) -> Option<f32> {
        match self.shown {
            "cafe" => Some(0.42),
            "townhall" => Some(0.30),
            "house" => Some(0.45),
            _ => None,
        }
    }

    /// Bottles need water to float in.
    pub fn has_water(&self) -> bool {
        self.shown == "harbour"
    }

    /// Takes the marks from the empty nodes of a file.
    fn read(&mut self, name: &str, node: &GltfNode) {
        let own: serde_json::Value =
            node.extras.as_ref().and_then(|e| serde_json::from_str(&e.value).ok()).unwrap_or_default();
        if let Some(name) = name.strip_prefix("shot-") {
            let get = |k: &str, or: f32| own.get(k).and_then(|v| v.as_f64()).map_or(or, |v| v as f32);
            let shot = Shot::new(node.transform.translation, get("away", 6.0), get("yaw", 0.0), get("pitch", 0.2));
            let (name, wide) =
                name.strip_suffix("-wide").filter(|n| !n.is_empty()).map_or((name, false), |n| (n, true));
            let both = self.shots.entry(name.into()).or_insert([shot; 2]);
            both[usize::from(wide)] = shot;
        } else if ["spot-", "slot-", "find-", "tray"].iter().any(|m| name.starts_with(m)) {
            // How large things are there, where the light and the way to it ask for more than their own size.
            let size = own.get("size").and_then(|v| v.as_f64()).map_or(0.0, |v| v as f32 / 0.30);
            self.marks.insert(name.into(), node.transform.with_scale(Vec3::splat(size)));
        }
    }
}

/// How high things lie on the raft, which is the table of the harbour.
pub const RAFT: f32 = 0.17;

/// A way to another place, and what comes after it.
#[derive(Resource, Debug)]
pub struct Trip {
    leg: Leg,
    then: Option<Scene>,
    to: &'static str,
    /// Seconds in this part of the way.
    t: f32,
    covered: bool,
    /// Files are missing, and the harbour stands in.
    stand_in: bool,
    /// Where people stand there, see [`Here::behind`].
    pub behind: bool,
    /// Only this person is there, and not the ones who are at home.
    pub alone: Option<Who>,
    calm: Calm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leg {
    Stay,
    /// The curtain comes up.
    Cover,
    /// Files arrive.
    Fetch,
    /// Everything is there, and the graphics card gets it.
    Settle,
    Uncover,
}

const COVER: f32 = 0.62;
const UNCOVER: f32 = 0.75;

impl Trip {
    fn new(to: &'static str) -> Self {
        Trip {
            leg: Leg::Fetch,
            then: None,
            to,
            t: 0.0,
            covered: false,
            stand_in: false,
            behind: true,
            alone: None,
            calm: Calm::default(),
        }
    }

    /// Goes to a place, and then to a scene. There is no curtain where the player already is.
    pub fn go(&mut self, here: &Here, place: &'static str, then: Scene) {
        if self.leg != Leg::Stay {
            return;
        }
        let covered = here.place != place;
        let leg = if covered { Leg::Cover } else { Leg::Fetch };
        *self = Trip { leg, then: Some(then), covered, ..Trip::new(place) };
    }

    /// Opens the curtain when nothing is on its way to the graphics card any more and everybody stands there.
    fn settle(&mut self, seconds: f32, there: bool, shaders: &Shaders) -> bool {
        let opens = self.calm.after(seconds, there, shaders);
        if opens {
            (self.leg, self.t) = (Leg::Uncover, 0.0);
        }
        opens
    }

    pub fn busy(&self) -> bool {
        self.leg != Leg::Stay
    }

    /// How far the curtain is up, 0 to 1, and from there to 2 as it goes on over the top.
    pub fn curtain(&self) -> f32 {
        let ease = |k: f32| k * k * (3.0 - 2.0 * k);
        match self.leg {
            Leg::Cover => ease((self.t / COVER).min(1.0)),
            Leg::Fetch | Leg::Settle if self.covered => 1.0,
            Leg::Uncover => 1.0 + ease((self.t / UNCOVER).min(1.0)),
            _ => 0.0,
        }
    }
}

#[derive(Component)]
struct Dome;

#[derive(Component)]
struct Buoy;

/// The controls of a round are where the buoy swims on a wide screen.
fn make_room(
    scene: Res<State<Scene>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut all: Query<&mut Visibility, With<Buoy>>,
) {
    let wide = windows.iter().any(|w| crate::labels::aside(w.size()).is_some());
    let hides = wide && *scene.get() == Scene::Round;
    for mut seen in &mut all {
        seen.set_if_neq(if hides { Visibility::Hidden } else { Visibility::Inherited });
    }
}

pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(Update, (travel, grow, (sway.run_if(resource_exists::<Here>), rise).chain(), make_room))
            // Whoever comes is dressed before the first picture, or they would be black in it.
            .add_systems(PostUpdate, (dress, follow.before(TransformSystems::Propagate)));
    }
}

/// The round of a gull or a sail. Measured on the models: where its front is, and on which side no roof is in the way.
pub fn oval(name: &str) -> Option<Oval> {
    const GULL: Oval = Oval { front: 0.85, long: 1.6, wide: 1.6, rise: 0.7, seconds: -11.0, lean: 0.22 };
    match name {
        "gull-1" => Some(GULL),
        "gull-2" => Some(Oval { front: -0.70, seconds: 12.5, ..GULL }),
        // Before the beach. Farther to the right the huts would hide it from the look at the open sea.
        "sail" => Some(Oval { front: -1.23, long: 2.2, wide: 1.2, rise: 0.0, seconds: -40.0, lean: 0.0 }),
        _ => None,
    }
}

/// The place that is seen first.
pub fn first(args: &Args, book: &Book) -> &'static str {
    let asked = args.place.as_deref().and_then(|p| PLACES.into_iter().find(|q| *q == p));
    asked.unwrap_or_else(|| opens_in(book))
}

fn load(
    mut commands: Commands,
    book: Res<Book>,
    server: Res<AssetServer>,
    args: Res<Args>,
    mut paints: ResMut<Assets<Paint>>,
    mut waters: ResMut<Assets<Water>>,
    mut skies: ResMut<Assets<Sky>>,
    mut glasses: ResMut<Assets<Glass>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let place = first(&args, &book);
    let all = paint::make(&server, &mut paints, &mut waters, &mut skies, &mut glasses, place);
    let dome = Sphere::new(60.0).mesh().uv(24, 12);
    commands.spawn((
        Dome,
        Mesh3d(meshes.add(dome.with_inverted_winding().unwrap_or_else(|_| Sphere::new(60.0).mesh().build()))),
        MeshMaterial3d(all.sky.clone()),
        NoFrustumCulling,
        Transform::default(),
    ));
    commands.insert_resource(all);
    commands.insert_resource(models(&server, place));
    commands.insert_resource(Here::at(place));
    commands.insert_resource(Trip::new(place));
}

fn models(server: &AssetServer, place: &str) -> Models {
    Models {
        place: small::model(server, format!("models/{place}.glb")),
        parts: small::model(server, format!("models/{place}-parts.glb")),
        props: small::model(server, "models/harbour-parts.glb".into()),
    }
}

/// When a part comes back, and how it moves: the name, the share of colour, the way.
type Habit = (&'static str, &'static str, Option<f32>, &'static str);
/// From the text files of the places.
const HABITS: &[Habit] = include!(concat!(env!("OUT_DIR"), "/habits.rs"));

/// Where an animal looks: its mesh is made with its turn, so the model does not say. From the scripts of the places.
fn turned(place: &str) -> f32 {
    match place {
        "station" => 0.9,
        "townhall" => -0.8,
        // The fifth sheep of the island.
        _ => -0.6,
    }
}

fn habit(place: &str, name: &str) -> (Option<f32>, Option<Sways>) {
    let part = name.split(['-', '.']).next().unwrap_or(name);
    if name == "fire-wood" {
        return (None, None);
    }
    let own = |n: &str| HABITS.iter().find(|h| h.0 == place && h.1 == n);
    if let Some((_, _, at, way)) = own(name).or_else(|| own(part)) {
        let sways = match *way {
            "float" => Some(Sways::Float(0.030, 0.05, 1.0)),
            "wind" => Some(Sways::Wind(0.06, 1.6)),
            "turn" => Some(Sways::Turn(0.08)),
            // A cloth that is held on one side.
            "cloth" => Some(Sways::Wind(0.035, 1.3)),
            "leans" => Some(Sways::Leans(0.11, 1.5)),
            "breathes" => Some(Sways::Breathes),
            "pecks" => Some(Sways::Pecks(turned(place))),
            "looks-up" => Some(Sways::LooksUp(turned(place))),
            _ => None,
        };
        return (at.filter(|a| *a > 0.0), sways);
    }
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
        "clock" => (None, Some(Sways::Ticks)),
        "fire" => (None, Some(Sways::Flickers)),
        "smoke" => (Some(0.80), Some(Sways::Float(0.05, 0.05, 0.5))),
        _ => (None, None),
    }
}

/// The way from place to place without files: for tests of the whole game.
#[cfg(test)]
pub fn without_models(app: &mut App) {
    let place = first(app.world().resource::<Args>(), app.world().resource::<Book>());
    app.insert_resource(Trip::new(place)).insert_resource(Here::at(place));
    app.add_systems(
        Update,
        (|time: Res<Time>, mut trip: ResMut<Trip>, mut here: ResMut<Here>, mut next: ResMut<NextState<Scene>>| {
            trip.t += time.delta_secs();
            match trip.leg {
                Leg::Cover if trip.t >= COVER => {
                    *here = Here::at(trip.to);
                    (here.behind, here.alone) = (trip.behind, trip.alone);
                    trip.then.take().into_iter().for_each(|s| next.set(s));
                    (trip.leg, trip.t) = (Leg::Uncover, 0.0);
                }
                Leg::Fetch => {
                    trip.leg = Leg::Stay;
                    trip.then.take().into_iter().for_each(|s| next.set(s));
                }
                Leg::Uncover if trip.t >= UNCOVER => trip.leg = Leg::Stay,
                _ => {}
            }
        })
        // As it can be in the game: the round begins in the picture in which the way ends.
        .before(crate::frame::run),
    );
}

fn travel(
    mut commands: Commands,
    time: Res<Time>,
    server: Res<AssetServer>,
    mut trip: ResMut<Trip>,
    mut here: ResMut<Here>,
    mut models: ResMut<Models>,
    paints: Res<Paints>,
    mut all: ResMut<Assets<Paint>>,
    mut next: ResMut<NextState<Scene>>,
    built: Option<Res<Built>>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    meshes: Res<Assets<GltfMesh>>,
    old: Query<Entity, With<Local>>,
    (mut cast, people): (ResMut<Cast>, Query<&Person>),
    (things, shaders, shadow, mut shapes): (Res<Things>, Res<Shaders>, Res<Shadow>, ResMut<Assets<Mesh>>),
) {
    if trip.leg == Leg::Stay {
        return;
    }
    trip.t += time.delta_secs();
    let leg = trip.leg;
    match leg {
        Leg::Cover if trip.t >= COVER => {
            old.iter().for_each(|e| commands.entity(e).despawn());
            paint::light(&server, &mut all, &paints, trip.to);
            *models = self::models(&server, trip.to);
            cast.clear();
            (trip.leg, trip.t) = (Leg::Fetch, 0.0);
        }
        Leg::Fetch => {
            let failed = |h: &Handle<Gltf>| server.load_state(h).is_failed();
            if failed(&models.place) || failed(&models.parts) {
                warn!("the place {} is not there, the harbour stands in for it", trip.to);
                paint::light(&server, &mut all, &paints, "harbour");
                *models = self::models(&server, "harbour");
                trip.stand_in = true;
                return;
            }
            let ready = |h: &Handle<Gltf>| server.is_loaded_with_dependencies(h);
            let there = ready(&models.place) && ready(&models.parts) && ready(&models.props);
            let new = built.is_none() || trip.covered;
            if !there || !cast.ready(&server) || !things.ready(&server) || new && !paint::lit(&server, &all, &paints) {
                return;
            }
            if new {
                *here = Here::at(if trip.stand_in { "harbour" } else { trip.to });
                (here.place, here.behind, here.alone) = (trip.to, trip.behind, trip.alone);
                build(&mut commands, &mut here, &models, &paints, &gltfs, &nodes, &meshes, (&shadow, &mut shapes));
                cast.stand(&server, trip.to);
                trip.alone.into_iter().for_each(|who| cast.ask(who, None));
                (trip.leg, trip.t) = (Leg::Settle, 0.0);
            } else {
                trip.leg = Leg::Stay;
                trip.then.take().into_iter().for_each(|s| next.set(s));
            }
        }
        // At the start the mist waits for it, because there is no curtain.
        Leg::Settle if built.is_none() => {
            commands.insert_resource(Built);
            trip.then.take().into_iter().for_each(|s| next.set(s));
            (trip.leg, trip.t) = (Leg::Stay, 0.0);
        }
        Leg::Settle => {
            if trip.settle(time.delta_secs(), cast.has_come(people.iter(), &server), &shaders) {
                trip.then.take().into_iter().for_each(|s| next.set(s));
            }
        }
        Leg::Uncover if trip.t >= UNCOVER => trip.leg = Leg::Stay,
        _ => {}
    }
}

/// Parts without a shade in the baked light, because they come back or move: how wide and deep their shade is, and
/// how far below their origin it lies.
const SHADED: [(&str, f32, f32, f32); 5] = [
    ("sheep", 0.62, 0.42, 0.0),
    ("boat", 2.1, 1.0, -0.03),
    ("parasol", 1.7, 1.5, 2.1),
    ("parcel-walker", 0.50, 0.42, 0.0),
    ("crab", 0.86, 0.50, 0.0),
];

fn build(
    commands: &mut Commands,
    here: &mut Here,
    models: &Models,
    paints: &Paints,
    gltfs: &Assets<Gltf>,
    nodes: &Assets<GltfNode>,
    meshes: &Assets<GltfMesh>,
    (shadow, shapes): (&Shadow, &mut Assets<Mesh>),
) {
    let (Some(place), Some(parts)) = (gltfs.get(&models.place), gltfs.get(&models.parts)) else { return };
    let numbered = !pieces::of(here.shown).is_empty();
    // Shades of what stands still, all on one sheet.
    let mut still = Vec::new();
    let mut put = |name: &str, node: &GltfNode, kind: Kind| {
        // Things that only serve as patterns are taken from the file when they are needed.
        if kind == Kind::Thing && ["bottle", "crate", "shell"].iter().any(|n| name.starts_with(n)) {
            return;
        }
        let mut e = commands.spawn((
            Local,
            Name::new(name.to_string()),
            node.transform,
            Rest(node.transform),
            Visibility::default(),
        ));
        let (back, sways) = habit(here.shown, name);
        let begins = Begins::find(here.shown, name, node.transform);
        // A boat may be taken away for a while.
        let mut stays = begins.is_none() && numbered && name != "boat";
        if let Some(begins) = begins {
            let sways = match name {
                "tram" => Some(Sways::Rides),
                "spray" => Some(Sways::Runs(8.0)),
                // Three boats in one, so they cannot go about.
                "sail" if here.shown != "harbour" => Some(Sways::Glides(1.5, 40.0)),
                "boat" | "sheep-8" if here.shown == "island" => Some(Sways::Rocks(moves::ASHORE)),
                _ => oval(name).map(Sways::Rounds).or(sways),
            };
            // The shade on the ground does not lean.
            stays = matches!(sways, Some(Sways::Rocks(_)));
            // It is there from the start, grey and still. Only what is made of air and light comes with its colour.
            e.insert(begins);
            sways.map(|s| e.insert(s));
            if ["smoke", "spray", "fire", "sun"].contains(&name.split('-').next().unwrap_or(name)) {
                e.insert((Airy, Visibility::Hidden));
            }
        } else if numbered {
            // The colour of its piece is all that comes.
        } else if kind == Kind::Thing {
            back.map(|at| e.insert(Returns { at, grown: 0.0 }));
            sways.map(|s| e.insert(s));
        }
        match name {
            "crab" => _ = e.insert(Nipper),
            "bell" => _ = e.insert(Bell),
            "buoy" => _ = e.insert(Buoy),
            "parasol" => _ = e.insert(InTheWay(1.5)),
            _ => {}
        }
        e.with_children(|c| tree(c, node, kind, paints, nodes, meshes));
        if kind == Kind::Thing
            // The water of the harbour has the shade of its boat already.
            && !(name == "boat" && here.has_water())
            && let Some((_, wide, deep, below)) = SHADED.iter().find(|s| name.starts_with(s.0))
        {
            if stays {
                still.push(node.transform.mul_transform(Shadow::spot(*wide, *deep, -below)));
            } else {
                e.with_child(shadow.at(*wide, *deep, -below));
            }
        }
    };
    let mut marks = Vec::new();
    for (name, h) in &place.named_nodes {
        if let Some(n) = nodes.get(h).filter(|n| n.mesh.is_some()) {
            put(name, n, Kind::Place);
        }
    }
    let children: Vec<_> =
        parts.nodes.iter().filter_map(|h| nodes.get(h)).flat_map(|n| n.children.iter().map(Handle::id)).collect();
    for (name, h) in parts.named_nodes.iter().filter(|(_, h)| !children.contains(&h.id())) {
        match nodes.get(h) {
            Some(n) if n.mesh.is_none() && n.children.is_empty() => marks.push((name.clone(), n)),
            Some(n) => put(name, n, Kind::Thing),
            None => {}
        }
    }
    for (name, n) in marks {
        // Where several things are one mesh, the model tells the place and the size of each shade.
        if name.starts_with("shade-") {
            still.push(n.transform.mul_transform(Shadow::spot(1.0, 1.0, 0.0)));
        } else {
            here.read(&name, n);
        }
    }
    if !still.is_empty() {
        let (sheet, middle) = sheet(&still);
        commands.spawn((
            Local,
            Name::new("shades"),
            Mesh3d(shapes.add(sheet)),
            MeshMaterial3d(shadow.1.clone()),
            Transform::from_translation(middle),
        ));
    }
}

/// The soft shadow under something of a width and depth, a child of what stands there.
#[derive(Resource)]
pub struct Shadow(Handle<Mesh>, Handle<Shade>);

impl FromWorld for Shadow {
    fn from_world(world: &mut World) -> Self {
        let sheet = Plane3d::default().mesh().size(1.0, 1.0).build();
        let mesh = world.resource_mut::<Assets<Mesh>>().add(sheet);
        Shadow(mesh, world.resource_mut::<Assets<Shade>>().add(Shade { look: Vec4::splat(0.75) }))
    }
}

impl Shadow {
    /// Longer towards the right and the back, away from the sun.
    pub fn under(&self, wide: f32, deep: f32) -> impl Bundle + use<> {
        self.at(wide, deep, 0.0)
    }

    /// The same above or below the feet.
    pub fn at(&self, wide: f32, deep: f32, up: f32) -> impl Bundle + use<> {
        (Mesh3d(self.0.clone()), MeshMaterial3d(self.1.clone()), Self::spot(wide, deep, up))
    }

    fn spot(wide: f32, deep: f32, up: f32) -> Transform {
        Transform::from_xyz(wide * 0.08, up + 0.012, -deep * 0.07).with_scale(Vec3::new(wide, 1.0, deep))
    }
}

/// One mesh for many shades, and where its middle is: what can be seen through is sorted by that.
fn sheet(all: &[Transform]) -> (Mesh, Vec3) {
    let middle = all.iter().map(|t| t.translation).sum::<Vec3>() / all.len().max(1) as f32;
    let one = Plane3d::default().mesh().size(1.0, 1.0).build();
    let mut whole: Option<Mesh> = None;
    for t in all {
        let piece = one.clone().transformed_by(t.with_translation(t.translation - middle));
        match &mut whole {
            None => whole = Some(piece),
            // They are all of the same kind.
            Some(w) => _ = w.merge(&piece),
        }
    }
    (whole.unwrap_or(one), middle)
}

/// The meshes of a node and of everything below it.
pub fn tree(
    c: &mut ChildSpawnerCommands,
    node: &GltfNode,
    kind: Kind,
    paints: &Paints,
    nodes: &Assets<GltfNode>,
    meshes: &Assets<GltfMesh>,
) {
    for p in node.mesh.as_ref().and_then(|m| meshes.get(m)).into_iter().flat_map(|m| &m.primitives) {
        let mut e = c.spawn(Mesh3d(p.mesh.clone()));
        match kind {
            // Only the sea: a glass of water has a name like that too.
            Kind::Place if node.name.starts_with("water") => e.insert(MeshMaterial3d(paints.water.clone())),
            _ if node.name.starts_with("bottle-glass") => e.insert(MeshMaterial3d(paints.glass.clone())),
            Kind::Place => e.insert(MeshMaterial3d(paints.place.clone())),
            Kind::Thing => e.insert(MeshMaterial3d(paints.things.clone())),
            Kind::Alive => e.insert(MeshMaterial3d(paints.alive.clone())),
        };
    }
    for n in node.children.iter().filter_map(|h| nodes.get(h)) {
        let mut e = c.spawn((n.transform, Visibility::default()));
        // An arm of somebody who belongs to a piece.
        if let Some(begins) = Begins::arm(&n.name, n.transform) {
            e.insert((begins, Rest(n.transform), Sways::Wave(0.35)));
        }
        e.with_children(|c| tree(c, n, kind, paints, nodes, meshes));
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

/// Things spring back into place once the colour has come far enough.
fn grow(
    time: Res<Time>,
    colour: Res<Colour>,
    gaze: Res<Gaze>,
    mut all: Query<(&mut Returns, &mut Transform, &mut Visibility, &Rest, &Name)>,
) {
    let share = colour.share();
    let eye = gaze.now.eye();
    for (mut r, mut place, mut seen, rest, name) in &mut all {
        // Who looks down on a table from above has what hangs over the place before the eyes.
        let hangs = name.starts_with("bunting") || name.starts_with("lanterns");
        if hangs && r.grown > 0.0 {
            let at = rest.0.translation;
            let between = gaze.now.pitch > 0.5 && eye.y > at.y - 0.3 && eye.z > at.z && at.z > -2.5;
            seen.set_if_neq(if between { Visibility::Hidden } else { Visibility::Inherited });
        }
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

/// So much lower the gulls are on the title page, where the first line is written in the sky.
const BELOW_THE_LINE: f32 = 1.25;

fn sway(
    time: Res<Time>,
    here: Res<Here>,
    scene: Option<Res<State<Scene>>>,
    mut low: bevy::prelude::Local<Option<f32>>,
    mut all: Query<(Option<&Name>, &Sways, &Rest, &mut Transform, Option<&Begins>)>,
) {
    let t = time.elapsed_secs();
    // On the way into the game they rise.
    let title = scene.is_some_and(|s| matches!(s.get(), Scene::Loading | Scene::Arrival));
    let want = if title { BELOW_THE_LINE } else { 0.0 };
    let now = low.unwrap_or(want);
    let now = now + (want - now) * (time.delta_secs() * 1.2).min(1.0);
    // They arrive, or they would have a new place in every picture for ever.
    let now = if (want - now).abs() < 0.01 { want } else { now };
    *low = Some(now);
    for (name, s, rest, mut place, begins) in &mut all {
        let much = begins.map_or(1.0, |b| b.grown);
        let low = if name.is_some_and(|n| n.starts_with("gull-")) { Vec3::NEG_Y * now } else { Vec3::ZERO };
        if low != Vec3::ZERO && much <= 0.0 {
            place.translation = rest.0.translation + low;
        }
        if much <= 0.0 {
            continue;
        }
        // Neighbours do not move together.
        let own = rest.0.translation.x * 2.1 + rest.0.translation.z;
        match *s {
            Sways::Float(up, turn, pace) => {
                place.translation.y = rest.0.translation.y + (t * pace + own).sin() * up * much;
                place.rotation = rest.0.rotation
                    * Quat::from_rotation_z((t * pace * 0.83 + own).sin() * turn * much)
                    * Quat::from_rotation_x((t * pace * 0.61 + own * 1.7).cos() * turn * 0.6 * much);
            }
            Sways::Wind(turn, pace) => {
                let gust = (t * pace + own).sin() + (t * pace * 2.3 + own).sin() * 0.35;
                place.rotation = rest.0.rotation * Quat::from_rotation_x(gust * turn * much);
            }
            Sways::Rides => {
                let path = begins.and_then(|b| pieces::of(here.shown).get(b.piece - 1)).map_or(&[][..], |p| p.path);
                let (home, since) = (rest.0.translation, begins.map_or(t, |b| b.since));
                let Some(((at, ahead), (_, level))) =
                    moves::on_rails(path, home, since).zip(moves::on_rails(path, home, 0.0))
                else {
                    continue;
                };
                place.translation = at;
                place.rotation = Quat::from_rotation_arc(level, ahead) * rest.0.rotation;
            }
            Sways::Rounds(oval) => {
                let (way, turn) = oval.at(begins.map_or(t, |b| b.since));
                let rocks = Quat::from_rotation_z((t * 0.9 + own).sin() * 0.04 * much);
                place.translation = rest.0.translation + low + way + Vec3::Y * (t * 0.9 + own).sin() * 0.05 * much;
                place.rotation = turn * rest.0.rotation * rocks;
            }
            Sways::Rocks(rocking) => {
                let now = rocking.of(&rest.0, begins.map_or(t, |b| b.since), much);
                (place.translation, place.rotation) = (now.translation, now.rotation);
            }
            Sways::Leans(turn, pace) => {
                let gust = (t * pace + own).sin() + (t * pace * 2.3 + own).sin() * 0.35;
                place.rotation = rest.0.rotation * Quat::from_rotation_z(gust * turn * much);
            }
            Sways::Breathes => {
                let since = begins.map_or(t, |b| b.since);
                let more = moves::breath(since) * much;
                place.scale = rest.0.scale * Vec3::new(1.0 + more * 0.25, 1.0 + more, 1.0 + more * 0.25);
            }
            Sways::Pecks(turn) | Sways::LooksUp(turn) => {
                let since = begins.map_or(t, |b| b.since);
                let down = if let Sways::Pecks(_) = s { moves::pecks(since) } else { -moves::looks_up(since) };
                let across = Vec3::new(turn.cos(), 0.0, -turn.sin());
                place.rotation = Quat::from_axis_angle(across, down * much) * rest.0.rotation;
            }
            Sways::Glides(wide, seconds) => {
                let since = begins.map_or(t, |b| b.since);
                place.translation = rest.0.translation + Vec3::X * wide * (since * PI * 2.0 / seconds).sin();
            }
            Sways::Runs(seconds) => {
                place.rotation = rest.0.rotation * Quat::from_rotation_y(t * PI * 2.0 / seconds);
            }
            Sways::Ticks => place.rotation = rest.0.rotation * Quat::from_rotation_z(-t.floor() * PI / 30.0),
            Sways::Flickers => {
                let high = (t * 7.3).sin() * 0.10 + (t * 12.1).sin() * 0.06;
                place.scale = rest.0.scale * Vec3::new(1.0 - high * 0.4, 1.0 + high, 1.0 - high * 0.4);
                place.rotation = rest.0.rotation * Quat::from_rotation_z((t * 3.1).sin() * 0.07);
            }
            Sways::Wave(turn) => {
                let rests = ((t * 0.9).sin() * 3.0 + 1.6).clamp(0.0, 1.0);
                place.rotation = rest.0.rotation * Quat::from_rotation_z((t * PI * 2.0).sin() * turn * rests * much);
            }
            Sways::Turn(pace) => place.rotation = rest.0.rotation * Quat::from_rotation_z(-t * pace * PI * 2.0),
        }
    }
}

/// What is made of air comes up when its piece is won.
fn rise(mut all: Query<(&Begins, &Rest, &mut Transform, &mut Visibility), With<Airy>>) {
    for (begins, rest, mut place, mut seen) in &mut all {
        seen.set_if_neq(if begins.grown > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if begins.grown < 1.0 {
            place.scale = rest.0.scale * spring(begins.grown).max(0.001);
        }
    }
}

fn follow(eye: Query<&Transform, (With<Eye>, Without<Dome>)>, mut dome: Query<&mut Transform, With<Dome>>) {
    if let (Ok(eye), Ok(mut dome)) = (eye.single(), dome.single_mut()) {
        dome.translation = eye.translation;
    }
}

/// Set by `--phone`: the models of phones on a computer, to look at them and to count.
pub static PLAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(PHONE);

/// The files of a person, the best one first: dressed for the place, and finer on computers.
pub fn person_files(who: Who, place: &str) -> Vec<String> {
    let name = format!("{who:?}").to_lowercase();
    let dress = match (who, place) {
        (Who::Rosa, "house" | "townhall") | (Who::Marta, "house") => Some("home"),
        (Who::Lia, "school") => Some("school"),
        (Who::Teo, "school") => Some("stage"),
        _ => None,
    };
    let mut out = Vec::new();
    for name in dress.map(|d| format!("{name}-{d}")).into_iter().chain([name]) {
        if !PLAIN.load(std::sync::atomic::Ordering::Relaxed) {
            out.push(format!("models/{name}-fine.glb"));
        }
        out.push(format!("models/{name}.glb"));
    }
    // Phones cannot look into their package, so there the next one is tried when one fails.
    out.retain(|f| cfg!(target_os = "android") || std::path::Path::new(&crate::assets()).join(f).is_file());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_has_every_shade_where_it_was() {
        let all = [Vec3::new(-1.5, 0.7, -2.5), Vec3::new(2.0, 3.9, -4.0)].map(|at| {
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(0.7))
                .mul_transform(Shadow::spot(0.62, 0.42, 0.0))
        });
        let (mesh, middle) = sheet(&all);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("no corners");
        };
        assert_eq!((at.len(), mesh.indices().unwrap().len()), (8, 12));
        for (n, t) in all.iter().enumerate() {
            let own = at[n * 4..][..4].iter().map(|p| Vec3::from(*p) + middle);
            let far = own.clone().map(|p| t.to_matrix().inverse().transform_point3(p)).map(|p| p.abs());
            assert!(far.into_iter().all(|p| (p - Vec3::new(0.5, 0.0, 0.5)).length() < 1e-4), "{n}");
        }
    }
    use crate::frame::{Running, may_begin};

    #[test]
    fn a_spring_starts_at_nothing_and_ends_in_place() {
        assert!(spring(0.0).abs() < 1e-6 && spring(1.0) == 1.0);
        let most = (0..100).map(|i| spring(i as f32 / 100.0)).fold(0.0, f32::max);
        assert!((1.02..1.4).contains(&most), "{most}");
    }

    /// People come between the systems of a picture and its drawing.
    #[test]
    fn nobody_is_drawn_before_they_are_dressed() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<StandardMaterial>();
        paint::without_card(&mut app);
        app.add_systems(PostUpdate, dress);
        app.add_systems(SpawnScene, |mut commands: Commands, there: Query<(), With<GltfMaterialName>>| {
            if there.is_empty() {
                commands.spawn((GltfMaterialName("skin".into()), MeshMaterial3d::<StandardMaterial>(default())));
            }
        });
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&MeshMaterial3d<Paint>>().iter(world).count(), 1);
        assert_eq!(world.query::<&MeshMaterial3d<StandardMaterial>>().iter(world).count(), 0);
    }

    #[test]
    fn nobody_is_at_home_where_lia_already_is() {
        assert_eq!(PLACES.iter().filter(|p| host(p) == Who::Lia).count(), 1, "only at the harbour is she alone");
    }

    #[test]
    fn every_unit_has_a_place() {
        let all: Vec<usize> = a1().units.iter().map(|u| chapter(&u.id)).collect();
        assert_eq!((all[0], all[2], all[3], all[23]), (0, 0, 1, 7));
    }

    #[test]
    fn marks_are_read_from_empty_nodes() {
        let node = |at: Vec3, own: &str| GltfNode {
            index: 0,
            name: String::new(),
            children: vec![],
            mesh: None,
            skin: None,
            transform: Transform::from_translation(at),
            is_animation_root: false,
            extras: Some(bevy::gltf::GltfExtras { value: own.into() }),
        };
        let mut here = Here::at("cafe");
        here.read("spot-a", &node(Vec3::X, ""));
        here.read("slot-3", &node(Vec3::Y, ""));
        here.read("find-1", &node(Vec3::Z, r#"{"size": 0.34}"#));
        here.read("shot-table", &node(Vec3::ONE, r#"{"away": 5, "yaw": 0.1, "pitch": 0.5}"#));
        here.read("shot-table-wide", &node(Vec3::ONE, r#"{"away": 7.5}"#));
        here.read("shot-wide", &node(Vec3::ONE, r#"{"away": 9}"#));
        here.read("shot-wide-wide", &node(Vec3::ONE, r#"{"away": 11}"#));
        assert_eq!((here.slot(2), here.finds()), (Vec3::Y, vec![(Vec3::Z, 0.34 / 0.30)]));
        here.behind = false;
        let forward = here.spot(false).rotation * Vec3::Z;
        assert!((forward - Vec3::NEG_Z).length() < 1e-5, "a person looks where the mark points");
        assert_eq!(here.shot("table").map(|s| s.away), [5.0, 7.5]);
        assert_eq!(here.shot("wide").map(|s| s.away), [9.0, 11.0]);
        assert_eq!(here.shot("end").map(|s| s.away), [9.0, 11.0], "others look from far away");
    }

    #[test]
    fn people_stand_behind_the_table_and_apart() {
        let mut here = Here::at("market");
        let mut mark = |name: &str, x: f32, y: f32, z: f32| {
            here.marks.insert(name.into(), Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(PI)));
        };
        mark("slot-1", -1.05, 1.23, 1.03);
        mark("slot-4", 0.21, 1.23, 1.03);
        mark("spot-a", 0.5, 0.5, 0.35);
        mark("spot-b", 1.32, 0.5, -0.05);
        let two = |here: &Here| [false, true].map(|s| here.spot(s).translation);
        let [a, b] = two(&here);
        assert!(a.z < 0.8 && b.z < 0.8 && a.distance(b) > 0.7 && b.x > -1.1, "{a} {b}");
        here.marks.insert("spot-b".into(), Transform::from_xyz(-0.6, 0.5, 2.5));
        let [a, b] = two(&here);
        assert!(b.z == a.z && a.distance(b) > 0.7, "{a} {b}");
        let chin = here.stand(true, Who::Lia).translation.y + tall(Who::Lia) - 0.56;
        assert!(chin > 1.23 + 0.4 && here.crate_for(false, Who::Nuno) < here.crate_for(true, Who::Lia));
        here.behind = false;
        assert_eq!((two(&here)[1].z, here.crate_for(true, Who::Lia)), (2.5, 0.0));
    }

    #[test]
    fn first_all_is_there_then_the_curtain_opens_then_the_round_begins() {
        // A slow computer: people come after 3 seconds, the last shader after 30, and more for the first task.
        let mut trip = Trip { leg: Leg::Settle, covered: true, ..Trip::new("cafe") };
        let mut round = Running::default();
        (round.began, round.held) = (true, true);
        let (mut opened, mut shown, mut said) = (None, None, None);
        for i in 0..600 {
            let (now, dt) = (i as f32 * 0.1, 0.1);
            // One gets ready every five seconds.
            let first = if now < 30.0 { 6 - (now / 5.0) as usize } else { 0 };
            let waiting = if shown.is_some_and(|t| now < t + 5.0) { 2 } else { first };
            let (there, shaders) = (now > 3.0, Shaders::of(40, waiting));
            trip.t += dt;
            match trip.leg {
                Leg::Settle => {
                    assert_eq!(trip.curtain(), 1.0);
                    if trip.settle(dt, there, &shaders) {
                        opened = Some(now);
                    }
                }
                Leg::Uncover if trip.t >= UNCOVER => trip.leg = Leg::Stay,
                _ => {}
            }
            assert!(!may_begin(&trip, false), "not in the mist");
            if !may_begin(&trip, true) {
                continue;
            }
            round.t += dt;
            if round.waits(there && shaders.ready(), dt) {
                continue;
            }
            if round.held {
                (round.held, round.t, shown) = (false, 0.0, Some(now));
            } else if round.t > round.comes - 0.5 {
                said = said.or(Some(now));
            }
        }
        let (opened, shown, said) = (opened.unwrap(), shown.unwrap(), said.unwrap());
        assert!(opened > 30.0 && shown > opened + UNCOVER - 0.1 && said >= shown + 4.9, "{opened} {shown} {said}");
    }

    #[test]
    fn a_curtain_only_comes_between_two_places() {
        let here = Here::at("harbour");
        let mut trip = Trip { leg: Leg::Stay, ..Trip::new("harbour") };
        trip.go(&here, "harbour", Scene::Round);
        assert!(trip.busy() && trip.curtain() == 0.0);
        trip.leg = Leg::Stay;
        trip.go(&here, "cafe", Scene::Round);
        trip.t = COVER;
        assert_eq!(trip.curtain(), 1.0);
        trip.leg = Leg::Fetch;
        assert_eq!(trip.curtain(), 1.0);
    }
}
