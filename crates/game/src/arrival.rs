// SPDX-License-Identifier: Apache-2.0
//! The title page: the grey harbour, a girl who waves, and at the first start the choice of languages.

use crate::{
    args::Args,
    book::{Book, speaks},
    camera::{Gaze, Shot},
    catch::{Only, Scene, big_button, paper_button, tr, whole},
    person::{Mood, Person},
    ui::{self, Fits, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, Tap, label},
    voice::Effect,
};
use bevy::prelude::*;
use falatide_core::{Direction, Lang, content::interface, progress::Settings};

/// What the player is asked.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asking {
    #[default]
    Nothing,
    Speaks,
    Learns,
    /// The settings are open.
    Settings,
}

/// The lower half of the page, filled anew for every question.
#[derive(Component)]
struct Panel;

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
    Close,
}

/// A setting that is on or off, and the knob that shows it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Switch {
    Sounds,
    Voices,
    Slow,
    Calm,
}

impl Switch {
    const ALL: [Switch; 4] = [Switch::Sounds, Switch::Voices, Switch::Slow, Switch::Calm];

    fn key(self) -> &'static str {
        match self {
            Switch::Sounds => "set.effects",
            Switch::Voices => "set.voices",
            Switch::Slow => "set.slow",
            Switch::Calm => "set.calm",
        }
    }

    fn of(self, s: &mut Settings) -> &mut bool {
        match self {
            Switch::Sounds => &mut s.effects,
            Switch::Voices => &mut s.voices,
            Switch::Slow => &mut s.slow,
            Switch::Calm => &mut s.calm,
        }
    }
}

pub struct ArrivalPlugin;

impl Plugin for ArrivalPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Asking>()
            .add_systems(OnEnter(Scene::Arrival), arrival)
            .add_systems(Update, (choose, fill, switches).chain().run_if(in_state(Scene::Arrival)));
    }
}

fn arrival(
    mut commands: Commands,
    fonts: Res<Fonts>,
    book: Res<Book>,
    args: Res<Args>,
    mut asking: ResMut<Asking>,
    mut gaze: ResMut<Gaze>,
    mut people: Query<&mut Person>,
) {
    gaze.want = [
        Shot::new(Vec3::new(0.0, 1.45, -0.6), 9.6, 0.05, 0.14),
        Shot::new(Vec3::new(-0.9, 1.35, -0.6), 9.2, 0.10, 0.12),
    ];
    for mut p in &mut people {
        p.act = Some("wave");
        p.mood = Mood::Glad;
    }
    *asking = match (args.from, args.to) {
        _ if args.settings => Asking::Settings,
        _ if book.save.started || args.auto => Asking::Nothing,
        (Some(_), Some(_)) => Asking::Nothing,
        (Some(_), None) => Asking::Learns,
        _ => Asking::Speaks,
    };
    commands.spawn((Only(Scene::Arrival), Free, whole(AlignItems::Stretch), Pickable::IGNORE)).with_children(|p| {
        // In the middle above the town, or beside it.
        let part = Node { flex_direction: FlexDirection::Column, ..default() };
        let title = Node { max_width: px(350), row_gap: px(6), ..part.clone() };
        let tall = Node {
            align_items: AlignItems::Center,
            align_self: AlignSelf::Center,
            margin: UiRect::top(px(34)),
            ..title.clone()
        };
        let wide = Node { align_items: AlignItems::Start, margin: UiRect::new(px(44), px(0), px(34), px(0)), ..title };
        p.spawn((tall.clone(), Fits { tall, wide }, Pickable::IGNORE)).with_children(|p| {
            p.spawn((Moves::up(0.3), ui::unseen(), label("Falatide", &fonts.bold, 58.0, INK)));
            p.spawn((Slogan, Moves::up(0.7), ui::unseen(), label("", &fonts.text, 19.0, INK)));
        });
        let part = Node { row_gap: px(11), ..part };
        let tall = Node {
            align_items: AlignItems::Center,
            align_self: AlignSelf::Center,
            margin: UiRect::bottom(px(26)),
            ..part.clone()
        };
        let wide = Node {
            align_items: AlignItems::Start,
            align_self: AlignSelf::Start,
            margin: UiRect::new(px(44), px(0), px(0), px(40)),
            ..part
        };
        p.spawn((Panel, tall.clone(), Fits { tall, wide }, Pickable::IGNORE));
    });
}

