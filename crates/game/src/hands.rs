// SPDX-License-Identifier: Apache-2.0
//! With `--hands` a game that plays by itself really presses, drags and types: it goes the whole way that a
//! finger goes, so that nothing is said to work that only works from inside. `touch` sends a finger into the
//! game. `mouse` only tells where to press, for a program outside that moves the real pointer. `keys` has no pointer at
//! all: it goes with Tab until the ring is where it wants to press, and then takes Enter.

use crate::{
    args::Args,
    camera::{Eye, on_screen},
    focus::Focus,
    frame::{Came, Give, GoOn, Running, Scene, Step},
    keyboard::Form,
    paint::Colour,
    stage::Here,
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
    render::view::screenshot::{Screenshot, save_to_disk},
    window::PrimaryWindow,
};
use falatide_core::play::Answer;

/// Something on the screen to press.
#[derive(Clone, Copy, Debug)]
pub enum Aim {
    /// The middle of a node.
    Node(Entity),
    /// A place in the world.
    World(Vec3),
    /// The middle of something that can be touched.
    Thing(Entity),
    /// A letter on the keyboard, or none to take the last one back.
    Letter(Option<char>),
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

/// Answers the way the round is played: with a press on what is there for it, or at once. Where nothing is there no hand can
/// answer, and nobody does it for the hand.
pub fn answer(commands: &mut Commands, args: &Args, on: Option<Press>, answer: Answer) {
    match on {
        _ if args.hands.is_none() => commands.trigger(Give(answer)),
        Some(press) => commands.trigger(press),
        None => {}
    }
}

/// No answer may come from inside while hands play: that would hide a button that does not work.
fn honest(on: On<Give>, args: Res<Args>, finger: Res<Finger>, mut last: Local<usize>) {
    let count = std::mem::replace(&mut *last, finger.count);
    if by_touch(args) && count == finger.count && on.0 != Answer::TimeOut {
        error!("hand: {:?} was answered without a press", on.0);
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
    /// What the keys are on their way to, and how often Tab was pressed for it.
    wants: Option<Aim>,
    tabs: usize,
}

/// Somebody in a hurry touches the picture again and again while an answer or a new word is shown.
fn hurry(mut commands: Commands, args: Res<Args>, running: Res<Running>, here: Res<crate::stage::Here>) {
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
            .add_observer(honest)
            .add_systems(PreUpdate, touch.before(InputSystems).run_if(by_touch))
            .add_systems(PreUpdate, (leave, rest, turn, type_on.run_if(by_keys)).before(InputSystems))
            .add_observer(tell)
            .add_systems(Update, (go_on, hurry.run_if(in_state(Scene::Round))))
            .add_systems(Last, marks);
    }
}

fn by_keys(args: Res<Args>) -> bool {
    args.hands.as_deref() == Some("keys")
}

/// One key at a time: Tab as long as the ring is somewhere else, and then Enter.
fn type_on(
    time: Res<Time>,
    windows: Query<Entity, With<PrimaryWindow>>,
    focus: Res<Focus>,
    there: Query<()>,
    mut finger: ResMut<Finger>,
    mut news: MessageWriter<KeyboardInput>,
) {
    finger.t += time.delta_secs();
    let (Some(aim), Ok(window)) = (finger.wants, windows.single()) else { return };
    if finger.t < 0.09 {
        return;
    }
    finger.t = 0.0;
    let (code, key, text) = match aim {
        Aim::Letter(Some('\n')) => (KeyCode::Enter, Key::Enter, None),
        Aim::Letter(Some(' ')) => (KeyCode::Space, Key::Space, None),
        Aim::Letter(Some(c)) => (KeyCode::F35, Key::Character(c.to_string().into()), Some(c.to_string())),
        Aim::Letter(None) => (KeyCode::Backspace, Key::Backspace, None),
        Aim::Node(e) | Aim::Thing(e) if focus.on == Some(e) => (KeyCode::Enter, Key::Enter, None),
        Aim::Node(e) | Aim::Thing(e) if there.contains(e) && finger.tabs < 60 => (KeyCode::Tab, Key::Tab, None),
        _ => {
            if finger.tabs >= 60 {
                warn!("hand: no key leads to {aim:?}");
            }
            finger.wants = None;
            return;
        }
    };
    if code == KeyCode::Tab {
        finger.tabs += 1;
    } else {
        finger.count += 1;
        info!("hand {}: {key:?} after {} tabs", finger.count, finger.tabs);
        (finger.wants, finger.rests) = (None, 0.25);
    }
    for state in [ButtonState::Pressed, ButtonState::Released] {
        let text = text.as_deref().map(Into::into);
        news.write(KeyboardInput { key_code: code, logical_key: key.clone(), state, text, repeat: false, window });
    }
}

/// With `--turn` the window changes from tall to wide and back again and again, as when somebody turns a tablet or pulls
/// at the edge of a window.
fn turn(args: Res<Args>, time: Res<Time>, mut windows: Query<&mut Window, With<PrimaryWindow>>, mut t: Local<f32>) {
    let (Some(every), Ok(mut w)) = (args.turn, windows.single_mut()) else { return };
    *t += time.delta_secs();
    if *t >= every {
        *t = 0.0;
        let (wide, high) = (w.physical_width(), w.physical_height());
        w.resolution.set_physical_resolution(high, wide);
        info!("hand: the window is {high}x{wide} now");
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
            Aim::Letter(_) => None,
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
    if args.hands.as_deref() == Some("keys") {
        if finger.wants.is_none() {
            (finger.wants, finger.tabs) = (Some(on.aim), 0);
        }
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

/// A picture at the start and at the end of each round and of every page between them, and in the log how much of the
/// place has its colour, as often as that changes.
fn marks(
    mut commands: Commands,
    args: Res<Args>,
    time: Res<Time>,
    scene: Res<State<Scene>>,
    running: Res<Running>,
    colour: Res<Colour>,
    here: Option<Res<Here>>,
    mut round: Local<String>,
    mut now: Local<(String, f32, bool)>,
    mut count: Local<usize>,
    mut share: Local<f32>,
) {
    let (true, Some(here)) = (args.hands.is_some(), here) else { return };
    if (colour.share() - *share).abs() > 0.002 {
        *share = colour.share();
        info!("share {:.3} in {} {:?}", *share, here.place, scene.get());
    }
    if let Some(play) = &running.play {
        *round = play.round().at.map_or("tide".into(), |(stop, stage)| format!("{stop}-{}", stage + 1));
    }
    let (what, wait) = match scene.get() {
        Scene::Round if running.began && running.play.is_some() => (format!("{}-start", *round), 0.7),
        Scene::Festival => (format!("{}-end", *round), 3.0),
        Scene::Way => (format!("{}-way", *round), 2.8),
        Scene::Arrival => ("title".into(), 2.8),
        Scene::Wall => ("wall".into(), 5.0),
        _ => return,
    };
    if now.0 != what {
        *now = (what, 0.0, false);
    }
    now.1 += time.delta_secs();
    if now.1 < wait || now.2 {
        return;
    }
    now.2 = true;
    *count += 1;
    let out = format!("{}/mark-{:03}-{}.png", args.out.as_deref().unwrap_or("shots"), *count, now.0);
    info!("mark {out} share {:.3}", colour.share());
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(out));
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
