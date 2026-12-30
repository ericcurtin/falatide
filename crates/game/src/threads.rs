// SPDX-License-Identifier: Apache-2.0
//! On a phone other apps start work of their own while the game runs. Android lifts only the first thread
//! of an app above theirs, and the game draws in others. So the threads that a picture waits for are lifted too, and
//! there are as few of them as possible.

use crate::start::Try;
use bevy::{
    app::TaskPoolThreadAssignmentPolicy,
    ecs::schedule::{ScheduleCleanupPolicy, Schedules, SingleThreadedExecutor},
    prelude::*,
    render::RenderApp,
    tasks::{AsyncComputeTaskPool, IoTaskPool},
    transform::{
        components::TransformTreeChanged,
        systems::{mark_dirty_trees, propagate_parent_transforms},
    },
};
use std::{
    sync::{
        Arc, LazyLock, Mutex,
        mpsc::{SendError, Sender, channel},
    },
    thread,
};

/// One helper for the work of a picture instead of one for each core: a picture is ready when the last of them is.
pub fn few() -> TaskPoolPlugin {
    let some = |n| TaskPoolThreadAssignmentPolicy {
        min_threads: n,
        max_threads: n,
        percent: 1.0,
        on_thread_spawn: None,
        on_thread_destroy: None,
    };
    let task_pool_options = TaskPoolOptions { io: some(1), async_compute: some(2), compute: some(1), ..default() };
    TaskPoolPlugin { task_pool_options }
}

/// Most systems take less time than waking another thread for them. So the game has one thread and the drawing another,
/// for all that is there when this is called.
pub fn one_after_the_other(app: &mut App) {
    app.world_mut().schedule_scope(PostUpdate, |world, s| {
        if let Err(e) = s.remove_systems_in_set(mark_dirty_trees, world, ScheduleCleanupPolicy::RemoveSystemsOnly) {
            error!("what moves is looked for twice: {e}");
        }
    });
    app.add_systems(PostUpdate, mark.in_set(TransformSystems::Propagate).before(propagate_parent_transforms));
    let one = |world: &mut World| {
        if let Some(mut all) = world.get_resource_mut::<Schedules>() {
            all.iter_mut().for_each(|(_, s)| _ = s.set_executor(SingleThreadedExecutor::new()));
        }
    };
    one(app.world_mut());
    // Apple gives the picture of the screen only to the first thread of a program, and the engine goes there from others.
    if !cfg!(any(target_os = "ios", target_os = "macos")) {
        app.get_sub_app_mut(RenderApp).into_iter().for_each(|r| one(r.world_mut()));
    }
}

/// Marks what has moved, and all that it belongs to, for the engine. Its own system asks two other threads, for a few
/// dozen things.
fn mark(
    moved: Query<Entity, Or<(Changed<Transform>, Changed<ChildOf>, Added<GlobalTransform>)>>,
    mut left: RemovedComponents<ChildOf>,
    mut trees: Query<&mut TransformTreeChanged>,
    parents: Query<&ChildOf>,
) {
    for e in moved.iter().chain(left.read()) {
        let mut next = Some(e);
        while let Some(e) = next {
            let Ok(mut tree) = trees.get_mut(e) else { break };
            // Somebody else has come by here in this picture.
            if tree.is_changed() && !tree.is_added() {
                break;
            }
            tree.set_changed();
            next = parents.get(e).ok().map(ChildOf::parent);
        }
    }
}

/// Behind the game, but not behind everything else on a phone. A new thread has the rank of the one that made it.
#[cfg(target_os = "android")]
pub fn step_back() {
    // SAFETY: only numbers go in, and a refusal changes nothing.
    unsafe { libc::setpriority(libc::PRIO_PROCESS, libc::gettid() as libc::id_t, 4) };
}

#[cfg(not(target_os = "android"))]
pub fn step_back() {}

type Job = Box<dyn FnOnce() + Send>;

/// Does this beside the game. The engine has a pool for it, but on a phone that has two threads which prepare the shaders
/// as well, and at the start those would wait behind sounds and small pictures. So the rest has two threads of its own.
pub fn aside(job: impl FnOnce() + Send + 'static) {
    if Try::Own.on() {
        own(Box::new(job));
    } else {
        AsyncComputeTaskPool::get_or_init(Default::default).spawn(async move { job() }).detach();
    }
}

