// SPDX-License-Identifier: Apache-2.0
//! A trial for the first seconds on a phone, with `--new-start`. The first pictures of a program are its slowest: the
//! graphics card sees every shape and every shader for the first time. So they are drawn but not shown, and the screen gets
//! its first picture when those that follow come one after the other. On a Redmi 13 this made the start longer: the first
//! picture came at 3.0 s and not at 1.2 to 1.4, or stood for more than a second. So it is not what players get.

use crate::args::Args;
use bevy::{
    ecs::schedule::{InternedSystemSet, ScheduleLabel},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{PollType, SurfaceTexture},
        renderer::{RenderDevice, RenderGraph, RenderGraphSystems},
        view::ExtractedWindow,
    },
};
use std::{
    sync::{
        Arc, LazyLock, Mutex, PoisonError,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

/// Pictures that take no longer than this, in milliseconds, one after the other, show that the slow ones are over.
const QUICK: f32 = 25.0;
const IN_A_ROW: u32 = 3;
/// Seconds after the program began at which the next picture is shown, whatever it took. On a Redmi 13 the first one was
/// seen after 2.8 before anything was held back.
const LATEST: f32 = 2.6;
/// The screen sets no pace for pictures that it does not get. Without one they would take the processor from the
/// shaders, which are made at the same time.
const LEAST: Duration = Duration::from_millis(8);

static TRIES: AtomicU32 = AtomicU32::new(0);
static TELLS: AtomicBool = AtomicBool::new(false);
static BEGAN: LazyLock<Instant> =
    LazyLock::new(|| age().and_then(|a| Instant::now().checked_sub(a)).unwrap_or_else(Instant::now));
static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The very first thing in the program.
pub fn begin(args: &Args) {
    LazyLock::force(&BEGAN);
    let phone = cfg!(target_os = "android") || args.phone;
    TRIES.store(if phone && args.film.is_none() { Try::asked(args) } else { 0 }, Relaxed);
    TELLS.store(args.pace, Relaxed);
    #[cfg(target_os = "android")]
    if Try::Ahead.on() {
        let read = || {
            let from = Look::now();
            let size = android::read_ahead();
            note(&format!("asking for {} MB of the program", size >> 20), &from);
        };
        if let Err(e) = thread::Builder::new().name("ahead".into()).spawn(read) {
            warn!("nobody reads ahead: {e}");
        }
    }
}

/// What may make the first pictures quicker. Each can be switched on alone with `--try`, so that one installed game can
/// be measured with and without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Try {
    /// The first pictures are drawn but not shown.
    Hold,
    /// The system reads the whole program from the storage at once.
    Ahead,
    /// The sound is opened beside the game.
    Sound,
    /// Sounds and small pictures do not share their threads with the shaders.
    Own,
    /// The threads that draw are lifted from the first moment on.
    Lift,
    /// The threads that prepare shaders stand behind those that draw until the mist lifts.
    Behind,
    /// Fewer letters in one picture, the larger they are.
    Letters,
}

impl Try {
    const ALL: [(&str, Try); 7] = [
        ("hold", Try::Hold),
        ("ahead", Try::Ahead),
        ("sound", Try::Sound),
        ("own", Try::Own),
        ("lift", Try::Lift),
        ("behind", Try::Behind),
        ("letters", Try::Letters),
    ];

    fn asked(args: &Args) -> u32 {
        const NEW: [Try; 5] = [Try::Hold, Try::Ahead, Try::Sound, Try::Own, Try::Lift];
        let named = |name: &str| Try::ALL.iter().find(|a| a.0 == name).map(|a| a.1);
        let new = NEW.into_iter().filter(|_| args.new_start);
        new.chain(args.tries.iter().filter_map(|t| named(t))).fold(0, |all, t| all | 1 << t as u32)
    }

    pub fn on(self) -> bool {
        TRIES.load(Relaxed) & 1 << self as u32 != 0
    }
}

/// Seconds since the system began the program.
pub fn seconds() -> f32 {
    BEGAN.elapsed().as_secs_f32()
}

/// How old this program is, where the system tells it.
#[cfg(any(target_os = "android", target_os = "linux"))]
fn age() -> Option<Duration> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // SAFETY: only numbers and a place for the time go in.
    let (each, now) = unsafe {
        let mut now: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut now);
        (libc::sysconf(libc::_SC_CLK_TCK), now)
    };
    let began = born(&stat)? as f64 / each.max(1) as f64;
    let age = now.tv_sec as f64 + now.tv_nsec as f64 / 1e9 - began;
    // Anything else is a mistake of the system.
    (0.0..20.0).contains(&age).then(|| Duration::from_secs_f64(age))
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
fn age() -> Option<Duration> {
    None
}

