// SPDX-License-Identifier: Apache-2.0
//! A touch goes on as soon as there was something to see and to hear. Without one everything takes its time.

use crate::{insets::Insets, labels, ui, voice::Speech};
use bevy::{ecs::system::SystemParam, prelude::*, ui::UiScale, window::PrimaryWindow};

/// Seconds in which a touch that came twice does not go on.
const SOON: f32 = 0.4;

#[derive(SystemParam)]
pub struct Onward<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: Res<'w, Touches>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    speech: Option<Res<'w, Speech>>,
    ui: Res<'w, UiScale>,
    insets: Res<'w, Insets>,
}

impl Onward<'_, '_> {
    /// Whether somebody wants to go on from what has been there for `t` seconds. The buttons are for something else.
    pub fn wants(&self, t: f32) -> bool {
        let touched = || {
            let w = self.windows.single().ok()?;
            let at = ui::press(w, &self.mouse, &self.touches)? / self.ui.0;
            let below = self.insets.bottom / w.scale_factor() / self.ui.0;
            Some(!labels::buttons(w.size() / self.ui.0, below).contains(at))
        };
        t > SOON && (touched().unwrap_or(false) || self.keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]))
    }

    /// The same after a clip that begins at `from`: it is heard to its end, and where there is none, one can read.
    pub fn wants_after(&self, from: f32, t: f32) -> bool {
        !self.speech.as_ref().is_some_and(|s| s.busy()) && self.wants(t - from - SOON)
    }
}
