// SPDX-License-Identifier: Apache-2.0
//! People: they come and go, breathe, blink, look at what matters, and speak with their mouths.

use crate::{
    camera::Eye,
    small,
    stage::{Here, Local, Shadow, host, person_files, spring},
    things::Toys,
    voice::Speech,
};
use bevy::{
    gltf::Gltf,
    mesh::morph::MorphWeights,
    prelude::*,
    world_serialization::{WorldAssetRoot, WorldInstanceReady},
};
use falatide_core::content::Who;
use std::{collections::HashMap, time::Duration};

/// The order of the shapes in the models.
const SHAPES: [&str; 12] = [
    "blink",
    "smile",
    "mouth-a",
    "mouth-o",
    "mouth-e",
    "mouth-m",
    "brows-up",
    "brows-down",
    "look-left",
    "look-right",
    "look-up",
    "look-down",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    Calm,
    Glad,
    Wow,
    Sorry,
}

#[derive(Component)]
pub struct Person {
    pub who: Who,
    /// Stands at the second spot.
    pub second: bool,
    pub mood: Mood,
    /// What they look at. Nothing is the player.
    pub look: Option<Vec3>,
    /// A clip to play once, then back to resting.
    pub act: Option<&'static str>,
    pub speaks: bool,
    /// Goes where the scene leads them, and back home when it lets go.
    pub led: Option<Transform>,
    walk: Option<Walk>,
    gltf: Handle<Gltf>,
    faces: Vec<Entity>,
    player: Option<Entity>,
    /// The model is there.
    seen: bool,
    clips: HashMap<String, AnimationNodeIndex>,
    playing: String,
    left: f32,
    weights: [f32; SHAPES.len()],
}

/// Coming from the side, or going there.
#[derive(Clone, Copy, Debug)]
struct Walk {
    t: f32,
    away: bool,
    /// Already in the picture, and only goes to another spot.
    from: Option<Vec3>,
}

/// How far to the side people come from, and how long that takes.
const ASIDE: f32 = 1.25;
const STEPS: f32 = 0.95;

impl Person {
    /// Has come to the spot and stands there.
    pub fn is_there(&self) -> bool {
        self.walk.is_none() && self.player.is_some()
    }

    fn new(who: Who, second: bool, gltf: Handle<Gltf>, walks: bool) -> Self {
        Person {
            who,
            second,
            mood: Mood::Calm,
            look: None,
            act: None,
            speaks: false,
            led: None,
            walk: walks.then_some(Walk { t: 0.0, away: false, from: None }),
            gltf,
            faces: vec![],
            player: None,
            seen: false,
            clips: HashMap::new(),
            playing: String::new(),
            left: 0.0,
            weights: [0.0; SHAPES.len()],
        }
    }
}

/// From the feet to the top of the head.
pub fn tall(who: Who) -> f32 {
    match who {
        Who::Lia => 1.21,
        Who::Rosa => 1.34,
        Who::You => 1.46,
        Who::Teo => 1.62,
        Who::Bruno => 1.67,
        Who::Marta | Who::Nuno => 1.72,
    }
}

/// How somebody is glad about a thing done well. Where two stand close, the one at the first spot laughs: with both arms
/// up, a hand would be before the face of the other.
pub fn joy(second: bool, two: bool) -> &'static str {
    if two && !second { "laugh" } else { "cheer" }
}

/// Who should be there. People change by themselves when it does.
#[derive(Resource, Default)]
pub struct Cast {
    want: [Option<Who>; 2],
    /// Already there when the player comes.
    still: [bool; 2],
    files: HashMap<Who, Files>,
    /// A test without models waits for nobody.
    #[cfg(test)]
    nobody: bool,
}

/// The model of a person, and the names of others to try if it is not there.
struct Files {
    now: Handle<Gltf>,
    name: String,
    others: Vec<String>,
}

impl Files {
    fn new(server: &AssetServer, who: Who, place: &str) -> Self {
        let mut others = person_files(who, place);
        let name = if others.is_empty() { String::new() } else { others.remove(0) };
        Files { now: small::model(server, name.clone()), name, others }
    }
}

impl Cast {
    #[cfg(test)]
    pub fn of_nobody() -> Self {
        Cast { nobody: true, ..default() }
    }

    /// Asks somebody to the first spot, and somebody or nobody to the second one.
    pub fn ask(&mut self, first: Who, second: Option<Who>) {
        self.want = [Some(first), second.filter(|w| *w != first)];
    }

