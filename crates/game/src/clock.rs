// SPDX-License-Identifier: Apache-2.0
//! How long frames take. With `--pace` it prints the slowest ones of every scene.

use crate::{
    args::Args,
    camera::Sharp,
    frame::{Exercise, Running, Scene, Step},
    music::Music,
    paint::Colour,
    stage::Built,
    voice::{Effect, Effects, Say},
    warm::Lifted,
    watch::{self, Watch},
};
use bevy::{
    diagnostic::{Diagnostic, DiagnosticsStore},
    prelude::*,
    render::{
        diagnostic::RenderDiagnosticsPlugin,
        view::screenshot::{Screenshot, save_to_disk},
    },
    text::FontAtlasSet,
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
        app.add_systems(Last, (shots, film.run_if(resource_exists::<Built>), listen));
        if app.world().get_resource::<Args>().is_some_and(|a| a.pace) {
            app.init_resource::<Times>().init_resource::<Moments>().add_systems(Last, (measure, moments, stock));
            watch::begin(app);
            if app.world().resource::<Args>().card {
                app.add_plugins(RenderDiagnosticsPlugin).init_resource::<Card>().add_systems(Last, card);
            }
            #[cfg(target_os = "android")]
            crate::heat::begin();
        }
    }
}

/// Median, slowest hundredth, longest, and how many took more than 33.4 ms.
fn sum_up(all: &mut [f32]) -> (f32, f32, f32, usize) {
    all.sort_by(f32::total_cmp);
    let at = |k: f32| all[((all.len() - 1) as f32 * k) as usize];
    (at(0.5), at(0.99), at(1.0), all.iter().filter(|t| **t > 33.4).count())
}

/// Every picture of three moments in which much is made ready: the start until the mist is gone, the first seconds of a
/// round, and its end.
#[derive(Resource, Default)]
struct Moments {
    start: Vec<(f32, f32)>,
    round: Vec<(f32, f32)>,
    evening: Vec<(f32, f32)>,
    told: [bool; 3],
    /// The scene before, and whether the round that is seen began on a page and not with the program.
    from: Option<Scene>,
    began: bool,
}

/// What lies in memory, every ten seconds: pictures on the card and those that the program keeps as well, letters, sounds
/// and music.
fn stock(
    time: Res<Time<Real>>,
    images: Res<Assets<Image>>,
    letters: Res<FontAtlasSet>,
    sounds: Res<Assets<AudioSource>>,
    (music, long): (Option<Res<Music>>, Option<Res<Effects>>),
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 10.0;
    let size = |i: &Image| {
        let (d, form) = (&i.texture_descriptor, i.texture_descriptor.format);
        let (wide, high) = form.block_dimensions();
        let blocks = d.size.width.div_ceil(wide) * d.size.height.div_ceil(high) * d.size.depth_or_array_layers;
        (blocks * form.block_copy_size(None).unwrap_or(0)) as usize
    };
    let mb = |bytes: usize| bytes as f32 / 1e6;
    let all: Vec<_> = images.iter().map(|(_, i)| (size(i), i.data.as_ref().map_or(0, Vec::len))).collect();
    let mut large: Vec<_> = images.iter().map(|(_, i)| (size(i), i.texture_descriptor.size)).collect();
    large.sort_by_key(|l| std::cmp::Reverse(l.0));
    let large: Vec<_> = large.iter().take(8).map(|(b, s)| format!("{}x{} {:.1}", s.width, s.height, mb(*b))).collect();
    let letters: Vec<_> = letters.iter().flat_map(|(_, all)| all).filter_map(|a| images.get(&a.texture)).collect();
    let cost = music.as_ref().map_or([0.0; 2], |m| m.cost());
    info!(
        "memory at {:.0} s: {} pictures {:.1} MB, kept twice {:.1} MB; {} sheets of letters {:.1} MB; sounds {:.1} MB; music {:.1} MB, {:.1} ms to decode a second of a layer and {:.2} to play it; largest: {}",
        time.elapsed_secs(),
        all.len(),
        mb(all.iter().map(|a| a.0).sum()),
        mb(all.iter().map(|a| a.1).sum()),
        letters.len(),
        mb(letters.iter().map(|i| size(i)).sum()),
        mb(sounds.iter().map(|(_, s)| s.bytes.len()).sum::<usize>() + long.map_or(0, |l| l.held())),
        mb(music.as_ref().map_or(0, |m| m.held())),
        cost[0],
        cost[1],
        large.join(", ")
    );
}

