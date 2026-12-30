// SPDX-License-Identifier: Apache-2.0
//! The title page: the grey harbour, a girl who waves, and at the first start the choice of languages.

use crate::{
    args::Args,
    book::{Book, now, speaks},
    camera::{Gaze, SWAY, Shot, angle},
    download::{self, On},
    finale::{Resting, until},
    frame::{Only, Scene, big_button, lamps, life, paper_button, tr, whole},
    insets::Insets,
    labels::is_low,
    paint::Colour,
    person::{Mood, Person},
    pieces,
    stage::{Here, PLACES},
    ui::{self, Fits, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, label},
    voice::{self, Effect},
    wall::Visit,
    warm::{NAME, Ready},
    way,
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    Direction, Lang,
    content::{Who, interface},
    plan,
    progress::{Level, Save, Settings},
};

/// What the player is asked.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asking {
    #[default]
    Nothing,
    Speaks,
    Learns,
    /// The settings are open.
    Settings,
    /// How long the way is.
    Plan,
    /// Whether voices may come where the connection costs money.
    Voices,
    /// What is stored on the device.
    Store,
}

impl Asking {
    fn is_a_card(self) -> bool {
        matches!(self, Asking::Settings | Asking::Plan | Asking::Voices | Asking::Store)
    }
}

/// The lower half of the page, filled anew for every question.
#[derive(Component)]
struct Panel;

/// The name of the game and the line below it.
#[derive(Component)]
struct Title;

#[derive(Component)]
struct Slogan;

#[derive(Component, Clone, Copy)]
enum Choice {
    Speaks(Lang),
    Learns(Lang),
    /// Choose the languages again.
    Change,
    Settings,
    Turn(Switch),
    Store,
    Plan,
    /// The badges.
    Wall,
    Goal(Level),
    Minutes(u32),
    Close,
}

/// A setting that is on or off, and the knob that shows it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Switch {
    Sounds,
    Voices,
    Slow,
    Calm,
    /// Missing voices come by themselves.
    Fetch,
    /// Also where the connection costs money.
    Mobile,
}

impl Switch {
    /// Those of the settings, and those of the page of what is stored.
    const ALL: [Switch; 4] = [Switch::Sounds, Switch::Voices, Switch::Slow, Switch::Calm];
    const STORE: [Switch; 2] = [Switch::Fetch, Switch::Mobile];

    fn key(self, to: Lang) -> &'static str {
        match self {
            Switch::Sounds => "set.effects",
            Switch::Voices => "set.voices",
            Switch::Slow if !voice::is_slow(to) => "set.slow.some",
            Switch::Slow => "set.slow",
            Switch::Calm => "set.calm",
            Switch::Fetch => "set.fetch",
            Switch::Mobile => "set.mobile",
        }
    }

    fn of(self, s: &mut Settings) -> &mut bool {
        match self {
            Switch::Sounds => &mut s.effects,
            Switch::Voices => &mut s.voices,
            Switch::Slow => &mut s.slow,
            Switch::Calm => &mut s.calm,
            Switch::Fetch => &mut s.fetch,
            Switch::Mobile => &mut s.mobile,
        }
    }
}

pub struct ArrivalPlugin;

impl Plugin for ArrivalPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Asking>()
            .init_resource::<Promise>()
            .add_systems(OnEnter(Scene::Arrival), arrival)
            .add_systems(Update, clear.run_if(in_state(Scene::Arrival)))
            .add_systems(
                Update,
                // Nobody can go on before there is something to see.
                (voices, choose, fill, tells, makes_room, switches, forecast, ebb)
                    .chain()
                    .after(download::Rows)
                    .run_if(in_state(Scene::Arrival))
                    .run_if(resource_exists::<Ready>),
            );
    }
}

/// At the very first start the town is seen in its colours before the tide takes them: so everybody knows
/// what there is to win back. Nothing has been won yet, and it is the only time that colour goes. Seconds since the mist began to lift.
#[derive(Resource, Default)]
struct Promise(Option<f32>);

fn ebb(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    (mouse, touches, keys): (Res<ButtonInput<MouseButton>>, Res<Touches>, Res<ButtonInput<KeyCode>>),
    mut promise: ResMut<Promise>,
    mut colour: ResMut<Colour>,
) {
    /// How long the town is whole. Then the tide needs about a second.
    const WHOLE: f32 = 1.2;
    let Some(t) = &mut promise.0 else { return };
    let dt = time.delta_secs().min(0.3);
    *t += dt;
    // Whoever touches anything has seen enough.
    let pressed = windows.iter().any(|w| ui::press(w, &mouse, &touches).is_some());
    let skips = pressed || keys.get_just_pressed().len() > 0;
    if *t < WHOLE && !skips {
        return;
    }
    let share = if skips { 1.0 } else { (dt * 3.0).min(1.0) };
    if colour.ebb(share) {
        promise.0 = None;
    }
}

fn arrival(
    mut commands: Commands,
    fonts: Res<Fonts>,
    book: Res<Book>,
    args: Res<Args>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut asking: ResMut<Asking>,
    mut gaze: ResMut<Gaze>,
    mut colour: ResMut<Colour>,
    here: Res<Here>,
    mut people: Query<&mut Person>,
    mut promise: ResMut<Promise>,
) {
    gaze.want = [upright(&here), here.shot("title")[1]];
    (colour.lamps_want, colour.dusk_want) = (lamps(&book), 0.0);
    *promise = Promise((!book.save.started && args.life.is_none()).then_some(0.0));
    if promise.0.is_some() {
        // Behind the mist the town still has its colour.
        colour.show_before_the_tide();
    }
    for mut p in &mut people {
        p.act = Some("wave");
        p.mood = Mood::Glad;
    }
    *asking = match (args.from, args.to) {
        _ if args.page.as_deref() == Some("settings") => Asking::Settings,
        _ if args.page.as_deref() == Some("plan") => Asking::Plan,
        _ if args.page.as_deref() == Some("store") => Asking::Store,
        // From the way to it.
        _ if *asking == Asking::Plan => Asking::Plan,
        _ if book.save.started || args.auto => Asking::Nothing,
        (Some(_), Some(_)) => Asking::Nothing,
        (Some(_), None) => Asking::Learns,
        _ => Asking::Speaks,
    };
    let wide_now = windows.single().is_ok_and(|w| w.width() > w.height() * 1.2);
    commands.spawn((Only(Scene::Arrival), Free, whole(AlignItems::Stretch), Pickable::IGNORE)).with_children(|p| {
        // In the middle above the town, or beside it.
        let part = Node { flex_direction: FlexDirection::Column, ..default() };
        // As wide as "Learn them in European Portuguese."
        let title = Node { max_width: px(362), row_gap: px(6), ..part.clone() };
        let tall = Node {
            align_items: AlignItems::Center,
            align_self: AlignSelf::Center,
            margin: UiRect::top(px(ABOVE)),
            ..title.clone()
        };
        let wide = Node { align_items: AlignItems::Start, margin: UiRect::new(px(44), px(0), px(34), px(0)), ..title };
        p.spawn((Title, tall.clone(), Fits { tall, wide, low: None }, Pickable::IGNORE)).with_children(|p| {
            p.spawn((Moves::up(0.3), ui::unseen(), label("Falatide", &fonts.bold, NAME, INK)));
            let lines = TextLayout::justify(if wide_now { Justify::Left } else { Justify::Center });
            let slogan = label("", &fonts.text, 19.0, INK);
            let plate =
                Node { padding: UiRect::axes(px(14), px(5)), border_radius: BorderRadius::all(px(18)), ..default() };
            p.spawn((Slogan, Moves::up(0.7), ui::unseen(), slogan, lines, plate, BackgroundColor(Color::NONE)));
        });
        let part = Node { row_gap: px(11), ..part };
        let tall = Node {
            align_items: AlignItems::Center,
            align_self: AlignSelf::Center,
            // It stays at the bottom, also where a large card hides the title.
            margin: UiRect::new(px(0), px(0), auto(), px(26)),
            flex_shrink: 0.0,
            ..part.clone()
        };
        let wide = Node {
            align_items: AlignItems::Start,
            align_self: AlignSelf::Start,
            margin: UiRect::new(px(44), px(0), auto(), px(BELOW)),
            flex_shrink: 0.0,
            ..part.clone()
        };
        let low = Some(Node { margin: UiRect::new(px(LEFT), px(0), auto(), px(12)), ..wide.clone() });
        p.spawn((Panel, tall.clone(), Fits { tall, wide, low }, Pickable::IGNORE));
    });
}