/// The moment in which a program began, in ticks since the system did, from its line of numbers. Its name, in brackets, may
/// have brackets and spaces of its own.
#[cfg_attr(not(any(target_os = "android", target_os = "linux")), allow(dead_code))]
fn born(stat: &str) -> Option<u64> {
    stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()
}

/// What a thread has used up to a moment.
#[derive(Clone, Copy)]
pub struct Look {
    at: Instant,
    used: Option<[f32; 4]>,
}

impl Look {
    pub fn now() -> Self {
        Look { at: Instant::now(), used: used() }
    }

    /// Milliseconds since then, and what the thread used in them, where the system tells it.
    pub fn lap(&mut self) -> (f32, Option<[f32; 4]>) {
        let last = std::mem::replace(self, Look::now());
        let ms = (self.at - last.at).as_secs_f32() * 1000.0;
        (ms, last.used.zip(self.used).map(|(a, b)| std::array::from_fn(|i| b[i] - a[i])))
    }

    fn milliseconds(&self) -> f32 {
        self.at.elapsed().as_secs_f32() * 1000.0
    }

    /// The time since then, and whether the thread worked in it, waited for others, or for the storage.
    fn tell(&self) -> String {
        let ms = self.milliseconds();
        match (self.used, used()) {
            (Some(a), Some(b)) => format!(
                "{ms:.1} ms, {:.1} of work and {:.1} in the system, read from the storage {} times, waited {} times",
                b[0] - a[0],
                b[1] - a[1],
                b[2] - a[2],
                b[3] - a[3]
            ),
            _ => format!("{ms:.1} ms"),
        }
    }
}

/// Milliseconds of work, milliseconds in the system, pages that had to be read, and pauses of this thread.
#[cfg(any(target_os = "android", target_os = "linux"))]
fn used() -> Option<[f32; 4]> {
    /// Only this thread. The library with the names of the system does not know it everywhere.
    const THREAD: libc::c_int = 1;
    // SAFETY: the system fills in all of it, or says that it did not.
    let all = unsafe {
        let mut all: libc::rusage = std::mem::zeroed();
        (libc::getrusage(THREAD, &mut all) == 0).then_some(all)?
    };
    let ms = |t: libc::timeval| t.tv_sec as f32 * 1000.0 + t.tv_usec as f32 / 1000.0;
    Some([ms(all.ru_utime), ms(all.ru_stime), all.ru_majflt as f32, all.ru_nvcsw as f32])
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
fn used() -> Option<[f32; 4]> {
    None
}

/// Keeps what a part of the start took, with `--pace`. There is no log yet when the first parts are done.
pub fn note(what: &str, from: &Look) {
    if TELLS.load(Relaxed) {
        let line = format!("{what}, until {:.2} s: {}", seconds(), from.tell());
        NOTES.lock().unwrap_or_else(PoisonError::into_inner).push(line);
    }
}

/// A moment between two systems.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct Mark(usize);

/// How long each system of a schedule takes the first time. Such a program does not know the names of the engine's systems, so
/// they are told by their place in the order. With the feature `bevy/debug` it knows them.
pub struct Parts {
    what: String,
    names: Vec<String>,
    marks: Arc<Mutex<Vec<(usize, Instant)>>>,
}

impl Parts {
    /// Puts the marks in, before the schedule runs.
    pub fn of(world: &mut World, label: impl ScheduleLabel) -> Self {
        let (what, marks) = (format!("{label:?}"), Arc::<Mutex<Vec<_>>>::default());
        let from = Look::now();
        let names = world.schedule_scope(label, |world, s| {
            if let Err(e) = s.initialize(world) {
                error!("{what} cannot be measured: {e}");
            }
            note(&format!("putting {what} in order"), &from);
            let all: Vec<_> = s
                .systems()
                .into_iter()
                .flatten()
                .map(|(_, s)| (s.name().to_string(), s.default_system_sets()))
                .collect();
            let single = |sets: &Vec<InternedSystemSet>| {
                sets.first().filter(|own| all.iter().filter(|a| a.1.first() == Some(*own)).count() == 1).copied()
            };
            let mut before: Option<(usize, InternedSystemSet)> = None;
            for (n, (_, sets)) in all.iter().enumerate() {
                let Some(own) = single(sets) else { continue };
                let look = |n: usize| {
                    let marks = marks.clone();
                    move || marks.lock().unwrap_or_else(PoisonError::into_inner).push((n, Instant::now()))
                };
                let mut mark = look(n).in_set(Mark(n)).before_ignore_deferred(own);
                if let Some((m, old)) = before.replace((n, own)) {
                    mark = mark.after_ignore_deferred(old).after_ignore_deferred(Mark(m));
                }
                s.add_systems(mark);
            }
            if let Some((_, last)) = before {
                let marks = marks.clone();
                s.add_systems(
                    (move || marks.lock().unwrap_or_else(PoisonError::into_inner).push((usize::MAX, Instant::now())))
                        .after_ignore_deferred(last),
                );
            }
            // The marks have to find their place too, and that is no part of the start.
            if let Err(e) = s.initialize(world) {
                error!("{what} has no place for the marks: {e}");
            }
            all.into_iter().map(|a| a.0).collect()
        });
        Parts { what, names, marks }
    }

    /// The longest, each with its place in the order.
    fn longest(&self) -> Vec<(usize, f32)> {
        let marks = self.marks.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all: Vec<_> = marks.windows(2).map(|w| (w[0].0, (w[1].1 - w[0].1).as_secs_f32() * 1000.0)).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all
    }

    pub fn tell(&self) {
        let all = self.longest();
        let sum: f32 = all.iter().map(|a| a.1).sum();
        info!("start: {}, {} systems in {sum:.1} ms", self.what, self.names.len());
        for (n, ms) in all.iter().take(12) {
            info!("start: {} number {n}, {ms:.1} ms: {}", self.what, self.names.get(*n).map_or("", |n| n));
        }
    }
}

/// What the game and the drawing know of each other in the first seconds.
#[derive(Resource, Clone, Default)]
pub struct First(Arc<[AtomicBool; 2]>);

impl First {
    /// Says whether all is there that makes pictures slow when it comes.
    pub fn there(&self, all: bool) {
        self.0[0].store(all, Relaxed);
    }

    /// Whether somebody sees the pictures already, and more work than usual belongs into several of them.
    pub fn careful(&self) -> bool {
        Try::Hold.on() && self.0[1].load(Relaxed)
    }
}

/// The picture of the screen that is drawn again and again until it is good enough to be seen.
#[derive(Resource, Default)]
struct Held {
    first: First,
    picture: Option<(Entity, SurfaceTexture)>,
    count: Count,
    last: Option<Instant>,
}

/// The pictures that nobody saw.
#[derive(Debug, Default)]
struct Count {
    all: u32,
    longest: f32,
    row: u32,
}

impl Count {
    /// One more picture is drawn: why it should be the first that is seen, if it should.
    fn step(&mut self, ms: f32, there: bool, seconds: f32) -> Option<&'static str> {
        self.row = if there && ms <= QUICK { self.row + 1 } else { 0 };
        let why = if self.row >= IN_A_ROW {
            Some("the slow ones are over")
        } else if seconds >= LATEST {
            Some("nobody waits longer")
        } else {
            None
        };
        if why.is_none() {
            (self.all, self.longest) = (self.all + 1, self.longest.max(ms));
        }
        why
    }
}

