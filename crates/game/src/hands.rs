// SPDX-License-Identifier: Apache-2.0
//! With `--hands` a game that plays by itself really presses, drags and types: it goes the whole way that a
//! finger goes, so that nothing is said to work that only works from inside. `touch` sends a finger into the
//! game. `mouse` only tells where to press, for a program outside that moves the real pointer.

use crate::{
    args::Args,
    camera::{Eye, on_screen},
    frame::{Came, GoOn, Running, Scene, Step},
    keyboard::Form,
    touch::{Touchable, Touched},
    ui::Moves,
};
use bevy::{
    ecs::system::SystemParam,
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardInput},
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    window::PrimaryWindow,
};

/// Something on the screen to press.
#[derive(Clone, Copy, Debug)]
pub enum Aim {
    /// The middle of a node.
    Node(Entity),
    /// A place in the world.
    World(Vec3),
    /// The middle of something that can be touched.
    Thing(Entity),
}

#[derive(Event, Clone, Copy, Debug)]
pub struct Press {
    pub aim: Aim,
    /// Stays down, and then goes to this form of a letter.
    pub form: Option<char>,
}

impl Press {
    pub fn node(e: Entity) -> Self {
        Press { aim: Aim::Node(e), form: None }
    }

    pub fn world(at: Vec3) -> Self {
        Press { aim: Aim::World(at), form: None }
    }
}

/// Takes a thing the way the round is played: with a press on it, or at once.
pub fn take(commands: &mut Commands, args: &Args, touched: Touched) {
    if args.hands.is_some() {
        commands.trigger(Press { aim: Aim::Thing(touched.thing), form: None });
    } else {
        commands.trigger(touched);
    }
}

/// The finger, where it is, and for how long it has been down.
#[derive(Resource, Default)]
struct Finger {
    down: Option<(Vec2, Option<char>)>,
    t: f32,
    /// Seconds until the next press.
    rests: f32,
    count: usize,
}

/// Somebody in a hurry touches the picture again and again while an answer or a new word is shown.
fn hurry(
    mut commands: Commands,
    args: Res<Args>,
    running: Res<Running>,
    here: Res<crate::stage::Here>,
) {
    let shows = matches!(running.step, Step::Told | Step::Meet | Step::Goal);
    if args.hurry && shows && running.play.is_some() {
        commands.trigger(Press::world(here.spot(false).translation + Vec3::Y));
    }
}

/// Seconds that a finger stays down, also with a letter to choose above the key.
const SHORT: f32 = 0.09;
const LONG: f32 = 0.75;

pub struct HandsPlugin;

impl Plugin for HandsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Finger>()
            .add_observer(press)
            .add_systems(PreUpdate, touch.before(InputSystems).run_if(by_touch))
            .add_systems(PreUpdate, (leave, rest).before(InputSystems))
            .add_observer(tell)
            .add_systems(Update, (go_on, hurry.run_if(in_state(Scene::Round))));
    }
}

fn by_touch(args: Res<Args>) -> bool {
    args.hands.as_deref() == Some("touch")
}