/// So far from the edges of the screen the title and the buttons are, at most.
const ABOVE: f32 = 34.0;
const BELOW: f32 = 40.0;
/// How wide the large buttons are, and how far from the edge of a low screen.
const WIDE: f32 = 318.0;
const LEFT: f32 = 24.0;

type Placed = (&'static ComputedNode, &'static UiGlobalTransform);

/// On an upright screen the name stands in the sky, and other places than the harbour have high roofs.
fn upright(here: &Here) -> Shot {
    let tall = here.shot("title")[0];
    let lower = if here.place == PLACES[0] { 0.0 } else { -0.17 };
    tall.put(tall.at, Vec2::new(0.0, lower), tall.away * 1.04, 0.46)
}

/// The top of the lighthouse, and where the quay meets the water.
const LAMP: Vec3 = Vec3::new(-0.96, 6.16, -13.4);
const WATER: Vec3 = Vec3::new(0.0, 0.0, 0.04);

/// Looks up as far as it takes for the lighthouse to stand below the line that ends at `line`. None if the quay would come to
/// the buttons, which begin at `buttons`.
fn below_the_line(shot: Shot, screen: Vec2, line: f32, buttons: f32) -> Option<Shot> {
    let shape = screen.x / screen.y;
    let high = |at: Vec3, shot: &Shot| shot.sees(at, shape).map_or(0.0, |s| s.y);
    // How steeply something is seen that stands so high in the picture.
    let steep = |y: f32| (y * (angle(shape) / 2.0).tan()).atan();
    let more = steep(high(LAMP, &shot)) + SWAY.y - steep(1.0 - 2.0 * line / screen.y);
    if more <= 0.0 {
        return Some(shot);
    }
    // The eye stays where it is and turns: so what is far goes down as much as what is near.
    let turned = Shot { pitch: shot.pitch - more, ..shot };
    let new = Shot { at: shot.eye() - turned.turn() * Vec3::Z * shot.away, ..turned };
    let ends = (1.0 - high(WATER, &new)) * screen.y / 2.0;
    (ends <= buttons).then_some(new)
}

/// Nothing stands behind the line below the name, or it has a light ground. And low windows of a computer are not as wide as a
/// phone, and the buttons reach as far as Lia.
fn clear(
    windows: Query<&Window, With<PrimaryWindow>>,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    (here, asking): (Res<Here>, Res<Asking>),
    mut gaze: ResMut<Gaze>,
    (titles, panels): (Query<Placed, With<Title>>, Query<Placed, With<Panel>>),
    mut slogans: Query<(&Text, &mut BackgroundColor), With<Slogan>>,
) {
    let Ok(w) = windows.single() else { return };
    let mut shot = here.shot("title")[1];
    let screen = w.size() / ui.0;
    // Behind it is the sky of the harbour, but the roofs of other places. In a low window of a computer it reaches down to the
    // roofs too.
    let mut free = here.place == PLACES[0] && !is_low(screen) && (screen.x <= screen.y * 1.2 || screen.y >= ROOFS);
    if free && screen.x <= screen.y * 1.2 {
        let ends = |(node, at): (&ComputedNode, &UiGlobalTransform), end: f32| {
            (at.translation.y + node.size().y * end) * node.inverse_scale_factor()
        };
        let line = titles.iter().next().map_or(0.0, |t| ends(t, 0.5));
        let buttons = panels.iter().next().map_or(screen.y, |p| ends(p, -0.5));
        let own = upright(&here);
        let new = below_the_line(own, screen, line, buttons);
        free = new.is_some();
        // Cards hide most of the town, and it need not move behind them.
        if *asking == Asking::Nothing && gaze.want[0] != new.unwrap_or(own) {
            gaze.want[0] = new.unwrap_or(own);
        }
    }
    for (text, mut ground) in &mut slogans {
        ground.set_if_neq(BackgroundColor(if free || text.0.is_empty() { Color::NONE } else { PAPER }));
    }
    if is_low(screen) {
        let left = insets.left / w.scale_factor() / ui.0;
        shot = past_buttons(shot, here.stand(false, Who::Lia).translation, screen, left);
    }
    if gaze.want[1] != shot {
        gaze.want[1] = shot;
    }
}

/// Looks further to the left where somebody would stand behind the large buttons.
fn past_buttons(shot: Shot, feet: Vec3, screen: Vec2, left: f32) -> Shot {
    /// Half of Lia and some air.
    const ROOM: f32 = 44.0;
    let right = shot.turn() * Vec3::X;
    let across = |at: Vec3| shot.sees(at, screen.x / screen.y).map_or(0.0, |s| (s.x + 1.0) * screen.x / 2.0);
    let (at, metre) = (across(feet), across(feet + right) - across(feet));
    let short = left + LEFT + WIDE + ROOM - at;
    Shot { at: shot.at - right * (short / metre.max(1.0)).max(0.0), ..shot }
}

/// Asks once whether voices may come where the connection costs money, and goes on with the answer.
fn voices(book: Res<Book>, args: Res<Args>, all: Res<download::Voices>, mut asking: ResMut<Asking>) {
    let ask = !args.auto && all.asks(&book);
    match *asking {
        Asking::Nothing if ask => *asking = Asking::Voices,
        Asking::Voices if !ask => *asking = Asking::Nothing,
        _ => {}
    }
}

