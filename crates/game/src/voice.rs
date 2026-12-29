// SPDX-License-Identifier: Apache-2.0
//! Voices and effects. Effects are made of a few waves, so there are no files for them.

use crate::{
    book::Book,
    sound::{Passing, Sound},
    stage::Here,
};
use bevy::{
    audio::{Decodable, Source},
    prelude::*,
    tasks::AsyncComputeTaskPool,
    window::AppLifecycle,
};
use falatide_core::{Lang, progress::Save, voice};
use std::{
    iter::successors,
    sync::{
        Mutex,
        mpsc::{Receiver, Sender, channel},
    },
};

const RATE: u32 = 24_000;
/// Loudness of a voice is kept for each of these many samples, to move a mouth.
const STEP: usize = 960;

/// Says a clip of the course.
#[derive(Message, Clone, Debug)]
pub struct Say {
    pub lang: Lang,
    pub id: String,
    pub slow: bool,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Effect {
    Tap,
    /// Rises with the number of right answers in a row.
    Right(u32),
    Wrong,
    /// Close, and one more try.
    Near,
    /// Something with weight comes to rest.
    Land,
    /// On the counter.
    Bell,
    Splash,
    Pop,
    Bloom,
    Win,
    /// What the town rings with once it is won, see [`crate::rings`].
    Tram,
    School,
    Tower,
    Till,
    /// A badge is pressed into the wall, with two soft taps.
    Tile,
}

/// What is being said now.
#[derive(Resource, Default)]
pub struct Speech {
    loud: Vec<f32>,
    pub since: f32,
}

impl Speech {
    /// How wide the mouth is open, 0 to 1.
    pub fn open(&self) -> f32 {
        let at = self.since * RATE as f32 / STEP as f32;
        let get = |i: usize| self.loud.get(i).copied().unwrap_or(0.0);
        let i = at as usize;
        get(i) + (get(i + 1) - get(i)) * at.fract()
    }
    pub fn busy(&self) -> bool {
        self.since < self.length()
    }
    pub fn length(&self) -> f32 {
        self.loud.len() as f32 * STEP as f32 / RATE as f32
    }
}

struct Clip {
    source: AudioSource,
    loud: Vec<f32>,
}

/// A clip that could not be played, because its file is gone or damaged. What it says has to be read.
#[derive(Message, Clone, Debug)]
pub struct Unheard(pub String);

/// Clips are decoded beside the game, because a frame has no time for it.
#[derive(Resource)]
struct Line {
    send: Sender<Result<Clip, Unheard>>,
    get: Mutex<Receiver<Result<Clip, Unheard>>>,
}

/// What is said, to say it again.
#[derive(Component)]
struct Voice(AudioSource);

#[derive(Resource)]
pub struct Effects {
    all: Vec<(Effect, Handle<AudioSource>)>,
    /// The long one of the place that is seen, once it is decoded. Only in the bundle.
    long: Option<(&'static str, AudioSource)>,
}

impl Effects {
    pub fn find(&self, e: Effect) -> Option<&Handle<AudioSource>> {
        self.all.iter().find(|(k, _)| *k == e).map(|(_, h)| h)
    }

    /// Bytes of the long one that is there.
    pub fn held(&self) -> usize {
        self.long.as_ref().map_or(0, |l| l.1.bytes.len())
    }

