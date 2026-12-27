// SPDX-License-Identifier: Apache-2.0
//! Leaving the game: a computer closes it, and Android puts it in the background, as it does with other apps.

use bevy::{
    prelude::*,
    window::AppLifecycle,
    winit::{UpdateMode, WinitSettings},
};
use std::time::Duration;

/// A phone may end a game in the background at any time and without a word. So whatever is new is written before it
/// goes there.
pub fn write_before_rest(mut news: MessageReader<AppLifecycle>, book: Res<crate::book::Book>) {
    // The engine never says `WillSuspend`, though it knows the word.
    if news.read().any(|n| *n == AppLifecycle::Suspended) {
        book.finish();
    }
}

/// Without the focus the engine wakes 60 times a second, even in the background, where no picture is drawn.
pub fn sleep(mut news: MessageReader<AppLifecycle>, mut settings: ResMut<WinitSettings>) {
    match news.read().last() {
        Some(AppLifecycle::Suspended) => settings.unfocused_mode = UpdateMode::reactive_low_power(Duration::MAX),
        Some(AppLifecycle::Running) => *settings = WinitSettings::default(),
        _ => {}
    }
}

#[cfg(not(target_os = "android"))]
pub fn leave(exit: &mut MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}

/// Runs after everything else of a picture.
#[cfg(not(target_os = "android"))]
#[derive(bevy::ecs::schedule::ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct End;

/// Ends the program as soon as anybody asks for it. Threads beside the game may still prepare shaders, and some
/// graphics drivers crash when they are tidied away under such a thread. So nothing is tidied, only the save is
/// written before.
#[cfg(not(target_os = "android"))]
pub fn at_once(app: &mut App) {
    use bevy::app::MainScheduleOrder;
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(Last, End);
    app.add_systems(End, |mut asked: MessageReader<AppExit>, book: Res<crate::book::Book>| {
        let Some(exit) = asked.read().next() else { return };
        book.finish();
        let code = if let AppExit::Error(code) = exit { i32::from(code.get()) } else { 0 };
        #[cfg(unix)]
        // SAFETY: ends the program, nothing runs after it.
        unsafe {
            libc::_exit(code)
        }
        #[cfg(not(unix))]
        std::process::exit(code)
    });
}

#[cfg(target_os = "android")]
pub fn leave(_: &mut MessageWriter<AppExit>) {
    android::to_background();
}

#[cfg(target_os = "android")]
pub mod android {
    use super::*;
    use bevy::android::ANDROID_APP;
    use jni::{Env, JavaVM, errors::Result, jni_sig, jni_str, objects::JObject, refs::Global};
    use std::{thread, time::Duration};

    /// Calls something of the activity.
    fn activity<T>(call: impl FnOnce(&mut Env, &JObject) -> Result<T>) -> Option<T> {
        let app = ANDROID_APP.get()?;
        // SAFETY: the machine this app runs in.
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let done = vm.attach_current_thread(|env| {
            // SAFETY: a global reference that lives as long as `app`.
            let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
            call(env, activity.as_ref())
        });
        done.inspect_err(|e| warn!("Android did not answer: {e}")).ok()
    }

    pub fn to_background() {
        let Some(app) = ANDROID_APP.get() else { return };
        app.run_on_java_main_thread(Box::new(|| {
            activity(|env, a| env.call_method(a, jni_str!("moveTaskToBack"), jni_sig!("(Z)Z"), &[true.into()])?.z());
        }));
    }

    /// Android can close the screen of the game and keep the program, which cannot open a second one.
    /// So the program ends with its screen, and the next start is a fresh one.
    pub fn end_with_screen() {
        thread::spawn(|| {
            while activity(|env, a| env.call_method(a, jni_str!("isDestroyed"), jni_sig!("()Z"), &[])?.z())
                != Some(true)
            {
                thread::sleep(Duration::from_secs(1));
            }
            end();
        });
    }

    pub fn end() -> ! {
        // Time for a save that has begun. Tidying up while the graphics driver works can crash, so there is none.
        thread::sleep(Duration::from_millis(300));
        // SAFETY: ends the program, nothing runs after it.
        unsafe { libc::_exit(0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{args::Args, book::Book};

    #[test]
    fn a_phone_writes_the_save_before_it_rests() {
        let dir = std::env::temp_dir().join(format!("falatide-rest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut book = Book::open(&Args { save: dir.to_str().map(String::from), ..default() });
        // An answer whose write beside the game has not come to its turn.
        (book.save.started, book.save.writes) = (true, 1);
        let mut app = App::new();
        app.add_message::<AppLifecycle>().insert_resource(book).add_systems(Last, write_before_rest);
        app.update();
        assert!(!dir.exists());
        app.world_mut().write_message(AppLifecycle::Suspended);
        app.update();
        assert!(falatide_core::store::Store::at(&dir).load().started);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