/// Says once, in the place of the story, that the other voices come by themselves.
fn tells(
    args: Res<Args>,
    all: Res<download::Voices>,
    asking: Res<Asking>,
    mut book: ResMut<Book>,
    mut slogans: Query<(&mut Text, &mut BackgroundColor), With<Slogan>>,
) {
    if args.auto || *asking != Asking::Nothing {
        return;
    }
    let Some(line) = all.tells(&book) else { return };
    for (mut text, mut ground) in &mut slogans {
        (text.0, ground.0) = (line.clone(), PAPER);
        download::told(&mut book);
    }
}

fn choose(
    mut commands: Commands,
    choices: Query<(&Tap, &Choice)>,
    keys: Res<ButtonInput<KeyCode>>,
    mut asking: ResMut<Asking>,
    mut book: ResMut<Book>,
    mut effects: MessageWriter<Effect>,
) {
    let numbers = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    let by_key = numbers.iter().position(|k| keys.just_pressed(*k)).and_then(|n| match *asking {
        Asking::Nothing | Asking::Plan | Asking::Voices => None,
        Asking::Settings => Switch::ALL.get(n).map(|s| Choice::Turn(*s)),
        Asking::Store => Switch::STORE.get(n).map(|s| Choice::Turn(*s)),
        Asking::Speaks => Some(Choice::Speaks(*Lang::ALL.get(n)?)),
        Asking::Learns => Some(Choice::Learns(others(book.save.settings.from).nth(n)?)),
    });
    let Some(choice) = by_key.or_else(|| choices.iter().find(|(t, _)| t.hit).map(|(_, c)| *c)) else { return };
    effects.write(Effect::Tap);
    let settings = &mut book.save.settings;
    *asking = match choice {
        Choice::Change => Asking::Speaks,
        Choice::Settings => Asking::Settings,
        Choice::Plan => Asking::Plan,
        Choice::Wall => {
            commands.trigger(Visit(Scene::Arrival));
            return;
        }
        Choice::Store => Asking::Store,
        Choice::Close if *asking == Asking::Store => Asking::Settings,
        Choice::Close => Asking::Nothing,
        // The page stays as it is.
        Choice::Turn(_) | Choice::Goal(_) | Choice::Minutes(_) => {
            match choice {
                Choice::Turn(s) => {
                    let on = s.of(settings);
                    *on = !*on;
                    // That answers the question too.
                    settings.asked |= s == Switch::Mobile;
                }
                Choice::Goal(level) => settings.target = level,
                Choice::Minutes(n) => settings.minutes = n,
                _ => {}
            }
            book.keep();
            return;
        }
        Choice::Speaks(lang) => {
            speaks(settings, lang);
            Asking::Learns
        }
        Choice::Learns(lang) => {
            if let Some(d) = Direction::new(settings.from, lang) {
                settings.to = d.to();
                book.save.started = true;
                book.keep();
            }
            Asking::Nothing
        }
    };
}

fn others(from: Lang) -> impl Iterator<Item = Lang> {
    Lang::ALL.into_iter().filter(move |l| *l != from)
}

/// "I speak English", each in its own language, so that nobody has to read a foreign one.
fn i_speak(lang: Lang) -> String {
    let verb = interface("speak", lang).unwrap_or_default();
    // Only English writes languages with a capital.
    let name =
        if lang == Lang::En { lang.name().to_string() } else { lang.name().replacen(['P', 'E'], first(lang), 1) };
    format!("{verb} {name}")
}

fn first(lang: Lang) -> &'static str {
    if lang == Lang::Es { "e" } else { "p" }
}

/// Which words welcome somebody who has not played yet today: others than the last time, and none that speak of what is
/// not there.
fn greeting(save: &Save, today: i64) -> Option<usize> {
    let journey = save.journey()?;
    let won = |unit: &str, stage| journey.finished(unit, stage) || journey.passed.contains_key(unit);
    let fits = |n: &usize| match n {
        2 => won("u01", 1),
        3 => !journey.stages.is_empty() || !journey.passed.is_empty(),
        _ => true,
    };
    let days = save.days.len();
    save.days.last_key_value().filter(|d| *d.0 < today)?;
    (0..4).map(|i| (days - 1 + i) % 4 + 1).find(fits)
}

/// Where the story is: what the tide did, the piece of this place that came back last, the place before this one, or how
/// it all ended. At the very beginning also what one learns here, once that is `chosen`.
fn story(book: &Book, place: &str, chosen: bool) -> String {
    if way::next_stage(book).is_none() {
        let passed = has_passed(book);
        return tr(book, if passed { "first.exam" } else { "first.whole" }).into();
    }
    let newest = pieces::Plan::of(&book.save, place).newest();
    if let Some(line) = newest.and_then(|n| pieces::told(place, n, 1.0, book.from())) {
        return line;
    }
    let name = |place: &str| tr(book, &format!("place.{place}"));
    match PLACES.iter().position(|p| *p == place) {
        None | Some(0) if !chosen => tr(book, "first.title").into(),
        // Nothing else on this page says that a language is learned here.
        None | Some(0) => {
            let lang = tr(book, &format!("lang.{}", book.to().key()));
            format!("{}\n{}", tr(book, "first.title"), tr(book, "first.learn").replace("{lang}", lang))
        }
        Some(n) if life(&book.save, PLACES[n - 1]) >= 1.0 => {
            tr(book, "first.next").replace("{place}", name(PLACES[n - 1]))
        }
        // Somebody went ahead to a place whose turn it is not.
        _ => name(place).into(),
    }
}

/// Breaks a line that is too long for a phone near its middle, or where a sentence ends, so that no word stands alone.
/// One that has its break already stays as it is.
pub fn in_two(text: &str) -> String {
    if text.chars().count() > 33 { halves(text) } else { text.into() }
}

/// Breaks a line near its middle, or where a sentence ends.
pub fn halves(text: &str) -> String {
    let all: Vec<char> = text.chars().collect();
    let cost = |i: &usize| {
        let ends = ".!?,:".contains(all[i - 1]);
        i.abs_diff(all.len() / 2) as i32 - if ends { 8 } else { 0 }
    };
    let gaps = (1..all.len()).filter(|i| all[*i] == ' ');
    match gaps.min_by_key(cost).filter(|_| !all.contains(&'\n')) {
        Some(at) => [&all[..at], &all[at + 1..]].map(|half| half.iter().collect::<String>()).join("\n"),
        None => text.into(),
    }
}

/// What stands below the name of the game. After some days a greeting goes first.
fn slogan(book: &Book, place: &str, today: i64, chosen: bool) -> String {
    let welcome = greeting(&book.save, today).map(|n| tr(book, &format!("back.{n}")).into());
    welcome.unwrap_or_else(|| in_two(&story(book, place, chosen)))
}