    /// Whether everybody who was asked stands where they should.
    pub fn has_come<'a>(&self, people: impl Iterator<Item = &'a Person>, server: &AssetServer) -> bool {
        #[cfg(test)]
        if self.nobody {
            return true;
        }
        let there: Vec<_> = people.filter(|p| p.seen && p.walk.is_none()).map(|p| (p.second, p.who)).collect();
        // Nobody waits for somebody without a model.
        let never =
            |w: &Who| self.files.get(w).is_some_and(|f| f.others.is_empty() && server.load_state(&f.now).is_failed());
        let come = |w: Who, second| there.contains(&(second, w)) || never(&w);
        self.want.iter().zip([false, true]).all(|(w, second)| w.is_none_or(|w| come(w, second)))
    }

    /// Everybody goes with their place.
    pub fn clear(&mut self) {
        self.want = [None; 2];
    }

    /// Those who are there from the start.
    pub fn stand(&mut self, server: &AssetServer, place: &str) {
        self.ask(host(place), Some(Who::Lia));
        self.still = [true; 2];
        self.fetch(server, [], place);
    }

    /// Holds these people ready, dressed for a place, and nobody else.
    pub fn fetch(&mut self, server: &AssetServer, all: impl IntoIterator<Item = Who>, place: &str) {
        let all: Vec<Who> =
            all.into_iter().chain([host(place), Who::Lia]).chain(self.want.into_iter().flatten()).collect();
        self.files.retain(|w, _| all.contains(w));
        for who in all {
            let best = person_files(who, place).into_iter().next().unwrap_or_default();
            if self.files.get(&who).is_none_or(|f| f.name != best) {
                self.files.insert(who, Files::new(server, who, place));
            }
        }
    }

    pub fn ready(&self, server: &AssetServer) -> bool {
        let done = |f: &Files| {
            server.is_loaded_with_dependencies(&f.now) || f.others.is_empty() && server.load_state(&f.now).is_failed()
        };
        self.files.values().all(done)
    }
}

/// Takes the next file of a person when one is not there.
fn mend(server: Res<AssetServer>, mut cast: ResMut<Cast>) {
    for f in cast.bypass_change_detection().files.values_mut() {
        if !f.others.is_empty() && server.load_state(&f.now).is_failed() {
            f.now = small::model(&server, f.others.remove(0));
        }
    }
}

pub struct PersonPlugin;

impl Plugin for PersonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cast>()
            .init_resource::<Shadow>()
            .add_observer(ready)
            .add_systems(Update, (mend, change, walk, act, face).chain());
    }
}

/// Lets the ones who are not wanted go, and the others come.
fn change(
    mut commands: Commands,
    mut cast: ResMut<Cast>,
    here: Res<Here>,
    gltfs: Res<Assets<Gltf>>,
    server: Res<AssetServer>,
    (shadow, toys): (Res<Shadow>, Toys),
    mut people: Query<&mut Person>,
) {
    for (i, want) in cast.want.into_iter().enumerate() {
        let second = i == 1;
        let mut free = true;
        for mut p in people.iter_mut().filter(|p| p.second == second) {
            let going = p.walk.is_some_and(|w| w.away);
            if Some(p.who) == want && !going {
                free = false;
            } else if !going {
                p.walk = Some(Walk { t: 0.0, away: true, from: None });
            }
            // The next one waits until the first has made room.
            free &= p.walk.is_none_or(|w| w.away && w.t > STEPS * 0.8);
        }
        let Some(who) = want.filter(|_| free) else { continue };
        let file = cast.files.entry(who).or_insert_with(|| Files::new(&server, who, here.place)).now.clone();
        if !server.is_loaded_with_dependencies(&file) {
            continue;
        }
        let Some(scene) = gltfs.get(&file).and_then(|g| g.default_scene.clone()) else { continue };
        let walks = !cast.still[i];
        let at = here.stand(second, who);
        let at = if walks { at.with_scale(Vec3::splat(0.001)) } else { at };
        let person = commands
            .spawn((Local, Person::new(who, second, file, walks), WorldAssetRoot(scene), at, Visibility::default()))
            .with_child(shadow.under(0.62, 0.46))
            .id();
        let high = here.crate_for(second, who);
        if high > 0.0 {
            commands.entity(person).with_child(shadow.at(0.86, 0.66, -high));
            // The crate whose height is nearest, made a little lower or higher.
            let (name, own) = match high {
                ..0.28 => ("stand-low", 0.20),
                0.28..0.47 => ("stand-mid", 0.36),
                _ => ("stand-high", 0.58),
            };
            let at = Transform::from_xyz(0.0, -high, 0.0).with_scale(Vec3::new(1.0, high / own, 1.0));
            // It goes with whoever stands on it.
            let stand = toys.piece(&mut commands, name, at).remove::<Local>().id();
            commands.entity(person).add_child(stand);
        }
        cast.still[i] = false;
    }
}

