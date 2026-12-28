// SPDX-License-Identifier: Apache-2.0
//! A grey town is silent but for wind and water. Its sounds come back with its colour, and the
//! players of the harbour band join in one after the other.

use crate::{
    args::Args,
    band::{self, Band, Player},
    book::Book,
    frame::Scene,
    paint::Colour,
    rings::Record,
    sound::Sound,
    voice::Speech,
};
use bevy::{platform::cell::SyncCell, prelude::*, tasks::AsyncComputeTaskPool, window::AppLifecycle};
use std::{
    sync::{
        Arc,
        mpsc::{Receiver, channel},
    },
    thread::Thread,
};

/// Files that go round all the time, and the share of colour from which each is heard. Those below 0
/// belong to the grey town and fall silent instead. A stage wins a 24th of a place, and the first one brings the music.
const LAYERS: [(&str, f32, f32); 7] = [
    ("ambience-grey", -1.0, 0.55),
    ("ambience-life", 0.05, 0.40),
    ("music-1", 0.0, 0.42),
    ("music-2", 0.12, 0.42),
    ("music-3", 0.30, 0.36),
    ("music-4", 0.52, 0.36),
    ("music-5", 0.80, 0.40),
];

/// The share of colour in which a layer comes in.
const COMES_IN: f32 = 0.04;
/// How much sooner than it is heard a layer is made ready, as a share of colour.
const SOON: f32 = 0.05;
/// Nobody hears less than this.
const NOTHING: f32 = 0.001;

/// The files, until all of them are there.
#[derive(Resource)]
struct Files(Vec<Handle<AudioSource>>);

#[derive(Resource)]
pub struct Music {
    band: Arc<Band>,
    thread: Thread,
    /// How loud each layer is now.
    now: [f32; LAYERS.len()],
    gaps: u32,
}

impl Music {
    pub fn held(&self) -> usize {
        self.band.held()
    }

    pub fn cost(&self) -> [f32; 2] {
        self.band.cost()
    }
}

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(Update, (begin, (follow, rest, gaps).run_if(resource_exists::<Music>)));
    }
}

/// Whether the bundle has a sound.
pub fn there(name: &str) -> bool {
    crate::small::there(&format!("sound/{name}.ogg"))
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    if LAYERS.iter().all(|l| there(l.0)) {
        commands.insert_resource(Files(LAYERS.iter().map(|l| server.load(format!("sound/{}.ogg", l.0))).collect()));
    }
}

type Started = Option<(Arc<Band>, Thread)>;

/// All start in the same moment, silent, and stay together. To open the files takes longer than a picture, so that is done
/// beside the game.
fn begin(
    mut commands: Commands,
    files: Option<Res<Files>>,
    sources: Res<Assets<AudioSource>>,
    sound: Res<Sound>,
    mut come: Local<Option<SyncCell<Receiver<Started>>>>,
) {
    if let Some(all) = files.and_then(|f| f.0.iter().map(|h| Some(sources.get(h)?.bytes.clone())).collect()) {
        commands.remove_resource::<Files>();
        let (send, get) = channel();
        AsyncComputeTaskPool::get().spawn(async move { _ = send.send(band::start(all)) }).detach();
        *come = Some(SyncCell::new(get));
    }
    let Some(started) = come.as_mut().and_then(|c| c.get().try_recv().ok()) else { return };
    *come = None;
    let Some((band, thread)) = started else {
        warn!("no music: a file of it cannot be played");
        return;
    };
    if let Some(all) = sound.play(Player::new(band.clone()), 1.0) {
        commands.spawn(all);
    }
    commands.insert_resource(Music { band, thread, now: [0.0; LAYERS.len()], gaps: 0 });
}

/// How loud a layer should be: slowly in from its share on, and softer while somebody speaks.
fn wanted(from: f32, full: f32, share: f32, busy: bool) -> f32 {
    let k = if from < 0.0 { 1.0 - share * 0.8 } else { ((share - from) / COMES_IN).clamp(0.0, 1.0) };
    full * k * if busy { 0.35 } else { 1.0 }
}

/// The next loudness of a layer, which never jumps.
fn step(now: f32, want: f32, dt: f32) -> f32 {
    let pace = if want < now { 4.0 } else { 0.9 };
    let next = now + (want - now) * (dt * pace).min(1.0);
    let next = if (next - now).abs() > 0.0005 { next } else { now };
    if want <= 0.0 && next < NOTHING { 0.0 } else { next }
}

fn follow(
    time: Res<Time>,
    colour: Res<Colour>,
    speech: Res<Speech>,
    scene: Res<State<Scene>>,
    book: Res<Book>,
    record: Query<(), With<Record>>,
    mut music: ResMut<Music>,
) {
    // During a round the words matter most.
    let calm = match scene.get() {
        _ if !book.save.settings.effects => 0.0,
        Scene::Round => 0.6,
        _ => 1.0,
    };
    let share = colour.share();
    let coming = share.max(colour.heading());
    let Music { band, now, .. } = &mut *music;
    // Two tunes at once are none.
    let record = if record.is_empty() { 1.0 } else { 0.06 };
    for (n, (name, from, full)) in LAYERS.into_iter().enumerate() {
        let other = if name.starts_with("music") { record } else { 1.0 };
        let want = wanted(from, full, share, speech.busy()) * calm * other;
        now[n] = step(now[n], want, time.delta_secs());
        band.set(n, now[n], now[n] > 0.0 || calm > 0.0 && coming > from - SOON);
    }
}

/// In the background nobody hears the band, and its thread sleeps.
fn rest(music: Res<Music>, mut news: MessageReader<AppLifecycle>) {
    for n in news.read() {
        match n {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => music.band.rest(true),
            AppLifecycle::Running => {
                music.band.rest(false);
                music.thread.unpark();
            }
            _ => {}
        }
    }
}

/// Tells when the music was not ready in time.
fn gaps(args: Res<Args>, time: Res<Time<Real>>, mut music: ResMut<Music>) {
    let now = music.band.gaps();
    if args.pace && now != music.gaps {
        info!("the music had nothing to play {now} times, at {:.1} s", time.elapsed_secs());
        music.gaps = now;
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// The layers, where somebody has fetched them.
    pub fn files() -> Option<Vec<Arc<[u8]>>> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |d: &str| -> Option<Vec<Arc<[u8]>>> {
            let file = |name: &str| std::fs::read(dir.join(d).join(format!("{name}.ogg"))).ok();
            LAYERS.iter().map(|l| Some(file(l.0)?.into())).collect()
        };
        ["assets/sound", "generated/sound"].into_iter().find_map(read)
    }

    /// What `follow` does.
    pub fn loudness(band: &Band, now: &mut [f32; 7], share: f32, coming: f32, busy: bool, dt: f32) {
        for (n, (_, from, full)) in LAYERS.into_iter().enumerate() {
            now[n] = step(now[n], wanted(from, full, share, busy), dt);
            band.set(n, now[n], now[n] > 0.0 || coming.max(share) > from - SOON);
        }
    }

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
        assert_eq!(heard(1.0 / 24.0), 2, "the first stage brings the music");
        assert!(heard(3.0 / 24.0) > 2 && heard(8.0 / 24.0) > heard(3.0 / 24.0), "and it grows in every unit");
        assert!(wanted(0.1, 0.4, 1.0, true) < wanted(0.1, 0.4, 1.0, false));
    }
}