fn fill(
    mut commands: Commands,
    fonts: Res<Fonts>,
    (book, resting): (Res<Book>, Res<Resting>),
    asking: Res<Asking>,
    panels: Query<(Entity, Ref<Panel>)>,
    mut slogans: Query<&mut Text, With<Slogan>>,
    here: Res<Here>,
    (windows, ui, insets): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>, Res<Insets>),
    mut titles: Query<&mut Fits, With<Title>>,
    mut was: Local<bool>,
) {
    let screen = windows.single().map_or(Vec2::new(390.0, 845.0), |w| w.size() / ui.0);
    let free = windows.single().map_or_else(|_| Insets::default(), |w| insets.units(w, ui.0));
    let low = is_low(screen);
    let turned = std::mem::replace(&mut *was, low) != low;
    for (e, panel) in &panels {
        if !panel.is_added() && !asking.is_changed() && !turned {
            continue;
        }
        // A large card needs all of a low screen.
        let covers = screen.y < 700.0
            && screen.x > screen.y
            && matches!(*asking, Asking::Settings | Asking::Plan | Asking::Store);
        let want = if covers { Display::None } else { Display::Flex };
        titles.iter_mut().for_each(|mut t| (t.tall.display, t.wide.display) = (want, want));
        let wait = if panel.is_added() { 1.1 } else { 0.05 };
        for mut s in &mut slogans {
            s.0 = if matches!(*asking, Asking::Speaks | Asking::Voices) {
                String::new()
            } else {
                // Who has just stopped for today hears when to come back, and nothing about work.
                let rest = resting.0.then(|| until(&book)).flatten();
                rest.unwrap_or_else(|| slogan(&book, here.place, now().day, *asking != Asking::Learns))
            };
        }
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            let late = |n: usize| wait + n as f32 * 0.07;
            match *asking {
                Asking::Nothing => {
                    big_button(p, &fonts, tr(&book, "first.go"), wait);
                    p.spawn(Node { column_gap: px(10), ..default() }).with_children(|p| {
                        pill(p, &fonts, tr(&book, "plan"), 15.0, late(2), Choice::Plan);
                        pill(p, &fonts, tr(&book, "settings"), 15.0, late(3), Choice::Settings);
                    });
                }
                Asking::Settings => below(p, |p| {
                    // The smallest phones have just room for all of it.
                    let high = if screen.y - free.top - free.bottom < 612.0 { 43.0 } else { 50.0 };
                    // Held sideways a phone shows the voices beside the switches.
                    p.spawn((Moves::up(wait), card(8.0, low.then_some(Val::Auto)))).with_children(|p| {
                        let half = Node { flex_direction: FlexDirection::Column, ..default() };
                        let most = screen.x - free.left - free.right - LEFT - 12.0;
                        let left = (most - 2.0 * 22.0 - 28.0 - VOICES).min(HALF);
                        let half = Node { width: if low { px(left) } else { percent(100) }, flex_shrink: 0.0, ..half };
                        p.spawn((half, Pickable::IGNORE)).with_children(|p| {
                            Switch::ALL.into_iter().for_each(|s| row(p, &fonts, tr(&book, s.key(book.to())), s, high));
                        });
                        if download::has_store() {
                            let width = if low { px(VOICES) } else { percent(100) };
                            p.spawn((Choice::Store, Tap::default(), UiTransform::default(), line(width, high)))
                                .with_children(|p| {
                                    p.spawn(label(tr(&book, "store"), &fonts.text, 17.0, INK));
                                    p.spawn(label("\u{203a}", &fonts.bold, 28.0, INK));
                                });
                        }
                        let version = label(format!("Falatide {}", crate::VERSION), &fonts.text, 15.0, QUIET);
                        if !low {
                            p.spawn(version);
                        }
                    });
                    let pair = format!("{} \u{203a} {}", book.from().name(), book.to().name());
                    under(p, |p| {
                        if low {
                            close(p, &fonts, tr(&book, "close"), late(1), low);
                            pill(p, &fonts, &pair, 15.0, late(2), Choice::Change);
                            let version = label(format!("Falatide {}", crate::VERSION), &fonts.text, 15.0, INK);
                            p.spawn((Moves::up(late(2)), ui::unseen(), version));
                        } else {
                            pill(p, &fonts, &pair, 15.0, late(1), Choice::Change);
                            close(p, &fonts, tr(&book, "close"), late(2), low);
                        }
                    });
                }),
                Asking::Store => below(p, |p| {
                    p.spawn((Moves::up(wait), card(8.0, low.then_some(Val::Auto)))).with_children(|p| {
                        let width = if low { px(VOICES) } else { percent(100) };
                        let half = Node { flex_direction: FlexDirection::Column, width, flex_shrink: 0.0, ..default() };
                        p.spawn((half.clone(), Pickable::IGNORE)).with_children(|p| {
                            let above = Node { margin: UiRect::top(px(if low { 0 } else { 8 })), ..default() };
                            p.spawn((label(tr(&book, "store"), &fonts.bold, 18.0, INK), above));
                            Switch::STORE
                                .into_iter()
                                .for_each(|s| row(p, &fonts, tr(&book, s.key(book.to())), s, 48.0));
                            if low {
                                download::row(p, On::Settings, percent(100));
                            }
                        });
                        if !low {
                            download::row(p, On::Settings, percent(100));
                        }
                        download::list(p, width);
                    });
                    under(p, |p| close(p, &fonts, tr(&book, "close"), late(1), low));
                }),
                // Held sideways a phone shows what is chosen and what that means side by side.
                Asking::Plan => below(p, |p| {
                    let wide = low.then(|| px((screen.x - free.left - free.right - LEFT - 12.0).min(640.0)));
                    p.spawn((Moves::up(wait), card(18.0, wide))).with_children(|p| plan_page(p, &fonts, &book, low));
                    under(p, |p| {
                        p.spawn((Node { column_gap: px(10), ..default() }, Pickable::IGNORE)).with_children(|p| {
                            pill(p, &fonts, tr(&book, "close"), 15.0, late(1), Choice::Close);
                            pill(p, &fonts, tr(&book, "badge.all"), 15.0, late(2), Choice::Wall);
                        });
                    });
                }),
                Asking::Voices => {
                    p.spawn((Moves::up(wait), card(14.0, None)))
                        .with_children(|p| download::row(p, On::Title, percent(100)));
                }
                Asking::Speaks => {
                    for (n, l) in Lang::ALL.into_iter().enumerate() {
                        pill(p, &fonts, &i_speak(l), 18.0, late(n), Choice::Speaks(l));
                    }
                }
                Asking::Learns => {
                    let round = Node {
                        padding: UiRect::axes(px(18), px(8)),
                        border_radius: BorderRadius::all(px(18)),
                        ..default()
                    };
                    let head = label(tr(&book, "learn"), &fonts.bold, 21.0, INK);
                    p.spawn((Moves::up(wait), ui::unseen(), ui::paper(PAPER), round)).with_child(head);
                    for (n, l) in others(book.from()).enumerate() {
                        pill(p, &fonts, l.name(), 18.0, late(n + 1), Choice::Learns(l));
                    }
                }
            }
        });
    }
}

