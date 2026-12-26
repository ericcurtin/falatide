// SPDX-License-Identifier: Apache-2.0
//! A wave that rises over the whole screen and goes on over the top. Behind it one place makes room for
//! another.

use crate::{
    stage::Trip,
    ui::{PAPER, SEA},
    voice::Effect,
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};

/// The wave: its top edge is at the bottom of the screen at 0, above the top from 1 on, and its lower edge is
/// there at 2.
#[derive(Component)]
struct Wave;

/// A round lump of the crest or of the tail.
#[derive(Component)]
struct Lump {
    n: usize,
    /// White foam behind the water.
    foam: bool,
    tail: bool,
}

const LUMPS: usize = 7;

pub struct CurtainPlugin;

impl Plugin for CurtainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hang).add_systems(Update, wash);
    }
}

fn hang(mut commands: Commands) {
    let at = Node { position_type: PositionType::Absolute, ..default() };
    commands.spawn((Wave, at.clone(), GlobalZIndex(50), Visibility::Hidden, Pickable::IGNORE)).with_children(|p| {
        for (foam, tail) in [(true, false), (true, true), (false, false), (false, true)] {
            for n in 0..LUMPS {
                let c = if foam { PAPER } else { SEA };
                p.spawn((Lump { n, foam, tail }, BackgroundColor(c), at.clone(), Pickable::IGNORE));
            }
        }
        p.spawn((
            BackgroundColor(SEA),
            Node { width: percent(100), height: percent(100), ..at.clone() },
            Pickable::IGNORE,
        ));
    });
}

fn wash(
    trip: Res<Trip>,
    time: Res<Time>,
    ui: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut waves: Query<(&mut Node, &mut Visibility), With<Wave>>,
    mut lumps: Query<(&Lump, &mut Node), Without<Wave>>,
    mut effects: MessageWriter<Effect>,
    mut was: Local<f32>,
) {
    let up = trip.curtain();
    let before = std::mem::replace(&mut *was, up);
    let (Ok(w), Ok((mut wave, mut seen))) = (windows.single(), waves.single_mut()) else { return };
    seen.set_if_neq(if up > 0.0 && up < 2.0 { Visibility::Visible } else { Visibility::Hidden });
    if up <= 0.0 || up >= 2.0 {
        return;
    }
    if before <= 0.0 || before <= 1.0 && up > 1.0 {
        effects.write(Effect::Splash);
    }
    let screen = w.size() / ui.0;
    let wide = screen.x / (LUMPS as f32 - 1.6);
    // The lumps reach half their size beyond the edge.
    let more = wide * 0.75;
    let long = screen.y + more * 2.0;
    let top = screen.y + more - up * (long + more * 0.5);
    (wave.left, wave.top) = (px(0), px(top));
    (wave.width, wave.height) = (px(screen.x), px(long + more * 0.5));
    let t = time.elapsed_secs();
    for (l, mut n) in &mut lumps {
        let own = l.n as f32 * 1.9 + if l.foam { 0.8 } else { 0.0 };
        let size = wide * (1.25 + (own * 2.3).sin() * 0.16) + if l.foam { 14.0 } else { 0.0 };
        let rock = (t * 3.1 + own).sin() * wide * 0.07;
        let middle = Vec2::new((l.n as f32 - 0.3) * wide, if l.tail { long + more * 0.5 } else { 0.0 } + rock);
        let foam = if !l.foam {
            0.0
        } else if l.tail {
            9.0
        } else {
            -9.0
        };
        (n.left, n.top) = (px(middle.x - size / 2.0), px(middle.y + foam - size / 2.0));
        (n.width, n.height) = (px(size), px(size));
        n.border_radius = BorderRadius::all(px(size / 2.0));
    }
}
