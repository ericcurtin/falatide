// SPDX-License-Identifier: Apache-2.0
//! People: they breathe, blink, look at the player, and speak with their mouths.

use crate::{
    stage::{Built, Models, person},
    voice::Speech,
};
use bevy::{gltf::Gltf, mesh::morph::MorphWeights, prelude::*, world_serialization::WorldInstanceReady};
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

#[derive(Component, Default)]
pub struct Person {
    pub mood: Mood,
    /// A clip to play once, then back to resting.
    pub act: Option<&'static str>,
    pub speaks: bool,
    faces: Vec<Entity>,
    player: Option<Entity>,
    clips: HashMap<String, AnimationNodeIndex>,
    playing: String,
    left: f32,
    weights: [f32; SHAPES.len()],
}

pub struct PersonPlugin;

impl Plugin for PersonPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(ready).add_systems(Update, (arrive.run_if(resource_added::<Built>), act, face));
    }
}

/// Where Lia stands: at the edge of the quay, behind the pool.
pub const PLACE: Vec3 = Vec3::new(-0.45, 0.535, -0.36);

fn arrive(mut commands: Commands, models: Res<Models>, gltfs: Res<Assets<Gltf>>) {
    let Some(scene) = person(&models, &gltfs) else { return };
    let at = Transform::from_translation(PLACE).with_rotation(Quat::from_rotation_y(0.14));
    commands.spawn((Person::default(), scene, at, Visibility::default()));
}

fn ready(
    on: On<WorldInstanceReady>,
    mut commands: Commands,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    children: Query<&Children>,
    morphs: Query<(), With<MorphWeights>>,
    mut players: Query<&mut AnimationPlayer>,
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut people: Query<&mut Person>,
) {
    let e = on.event_target();
    let Ok(mut me) = people.get_mut(e) else { return };
    let Some(gltf) = gltfs.get(&models.person) else { return };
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
    let _ = (&mut players, clips);
    if me.player.is_none() {
        warn!("this person cannot move");
    }
}

fn act(
    time: Res<Time>,
    models: Option<Res<Models>>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    speech: Res<Speech>,
    mut people: Query<&mut Person>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let Some(gltf) = models.and_then(|m| gltfs.get(&m.person)) else { return };
    for mut p in &mut people {
        p.left -= time.delta_secs();
        let resting = if p.speaks && speech.busy() { "talk" } else { "idle" };
        let once = p.act.take();
        let want = match once {
            Some(name) => name,
            None if p.left > 0.0 => continue,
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

fn face(time: Res<Time>, speech: Res<Speech>, mut people: Query<&mut Person>, mut morphs: Query<&mut MorphWeights>) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    for mut p in &mut people {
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
        let look = (t * 0.13).sin() * (t * 0.37).cos();
        set("look-left", (look - 0.4).max(0.0) * 0.6);
        set("look-right", (-look - 0.4).max(0.0) * 0.6);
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
