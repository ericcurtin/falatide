// SPDX-License-Identifier: Apache-2.0
//! How long frames take. With `--pace` it prints the slowest ones of every scene.

use crate::{
    args::Args,
    camera::Sharp,
    frame::Scene,
    paint::Colour,
    stage::Built,
    voice::{Effect, Say},
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

use std::{fs::File, io::Write};

#[derive(Resource, Default)]
struct Times {
    all: Vec<f32>,
    scene: Option<Scene>,
    since: f32,
}

pub struct ClockPlugin;

impl Plugin for ClockPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Times>().add_systems(Last, (measure, shots, film.run_if(resource_exists::<Built>), listen));
    }
}

/// Median, slowest hundredth, longest, and how many took more than 33.4 ms.
fn sum_up(all: &mut [f32]) -> (f32, f32, f32, usize) {
    all.sort_by(f32::total_cmp);
    let at = |k: f32| all[((all.len() - 1) as f32 * k) as usize];
    (at(0.5), at(0.99), at(1.0), all.iter().filter(|t| **t > 33.4).count())
}

fn measure(
    args: Res<Args>,
    time: Res<Time<Real>>,
    scene: Res<State<Scene>>,
    sharp: Res<Sharp>,
    mut times: ResMut<Times>,
) {
    if !args.pace {
        return;
    }
    let ms = time.delta_secs() * 1000.0;
    let s = *scene.get();
    if times.scene != Some(s) || times.since > 20.0 {
        if let (Some(old), false) = (times.scene, times.all.is_empty()) {
            let count = times.all.len();
            let (half, slow, long, late) = sum_up(&mut times.all);
            info!(
                "pace {old:?}: {count} frames, half in {half:.1} ms, slowest 1% {slow:.1} ms, longest {long:.1} ms, {late} over 33.4 ms, share of pixels {:.2}",
                sharp.share
            );
        }
        *times = Times { scene: Some(s), ..default() };
    }
    times.since += time.delta_secs();
    times.all.push(ms);
    if ms > 33.4 {
        info!("late {s:?}: {ms:.1} ms at {:.2} s", time.elapsed_secs());
    }
}

fn shots(
    mut commands: Commands,
    args: Res<Args>,
    time: Res<Time<Real>>,
    mut done: Local<usize>,
    open: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(at) = args.shots.get(*done) else {
        // A slow computer needs a while for the last picture.
        if !args.shots.is_empty() && open.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    if time.elapsed_secs() >= *at {
        *done += 1;
        let dir = args.out.clone().unwrap_or_else(|| "shots".into());
        let _ = std::fs::create_dir_all(&dir);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{dir}/{:02}.png", *done)));
    }
}

/// What is heard at which second, for the sound of a film: `cues.txt` beside the pictures.
#[derive(Resource)]
pub struct Cues(File);

impl Cues {
    fn note(&mut self, t: f32, what: &str) {
        let _ = writeln!(self.0, "{t:.3} {what}");
    }
}

fn listen(
    time: Res<Time>,
    args: Res<Args>,
    built: Option<Res<Built>>,
    cues: Option<ResMut<Cues>>,
    mut commands: Commands,
    mut says: MessageReader<Say>,
    mut effects: MessageReader<Effect>,
    colour: Res<Colour>,
    mut start: Local<f32>,
) {
    if args.film.is_none() || built.is_none() {
        return;
    }
    let Some(mut cues) = cues else {
        let dir = args.out.clone().unwrap_or_else(|| "shots".into());
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(f) = File::create(format!("{dir}/cues.txt")) {
            commands.insert_resource(Cues(f));
            *start = time.elapsed_secs();
        }
        return;
    };
    let t = time.elapsed_secs() - *start;
    says.read().for_each(|s| cues.note(t, &format!("say {} {}", s.lang.key(), s.id)));
    effects.read().for_each(|e| cues.note(t, &format!("sound {}", crate::voice::file(*e))));
    cues.note(t, &format!("share {:.3}", colour.share()));
}

/// Every frame as a picture. Time goes on by a thirtieth of a second for each, however long it takes.
fn film(
    mut commands: Commands,
    args: Res<Args>,
    mut n: Local<u32>,
    open: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(long) = args.film else { return };
    if *n as f32 / 30.0 >= long {
        if open.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    }
    *n += 1;
    let dir = args.out.clone().unwrap_or_else(|| "shots".into());
    let _ = std::fs::create_dir_all(&dir);
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{dir}/{:05}.png", *n)));
}

#[cfg(test)]
mod tests {
    #[test]
    fn late_frames_are_counted() {
        let mut all = vec![16.0; 99];
        all.push(40.0);
        assert_eq!(super::sum_up(&mut all), (16.0, 16.0, 40.0, 1));
    }
}