    /// The water of the fountain, a loop, or the record of the gramophone, where they are.
    pub fn long(&self, name: &str) -> Option<&AudioSource> {
        self.long.as_ref().filter(|l| l.0 == name).map(|l| &l.1)
    }
}

/// Decoded, the long ones are larger than all others together, and each is heard in one place only.
const LONG: [(&str, &str); 2] = [("station", "fountain"), ("house", "gramophone")];

/// What has been asked for, and where it comes from.
#[derive(Default)]
struct Asked {
    name: Option<&'static str>,
    file: Option<Handle<AudioSource>>,
    come: Option<Mutex<Receiver<AudioSource>>>,
}

fn long(
    here: Option<Res<Here>>,
    server: Res<AssetServer>,
    sources: Res<Assets<AudioSource>>,
    mut all: ResMut<Effects>,
    mut asked: Local<Asked>,
) {
    let Some(here) = here else { return };
    let name = LONG.iter().find(|l| l.0 == here.shown).map(|l| l.1);
    if asked.name != name {
        all.long = None;
        let file = name.filter(|n| crate::music::there(n)).map(|n| server.load(format!("sound/{n}.ogg")));
        *asked = Asked { name, file, come: None };
    }
    if let Some(source) = asked.file.as_ref().and_then(|h| sources.get(h)).cloned() {
        let (send, get) = channel();
        AsyncComputeTaskPool::get().spawn(async move { _ = send.send(unpacked(&source)) }).detach();
        (asked.file, asked.come) = (None, Some(Mutex::new(get)));
    }
    let come = asked.come.as_ref().and_then(|c| c.lock().ok()?.try_recv().ok());
    if let (Some(source), Some(name)) = (come, asked.name) {
        (all.long, asked.come) = (Some((name, source)), None);
    }
}

pub struct VoicePlugin;

impl Plugin for VoicePlugin {
    fn build(&self, app: &mut App) {
        let (send, get) = channel();
        app.insert_resource(Line { send, get: Mutex::new(get) })
            .init_resource::<Speech>()
            .add_message::<Say>()
            .add_message::<Unheard>()
            .add_message::<Effect>()
            .add_systems(Startup, prepare)
            .add_systems(Update, (ask, (again, play).chain(), effects, long, unpack.run_if(resource_exists::<Packed>)));
    }
}

/// Samples as they are, which cost nothing to play.
fn wav(samples: &[i16], rate: u32, channels: u16) -> AudioSource {
    let size = samples.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + size as usize);
    b.extend(b"RIFF");
    b.extend((36 + size).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(channels.to_le_bytes());
    b.extend(rate.to_le_bytes());
    b.extend((rate * 2 * u32::from(channels)).to_le_bytes());
    b.extend((2 * channels).to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(size.to_le_bytes());
    samples.iter().for_each(|s| b.extend(s.to_le_bytes()));
    AudioSource { bytes: b.into() }
}

/// A recording, decoded.
fn unpacked(packed: &AudioSource) -> AudioSource {
    let all = packed.decoder();
    let (rate, channels) = (all.sample_rate().get(), all.channels().get());
    let samples: Vec<i16> = all.map(|v| (v * 32768.0).round() as i16).collect();
    wav(&samples, rate, channels)
}

/// Effects that are still packed. Decoded only when they are heard, they would cost a picture its time.
#[derive(Resource)]
struct Packed {
    all: Vec<Handle<AudioSource>>,
    /// How many have not come back.
    left: usize,
    send: Sender<(Handle<AudioSource>, AudioSource)>,
    get: Mutex<Receiver<(Handle<AudioSource>, AudioSource)>>,
}

fn unpack(mut commands: Commands, mut packed: ResMut<Packed>, mut sources: ResMut<Assets<AudioSource>>) {
    let done: Vec<_> = packed.get.lock().map_or_else(|_| vec![], |g| g.try_iter().collect());
    packed.left -= done.len();
    for (handle, source) in done {
        let _ = sources.insert(&handle, source);
    }
    let send = packed.send.clone();
    packed.all.retain(|handle| {
        let Some(source) = sources.get(handle).cloned() else { return true };
        let (send, handle) = (send.clone(), handle.clone());
        AsyncComputeTaskPool::get().spawn(async move { _ = send.send((handle, unpacked(&source))) }).detach();
        false
    });
    if packed.left == 0 {
        commands.remove_resource::<Packed>();
    }
}

/// Loudness of each step, 0 to 1.
fn loudness(samples: &[i16]) -> Vec<f32> {
    let part = |c: &[i16]| (c.iter().map(|s| (*s as f32 / 32768.0).powi(2)).sum::<f32>() / c.len() as f32).sqrt();
    let all: Vec<f32> = samples.chunks(STEP).map(part).collect();
    let most = all.iter().copied().fold(0.02, f32::max);
    all.iter().map(|v| (v / most).powf(0.7)).collect()
}

fn ask(mut news: MessageReader<Say>, line: Res<Line>, book: Res<Book>) {
    // Only the last wish counts.
    let Some(s) = news.read().last().cloned() else { return };
    if !book.save.settings.voices {
        return;
    }
    let send = line.send.clone();
    AsyncComputeTaskPool::get()
        .spawn(async move {
            let samples = voice::sound(s.lang, &s.id, s.slow).ok_or(Unheard(s.id));
            let _ = send.send(samples.map(|s| Clip { loud: loudness(&s), source: wav(&s, RATE, 1) }));
        })
        .detach();
}

fn play(
    mut commands: Commands,
    time: Res<Time>,
    line: Res<Line>,
    mut speech: ResMut<Speech>,
    sound: Res<Sound>,
    old: Query<Entity, With<Voice>>,
    mut unheard: MessageWriter<Unheard>,
) {
    speech.since += time.delta_secs();
    let clip = line.get.lock().ok().and_then(|g| g.try_iter().last());
    if let Some(Err(id)) = clip {
        unheard.write(id);
    } else if let Some(Ok(c)) = clip {
        old.iter().for_each(|e| commands.entity(e).despawn());
        *speech = Speech { loud: c.loud, since: 0.0 };
        if let Some(playing) = sound.play(c.source.decoder(), 1.0) {
            commands.spawn((Voice(c.source), playing));
        }
    }
}

/// Who left the game in the middle of a word hears it from its beginning, and the task waits for it as before.
fn again(
    mut commands: Commands,
    mut news: MessageReader<AppLifecycle>,
    mut speech: ResMut<Speech>,
    sound: Res<Sound>,
    voices: Query<(Entity, &Voice)>,
) {
    if !news.read().any(|n| *n == AppLifecycle::Running) || !speech.busy() {
        return;
    }
    for (e, voice) in &voices {
        if let Some(playing) = sound.play(voice.0.decoder(), 1.0) {
            commands.entity(e).insert(playing);
            speech.since = 0.0;
        }
    }
}

/// Whether there is a recording, so that the word need not be shown.
pub fn heard(lang: Lang, id: &str) -> bool {
    voice::pack(lang).is_some_and(|p| p.has(id))
}

/// Whether the player hears this clip: it is there, and voices are on.
pub fn hears(save: &Save, id: &str) -> bool {
    save.settings.voices && heard(save.direction().to(), id)
}

/// The same for its slow reading.
pub fn hears_slowly(save: &Save, id: &str) -> bool {
    save.settings.voices && voice::pack(save.direction().to()).is_some_and(|p| p.has_slow(id))
}

#[cfg(test)]
thread_local! {
    /// As if only some of it could be heard slowly.
    pub static FEW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether one may promise that everything can be heard slowly too. In some languages only a part has been read slowly.
pub fn is_slow(lang: Lang) -> bool {
    #[cfg(test)]
    if FEW.get() {
        return false;
    }
    voice::pack(lang).is_none_or(|p| p.is_slow())
}

/// One tone: start, length, pitch from and to, loudness.
type Tone = (f32, f32, f32, f32, f32);

fn mix(tones: &[Tone], splash: f32) -> Vec<i16> {
    let length = tones.iter().map(|t| t.0 + t.1).fold(splash, f32::max) + 0.05;
    let mut noise = falatide_core::rng::Rng::new(7);
    let mut low = 0.0f32;
    (0..(length * RATE as f32) as usize)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let mut v = 0.0;
            for (from, long, a, b, loud) in tones.iter().copied().filter(|x| t >= x.0 && t < x.0 + x.1) {
                let x = (t - from) / long;
                // Like a struck bar of wood: a soft start and overtones that fade first.
                let phase = std::f32::consts::TAU * (t - from) * (a + (b - a) * x * 0.5);
                let fade = (1.0 - x).powi(2) * (1.0 - (-(t - from) * 600.0).exp());
                v += (phase.sin() + (phase * 3.0).sin() * 0.22 * (1.0 - x).powi(3) + (phase * 2.0).sin() * 0.16)
                    * fade
                    * loud;
            }
            if t < splash {
                let white = noise.below(2000) as f32 / 1000.0 - 1.0;
                low += (white - low) * (0.10 + 0.25 * (1.0 - t / splash));
                v += low * (1.0 - t / splash).powi(2) * 0.5;
            }
            (v.clamp(-1.0, 1.0) * 26000.0) as i16
        })
        .collect()
}

fn sound(e: Effect) -> Vec<i16> {
    match e {
        Effect::Tap => mix(&[(0.0, 0.07, 660.0, 520.0, 0.22)], 0.0),
        Effect::Right(n) => {
            // A scale that has no wrong notes.
            let f = 392.0 * 2f32.powf([0, 2, 4, 7, 9, 12, 14, 16][n.min(7) as usize] as f32 / 12.0);
            mix(&[(0.0, 0.5, f, f, 0.34), (0.08, 0.6, f * 1.5, f * 1.5, 0.26)], 0.0)
        }
        Effect::Wrong => mix(&[(0.0, 0.3, 220.0, 160.0, 0.30)], 0.25),
        Effect::Near => mix(&[(0.0, 0.16, 330.0, 330.0, 0.24), (0.13, 0.22, 294.0, 294.0, 0.24)], 0.0),
        Effect::Land => mix(&[(0.0, 0.13, 165.0, 82.0, 0.62), (0.0, 0.05, 740.0, 520.0, 0.14)], 0.0),
        Effect::Bell => mix(&[(0.0, 1.3, 1568.0, 1568.0, 0.30), (0.0, 0.7, 3136.0, 3136.0, 0.10)], 0.0),
        Effect::Splash => mix(&[], 0.55),
        Effect::Pop => mix(&[(0.0, 0.09, 300.0, 900.0, 0.5)], 0.05),
        Effect::Bloom => mix(&[523.0, 659.0, 784.0, 1047.0].map(|f| ((f - 523.0) / 2600.0, 1.3, f, f, 0.13)), 0.0),
        Effect::Win => {
            let notes = [392.0, 523.0, 659.0, 784.0, 1047.0, 1319.0];
            let mut n = 0.0;
            mix(
                &notes.map(|f| {
                    n += 0.1;
                    (n - 0.1, 0.9, f, f, 0.2)
                }),
                0.0,
            )
        }
        Effect::Tram => mix(&[(0.0, 0.9, 880.0, 880.0, 0.26), (0.24, 1.1, 880.0, 880.0, 0.20)], 0.0),
        Effect::School => mix(&[0.0, 0.46, 0.93, 1.42].map(|s| (s, 1.2, 740.0, 740.0, 0.17)), 0.0),
        Effect::Tower => mix(&[(0.0, 2.6, 294.0, 294.0, 0.30), (1.75, 2.8, 294.0, 294.0, 0.26)], 0.0),
        Effect::Till => mix(&[(0.0, 0.06, 410.0, 300.0, 0.3), (0.12, 0.8, 1175.0, 1175.0, 0.24)], 0.0),
        Effect::Tile => mix(
            &[(0.03, 0.12, 170.0, 118.0, 0.4), (0.28, 0.12, 180.0, 122.0, 0.3), (0.46, 0.9, 1175.0, 1175.0, 0.06)],
            0.0,
        ),
    }
}

/// The recording of an effect in the bundle.
pub fn file(e: Effect) -> &'static str {
    const WORDS: [&str; 5] = ["word-1", "word-2", "word-3", "word-4", "word-5"];
    match e {
        Effect::Tap => "button",
        Effect::Right(n) => WORDS[(n as usize).min(4)],
        Effect::Wrong => "wrong",
        Effect::Near => "near",
        Effect::Land => "land",
        Effect::Bell => "bell",
        Effect::Splash => "bottle-splash",
        Effect::Pop => "bottle-pop",
        Effect::Bloom => "wave-of-colour",
        Effect::Win => "finish",
        Effect::Tram => "tram-bell",
        Effect::School => "school-bell",
        Effect::Tower => "tower-bell",
        Effect::Till => "till",
        Effect::Tile => "tile",
    }
}

/// The next effect in the list of all. A new one does not compile until it has its place here.
fn after(e: &Effect) -> Option<Effect> {
    Some(match *e {
        Effect::Tap => Effect::Right(0),
        Effect::Right(n) if n < 7 => Effect::Right(n + 1),
        Effect::Right(_) => Effect::Wrong,
        Effect::Wrong => Effect::Near,
        Effect::Near => Effect::Land,
        Effect::Land => Effect::Bell,
        Effect::Bell => Effect::Splash,
        Effect::Splash => Effect::Pop,
        Effect::Pop => Effect::Bloom,
        Effect::Bloom => Effect::Win,
        Effect::Win => Effect::Tram,
        Effect::Tram => Effect::School,
        Effect::School => Effect::Tower,
        Effect::Tower => Effect::Till,
        Effect::Till => Effect::Tile,
        Effect::Tile => return None,
    })
}

/// Recordings where there are some, otherwise sounds made here.
fn prepare(mut commands: Commands, sources: Res<Assets<AudioSource>>, server: Res<AssetServer>) {
    let (mut made, mut packed) = (Vec::new(), Vec::new());
    let (send, get) = channel();
    let all = successors(Some(Effect::Tap), after).map(|e| {
        let name = file(e);
        if crate::music::there(name) {
            let handle = server.load(format!("sound/{name}.ogg"));
            if !packed.contains(&handle) {
                packed.push(handle.clone());
            }
            return (e, handle);
        }
        made.push(name);
        // To work one out takes some milliseconds, and the first pictures have enough to do.
        let (send, handle) = (send.clone(), sources.reserve_handle());
        let own = handle.clone();
        AsyncComputeTaskPool::get().spawn(async move { _ = send.send((own, wav(&sound(e), RATE, 1))) }).detach();
        (e, handle)
    });
    let all = all.collect();
    commands.insert_resource(Effects { all, long: None });
    commands.insert_resource(Packed { left: packed.len() + made.len(), all: packed, send, get: Mutex::new(get) });
    info!("sounds without a recording, made here: {made:?}");
}

fn effects(
    mut commands: Commands,
    all: Res<Effects>,
    book: Res<Book>,
    sound: Res<Sound>,
    sources: Res<Assets<AudioSource>>,
    mut news: MessageReader<Effect>,
) {
    if !book.save.settings.effects {
        news.clear();
        return;
    }
    for e in news.read() {
        let e = if let Effect::Right(n) = e { Effect::Right((*n).min(7)) } else { *e };
        let source = all.find(e).and_then(|h| sources.get(h));
        if let Some(playing) = source.and_then(|s| sound.play(s.decoder(), 0.6)) {
            commands.spawn((Passing, playing));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_that_was_cut_begins_again() {
        let (rate, one) = (RATE.try_into().unwrap(), 1.try_into().unwrap());
        let (mixer, mut heard) = rodio::mixer::mixer(one, rate);
        let word: Vec<i16> = (1..=RATE as i16 / 2).collect();
        let clip = || Clip { loud: loudness(&word), source: wav(&word, RATE, 1) };
        let mut app = App::new();
        let (send, get) = channel();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Line { send: send.clone(), get: Mutex::new(get) })
            .insert_resource(Sound { mixer: Some(mixer), out: None })
            .init_resource::<Speech>()
            .add_message::<AppLifecycle>()
            .add_message::<Unheard>()
            .add_systems(Update, (again, play).chain());
        // The numbers of the samples that come next, without the silence in front of a new sound.
        let mut hear = |n: usize| -> Vec<i16> {
            let all = std::iter::from_fn(|| heard.next()).take(RATE as usize).skip_while(|v| *v == 0.0);
            all.take(n).map(|v| (v * 32768.0).round() as i16).collect()
        };
        assert!(send.send(Ok(clip())).is_ok());
        app.update();
        assert_eq!(hear(5000), word[..5000]);
        app.world_mut().resource_mut::<Speech>().since = 0.2;
        app.world_mut().write_message(AppLifecycle::Running);
        app.update();
        let (all, gone) = (hear(12_000), RATE as usize / 200);
        // The cut one goes within 5 ms, while the sound is still coming back.
        assert_eq!((all.len(), &all[gone..]), (word.len(), &word[gone..]), "from its beginning, and only once");
        assert!(app.world().resource::<Speech>().since < 0.1);
        // Who comes back after the word hears nothing.
        app.world_mut().resource_mut::<Speech>().since = 1.0;
        app.world_mut().write_message(AppLifecycle::Running);
        app.update();
        assert!(hear(100).is_empty());
    }

    #[test]
    fn a_recording_sounds_the_same_unpacked() {
        let made = wav(&sound(Effect::Bell), RATE, 1);
        assert_eq!(made.bytes, unpacked(&made).bytes);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for sound in ["assets/sound", "generated/sound"].map(|d| dir.join(d)).into_iter().filter(|d| d.is_dir()) {
            for name in successors(Some(Effect::Tap), after).map(file) {
                let Ok(bytes) = std::fs::read(sound.join(format!("{name}.ogg"))) else { continue };
                let packed = AudioSource { bytes: bytes.into() };
                let (old, new): (Vec<f32>, Vec<f32>) =
                    (packed.decoder().collect(), unpacked(&packed).decoder().collect());
                assert_eq!(old.len(), new.len(), "{name}");
                // Half of the smallest step of a CD.
                assert!(old.iter().zip(&new).all(|(a, b)| (a - b).abs() < 1.6e-5), "{name}");
            }
        }
    }

    #[test]
    fn a_mouth_follows_the_voice() {
        let mut samples = vec![0i16; STEP * 4];
        samples[STEP..STEP * 2].fill(12_000);
        let mut s = Speech { loud: loudness(&samples), since: 0.0 };
        assert_eq!(s.open(), 0.0);
        s.since = STEP as f32 / RATE as f32;
        assert!(s.open() > 0.9 && s.busy());
        s.since = 9.0;
        assert!(s.open() == 0.0 && !s.busy());
    }

    #[test]
    fn effects_are_heard_and_do_not_clip() {
        let all: Vec<Effect> = successors(Some(Effect::Tap), after).collect();
        assert_eq!(all.len(), 22);
        for e in all {
            let s = sound(e);
            let most = s.iter().map(|v| v.unsigned_abs()).max().unwrap();
            assert!((2_000..26_000).contains(&most), "{e:?} {most}");
        }
    }
}