fn choose(
    choices: Query<(&Tap, &Choice)>,
    keys: Res<ButtonInput<KeyCode>>,
    mut asking: ResMut<Asking>,
    mut book: ResMut<Book>,
    mut effects: MessageWriter<Effect>,
) {
    let numbers = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    let by_key = numbers.iter().position(|k| keys.just_pressed(*k)).and_then(|n| match *asking {
        Asking::Nothing => None,
        Asking::Settings => Switch::ALL.get(n).map(|s| Choice::Turn(*s)),
        Asking::Speaks => Some(Choice::Speaks(*Lang::ALL.get(n)?)),
        Asking::Learns => Some(Choice::Learns(others(book.save.settings.from).nth(n)?)),
    });
    let Some(choice) = by_key.or_else(|| choices.iter().find(|(t, _)| t.hit).map(|(_, c)| *c)) else { return };
    effects.write(Effect::Tap);
    let settings = &mut book.save.settings;
    *asking = match choice {
        Choice::Change => Asking::Speaks,
        Choice::Settings => Asking::Settings,
        Choice::Close => Asking::Nothing,
        Choice::Turn(s) => {
            let on = s.of(settings);
            *on = !*on;
            book.keep();
            // The page stays as it is.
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

fn fill(
    mut commands: Commands,
    fonts: Res<Fonts>,
    book: Res<Book>,
    asking: Res<Asking>,
    panels: Query<(Entity, Ref<Panel>)>,
    mut slogans: Query<&mut Text, With<Slogan>>,
) {
    for (e, panel) in &panels {
        if !panel.is_added() && !asking.is_changed() {
            continue;
        }
        let wait = if panel.is_added() { 1.1 } else { 0.05 };
        for mut s in &mut slogans {
            s.0 = if *asking == Asking::Speaks { String::new() } else { tr(&book, "first.title").into() };
        }
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            let late = |n: usize| wait + n as f32 * 0.07;
            match *asking {
                Asking::Nothing => {
                    big_button(p, &fonts, tr(&book, "first.go"), wait);
                    pill(p, &fonts, tr(&book, "settings"), 15.0, late(2), Choice::Settings);
                }
                Asking::Settings => {
                    p.spawn((
                        Moves::up(wait),
                        ui::unseen(),
                        paper_button(PAPER),
                        Node {
                            width: px(318),
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::axes(px(22), px(8)),
                            border_radius: BorderRadius::all(px(28)),
                            ..default()
                        },
                    ))
                    .with_children(|p| Switch::ALL.into_iter().for_each(|s| row(p, &fonts, tr(&book, s.key()), s)));
                    let pair = format!("{} \u{203a} {}", book.from().name(), book.to().name());
                    pill(p, &fonts, &pair, 15.0, late(1), Choice::Change);
                    pill(p, &fonts, tr(&book, "close"), 19.0, late(2), Choice::Close);
                }
                Asking::Speaks => {
                    for (n, l) in Lang::ALL.into_iter().enumerate() {
                        pill(p, &fonts, &i_speak(l), 19.0, late(n), Choice::Speaks(l));
                    }
                }
                Asking::Learns => {
                    let head = label(tr(&book, "learn"), &fonts.bold, 24.0, PAPER);
                    p.spawn((Moves::up(wait), ui::unseen(), head));
                    for (n, l) in others(book.from()).enumerate() {
                        pill(p, &fonts, l.name(), 19.0, late(n + 1), Choice::Learns(l));
                    }
                }
            }
        });
    }
}

/// A setting: its name, and a switch at the end of the line.
fn row(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, switch: Switch) {
    p.spawn((
        Choice::Turn(switch),
        Tap::default(),
        UiTransform::default(),
        Node {
            min_height: px(50),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
    ))
    .with_children(|p| {
        p.spawn(label(text, &fonts.text, 18.0, INK));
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
            width: if big { px(318) } else { auto() },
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

    #[test]
    fn everybody_reads_their_own_language() {
        let all: Vec<String> = Lang::ALL.into_iter().map(i_speak).collect();
        assert_eq!(
            all,
            ["I speak English", "Eu falo português (Portugal)", "Eu falo português (Brasil)", "Hablo español"]
        );
    }
}