pub struct StartPlugin;

impl Plugin for StartPlugin {
    fn build(&self, app: &mut App) {
        let first = First::default();
        app.insert_resource(first.clone()).add_systems(Last, tell);
        if !Try::Hold.on() {
            return;
        }
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            let end = RenderGraphSystems::Submit;
            render
                .insert_resource(Held { first, ..default() })
                .add_systems(
                    RenderGraph,
                    keep.after(end).in_set(RenderGraphSystems::Finish).run_if(resource_exists::<Held>),
                )
                .add_systems(Render, give_back.in_set(RenderSystems::Cleanup).run_if(resource_exists::<Held>));
        }
    }
}

/// Takes the finished picture away before the engine hands it to the screen.
fn keep(
    mut commands: Commands,
    mut held: ResMut<Held>,
    mut windows: Query<(Entity, &mut ExtractedWindow)>,
    card: Res<RenderDevice>,
) {
    let Some((window, mut w)) = windows.iter_mut().find(|(_, w)| w.swap_chain_texture.is_some()) else { return };
    // Nothing else holds the processor back when the card has not finished the picture before.
    if let Err(e) = card.poll(PollType::wait_indefinitely()) {
        warn!("the card does not say when it is ready: {e}");
    }
    // What was before the first picture is none.
    let ms = held.last.map_or(f32::MAX, |l| l.elapsed().as_secs_f32() * 1000.0);
    let there = held.first.0[0].load(Relaxed);
    if let Some(why) = held.count.step(ms, there, seconds()) {
        let Count { all, .. } = held.count;
        info!("the first picture is shown {:.2} s after the start, {why}; {all} before it were only drawn", seconds());
        held.first.0[1].store(true, Relaxed);
        commands.remove_resource::<Held>();
        return;
    }
    if let Some(rest) = held.last.and_then(|l| LEAST.checked_sub(l.elapsed())) {
        thread::sleep(rest);
    }
    held.last = Some(Instant::now());
    held.picture = w.swap_chain_texture.take().map(|p| (window, p));
}

