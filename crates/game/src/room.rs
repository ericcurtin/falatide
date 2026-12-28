// SPDX-License-Identifier: Apache-2.0
//! The window of a computer: at the start no larger than what the screen has free, in the middle of that, and on Windows
//! with the icon that lies in the program.

use crate::{args::Args, camera::PHONE, warm::Lifted};
use bevy::{
    prelude::*,
    window::{Monitor, PrimaryMonitor, PrimaryWindow},
};

/// The size on a screen with room for it, in points.
pub const WANTED: (u32, u32) = (1280, 800);
/// The title of a window, and what bars take above and below, in points. The taskbar of Windows has 48, and a Mac has its
/// menu and the Dock.
const TITLE: f32 = 32.0;
const BARS: (f32, f32) = if cfg!(target_os = "macos") {
    (30.0, 74.0)
} else if cfg!(windows) {
    (0.0, 50.0)
} else {
    (32.0, 50.0)
};
/// Air above and below on a screen with room for it.
const AIR: f32 = 24.0;
/// Below 600 everything is laid out as on a phone held sideways, and large. So air is given up first.
const ROOMY: f32 = 602.0;
/// Nothing can be read in a smaller one.
const LEAST: Vec2 = Vec2::new(640.0, 400.0);

/// The size of a window on a screen, both in points.
fn fitting(screen: Vec2) -> Vec2 {
    let high = screen.y - TITLE - BARS.0 - BARS.1;
    let free = Vec2::new(screen.x * 0.9, (high - 2.0 * AIR).max(high.min(ROOMY)));
    Vec2::new(WANTED.0 as f32, WANTED.1 as f32).min(free.max(LEAST)).floor()
}

/// Where its corner goes, title and all: in the middle between the bars.
fn corner(screen: Vec2, window: Vec2) -> Vec2 {
    let free = screen - window - Vec2::new(0.0, TITLE + BARS.0 + BARS.1);
    (free / 2.0 + Vec2::new(0.0, BARS.0)).max(Vec2::ZERO).floor()
}

/// The size of a point may become known only after the first pictures.
fn fit(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    monitors: Query<(&Monitor, Has<PrimaryMonitor>)>,
    mut last: Local<Option<Vec2>>,
) {
    let Ok(mut window) = windows.single_mut() else { return };
    // Wayland does not tell which one is the first, and the smallest is safe.
    let Some((monitor, _)) = monitors.iter().min_by_key(|(m, first)| (!first, m.physical_height)) else { return };
    let scale = window.resolution.scale_factor();
    let screen = Vec2::new(monitor.physical_width as f32, monitor.physical_height as f32) / scale;
    if screen.min_element() < 1.0 || last.replace(screen) == Some(screen) {
        return;
    }
    let size = fitting(screen);
    window.resolution.set(size.x, size.y);
    let at = (corner(screen, size) * scale).as_ivec2();
    window.position = WindowPosition::At(monitor.physical_position + at);
}

/// Windows shows the icon of the program for the file only, and not for its window.
#[cfg(windows)]
fn icon(
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
    mut done: Local<bool>,
    _main: bevy::ecs::system::NonSendMarker,
) {
    use winit::{
        dpi::PhysicalSize,
        platform::windows::{IconExtWindows, WindowExtWindows},
        window::Icon,
    };
    let Ok((e, window)) = windows.single() else { return };
    if *done {
        return;
    }
    bevy::winit::WINIT_WINDOWS.with_borrow(|all| {
        let Some(w) = all.get_window(e) else { return };
        *done = true;
        // Only packages have one.
        let load = |points: f32| {
            let size = (points * window.resolution.scale_factor()).round() as u32;
            Icon::from_resource(1, Some(PhysicalSize::new(size, size))).ok()
        };
        w.set_window_icon(load(16.0));
        w.set_taskbar_icon(load(32.0));
    });
}

pub struct RoomPlugin;

impl Plugin for RoomPlugin {
    fn build(&self, app: &mut App) {
        // Whoever gives a size gets it.
        let own = |args: Res<Args>| args.size.is_none();
        if !PHONE {
            app.add_systems(PreUpdate, fit.run_if(own).run_if(not(resource_exists::<Lifted>)));
        }
        #[cfg(windows)]
        app.add_systems(Update, icon);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_has_room_on_every_screen() {
        let high = |screen: f32| screen - TITLE - BARS.0 - BARS.1;
        for (screen, want) in [
            ((1920.0, 1080.0), (1280.0, 800.0)),
            ((2560.0, 1440.0), (1280.0, 800.0)),
            ((1366.0, 768.0), (1229.0, (high(768.0) - 2.0 * AIR).max(ROOMY))),
            ((1024.0, 768.0), (921.0, (high(768.0) - 2.0 * AIR).max(ROOMY))),
            // A laptop with 1920 by 1080 pixels at 150 %. Between the bars of a Mac there is less.
            ((1280.0, 720.0), (1152.0, high(720.0).min(ROOMY))),
            // The same with 1366 by 768 at 125 %.
            ((1093.0, 614.0), (983.0, high(614.0))),
            // Upright.
            ((1080.0, 1920.0), (972.0, 800.0)),
        ] {
            let screen = Vec2::from(screen);
            let size = fitting(screen);
            assert_eq!(size, Vec2::from(want), "{screen}");
            let from = corner(screen, size);
            let below = screen.y - from.y - TITLE - size.y;
            assert!(from.y >= BARS.0 && below >= BARS.1, "{screen}: {} above and {below} below", from.y);
            assert!((screen.x - size.x - 2.0 * from.x).abs() <= 1.0, "{screen}: not in the middle");
        }
        assert_eq!(fitting(Vec2::new(320.0, 200.0)), LEAST);
    }

    #[test]
    fn the_first_screen_counts_and_an_unknown_one_changes_nothing() {
        let mut app = App::new();
        app.add_systems(Update, fit);
        let first = Window { resolution: WANTED.into(), ..default() };
        let id = app.world_mut().spawn((first, PrimaryWindow)).id();
        let look = |app: &mut App| {
            app.update();
            let w = app.world().get::<Window>(id).unwrap();
            (w.resolution.physical_size(), w.position)
        };
        assert_eq!(look(&mut app), (UVec2::from(WANTED), WindowPosition::Automatic));
        let screen = |wide, high, x| Monitor {
            name: None,
            physical_width: wide,
            physical_height: high,
            physical_position: IVec2::new(x, 0),
            refresh_rate_millihertz: None,
            scale_factor: 1.0,
            video_modes: vec![],
        };
        app.world_mut().spawn(screen(800, 600, 0));
        app.world_mut().spawn((screen(1366, 768, 800), PrimaryMonitor));
        let (size, at) = look(&mut app);
        assert_eq!(size, fitting(Vec2::new(1366.0, 768.0)).as_uvec2());
        assert!(matches!(at, WindowPosition::At(p) if p.x == 800 + (1366 - 1229) / 2), "{at:?}");
        // Now the player makes it larger, and it stays so.
        app.world_mut().get_mut::<Window>(id).unwrap().resolution.set(1300.0, 700.0);
        assert_eq!(look(&mut app).0, UVec2::new(1300, 700));
        // A point has two pixels, as is told a little later.
        app.world_mut().get_mut::<Window>(id).unwrap().resolution.set_scale_factor(0.5);
        assert_eq!(look(&mut app).0, UVec2::from(WANTED) / 2);
    }
}
