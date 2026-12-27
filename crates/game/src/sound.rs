// SPDX-License-Identifier: Apache-2.0
//! The way to the loudspeaker. The engine has one too, but it plays on in the background and cannot be stopped.

use bevy::{
    audio::{AudioLoader, Source},
    prelude::*,
    window::AppLifecycle,
};
use rodio::{Player, mixer::Mixer};

/// Something that is played, and ends when this is dropped.
#[derive(Component)]
pub struct Playing(Player);

impl Playing {
    /// 1 is as loud as it was made.
    pub fn set(&self, loud: f32) {
        self.0.set_volume(loud);
    }
}

/// Goes when it has been heard to its end.
#[derive(Component)]
pub struct Passing;

/// Without a loudspeaker the game goes on in silence.
#[derive(Resource)]
pub struct Sound {
    pub mixer: Option<Mixer>,
    pub out: Option<Out>,
}

impl Sound {
    pub fn play(&self, source: impl Source + Send + 'static, loud: f32) -> Option<Playing> {
        let mixer = self.mixer.as_ref()?;
        let (player, out) = Player::new();
        player.set_volume(loud);
        player.append(source);
        // Only now: the mixer looks at the rate when it gets the sound, and would play the first moments too fast.
        mixer.add(out);
        Some(Playing(player))
    }
}

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        let (mixer, out) = open().inspect_err(|e| warn!("no loudspeaker: {e}")).ok().unzip();
        app.insert_resource(Sound { mixer, out })
            .init_asset::<AudioSource>()
            .init_asset_loader::<AudioLoader>()
            .add_systems(PreUpdate, rest)
            .add_systems(PostUpdate, tidy);
    }
}

fn tidy(mut commands: Commands, all: Query<(Entity, &Playing), With<Passing>>) {
    all.iter().filter(|(_, p)| p.0.empty()).for_each(|(e, _)| commands.entity(e).despawn());
}

/// Everything holds its place in the background and goes on from there.
fn rest(sound: Res<Sound>, mut news: MessageReader<AppLifecycle>) {
    let Some(out) = &sound.out else { return };
    match news.read().last() {
        Some(AppLifecycle::Suspended) => out.rest(true),
        Some(AppLifecycle::Running) => out.rest(false),
        _ => {}
    }
}