/// People come from the side with a few steps, and turn towards what they look at.
fn walk(
    mut commands: Commands,
    time: Res<Time>,
    here: Res<Here>,
    mut people: Query<(Entity, &mut Person, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut place) in &mut people {
        if let Some(at) = p.led {
            *place = at;
            continue;
        }
        let home = here.stand(p.second, p.who);
        // Each comes from their own side, away from the other one.
        let side = (home.translation.x - here.spot(!p.second).translation.x).signum();
        if p.walk.is_none() && place.translation.distance(home.translation) > 0.05 {
            p.walk = Some(Walk { t: 0.0, away: false, from: Some(place.translation) });
        }
        let Some(mut w) = p.walk else {
            let turn = p.look.map_or(0.0, |to| {
                let to = home.rotation.inverse() * (to - home.translation);
                to.x.atan2(to.z.max(0.2)).clamp(-0.5, 0.5) * 0.7
            });
            let want = home.rotation * Quat::from_rotation_y(turn);
            if place.rotation.angle_between(want) > 0.002 {
                place.rotation = place.rotation.slerp(want, (dt * 5.0).min(1.0));
            }
            continue;
        };
        w.t += dt;
        p.walk = Some(w);
        let k = (w.t / STEPS).min(1.0);
        let far = if w.away { k } else { 1.0 - k };
        if let Some(from) = w.from {
            place.translation = home.translation.lerp(from, far);
            let way = home.translation - from;
            // A long way back is a leap: there may be water below.
            if way.length() > 1.0 {
                place.translation.y += (k * std::f32::consts::PI).sin() * 0.8;
            }
            let ahead = Quat::from_rotation_y(way.x.atan2(way.z));
            place.rotation = ahead.slerp(home.rotation, ((0.3 - far) / 0.3).clamp(0.0, 1.0));
            if k >= 1.0 {
                p.walk = None;
            }
            continue;
        }
        place.translation = home.translation + Vec3::X * side * ASIDE * far;
        let ahead = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 * if w.away { side } else { -side });
        // The last steps turn to the player.
        place.rotation = ahead.slerp(home.rotation, ((0.3 - far) / 0.3).clamp(0.0, 1.0));
        place.scale = Vec3::splat(spring(((1.0 - far) * 3.2).clamp(0.0, 1.0)).max(0.001));
        if k >= 1.0 {
            p.walk = None;
            if w.away {
                commands.entity(e).despawn();
            } else {
                place.scale = Vec3::ONE;
            }
        }
    }
}

fn ready(
    on: On<WorldInstanceReady>,
    mut commands: Commands,
    gltfs: Res<Assets<Gltf>>,
    children: Query<&Children>,
    morphs: Query<(), With<MorphWeights>>,
    players: Query<(), With<AnimationPlayer>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut people: Query<&mut Person>,
) {
    let e = on.event_target();
    let Ok(mut me) = people.get_mut(e) else { return };
    me.seen = true;
    let Some(gltf) = gltfs.get(&me.gltf) else { return };
    for c in children.iter_descendants(e) {
        if morphs.contains(c) {
            me.faces.push(c);
        }
        if players.contains(c) && me.player.is_none() {
            let mut graph = AnimationGraph::new();
            for (name, clip) in &gltf.named_animations {
                me.clips.insert(name.to_string(), graph.add_clip(clip.clone(), 1.0, graph.root));
            }
            commands.entity(c).insert((AnimationGraphHandle(graphs.add(graph)), AnimationTransitions::new()));
            me.player = Some(c);
        }
    }
    if me.player.is_none() {
        warn!("this person cannot move");
    }
}