/// Up to this height the line of the title page lies over roofs, in units of the interface.
const ROOFS: f32 = 810.0;

/// How wide the switches and the voices are at most, side by side.
const HALF: f32 = 286.0;
const VOICES: f32 = 246.0;

/// A card and its buttons, one below the other.
fn below(p: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    let all =
        Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Start, row_gap: px(11), ..default() };
    p.spawn((all, Pickable::IGNORE)).with_children(fill);
}

/// The buttons below a card. Held sideways a phone has them in a row.
fn under(p: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    let node = |align_items| Node { flex_direction: FlexDirection::Column, align_items, row_gap: px(11), ..default() };
    let (tall, wide) = (node(AlignItems::Center), node(AlignItems::Start));
    let tall = Node { align_self: AlignSelf::Center, ..tall };
    let low =
        Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(12), ..default() };
    p.spawn((tall.clone(), Fits { tall, wide, low: Some(low) }, Pickable::IGNORE)).with_children(fill);
}

/// The title goes where a card needs its room, on whatever screen, or the way out of the card would be cut off.
fn makes_room(
    asking: Res<Asking>,
    pages: Query<(&Children, &ComputedNode, &Node), (With<Free>, Without<Title>)>,
    mut titles: Query<(&mut Fits, &ComputedNode), With<Title>>,
    panels: Query<&ComputedNode, With<Panel>>,
    mut high: Local<f32>,
) {
    if !asking.is_a_card() {
        return;
    }
    for (parts, page, node) in &pages {
        let Some(panel) = parts.iter().find_map(|e| panels.get(e).ok()) else { continue };
        let Some(title) = parts.iter().find(|e| titles.contains(*e)) else { continue };
        let Ok((mut fits, title)) = titles.get_mut(title) else { continue };
        let units = |n: &ComputedNode| n.size().y * n.inverse_scale_factor();
        if units(title) > 1.0 {
            *high = units(title);
        }
        let bar = |v: Val| if let Val::Px(x) = v { x } else { 0.0 };
        let room = units(page) - bar(node.padding.top) - bar(node.padding.bottom) - ABOVE - BELOW;
        let want = if units(panel) + *high + 8.0 > room { Display::None } else { Display::Flex };
        // A low screen has none beside a large card anyway.
        if want == Display::None && fits.tall.display != want {
            (fits.tall.display, fits.wide.display) = (want, want);
        }
    }
}

fn close(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, wait: f32, low: bool) {
    if low {
        pill(p, fonts, text, 15.0, wait, Choice::Close);
    } else {
        pill(p, fonts, text, 18.0, wait, Choice::Close);
    }
}

/// A card. Held sideways a phone has its halves side by side, and it is so `wide`.
fn card(above: f32, wide: Option<Val>) -> impl Bundle {
    let low = wide.is_some();
    (
        ui::unseen(),
        paper_button(PAPER),
        Node {
            width: wide.unwrap_or(px(330)),
            flex_direction: if low { FlexDirection::Row } else { FlexDirection::Column },
            column_gap: px(28),
            padding: UiRect::axes(px(22), px(if low { above.min(12.0) } else { above })),
            row_gap: px(if above <= 10.0 {
                0
            } else if low {
                5
            } else {
                8
            }),
            border_radius: BorderRadius::all(px(28)),
            ..default()
        },
    )
}

/// A line of the forecast that follows the choices above it.
#[derive(Component, Clone, Copy)]
enum Told {
    /// Which of the levels can be reached here.
    Goal,
    When,
    Need,
    /// How far the forecast can be believed.
    Truth,
}

fn plan_page(p: &mut ChildSpawnerCommands, fonts: &Fonts, book: &Book, low: bool) {
    let part = Node { flex_direction: FlexDirection::Column, row_gap: px(if low { 5 } else { 8 }), ..default() };
    let half = Node { flex_basis: if low { px(0) } else { Val::Auto }, flex_grow: 1.0, ..part };
    if book.direction().is_contrast() {
        p.spawn(half.clone()).with_children(|p| {
            p.spawn(label(tr(book, "plan"), &fonts.bold, 25.0, INK));
            p.spawn(label(tr(book, "plan.contrast"), &fonts.text, 17.0, INK));
        });
        return;
    }
    p.spawn(half.clone()).with_children(|p| {
        p.spawn(label(tr(book, "plan"), &fonts.bold, 25.0, INK));
        p.spawn((Told::Goal, label("", &fonts.text, 15.0, QUIET)));
        chips(p, fonts, Level::ALL.map(|l| (format!("{l:?}"), Choice::Goal(l), l.has_course())));
        p.spawn(label(tr(book, "plan.minutes"), &fonts.text, 15.0, QUIET));
        chips(p, fonts, [10, 20, 45, 90].map(|n| (n.to_string(), Choice::Minutes(n), true)));
    });
    p.spawn(half).with_children(|p| {
        p.spawn((Told::When, label("", &fonts.bold, 18.0, INK)));
        p.spawn((Told::Need, label("", &fonts.text, 15.0, INK)));
        // After the exam it says how to go on. That is not small print.
        if has_passed(book) {
            p.spawn(label(tr(book, "plan.after"), &fonts.text, 15.0, INK));
        } else {
            p.spawn((Told::Truth, label("", &fonts.text, 15.0, QUIET)));
        }
    });
}

/// One of some, side by side, and whether it is there already.
fn chips<const N: usize>(p: &mut ChildSpawnerCommands, fonts: &Fonts, all: [(String, Choice, bool); N]) {
    let row = Node { justify_content: JustifyContent::SpaceBetween, column_gap: px(3), ..default() };
    p.spawn(row).with_children(|p| {
        for (text, choice, there) in all {
            p.spawn((
                choice,
                Chip { there },
                Tap::default(),
                UiTransform::default(),
                BackgroundColor(PAPER),
                BorderColor::all(QUIET),
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    max_width: px(66),
                    height: px(49),
                    border: UiRect::all(px(2)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(24.5)),
                    ..default()
                },
            ))
            .with_child(label(text, &fonts.bold, 18.0, if there { INK } else { QUIET }));
        }
    });
}

#[derive(Component)]
struct Chip {
    there: bool,
}

/// Whether the exam of this course is passed.
fn has_passed(book: &Book) -> bool {
    book.save.journey().is_some_and(|j| j.exam.is_some())
}