/// Puts it back, so that the next one is painted over it.
fn give_back(mut held: ResMut<Held>, mut windows: Query<&mut ExtractedWindow>) {
    if let Some((window, picture)) = held.picture.take()
        && let Ok(mut w) = windows.get_mut(window)
    {
        w.swap_chain_texture = Some(picture);
    }
}

/// Prints what was noted.
fn tell() {
    if TELLS.load(Relaxed) {
        let all = std::mem::take(&mut *NOTES.lock().unwrap_or_else(PoisonError::into_inner));
        all.iter().for_each(|n| info!("start: {n}"));
    }
}

#[cfg(target_os = "android")]
mod android {
    /// Asks the system to read the program from the storage now, and not page by page when each is needed.
    pub fn read_ahead() -> usize {
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        let mut size = 0;
        for (from, to) in super::own(&maps, read_ahead as *const () as usize) {
            // SAFETY: the whole range is the program itself, which stays, and this is only advice.
            if unsafe { libc::madvise(from as *mut libc::c_void, to - from, libc::MADV_WILLNEED) } == 0 {
                size += to - from;
            }
        }
        size
    }
}

/// Where the file that holds this address lies in memory. On Android it is a part of the package.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn own(maps: &str, address: usize) -> Vec<(usize, usize)> {
    let read = |line: &str| {
        let mut parts = line.split_whitespace();
        let (from, to) = parts.next()?.split_once('-')?;
        let range = (usize::from_str_radix(from, 16).ok()?, usize::from_str_radix(to, 16).ok()?);
        // Rights, offset, device and number come before the name.
        Some((range, parts.nth(4)?.to_string()))
    };
    let all: Vec<_> = maps.lines().filter_map(read).collect();
    let Some(name) = all.iter().find(|((from, to), _)| (*from..*to).contains(&address)).map(|a| a.1.clone()) else {
        return vec![];
    };
    all.into_iter().filter(|a| a.1 == name).map(|a| a.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_picture_comes_after_the_slow_ones_and_never_later_than_it_may() {
        let mut c = Count::default();
        // Quick ones do not count while something is still to come.
        assert!((0..10).all(|_| c.step(9.0, false, 1.0).is_none()));
        for ms in [128.0, 20.0, 20.0, 273.0, 20.0, 24.9] {
            assert_eq!(c.step(ms, true, 1.5), None);
        }
        assert_eq!(c.step(19.0, true, 1.6), Some("the slow ones are over"));
        assert_eq!((c.all, c.longest), (16, 273.0));
        let mut c = Count::default();
        assert_eq!(c.step(200.0, false, 2.59), None);
        assert_eq!(c.step(200.0, false, 2.79), Some("nobody waits longer"));
    }

    #[test]
    fn every_trial_can_be_asked_for_alone() {
        let of = |new_start, tries: &str| {
            Try::asked(&Args { new_start, tries: tries.split(',').map(String::from).collect(), ..default() })
        };
        assert_eq!((of(false, ""), of(false, "what")), (0, 0));
        assert_eq!(of(true, ""), of(false, "hold,ahead,sound,own,lift"));
        for (i, (name, what)) in Try::ALL.into_iter().enumerate() {
            assert_eq!((what as usize, of(false, name)), (i, 1 << i));
        }
    }

    #[test]
    fn the_longest_part_is_found() {
        fn short() {}
        fn long() {
            thread::sleep(Duration::from_millis(30));
        }
        fn end() {}
        let mut world = World::new();
        let mut all = Schedule::new(Update);
        // One that is there twice cannot be told from the other, and counts to the one before.
        all.add_systems((short, end, long, end).chain());
        world.add_schedule(all);
        let parts = Parts::of(&mut world, Update);
        world.run_schedule(Update);
        let longest = parts.longest();
        assert!(longest[0].0 == 2 && longest[0].1 >= 30.0, "{longest:?}");
        assert_eq!((parts.names.len(), longest.len()), (4, 2));
    }

    #[test]
    fn the_program_knows_when_it_began() {
        let stat = "4711 (a (b) c) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 50211595 20 21";
        assert_eq!(born(stat), Some(50_211_595));
        assert_eq!(born("nothing"), None);
        assert!(seconds() < 600.0);
    }

    #[test]
    fn the_program_finds_itself_in_memory() {
        let maps = "1000-2000 r--p 00000000 fe:01 77 /data/app/x/base.apk\n\
            2000-5000 r-xp 00001000 fe:01 77 /data/app/x/base.apk\n\
            5000-6000 rw-p 00000000 00:00 0\n\
            7000-8000 r-xp 00000000 fe:01 78 /system/lib64/libc.so\n";
        assert_eq!(own(maps, 0x2100), [(0x1000, 0x2000), (0x2000, 0x5000)]);
        assert!(own(maps, 0x5100).is_empty() && own(maps, 0x9000).is_empty());
    }
}