fn act(
    time: Res<Time>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    speech: Res<Speech>,
    mut people: Query<&mut Person>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for mut p in &mut people {
        let Some(gltf) = gltfs.get(&p.gltf) else { continue };
        p.left -= time.delta_secs();
        let resting = match p.walk {
            Some(_) => "walk",
            None if p.led.is_some() => "walk",
            None if p.speaks && speech.busy() => "talk",
            None => "idle",
        };
        let once = p.act.take();
        // Older models do not have all clips.
        let once = once.map(|name| if p.clips.contains_key(name) { name } else { instead(name) });
        let want = match once {
            Some(name) => name,
            None if p.left > 0.0 && p.walk.is_none() => continue,
            None => resting,
        };
        if want == p.playing && once.is_none() {
            continue;
        }
        let (Some(node), Some(e)) = (p.clips.get(want).copied(), p.player) else { continue };
        let Ok((mut player, mut change)) = players.get_mut(e) else { continue };
        let playing = change.play(&mut player, node, Duration::from_millis(280));
        if once.is_none() {
            playing.repeat();
        }
        let length = gltf.named_animations.get(want).and_then(|c| clips.get(c)).map_or(1.0, |c| c.duration());
        p.left = if once.is_some() { (length - 0.28).max(0.2) } else { 0.0 };
        p.playing = want.to_string();
    }
}

/// The clip that comes closest to one that is missing.
fn instead(name: &'static str) -> &'static str {
    match name {
        "take" => "give",
        "laugh" => "cheer",
        "sorry" => "sad",
        "nod" => "listen",
        "shake-head" => "think",
        name => name,
    }
}

fn face(
    time: Res<Time>,
    speech: Res<Speech>,
    eye: Query<&Transform, (With<Eye>, Without<Person>)>,
    mut people: Query<(&mut Person, &Transform)>,
    mut morphs: Query<&mut MorphWeights>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    let eye = eye.single().map_or(Vec3::new(0.0, 1.5, 5.0), |e| e.translation);
    for (mut p, place) in &mut people {
        let mut want = [0.0f32; SHAPES.len()];
        let mut set = |name: &str, v: f32| {
            if let Some(i) = SHAPES.iter().position(|s| *s == name) {
                want[i] = v;
            }
        };
        // Blinks come unevenly, sometimes two in a row.
        let beat = (t * 0.31).fract() * 3.2;
        let again = (t * 0.31).floor() % 3.0 == 1.0;
        let lid = |at: f32| (1.0 - ((beat - at) / 0.075).abs()).max(0.0);
        set("blink", (lid(0.4) + if again { lid(0.68) } else { 0.0 }).min(1.0));
        if let Some(to) = p.look {
            let head = place.translation + Vec3::Y * tall(p.who) * 0.75;
            let to = place.rotation.inverse() * (to - head).normalize_or_zero();
            set("look-left", (to.x * 2.2).clamp(0.0, 1.0));
            set("look-right", (-to.x * 2.2).clamp(0.0, 1.0));
            set("look-up", (to.y * 1.6).clamp(0.0, 1.0));
            set("look-down", (-to.y * 1.6).clamp(0.0, 1.0));
        } else {
            // At the player, with a glance to the side now and then.
            let to = place.rotation.inverse() * (eye - place.translation).normalize_or_zero();
            let look = (t * 0.13).sin() * (t * 0.37).cos();
            set("look-left", ((look - 0.4).max(0.0) * 0.6 + to.x * 0.8).clamp(0.0, 1.0));
            set("look-right", ((-look - 0.4).max(0.0) * 0.6 - to.x * 0.8).clamp(0.0, 1.0));
        }
        match p.mood {
            Mood::Calm => set("smile", 0.35),
            Mood::Glad => {
                set("smile", 1.0);
                set("brows-up", 0.35);
            }
            Mood::Wow => {
                set("mouth-o", 0.7);
                set("brows-up", 1.0);
            }
            Mood::Sorry => {
                set("brows-down", 0.35);
                set("brows-up", 0.4);
            }
        }
        if p.speaks && speech.busy() {
            let open = speech.open();
            // Which shape follows from the time, so a long sound is not one stiff mouth.
            let round = (speech.since * 7.3).sin() * 0.5 + 0.5;
            set("mouth-a", open * (1.0 - round * 0.6));
            set("mouth-o", open * round * 0.7);
            set("mouth-e", open * (1.0 - round) * 0.35);
            set("mouth-m", (0.25 - open).max(0.0) * 2.0);
            set("brows-up", 0.2 + open * 0.3);
        }
        for (i, (now, want)) in p.weights.iter_mut().zip(want).enumerate() {
            let pace = if i == 0 {
                40.0
            } else if (2..6).contains(&i) {
                24.0
            } else {
                9.0
            };
            *now += (want - *now) * (dt * pace).min(1.0);
        }
        for e in &p.faces {
            if let Ok(mut m) = morphs.get_mut(*e) {
                m.weights_mut().iter_mut().zip(p.weights).for_each(|(w, v)| *w = v);
            }
        }
    }
}
