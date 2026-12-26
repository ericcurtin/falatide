// SPDX-License-Identifier: Apache-2.0
//! A grey town is silent but for wind and water. Its sounds come back with its colour, and the
//! players of the harbour band join in one after the other.

use crate::{book::Book, frame::Scene, paint::Colour, voice::Speech};
use bevy::{
    audio::{PlaybackMode, Volume},
    prelude::*,
};

/// Files that play all the time, and the share of colour from which each is heard. Those below 0
/// belong to the grey town and fall silent instead.
const LAYERS: [(&str, f32, f32); 7] = [
    ("ambience-grey", -1.0, 0.55),
    ("ambience-life", 0.12, 0.40),
    ("music-1", 0.08, 0.42),
    ("music-2", 0.28, 0.42),
    ("music-3", 0.46, 0.36),
    ("music-4", 0.64, 0.36),
    ("music-5", 0.86, 0.40),
];

#[derive(Component)]
struct Layer {
    from: f32,
    full: f32,
    now: f32,
}

#[derive(Resource)]
struct Band(Vec<Handle<AudioSource>>);

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(Update, (begin, follow));
    }
}

/// Whether the bundle has a sound.
pub fn there(name: &str) -> bool {
    crate::small::there(&format!("sound/{name}.ogg"))
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    if LAYERS.iter().all(|l| there(l.0)) {
        commands.insert_resource(Band(LAYERS.iter().map(|l| server.load(format!("sound/{}.ogg", l.0))).collect()));
    }
}

/// All start in the same moment, silent, so that they stay together.
fn begin(mut commands: Commands, band: Option<Res<Band>>, server: Res<AssetServer>) {
    let Some(band) = band else { return };
    if !band.0.iter().all(|h| server.is_loaded(h)) {
        return;
    }
    for (h, (_, from, full)) in band.0.iter().zip(LAYERS) {
        commands.spawn((
            Layer { from, full, now: 0.0 },
            AudioPlayer(h.clone()),
            PlaybackSettings { mode: PlaybackMode::Loop, volume: Volume::Linear(0.0), ..default() },
        ));
    }
    commands.remove_resource::<Band>();
}

/// How loud a layer should be: slowly in from its share on, and softer while somebody speaks.
fn wanted(from: f32, full: f32, share: f32, busy: bool) -> f32 {
    let k = if from < 0.0 { 1.0 - share * 0.8 } else { ((share - from) / 0.08).clamp(0.0, 1.0) };
    full * k * if busy { 0.35 } else { 1.0 }
}

fn follow(
    time: Res<Time>,
    colour: Res<Colour>,
    speech: Res<Speech>,
    scene: Res<State<Scene>>,
    book: Res<Book>,
    mut all: Query<(&mut Layer, &mut AudioSink)>,
) {
    // During a round the words matter most.
    let calm = match scene.get() {
        _ if !book.save.settings.effects => 0.0,
        Scene::Round => 0.6,
        _ => 1.0,
    };
    for (mut l, mut sink) in &mut all {
        let want = wanted(l.from, l.full, colour.share(), speech.busy()) * calm;
        let pace = if want < l.now { 4.0 } else { 0.9 };
        let next = l.now + (want - l.now) * (time.delta_secs() * pace).min(1.0);
        if (next - l.now).abs() > 0.0005 {
            l.now = next;
            sink.set_volume(Volume::Linear(next));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Effects without a recording are made by the game, see `voice.rs`, but music has to be in the bundle. Where nobody
    /// has fetched it, there is nothing to compare.
    #[test]
    fn all_music_is_in_the_bundle() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for sound in ["assets/sound", "generated/sound"].map(|d| dir.join(d)).into_iter().filter(|d| d.is_dir()) {
            for (name, ..) in LAYERS {
                assert!(sound.join(format!("{name}.ogg")).is_file(), "{name} is not in {}", sound.display());
            }
        }
    }

    #[test]
    fn the_band_joins_in_one_by_one() {
        let heard = |share| LAYERS.iter().filter(|(_, from, full)| wanted(*from, *full, share, false) > 0.1).count();
        let steps = [0.0, 0.2, 0.4, 0.6, 0.75, 1.0].map(heard);
        assert!(steps.windows(2).all(|w| w[1] >= w[0]), "{steps:?}");
        assert_eq!((steps[0], steps[5]), (1, LAYERS.len()));
        assert!(wanted(0.1, 0.4, 1.0, true) < wanted(0.1, 0.4, 1.0, false));
    }
}
