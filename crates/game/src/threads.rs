// SPDX-License-Identifier: Apache-2.0
//! On a phone other apps start work of their own while the game runs. Android lifts only the first thread
//! of an app above theirs, and the game draws in others. So the threads that a picture waits for are lifted too, and
//! there are as few of them as possible.

use bevy::{app::TaskPoolThreadAssignmentPolicy, prelude::*};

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

pub struct ThreadsPlugin;

impl Plugin for ThreadsPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_os = "android")]
        app.add_systems(Update, android::lift);
        #[cfg(not(target_os = "android"))]
        let _ = app;
    }
}

/// Whether a picture waits for the thread with this name. The system cuts names after 15 letters.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn matters(name: &str) -> bool {
    ["android_main", "Render thread", "Compute Task Po", "mali-cmar-backe"].iter().any(|n| name.trim() == *n)
}

#[cfg(target_os = "android")]
mod android {
    use bevy::prelude::*;

    /// What Android gives to threads that draw.
    const DISPLAY: i32 = -10;

    /// Some threads begin later than others, so it looks a few times.
    pub fn lift(time: Res<Time<Real>>, mut looked: Local<u32>) {
        const TIMES: [f32; 4] = [0.5, 3.0, 10.0, 30.0];
        if TIMES.get(*looked as usize).is_none_or(|t| time.elapsed_secs() < *t) {
            return;
        }
        *looked += 1;
        let mut lifted = 0;
        for task in std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten() {
            let name = std::fs::read_to_string(task.path().join("comm")).unwrap_or_default();
            let id = task.file_name().to_string_lossy().parse::<libc::id_t>();
            if let (true, Ok(id)) = (super::matters(&name), id) {
                // SAFETY: only numbers go in, and a refusal changes nothing.
                lifted += i32::from(unsafe { libc::setpriority(libc::PRIO_PROCESS, id, DISPLAY) } == 0);
            }
        }
        info!("{lifted} threads work for the picture");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_threads_of_a_picture_are_known() {
        assert!(matters("Render thread\n") && matters("android_main") && matters("Compute Task Po"));
        assert!(!matters("Async Compute T") && !matters("AudioTrack") && !matters("download"));
    }
}