/// The same for work with large files. On a phone the engine has one thread that reads files, and at the start it reads
/// all that the first picture needs.
pub fn apart(job: impl FnOnce() + Send + 'static) {
    if !Try::Own.on() {
        return IoTaskPool::get_or_init(Default::default).spawn(async move { job() }).detach();
    }
    let job = Arc::new(Mutex::new(Some(Box::new(job) as Job)));
    let mine = job.clone();
    let work = move || {
        step_back();
        once(&mine);
    };
    if let Err(e) = thread::Builder::new().name("apart".into()).spawn(work) {
        warn!("the game waits for its files: {e}");
        once(&job);
    }
}

fn once(job: &Mutex<Option<Job>>) {
    let job = job.lock().ok().and_then(|mut j| j.take());
    job.into_iter().for_each(|job| job());
}

fn own(job: Job) {
    static JOBS: LazyLock<Sender<Job>> = LazyLock::new(|| {
        let (send, get) = channel::<Job>();
        let get = Arc::new(Mutex::new(get));
        for _ in 0..2 {
            let get = get.clone();
            let next = move || get.lock().ok()?.recv().ok();
            let work = move || {
                step_back();
                std::iter::from_fn(&next).for_each(|job| job());
            };
            if let Err(e) = thread::Builder::new().name("aside".into()).spawn(work) {
                error!("nobody works beside the game: {e}");
            }
        }
        send
    });
    // Without a thread it is done here and now.
    if let Err(SendError(job)) = JOBS.send(Box::new(job)) {
        job();
    }
}

pub struct ThreadsPlugin;

impl Plugin for ThreadsPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_os = "android")]
        {
            use crate::warm::Ready;
            if Try::Lift.on() {
                android::lift_aside();
            } else {
                app.add_systems(Update, android::lift);
            }
            if Try::Behind.on() {
                android::back();
                app.add_systems(Update, android::over.run_if(resource_added::<Ready>));
            }
        }
        #[cfg(not(target_os = "android"))]
        let _ = app;
    }
}

/// Whether a picture waits for the thread with this name. The system cuts names after 15 letters.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn matters(name: &str) -> bool {
    ["android_main", "Render thread", "Compute Task Po", "mali-cmar-backe"].iter().any(|n| name.trim() == *n)
}

/// Whether the thread with this name prepares shaders, for the engine or in the driver of the card.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn prepares(name: &str) -> bool {
    ["Async Compute T", "mali-cmar-backe"].iter().any(|n| name.trim() == *n)
}

#[cfg(target_os = "android")]
mod android {
    use crate::start::Try;
    use bevy::prelude::*;
    use std::{
        collections::HashSet,
        sync::atomic::{AtomicBool, Ordering::Relaxed},
        thread,
        time::Duration,
    };

    /// What Android gives to threads that draw.
    const DISPLAY: i32 = -10;

    /// Some threads begin later than others, so it looks a few times. Not with `--try lift`.
    pub fn lift(time: Res<Time<Real>>, mut looked: Local<u32>) {
        const TIMES: [f32; 4] = [0.5, 3.0, 10.0, 30.0];
        if TIMES.get(*looked as usize).is_none_or(|t| time.elapsed_secs() < *t) {
            return;
        }
        *looked += 1;
        let lifted = look(&mut HashSet::new());
        info!("{lifted} threads work for the picture");
    }

    /// Looks beside the game, from the first moment on and often: such a look reads two files for each of sixty threads.
    pub fn lift_aside() {
        let work = || {
            super::step_back();
            let mut done = HashSet::new();
            let often = std::iter::repeat_n(Duration::from_millis(150), 20);
            for wait in often.chain([7, 20, 60].map(Duration::from_secs)) {
                look(&mut done);
                thread::sleep(wait);
            }
            look(&mut done);
            info!("{} threads work for the picture", done.len());
        };
        if let Err(e) = thread::Builder::new().name("lift".into()).spawn(work) {
            warn!("no thread is lifted: {e}");
        }
    }

    /// Whether the mist has lifted.
    static OVER: AtomicBool = AtomicBool::new(false);

    pub fn over() {
        OVER.store(true, Relaxed);
    }

