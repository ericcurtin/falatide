// SPDX-License-Identifier: Apache-2.0
//! How far camera holes, round corners and system bars reach into the screen. The world is
//! drawn below them, text and buttons stay clear. And how often the screen of a phone shows a new picture.

use bevy::prelude::*;

/// Physical pixels from each edge.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Insets {
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    pub const fn new([left, top, right, bottom]: [f32; 4]) -> Self {
        Self { left, top, right, bottom }
    }

    /// The same in units of the interface.
    pub fn units(&self, w: &Window, unit: f32) -> Insets {
        let k = 1.0 / (w.scale_factor() * unit);
        Insets { left: self.left * k, top: self.top * k, right: self.right * k, bottom: self.bottom * k }
    }

    /// Where something may stand on a screen: this far from its edges, and off holes and bars. All in the same units.
    pub fn inside(&self, screen: Vec2, edge: f32) -> Rect {
        let off = |inset: f32| edge.max(if inset > 0.0 { inset + 2.0 } else { 0.0 });
        Rect::from_corners(
            Vec2::new(off(self.left), off(self.top)),
            Vec2::new(screen.x - off(self.right), screen.y - off(self.bottom)),
        )
    }
}

pub struct InsetsPlugin;

impl Plugin for InsetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Insets>().add_systems(PreUpdate, pretend);
        #[cfg(target_os = "android")]
        app.add_systems(PreUpdate, android::read);
        #[cfg(target_os = "ios")]
        app.add_systems(PreUpdate, ios);
    }
}