/// Where the player gets when, in words: the honest one when it takes too long, and none for what is reached.
fn told(what: Told, book: &Book) -> String {
    let (s, d) = (&book.save.settings, book.direction());
    if matches!(what, Told::Goal) {
        let last = Level::ALL.into_iter().rfind(|l| l.has_course()).unwrap_or(Level::A1);
        let line = match s.target {
            goal if goal.has_course() => tr(book, "plan.only").replace("{level}", &format!("{last:?}")),
            goal => tr(book, "plan.none").replace("{level}", &format!("{goal:?}")),
        };
        return format!("{} \u{b7} {line}", tr(book, "plan.goal"));
    }
    if matches!(what, Told::Truth) {
        // What B2 takes is told to who wants to go there.
        return tr(book, if s.target >= Level::B2 { "plan.truth" } else { "plan.truth.near" }).into();
    }
    // After the exam the game has nothing more to teach, so the time is not one with the game. The hours of the level
    // make room for that.
    let passed = has_passed(book);
    if passed && (s.target == Level::A1 || matches!(what, Told::Need)) {
        return String::new();
    }
    let done = plan::hours_done(&book.save);
    match what {
        Told::Goal | Told::Truth => String::new(),
        Told::When => match plan::months(s.target, d, done, f64::from(s.minutes)) {
            None => tr(book, "plan.long").into(),
            Some(0 | 1) => tr(book, if passed { "plan.soon.after" } else { "plan.soon" }).into(),
            // Nobody counts more than two years in months.
            Some(n) if n > 24 => {
                let years = ((n + 6) / 12).to_string();
                tr(book, if passed { "plan.years.after" } else { "plan.years" }).replace("{n}", &years)
            }
            Some(n) => tr(book, if passed { "plan.when.after" } else { "plan.when" }).replace("{n}", &n.to_string()),
        },
        Told::Need => {
            let hours = plan::hours(s.target, d).unwrap_or(0);
            let text =
                tr(book, "plan.need").replace("{n}", &hours.to_string()).replace("{level}", &format!("{:?}", s.target));
            let text = format!("{text} {}", tr(book, "plan.course"));
            match plan::pace(&book.save, now()) {
                Some(real) => format!("{text} {}", tr(book, "plan.real").replace("{n}", &format!("{real:.0}"))),
                None => text,
            }
        }
    }
}

fn forecast(
    book: Res<Book>,
    mut chips: Query<(&Choice, &Chip, &Children, &mut BackgroundColor, &mut BorderColor)>,
    mut inks: Query<&mut TextColor>,
    mut lines: Query<(&Told, &mut Text, &mut Node), Without<Chip>>,
) {
    let s = &book.save.settings;
    for (c, chip, text, mut back, mut edge) in &mut chips {
        let on = match c {
            Choice::Goal(l) => *l == s.target,
            Choice::Minutes(n) => *n == s.minutes,
            _ => false,
        };
        back.set_if_neq(BackgroundColor(match on {
            true if chip.there => SUN,
            false if chip.there => PAPER,
            _ => way::LOCKED,
        }));
        if let Ok(mut ink) = inks.get_mut(text[0]) {
            ink.set_if_neq(TextColor(if on || chip.there { INK } else { QUIET }));
        }
        // Somebody may dream of a level that is not there yet. It has a ring, and does not shine.
        edge.set_if_neq(BorderColor::all(match (on, chip.there) {
            (true, true) => INK,
            (true, false) => QUIET,
            (false, true) => QUIET.with_alpha(0.45),
            (false, false) => Color::NONE,
        }));
    }
    for (what, mut text, mut node) in &mut lines {
        if book.is_changed() || text.is_added() {
            text.0 = told(*what, &book);
            node.display = if text.0.is_empty() { Display::None } else { Display::Flex };
        }
    }
}

/// A line of the settings, with something at its end.
fn line(width: Val, high: f32) -> Node {
    Node {
        width,
        min_height: px(high),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    }
}

/// A setting: its name, and a switch at the end of the line.
fn row(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, switch: Switch, high: f32) {
    p.spawn((Choice::Turn(switch), Tap::default(), UiTransform::default(), line(auto(), high))).with_children(|p| {
        p.spawn(label(text, &fonts.text, 17.0, INK));
        p.spawn((
            switch,
            BackgroundColor(QUIET),
            Node {
                width: px(50),
                height: px(30),
                padding: UiRect::all(px(4)),
                border_radius: BorderRadius::all(px(15)),
                ..default()
            },
        ))
        .with_child((
            BackgroundColor(PAPER),
            Node { width: px(22), height: px(22), border_radius: BorderRadius::all(px(11)), ..default() },
        ));
    });
}

/// The knob is at the right when the setting is on, so that colour alone does not tell.
fn switches(book: Res<Book>, mut all: Query<(&Switch, &mut Node, &mut BackgroundColor)>) {
    let mut settings = book.save.settings.clone();
    for (s, mut n, mut c) in &mut all {
        let on = *s.of(&mut settings);
        c.set_if_neq(BackgroundColor(if on { SEA } else { QUIET }));
        let side = if on { JustifyContent::End } else { JustifyContent::Start };
        if n.justify_content != side {
            n.justify_content = side;
        }
    }
}