    /// Puts the threads that prepare shaders behind the drawing, as soon as each of them is there. When the mist lifts they
    /// get their usual place again. A look reads a file for each of sixty threads, so it is done beside the game.
    pub fn back() {
        let work = || {
            super::step_back();
            let mut done = HashSet::new();
            loop {
                let over = OVER.load(Relaxed);
                for (id, name) in threads() {
                    if !super::prepares(&name) || !over && done.contains(&id) {
                        continue;
                    }
                    let rank = match name.trim() {
                        _ if !over => 4,
                        "mali-cmar-backe" => DISPLAY,
                        _ => 0,
                    };
                    // SAFETY: only numbers go in, and a refusal changes nothing.
                    if unsafe { libc::setpriority(libc::PRIO_PROCESS, id, rank) } == 0 {
                        done.insert(id);
                    }
                }
                if over {
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
            info!("{} threads prepared shaders behind the drawing", done.len());
        };
        if let Err(e) = thread::Builder::new().name("back".into()).spawn(work) {
            warn!("the shaders stay beside the drawing: {e}");
        }
    }

    /// All threads of the game, with their names.
    fn threads() -> impl Iterator<Item = (libc::id_t, String)> {
        std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten().filter_map(|task| {
            let id = task.file_name().to_string_lossy().parse::<libc::id_t>().ok()?;
            Some((id, std::fs::read_to_string(task.path().join("comm")).unwrap_or_default()))
        })
    }

    /// Lifts those that are not in the list, and puts them there.
    fn look(done: &mut HashSet<libc::id_t>) -> usize {
        for (id, name) in threads() {
            if done.contains(&id) {
                continue;
            }
            // Those that stand behind for now are lifted by whoever put them there.
            if Try::Behind.on() && super::prepares(&name) {
                continue;
            }
            // SAFETY: only numbers go in, and a refusal changes nothing.
            if super::matters(&name) && unsafe { libc::setpriority(libc::PRIO_PROCESS, id, DISPLAY) } == 0 {
                done.insert(id);
            }
        }
        done.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same things move as with the engine alone, whatever moves, comes, goes or gets another place in the tree.
    #[test]
    fn everything_is_where_the_engine_puts_it() {
        let make = |own: bool| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, TransformPlugin));
            if own {
                one_after_the_other(&mut app);
            }
            let mut all: Vec<Entity> = vec![];
            for i in 0..40_usize {
                let e = app.world_mut().spawn(Transform::from_xyz(i as f32, 1.0, 0.0)).id();
                if i % 4 > 0 {
                    app.world_mut().entity_mut(e).insert(ChildOf(all[i - 1]));
                }
                all.push(e);
            }
            (app, all)
        };
        let (mut a, all) = make(false);
        let (mut b, same) = make(true);
        assert_eq!(all, same);
        let mut n = 7_usize;
        for step in 0..60 {
            for app in [&mut a, &mut b] {
                let world = app.world_mut();
                world.get_mut::<Transform>(all[n % 40]).unwrap().rotate_y(0.3);
                if step % 7 == 3 {
                    world.entity_mut(all[n % 40]).remove::<ChildOf>();
                }
                if step % 7 == 5 {
                    // Under one of another tree that is a root for sure.
                    let root =
                        (0..40).find(|i| world.get::<ChildOf>(all[*i]).is_none() && i / 4 != n % 40 / 4).unwrap();
                    world.entity_mut(all[n % 40]).insert(ChildOf(all[root]));
                }
                app.update();
            }
            for e in &all {
                let at = [&a, &b].map(|app| *app.world().get::<GlobalTransform>(*e).unwrap());
                assert_eq!(at[0], at[1], "{step}");
            }
            n = n * 31 + 11 + step;
            n %= 1000;
        }
    }

    #[test]
    fn work_beside_the_game_is_done_by_two_at_once() {
        let (send, get) = channel();
        // Each waits for the other, so one thread alone would never end.
        let both = Arc::new(std::sync::Barrier::new(2));
        for n in 0..10 {
            let (send, both) = (send.clone(), both.clone());
            own(Box::new(move || {
                both.wait();
                send.send((n, thread::current().name().map(String::from))).unwrap();
            }));
        }
        let wait = std::time::Duration::from_secs(20);
        let mut all: Vec<_> = (0..10).map(|_| get.recv_timeout(wait).unwrap()).collect();
        all.sort();
        assert!(all.iter().enumerate().all(|(i, (n, name))| i == *n && name.as_deref() == Some("aside")), "{all:?}");
    }

    #[test]
    fn the_threads_of_a_picture_are_known() {
        assert!(matters("Render thread\n") && matters("android_main") && matters("Compute Task Po"));
        assert!(prepares("Async Compute T\n") && prepares("mali-cmar-backe") && !prepares("Render thread"));
        assert!(!matters("Async Compute T") && !matters("AudioTrack") && !matters("download"));
    }
}