fn moments(time: Res<Time<Real>>, scene: Res<State<Scene>>, lifted: Option<Res<Lifted>>, mut all: ResMut<Moments>) {
    let (at, ms) = (time.elapsed_secs(), time.delta_secs() * 1000.0);
    // Android cuts long lines.
    let tell = |name: &str, all: &[(f32, f32)]| {
        for some in all.chunks(60) {
            let some: Vec<_> = some.iter().map(|(ms, at)| format!("{ms:.1}@{at:.2}")).collect();
            info!("pictures {name}: {}", some.join(" "));
        }
    };
    if !all.told[0] {
        // Before the title there is nothing to see but the empty window.
        if *scene.get() != Scene::Loading {
            all.start.push((ms, at));
        }
        if lifted.is_some() {
            tell("start", &all.start);
            all.told[0] = true;
        }
    }
    let now = *scene.get();
    if all.from.replace(now) != Some(now) {
        // What is left from a page or from behind the curtain counts as well.
        all.began = now == Scene::Round && lifted.is_some();
    }
    if all.began && !all.told[2] {
        all.round.push((ms, at));
        if all.round.iter().map(|p| p.0).sum::<f32>() > 8000.0 {
            tell("round", &all.round);
            all.told[2] = true;
        }
    }
    if *scene.get() == Scene::Festival && !all.told[1] {
        all.evening.push((ms, at));
        if all.evening.iter().map(|p| p.0).sum::<f32>() > 4000.0 {
            tell("evening", &all.evening);
            all.told[1] = true;
        }
    }
}

fn measure(
    watch: Res<Watch>,
    time: Res<Time<Real>>,
    scene: Res<State<Scene>>,
    sharp: Res<Sharp>,
    mut times: ResMut<Times>,
) {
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
            info!("average {old:?}: {}", watch.average().tell());
        }
        *times = Times { scene: Some(s), ..default() };
    }
    times.since += time.delta_secs();
    times.all.push(ms);
    if ms > watch::LATE {
        info!("late {s:?}: {ms:.1} ms at {:.2} s", time.elapsed_secs());
    }
    // The engine tells the time of a picture later than it was, so these are pictures of their own.
    for (at, p) in watch.late() {
        info!("why, at {at:.2} s: {}", p.tell());
    }
}

/// How long the graphics card needs for the world and for the interface in each picture of a scene.
#[derive(Resource, Default)]
struct Card {
    of: Option<(Scene, Exercise, Option<Step>)>,
    all: [Vec<f32>; 2],
}

fn card(
    all: Res<DiagnosticsStore>,
    (scene, exercise): (Res<State<Scene>>, Res<State<Exercise>>),
    running: Res<Running>,
    mut card: ResMut<Card>,
) {
    let of = (*scene.get(), *exercise.get(), (*scene.get() == Scene::Round).then_some(running.step));
    if card.of != Some(of) {
        if let Some((scene, exercise, step)) = card.of.filter(|_| card.all[0].len() > 8) {
            let count = card.all[0].len();
            let [world, screen] = [0, 1].map(|n| sum_up(&mut card.all[n]).0);
            info!(
                "card {scene:?} {exercise:?} {step:?}: half in {world:.2} ms for the world and {screen:.2} ms for the interface, {count} pictures"
            );
        }
        *card = Card { of: Some(of), ..default() };
    }
    let last = |name: &str| {
        let fits = |d: &&Diagnostic| d.path().as_str().contains(name) && d.path().as_str().ends_with("elapsed_gpu");
        all.iter().find(fits).and_then(Diagnostic::value)
    };
    if let (Some(world), Some(screen)) = (last("whole world"), last("whole screen")) {
        card.all[0].push(world as f32);
        card.all[1].push(screen as f32);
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
    use super::*;
    use bevy::{app::MainScheduleOrder, state::app::StatesPlugin};

    #[test]
    fn nobody_looks_at_the_watch_without_being_asked() {
        let order = |pace: bool| {
            let mut app = App::new();
            app.add_plugins(StatesPlugin).insert_resource(Args { pace, ..default() }).add_plugins(ClockPlugin);
            assert_eq!(app.world().contains_resource::<Watch>(), pace);
            app.world().resource::<MainScheduleOrder>().labels.len()
        };
        let mut plain = App::new();
        plain.add_plugins(StatesPlugin);
        let plain = plain.world().resource::<MainScheduleOrder>().labels.len();
        assert_eq!((order(false), order(true)), (plain, plain + 6));
    }

    #[test]
    fn late_frames_are_counted() {
        let mut all = vec![16.0; 99];
        all.push(40.0);
        assert_eq!(super::sum_up(&mut all), (16.0, 16.0, 40.0, 1));
    }
}