fn pill(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, size: f32, wait: f32, choice: Choice) {
    let big = size > 16.0;
    p.spawn((
        choice,
        Tap::default(),
        Moves::up(wait),
        ui::unseen(),
        paper_button(PAPER),
        Node {
            width: if big { px(WIDE) } else { auto() },
            // Fingers need 48.
            min_height: px(if big { 56 } else { 48 }),
            padding: UiRect::axes(px(22), px(8)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(28)),
            ..default()
        },
    ))
    .with_child(label(text, &fonts.bold, size, INK));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Args;
    use crate::laid;
    use falatide_core::progress::Day;

    #[test]
    fn nobody_stands_behind_the_buttons_of_a_low_window() {
        for place in PLACES {
            let here = Here::at(place);
            let (shot, feet) = (here.shot("title")[1], here.stand(false, Who::Lia).translation);
            // The small Mac, a laptop with large letters, two phones, and one with a camera hole.
            for (wide, left) in [(611.0, 0.0), (775.0, 0.0), (693.0, 0.0), (844.0, 0.0), (848.0, 60.0)] {
                let screen = Vec2::new(wide, 390.0);
                let new = past_buttons(shot, feet, screen, left);
                let x = new.sees(feet, screen.x / screen.y).map_or(0.0, |s| (s.x + 1.0) * screen.x / 2.0);
                assert!(x > left + LEFT + WIDE + 40.0 && x < screen.x - 60.0, "{place} {wide}: {x}");
                assert!(!crate::cards::shows_the_end(place, &new, 1), "{place} {wide}: {:.2}", shot.at.x - new.at.x);
            }
            let phone = past_buttons(shot, feet, Vec2::new(844.0, 390.0), 0.0);
            assert_eq!(phone, shot, "{place}: a phone has room");
        }
    }

    #[test]
    fn the_lighthouse_stands_below_the_line() {
        let own = upright(&Here::at(PLACES[0]));
        // Screens with what the camera hole and the bar take, and whether the town has room to go down for two rows.
        let all = [
            (360.0, 640.0, 24.0, 0.0, false),
            (375.0, 667.0, 20.0, 0.0, false),
            (360.0, 780.0, 24.0, 24.0, true),
            (375.0, 812.0, 47.0, 34.0, true),
            (390.0, 845.0, 59.0, 34.0, true),
            (412.0, 915.0, 24.0, 24.0, true),
            (430.0, 932.0, 59.0, 34.0, true),
            (768.0, 1024.0, 24.0, 0.0, true),
        ];
        for (wide, high, top, bottom, room) in all {
            let screen = Vec2::new(wide, high);
            // The large button, the small ones and the space below them.
            let buttons = high - bottom - 26.0 - 48.0 - 11.0 - 64.0;
            for rows in [1.0, 2.0] {
                let line = top + ABOVE + 86.0 + rows * 23.0;
                let new = below_the_line(own, screen, line, buttons);
                assert!(new.is_some() || !room, "{screen}, {rows} rows");
                // Also where the eye has turned down as far as it does while it rests.
                let Some(new) = new else { continue };
                let low = Shot { pitch: new.pitch + SWAY.y, ..new };
                let [lamp, water] = [(LAMP, low), (WATER, new)]
                    .map(|(at, shot)| (1.0 - shot.sees(at, wide / high).unwrap().y) * high / 2.0);
                assert!(
                    lamp > line - 1.0 && water <= buttons,
                    "{screen}, {rows} rows: {lamp} {line}, {water} {buttons}"
                );
            }
        }
        assert_eq!(below_the_line(own, Vec2::new(390.0, 845.0), 0.0, 660.0).map(|s| s.at.y), Some(own.at.y));
    }

    #[test]
    fn a_welcome_is_never_the_same_twice_and_true() {
        use falatide_core::progress::Day;
        let mut save = Save::default();
        assert_eq!(greeting(&save, 5), None, "the very first start");
        save.journey_mut();
        let play = |save: &mut Save, day| _ = save.days.insert(day, Day::default());
        play(&mut save, 5);
        assert_eq!((greeting(&save, 5), greeting(&save, 6)), (None, Some(1)));
        play(&mut save, 6);
        assert_eq!(greeting(&save, 9), Some(4), "neither the crab nor anything else is won");
        save.journey_mut().finish("u01", 0);
        assert_eq!(greeting(&save, 9), Some(3));
        save.journey_mut().finish("u01", 1);
        let mut last = None;
        for day in 10..20 {
            let words = greeting(&save, day);
            assert!(words.is_some() && words != last, "{day}");
            last = words;
            play(&mut save, day);
        }
    }

    #[test]
    fn the_title_tells_where_the_story_is() {
        use falatide_core::progress::Day;
        let mut book = Book::open(&Args { auto: true, ..default() });
        let at = |book: &Book| slogan(book, way::opens_in(book), 5, true);
        let first = "The tide took every word in town.\nLearn them in European Portuguese.";
        assert_eq!(at(&book), first);
        assert_eq!(
            slogan(&book, "harbour", 5, false),
            "The tide took every word in town.",
            "no language is chosen yet"
        );
        book.save.journey_mut().paint("u01", 0, 0.5);
        assert_eq!(at(&book), first, "no piece is whole yet");
        book.save.journey_mut().finish("u01", 0);
        assert_eq!(at(&book), "The water sparkles at the quay.");
        book.save.journey_mut().finish("u01", 1);
        assert_eq!(at(&book), "Nipper the crab is back.");

        let pass = |book: &mut Book, units: std::ops::RangeInclusive<usize>| {
            units.for_each(|n| _ = book.save.journey_mut().passed.insert(format!("u{n:02}"), 90));
        };
        pass(&mut book, 1..=3);
        assert_eq!(way::opens_in(&book), "cafe");
        assert_eq!(at(&book), "The harbour shines again.\nHere the words are still missing.");
        assert!(slogan(&book, "harbour", 5, true).contains("The harbour is"), "back from its last round");
        assert_eq!(slogan(&book, "house", 5, true), "Rosa's house", "the market before it is grey");
        book.save.journey_mut().finish("u04", 0);
        let line = falatide_core::content::pieces("cafe")[0].line.get(Lang::En);
        assert_eq!(at(&book).replace('\n', " "), line);

        book.save.days.insert(5, Day::default());
        assert_eq!(slogan(&book, "cafe", 6, true), "The sea has brought you back!", "a greeting goes first");
        pass(&mut book, 4..=24);
        assert_eq!(at(&book), "Every word is back in town.");
        assert_eq!(slogan(&book, "island", 5, true), at(&book));
        book.save.journey_mut().exam = Some(80);
        assert_eq!(at(&book), "The town has its words back,\nand now they are yours too.");
    }

    #[test]
    fn a_line_of_the_title_has_two_halves_at_most_and_no_word_alone() {
        assert_eq!(in_two("Nipper the crab is back."), "Nipper the crab is back.");
        assert_eq!(in_two("O farol volta a ser vermelho e branco."), "O farol volta a ser\nvermelho e branco.");
        for lang in Lang::ALL {
            let say = |key: &str| interface(key, lang).unwrap().to_string();
            let pieces = PLACES.iter().flat_map(|p| falatide_core::content::pieces(p));
            let mut all: Vec<String> = pieces.map(|p| p.line.get(lang).to_string()).collect();
            all.extend(["first.title", "first.whole", "first.exam"].map(say));
            all.extend(PLACES.map(|p| say("first.next").replace("{place}", &say(&format!("place.{p}")))));
            for to in Lang::ALL.into_iter().filter(|to| *to != lang) {
                let book = Book::open(&Args { auto: true, from: Some(lang), to: Some(to), ..default() });
                let text = slogan(&book, PLACES[0], 5, true);
                assert!(text.ends_with(&format!(" {}.", say(&format!("lang.{}", to.key())))), "{text}");
                all.push(text);
            }
            for text in all.iter().map(|t| in_two(t)) {
                let halves: Vec<&str> = text.split('\n').collect();
                assert!(halves.iter().all(|h| h.chars().count() <= 35), "{text}");
                // A word may stand alone when it is a sentence: "Senta-te!"
                let whole = halves[0].ends_with(['.', '!', '?']);
                assert!(halves.len() == 1 || whole || halves.iter().all(|h| h.contains(' ')), "{text}");
            }
        }
    }

    #[test]
    fn the_plan_does_not_promise_too_much() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        let mut say = |target, minutes| {
            (book.save.settings.target, book.save.settings.minutes) = (target, minutes);
            told(Told::When, &book)
        };
        assert_eq!(say(Level::B2, 90), "At this pace, here and elsewhere: about 14 months.");
        assert_eq!(say(Level::B2, 40), "At this pace, here and elsewhere: about 3 years.");
        assert_eq!(say(Level::A1, 90), "At this pace, here and elsewhere: about 2 months.");
        assert!(say(Level::B2, 0).contains("more than ten years"));
        assert!(say(Level::B2, 10).contains("more than ten years") || say(Level::B2, 10).contains("years"));
    }

    /// What stands on the plan page.
    fn plan_of(book: Book) -> Vec<String> {
        let mut app = App::new();
        app.insert_resource(book).insert_resource(Fonts { bold: default(), text: default() });
        app.add_systems(Startup, |mut commands: Commands, fonts: Res<Fonts>, book: Res<Book>| {
            commands.spawn(Node::default()).with_children(|p| plan_page(p, &fonts, &book, false));
        });
        app.add_systems(Update, forecast);
        app.update();
        let mut all = app.world_mut().query::<(&Text, &Node)>();
        all.iter(app.world()).filter(|(_, n)| n.display != Display::None).map(|(t, _)| t.0.clone()).collect()
    }

    #[test]
    fn the_plan_says_how_to_go_on_only_after_the_exam() {
        for direction in Direction::all() {
            let text = |key: &str| interface(key, direction.from()).unwrap().to_string();
            let page = |target, passed: Option<Direction>| {
                let mut book = Book::open(&Args { auto: true, ..default() });
                let s = &mut book.save.settings;
                (s.from, s.to, s.target) = (direction.from(), direction.to(), target);
                passed.into_iter().for_each(|d| book.save.journey_of(d).exam = Some(80));
                let today = now().day;
                book.save.days = (today - 5..=today).map(|d| (d, Day { seconds: 900, ..default() })).collect();
                plan_of(book)
            };
            let has = |page: &[String], key: &str| page.contains(&text(key));
            if direction.is_contrast() {
                assert!(!has(&page(Level::A1, Some(direction)), "plan.after"), "{}", direction.key());
                continue;
            }
            // Beside the title, two headings, ten choices and the last lines.
            let forecasts = |page: &[String]| page.len() - 14;
            // Another course that was passed does not count.
            let other = Direction::all().into_iter().find(|d| *d != direction);
            for before in [page(Level::A1, None), page(Level::A1, other)] {
                assert!(has(&before, "plan.truth.near") && !has(&before, "plan.after"), "{before:?}");
                assert_eq!(forecasts(&before), 2, "{before:?}");
            }
            let after = page(Level::A1, Some(direction));
            assert!(has(&after, "plan.after") && !has(&after, "plan.truth.near"), "{after:?}");
            assert_eq!(forecasts(&after), 0, "A1 is reached: {after:?}");
            let further = page(Level::A2, Some(direction));
            assert!(has(&further, "plan.after") && forecasts(&further) == 1, "{further:?}");
            // Months to A2 are no promise of a game that ends with A1.
            let starts = |page: &[String], key: &str| {
                let start = text(key).split('{').next().unwrap().to_string();
                page.iter().any(|t| t.starts_with(&start))
            };
            assert!(starts(&further, "plan.when.after") && !starts(&further, "plan.when"), "{further:?}");
            assert!(starts(&page(Level::A2, None), "plan.when"), "before the exam");
            let real = text("plan.real").split('{').next().unwrap().to_string();
            let tells_pace = |page: &[String]| page.iter().any(|t| t.contains(&real));
            assert!(tells_pace(&page(Level::A2, None)) && !tells_pace(&further), "{further:?}");
        }
    }

    #[test]
    fn everybody_reads_their_own_language() {
        let all: Vec<String> = Lang::ALL.into_iter().map(i_speak).collect();
        assert_eq!(
            all,
            ["I speak English", "Eu falo português (Portugal)", "Eu falo português (Brasil)", "Hablo español"]
        );
    }

    /// With everything that can be said about voices, in every language and on every screen.
    #[test]
    fn the_way_out_of_every_card_is_seen_whole() {
        let mut bad = Vec::new();
        // Which of the two stands there depends on the voices.
        for from in Lang::ALL {
            // So many letters have room beside a switch.
            let long = |key: &str| interface(key, from).unwrap().chars().count();
            assert!(["set.slow", "set.slow.some", "set.calm"].into_iter().all(|k| long(k) <= 24), "{from:?}");
        }
        for (screen, holes) in laid::SCREENS {
            let mut app = laid::app(screen, holes);
            download::fills(&mut app);
            app.insert_resource(Here::at("cafe"));
            app.init_resource::<Asking>().init_resource::<Resting>().init_resource::<Gaze>().init_resource::<Colour>();
            app.init_resource::<Promise>().insert_resource(Args { auto: true, ..default() });
            app.insert_resource(Book::open(&Args { auto: true, ..default() }));
            app.add_systems(Startup, arrival);
            app.add_systems(Update, (fill, makes_room, forecast).chain());
            app.update();
            for from in Lang::ALL {
                let to = others(from).max_by_key(|l| l.name().len()).unwrap();
                let mut book = app.world_mut().resource_mut::<Book>();
                (book.save.settings.from, book.save.settings.to) = (from, to);
                let mut n = 0;
                while let Some(voices) = download::show(&mut app, n) {
                    n += 1;
                    for asking in [Asking::Settings, Asking::Plan, Asking::Voices, Asking::Store] {
                        // Only the store says everything about voices, and without anything to say nobody is asked.
                        let once = matches!(asking, Asking::Plan | Asking::Settings);
                        if once && n > 1 || asking == Asking::Voices && !(2..=3).contains(&n) {
                            continue;
                        }
                        *app.world_mut().resource_mut::<Asking>() = asking;
                        // The title goes once the card has its size, and that has it once the voices are in it.
                        (0..6).for_each(|_| app.update());
                        let title =
                            app.world_mut().query_filtered::<Entity, With<Title>>().single(app.world()).unwrap();
                        let panel =
                            app.world_mut().query_filtered::<Entity, With<Panel>>().single(app.world()).unwrap();
                        let (title, panel) = (laid::rect(&app, title), laid::rect(&app, panel));
                        let what = format!("{screen} {} {from:?} {asking:?} {voices}", holes.top);
                        let free = holes.inside(screen, 0.0).inflate(0.5);
                        if !free.contains(panel.min) || !free.contains(panel.max) {
                            bad.push(format!("{what}: the card {panel:?} is cut off"));
                        }
                        if panel.max.y < free.max.y - 50.0 {
                            bad.push(format!("{what}: the card ends at {}, far from the bottom", panel.max.y));
                        }
                        if title.height() > 1.0 && title.max.y > panel.min.y {
                            bad.push(format!(
                                "{what}: the title ends at {} and the card begins at {}",
                                title.max.y, panel.min.y
                            ));
                        }
                        bad.extend(laid::cut_off(&mut app, screen, holes).into_iter().map(|b| format!("{what}: {b}")));
                    }
                }
            }
        }
        assert!(
            bad.is_empty(),
            "{}\n{}",
            bad.len(),
            bad.iter().step_by(bad.len() / 30 + 1).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}