#[derive(SystemParam)]
struct Screen<'w, 's> {
    windows: Query<'w, 's, (Entity, &'static Window), With<PrimaryWindow>>,
    eye: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Eye>>,
    nodes: Query<'w, 's, &'static UiGlobalTransform>,
    things: Query<'w, 's, (&'static Touchable, &'static GlobalTransform)>,
}

impl Screen<'_, '_> {
    /// Where that is on the screen, in logical pixels.
    fn find(&self, aim: Aim) -> Option<Vec2> {
        let (_, w) = self.windows.single().ok()?;
        match aim {
            Aim::Node(e) => Some(self.nodes.get(e).ok()?.translation / w.scale_factor()),
            Aim::World(at) => on_screen(at, self.eye.single().ok()?, w.size()),
            Aim::Thing(e) => {
                let (touch, at) = self.things.get(e).ok()?;
                Some(touch.covers(at, self.eye.single().ok()?, w.size(), 1.0)?.center())
            }
        }
    }
}

fn press(on: On<Press>, args: Res<Args>, screen: Screen, mut finger: ResMut<Finger>) {
    if finger.down.is_some() || finger.rests > 0.0 || args.hands.is_none() {
        return;
    }
    let Some(at) = screen.find(on.aim) else { return };
    finger.count += 1;
    info!("hand {}: tap {:.0} {:.0}", finger.count, at.x, at.y);
    if by_touch(args) {
        (finger.down, finger.t) = (Some((at, on.form)), 0.0);
    } else {
        finger.rests = 0.8;
    }
}

/// Sends the finger into the game, the way a screen does.
fn touch(
    time: Res<Time>,
    screen: Screen,
    forms: Query<(&Form, &UiGlobalTransform)>,
    mut finger: ResMut<Finger>,
    mut news: MessageWriter<TouchInput>,
) {
    let Ok((window, w)) = screen.windows.single() else { return };
    let f = &mut *finger;
    let Some((at, form)) = f.down else { return };
    let mut send = |phase, position| {
        news.write(TouchInput { phase, position, window, force: None, id: 7 });
    };
    if f.t == 0.0 {
        send(TouchPhase::Started, at);
    }
    f.t += time.delta_secs().max(1e-4);
    let mut end = at;
    if let Some(c) = form {
        if let Some(to) = forms.iter().find(|q| q.0.0 == c).map(|q| q.1.translation / w.scale_factor()) {
            end = to;
        }
        if f.t > LONG * 0.7 {
            send(TouchPhase::Moved, end);
        }
    }
    if f.t > if form.is_some() { LONG } else { SHORT } {
        send(TouchPhase::Ended, end);
        (f.down, f.rests) = (None, 0.22);
    }
}

fn rest(time: Res<Time>, mut finger: ResMut<Finger>) {
    if finger.down.is_none() {
        finger.rests -= time.delta_secs();
    }
}

/// What came of it, for whoever reads the log.
fn tell(on: On<Came>, args: Res<Args>) {
    if args.hands.is_some() {
        let shown = on.outcome.answer.as_ref().map_or("", |a| a.text.as_str());
        info!("came: {:?} {:?} {:?} {shown}", on.answer, on.outcome.mark, on.outcome.note);
    }
}

/// With `--leave` the first round is left in the middle, by the button that every phone has for it.
fn leave(
    args: Res<Args>,
    time: Res<Time>,
    running: Res<Running>,
    windows: Query<Entity, With<PrimaryWindow>>,
    mut news: MessageWriter<KeyboardInput>,
    mut t: Local<f32>,
) {
    let (Some(after), Ok(window)) = (args.leave, windows.single()) else { return };
    if running.play.is_none() || *t < 0.0 {
        return;
    }
    *t += time.delta_secs();
    if *t < after {
        return;
    }
    *t = -1.0;
    info!("hand: back");
    for state in [ButtonState::Pressed, ButtonState::Released] {
        news.write(KeyboardInput {
            key_code: KeyCode::BrowserBack,
            logical_key: Key::BrowserBack,
            state,
            text: None,
            repeat: false,
            window,
        });
    }
}

/// Tips, pictures and results wait for a press too.
fn go_on(
    mut commands: Commands,
    args: Res<Args>,
    running: Res<Running>,
    buttons: Query<(Entity, &Moves), With<GoOn>>,
    time: Res<Time>,
    mut wait: Local<f32>,
) {
    if args.hands.is_none() {
        return;
    }
    let ready = buttons.iter().find(|b| b.1.t >= 1.0).filter(|_| running.step != Step::Open);
    *wait = if ready.is_some() { *wait + time.delta_secs() } else { 0.0 };
    if let Some((e, _)) = ready.filter(|_| *wait > 2.5) {
        *wait = 0.0;
        commands.trigger(Press::node(e));
    }
}