/// On a computer, to see how it looks on a phone with holes and bars.
fn pretend(
    args: Res<crate::args::Args>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut insets: ResMut<Insets>,
) {
    if let (Some(holes), Ok(w)) = (args.holes, windows.single()) {
        insets.set_if_neq(Insets::new(holes.map(|h| h * w.scale_factor())));
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use bevy::android::{ANDROID_APP, android_activity::AndroidApp};
    use jni::{Env, JavaVM, errors::Result, jni_sig, jni_str, objects::JObject, refs::Global};
    use std::sync::Mutex;

    static SEEN: Mutex<Option<Insets>> = Mutex::new(None);

    /// Turning the phone from one landscape to the other sends no event, so this asks again and again.
    pub fn read(
        mut insets: ResMut<Insets>,
        time: Res<Time<Real>>,
        args: Res<crate::args::Args>,
        mut wait: Local<f32>,
        mut last: Local<Insets>,
    ) {
        if let Some(new) = SEEN.lock().ok().and_then(|mut s| s.take()) {
            *last = new;
        }
        let new = *last;
        if *insets != new {
            info!("free of holes and bars: {new:?}");
            *insets = new;
        }
        *wait -= time.delta_secs();
        if *wait > 0.0 {
            return;
        }
        *wait = 0.3;
        let Some(app) = ANDROID_APP.get() else { return };
        let own = app.clone();
        let rate = args.refresh.unwrap_or(60.0);
        // The window belongs to the Java main thread.
        app.run_on_java_main_thread(Box::new(move || {
            // SAFETY: the machine this app runs in.
            let vm = unsafe { JavaVM::from_raw(own.vm_as_ptr().cast()) };
            let ask = |env: &mut Env| {
                if let Err(e) = steady(env, &own, rate) {
                    // Without it the game goes on as before.
                    env.exception_clear();
                    warn_once!("the screen keeps its own pace: {e}");
                }
                measure(env, &own)
            };
            match vm.attach_current_thread(ask) {
                Ok(Some(new)) => _ = SEEN.lock().map(|mut s| *s = Some(new)),
                Ok(None) => {}
                Err(e) => warn_once!("cannot read the insets of the window: {e}"),
            }
        }));
    }

    /// A screen that could show 90 pictures a second shows each of the 60 of the game for one or for two of its turns, and
    /// what moves stutters. So it is asked for as many as the game has.
    fn steady(env: &mut Env, app: &AndroidApp, rate: f32) -> Result<()> {
        if rate <= 0.0 {
            return Ok(());
        }
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        // SAFETY: a global reference that lives as long as `app`.
        let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
        let window =
            env.call_method(activity.as_ref(), jni_str!("getWindow"), jni_sig!("()Landroid/view/Window;"), &[])?.l()?;
        let sig = jni_sig!("()Landroid/view/WindowManager$LayoutParams;");
        let all = env.call_method(&window, jni_str!("getAttributes"), sig, &[])?.l()?;
        let name = jni_str!("preferredRefreshRate");
        if env.get_field(&all, name, jni_sig!("F"))?.f()? == rate {
            return Ok(());
        }
        env.set_field(&all, name, jni_sig!("F"), rate.into())?;
        let sig = jni_sig!("(Landroid/view/WindowManager$LayoutParams;)V");
        env.call_method(&window, jni_str!("setAttributes"), sig, &[(&all).into()])?;
        info!("the screen is asked for {rate} pictures a second");
        Ok(())
    }

    fn measure(env: &mut Env, app: &AndroidApp) -> Result<Option<Insets>> {
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        // SAFETY: a global reference that lives as long as `app`.
        let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
        let window =
            env.call_method(activity.as_ref(), jni_str!("getWindow"), jni_sig!("()Landroid/view/Window;"), &[])?.l()?;
        let view = env.call_method(&window, jni_str!("getDecorView"), jni_sig!("()Landroid/view/View;"), &[])?.l()?;
        let all = env
            .call_method(&view, jni_str!("getRootWindowInsets"), jni_sig!("()Landroid/view/WindowInsets;"), &[])?
            .l()?;
        if all.is_null() {
            return Ok(None);
        }
        let mut get = |o: &JObject, name: &jni::strings::JNIStr| -> Result<f32> {
            Ok(env.call_method(o, name, jni_sig!("()I"), &[])?.i()? as f32)
        };
        let bars = [
            get(&all, jni_str!("getSystemWindowInsetLeft"))?,
            get(&all, jni_str!("getSystemWindowInsetTop"))?,
            get(&all, jni_str!("getSystemWindowInsetRight"))?,
            get(&all, jni_str!("getSystemWindowInsetBottom"))?,
        ];
        let mut most = bars;
        let hole = env
            .call_method(&all, jni_str!("getDisplayCutout"), jni_sig!("()Landroid/view/DisplayCutout;"), &[])?
            .l()?;
        if !hole.is_null() {
            let names = [
                jni_str!("getSafeInsetLeft"),
                jni_str!("getSafeInsetTop"),
                jni_str!("getSafeInsetRight"),
                jni_str!("getSafeInsetBottom"),
            ];
            for (m, name) in most.iter_mut().zip(names) {
                *m = m.max(env.call_method(&hole, name, jni_sig!("()I"), &[])?.i()? as f32);
            }
        }
        if AndroidApp::sdk_version() >= 31 {
            // From the top left, clockwise.
            for corner in 0..4 {
                let c = env
                    .call_method(
                        &all,
                        jni_str!("getRoundedCorner"),
                        jni_sig!("(I)Landroid/view/RoundedCorner;"),
                        &[corner.into()],
                    )?
                    .l()?;
                if !c.is_null() {
                    let r = env.call_method(&c, jni_str!("getRadius"), jni_sig!("()I"), &[])?.i()? as f32;
                    let side = if matches!(corner, 0 | 3) { 0 } else { 2 };
                    // The corner of a square just inside a circle.
                    most[side] = most[side].max(r * 0.293);
                }
            }
        }
        if bars.iter().any(|b| *b > 0.0) {
            hide(env, &window, &view)?;
        }
        Ok(Some(Insets::new(most)))
    }

    /// Asks for the whole screen. A swipe from the edge still shows the bars for a moment.
    fn hide(env: &mut Env, window: &JObject, view: &JObject) -> Result<()> {
        if AndroidApp::sdk_version() < 30 {
            // Sticky, no navigation, no status, and a layout that does not move when they come and go.
            let flags = 0x1000 | 0x2 | 0x4 | 0x100 | 0x200 | 0x400;
            env.call_method(view, jni_str!("setSystemUiVisibility"), jni_sig!("(I)V"), &[flags.into()])?;
            return Ok(());
        }
        let sig = jni_sig!("()Landroid/view/WindowInsetsController;");
        let c = env.call_method(window, jni_str!("getInsetsController"), sig, &[])?.l()?;
        if c.is_null() {
            return Ok(());
        }
        let bars = env
            .call_static_method(
                jni_str!("android/view/WindowInsets$Type"),
                jni_str!("systemBars"),
                jni_sig!("()I"),
                &[],
            )?
            .i()?;
        let by_swipe = 2;
        env.call_method(&c, jni_str!("setSystemBarsBehavior"), jni_sig!("(I)V"), &[by_swipe.into()])?;
        env.call_method(&c, jni_str!("hide"), jni_sig!("(I)V"), &[bars.into()])?;
        Ok(())
    }
}

/// The inner size of a window is its safe area there.
#[cfg(target_os = "ios")]
fn ios(
    windows: Query<Entity, With<bevy::window::PrimaryWindow>>,
    mut insets: ResMut<Insets>,
    _main: bevy::ecs::system::NonSendMarker,
) {
    let Ok(e) = windows.single() else { return };
    bevy::winit::WINIT_WINDOWS.with_borrow(|all| {
        let Some(w) = all.get_window(e) else { return };
        let (Ok(out), Ok(free)) = (w.outer_position(), w.inner_position()) else { return };
        let (left, top) = ((free.x - out.x) as f32, (free.y - out.y) as f32);
        let (full, size) = (w.outer_size(), w.inner_size());
        let right = full.width as f32 - size.width as f32 - left;
        let bottom = full.height as f32 - size.height as f32 - top;
        insets.set_if_neq(Insets::new([left, top, right, bottom].map(|v| v.max(0.0))));
    });
}