#[cfg(not(target_os = "android"))]
pub struct Out(#[expect(dead_code, reason = "it plays as long as it is there")] rodio::MixerDeviceSink);

#[cfg(not(target_os = "android"))]
impl Out {
    /// Only a phone puts a game away.
    fn rest(&self, _: bool) {}
}

#[cfg(not(target_os = "android"))]
fn open() -> Result<(Mixer, Out), rodio::DeviceSinkError> {
    let mut sink = rodio::DeviceSinkBuilder::open_default_sink()?;
    sink.log_on_drop(false);
    Ok((sink.mixer().clone(), Out(sink)))
}

#[cfg(target_os = "android")]
pub use android::Out;
#[cfg(target_os = "android")]
use android::open;

#[cfg(any(target_os = "android", test))]
mod gate {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering::*},
    };

    #[derive(Default)]
    pub struct Sign {
        /// It should be silent.
        pub quiet: AtomicBool,
        /// It is.
        pub silent: AtomicBool,
    }

    /// Falls silent within 10 ms and comes back as fast, because a wave that is cut is heard as a click. In between
    /// nothing is taken from the source.
    pub struct Gate<S> {
        pub source: S,
        pub sign: Arc<Sign>,
        pub channels: u16,
        /// How much louder or softer the next moment may be.
        pub step: f32,
        pub loud: f32,
        /// The channel that comes next.
        pub at: u16,
    }

    impl<S: Iterator<Item = f32>> Iterator for Gate<S> {
        type Item = f32;

        fn next(&mut self) -> Option<f32> {
            if self.at == 0 {
                let quiet = self.sign.quiet.load(Acquire);
                self.loud = (self.loud + if quiet { -self.step } else { self.step }).clamp(0.0, 1.0);
                if quiet && self.loud <= 0.0 {
                    self.sign.silent.store(true, Release);
                }
            }
            self.at = (self.at + 1) % self.channels;
            Some(if self.loud > 0.0 { self.source.next().unwrap_or(0.0) * self.loud } else { 0.0 })
        }
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::gate::{Gate, Sign};
    use bevy::log::{error, warn};
    use rodio::{
        cpal::{
            self, BufferSize, FromSample, SampleFormat, SizedSample, Stream,
            traits::{DeviceTrait, HostTrait, StreamTrait},
        },
        mixer::{Mixer, mixer},
    };
    use std::{
        error::Error,
        sync::{Arc, Mutex, atomic::Ordering::*},
        thread,
        time::Duration,
    };

    /// What was handed over is heard within this time, even by wireless headphones.
    const ON_ITS_WAY: Duration = Duration::from_millis(600);

    pub struct Out {
        /// And whether it is stopped.
        stream: Arc<Mutex<(Stream, bool)>>,
        sign: Arc<Sign>,
    }

    impl Out {
        pub fn rest(&self, on: bool) {
            if on {
                self.sign.silent.store(false, Release);
                self.sign.quiet.store(true, Release);
                let (stream, sign) = (self.stream.clone(), self.sign.clone());
                // Going away does not wait for the last sound.
                let stop = move || {
                    for _ in 0..50 {
                        if sign.silent.load(Acquire) {
                            break;
                        }
                        thread::sleep(Duration::from_millis(10));
                    }
                    thread::sleep(ON_ITS_WAY);
                    let Ok(mut stream) = stream.lock() else { return };
                    // Somebody may have come back already.
                    if sign.quiet.load(Acquire) && !stream.1 {
                        match stream.0.pause() {
                            Ok(()) => stream.1 = true,
                            Err(e) => warn!("the sound does not rest: {e}"),
                        }
                    }
                };
                if let Err(e) = thread::Builder::new().name("hush".into()).spawn(stop) {
                    warn!("the sound does not rest: {e}");
                }
            } else if let Ok(mut stream) = self.stream.lock() {
                self.sign.quiet.store(false, Release);
                if stream.1 {
                    stream.1 = false;
                    if let Err(e) = stream.0.play() {
                        warn!("the sound does not come back: {e}");
                    }
                }
            }
        }
    }

    pub fn open() -> Result<(Mixer, Out), Box<dyn Error>> {
        let device = cpal::default_host().default_output_device().ok_or("there is none")?;
        let best = device.default_output_config()?;
        let mut config = best.config();
        // 50 ms, as a power of two.
        config.buffer_size = BufferSize::Fixed((config.sample_rate / 20).next_power_of_two());
        let (channels, rate) = (config.channels.try_into()?, config.sample_rate.try_into()?);
        let (mixer, source) = mixer(channels, rate);
        let sign = Arc::<Sign>::default();
        let step = 100.0 / config.sample_rate as f32;
        let gate = Gate { source, sign: sign.clone(), channels: config.channels, step, loud: 1.0, at: 0 };
        let stream = match best.sample_format() {
            SampleFormat::I16 => begin::<i16>(&device, &config, gate)?,
            _ => begin::<f32>(&device, &config, gate)?,
        };
        stream.play()?;
        Ok((mixer, Out { stream: Arc::new(Mutex::new((stream, false))), sign }))
    }

    fn begin<T: SizedSample + FromSample<f32>>(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        mut from: impl Iterator<Item = f32> + Send + 'static,
    ) -> Result<Stream, cpal::BuildStreamError> {
        let fill = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            data.iter_mut().for_each(|d| *d = T::from_sample(from.next().unwrap_or(0.0)));
        };
        device.build_output_stream(config, fill, |e| error!("the sound: {e}"), None)
    }
}

#[cfg(test)]
mod tests {
    use super::gate::{Gate, Sign};
    use std::sync::{Arc, atomic::Ordering::*};

    #[test]
    fn it_falls_silent_without_a_click_and_goes_on_where_it_was() {
        let sign = Arc::<Sign>::default();
        // The number of the moment, on both sides.
        let source = (0..10_000).flat_map(|m| [m as f32; 2]);
        let mut gate = Gate { source, sign: sign.clone(), channels: 2, step: 0.01, loud: 1.0, at: 0 };
        let mut hear = |moments: usize| -> Vec<[f32; 2]> {
            (0..moments).map(|_| [gate.next().unwrap(), gate.next().unwrap()]).collect()
        };
        assert_eq!(hear(1000), (0..1000).map(|m| [m as f32; 2]).collect::<Vec<_>>());
        sign.quiet.store(true, Release);
        let out = hear(200);
        assert!(out.iter().all(|m| m[0] == m[1]));
        // Between two moments no more than a hundredth of the wave, which is 1100 at most, is missing.
        assert!(out.windows(2).all(|w| w[1][0] <= w[0][0] && w[0][0] - w[1][0] < 11.0), "{out:?}");
        assert!(out[101..].iter().all(|m| *m == [0.0; 2]) && sign.silent.load(Acquire));
        sign.quiet.store(false, Release);
        let back = hear(200);
        assert!(back.windows(2).all(|w| w[1][0] - w[0][0] < 13.0));
        let went_on = back[150][0];
        assert!((1240.0..1255.0).contains(&went_on), "{went_on}");
    }
}
