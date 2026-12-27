// SPDX-License-Identifier: Apache-2.0
//! The end of a unit: what somebody can do now, the words that were won, and the place as far as it has come. Then it is
//! as easy to stop for today as to go on.

use crate::{
    book::Book,
    frame::{GoOn, Only, Scene, paper_button, tr},
    ui::{self, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, label, paper},
    way::OPEN,
};
use bevy::prelude::*;
use falatide_core::{
    path::{CHECKPOINT, Stop, all_stops},
    progress::Journey,
    round::first_due,
};

/// Leads to the title page, for today.
#[derive(Component)]
pub struct Enough;

/// The title page says when to come back, and asks for nothing.
#[derive(Resource, Default)]
pub struct Resting(pub bool);

pub struct FinalePlugin;

impl Plugin for FinalePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Resting>()
            .add_systems(OnExit(Scene::Arrival), |mut resting: ResMut<Resting>| resting.0 = false);
    }
}

/// What the units of a stop teach, each in one line.
pub fn goals(stop: &Stop, book: &Book) -> String {
    stop.units.iter().map(|u| u.goal.get(book.from())).collect::<Vec<_>>().join("\n")
}

/// The stop that begins with this unit.
pub fn stop_of(id: &str, book: &Book) -> Option<Stop> {
    all_stops(book.direction()).iter().find(|s| s.id == id).cloned()
}

/// Whether somebody passed the test without any stage, and otherwise the words that were met in those that were played.
/// The words of the others are booked by the test, but nobody has seen them here.
fn met(stop: &Stop, book: &Book) -> Option<Vec<String>> {
    let journey = book.save.journey()?;
    let played: Vec<usize> = (0..CHECKPOINT).filter(|s| journey.finished(stop.id, *s)).collect();
    let words = played.iter().flat_map(|s| stop.new_words(*s));
    (!played.is_empty()).then(|| words.map(|w| w.text().get(book.to()).to_string()).collect())
}

/// When the first words want to be seen again, and that nothing is lost by then.
pub fn until(book: &Book) -> Option<String> {
    let blank = Journey::default();
    let due = first_due(all_stops(book.direction()), book.save.journey().unwrap_or(&blank))?;
    let day = chrono::DateTime::from_timestamp(due, 0)?.with_timezone(&chrono::Local).date_naive();
    // What was learned today is not asked for today.
    let days = (day - chrono::Local::now().date_naive()).num_days().max(1);
    let key = if days == 1 { "rest.one" } else { "rest.days" };
    Some(tr(book, key).replace("{n}", &days.to_string()))
}

/// `high` is the height of the screen in units of the interface. On a low one the words are only counted.
pub fn show(
    commands: &mut Commands,
    fonts: &Fonts,
    book: &Book,
    stop: &Stop,
    score: &str,
    wide: bool,
    high: f32,
    later: f32,
) {
    let met = met(stop, book);
    let title = if met.is_some() { "unit.now" } else { "unit.knew" };
    // Nobody wins a word that they brought along.
    let words = met.unwrap_or_default();
    let screen = Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        // The town is seen between the two, or beside them.
        justify_content: if wide { JustifyContent::Center } else { JustifyContent::SpaceBetween },
        align_items: if wide { AlignItems::End } else { AlignItems::Center },
        row_gap: px(14),
        ..default()
    };
    // The screen keeps its own edges free, and these come on top.
    let side = if wide { percent(5) } else { px(0) };
    let card = |above: f32, margin: UiRect| Node {
        width: px(350),
        margin: UiRect { right: side, ..margin },
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::axes(px(22), px(above)),
        row_gap: px(7),
        border_radius: BorderRadius::all(px(28)),
        ..default()
    };
    let middle = || TextLayout::justify(Justify::Center);
    let from = book.from();
    commands.spawn((Only(Scene::Festival), Free, screen, Pickable::IGNORE)).with_children(|p| {
        p.spawn((
            Moves::up(0.6 + later),
            ui::unseen(),
            paper(PAPER),
            card(14.0, UiRect::top(px(if wide { 0 } else { 22 }))),
        ))
        .with_children(|p| {
            p.spawn((label(stop.units[0].title.get(from), &fonts.bold, 25.0, INK), middle()));
            let story = stop.units.last().map_or("", |u| u.story.get(from));
            p.spawn((label(story, &fonts.text, 17.0, QUIET), middle()));
        });
        p.spawn((
            Moves::up(1.3 + later),
            ui::unseen(),
            paper(PAPER),
            card(18.0, UiRect::bottom(px(if wide { 0 } else { 22 }))),
        ))
        .with_children(|p| {
            p.spawn(label(tr(book, title), &fonts.bold, 15.0, SEA));
            let size = if stop.units.len() > 1 { 17.0 } else { 21.0 };
            p.spawn((label(goals(stop, book), &fonts.bold, size, INK), middle()));
            if !words.is_empty() {
                let count = tr(book, "unit.words").replace("{n}", &words.len().to_string());
                let above = Node { margin: UiRect::top(px(5)), ..default() };
                p.spawn((above, Pickable::IGNORE)).with_child(label(count, &fonts.bold, 15.0, SEA));
            }
            if high > 760.0 && !words.is_empty() {
                p.spawn((label(words.join(" \u{b7} "), &fonts.text, 15.0, QUIET), middle()));
            }
            if !score.is_empty() {
                p.spawn((label(score, &fonts.bold, 15.0, INK), middle()));
            }
            let row = Node { width: percent(100), column_gap: px(10), margin: UiRect::top(px(6)), ..default() };
            p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                let button = |colour| {
                    let node = Node {
                        // Both of the same size, whatever the words.
                        flex_basis: px(0),
                        flex_grow: 1.0,
                        min_height: px(64),
                        padding: UiRect::axes(px(10), px(8)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(32)),
                        ..default()
                    };
                    (Tap::default(), Moves::up(1.7 + later), ui::unseen(), paper_button(colour), node)
                };
                let word = |key| (label(tr(book, key), &fonts.bold, 18.0, INK), middle());
                p.spawn((Enough, button(OPEN))).with_child(word("enough"));
                p.spawn((GoOn, button(SUN))).with_child(word("go-on"));
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Args;
    use falatide_core::{content::a1, path::stops};
    use falatide_core::{fsrs::Grade, progress::Now};

    #[test]
    fn who_stops_is_told_when_to_come_back() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        assert_eq!(until(&book), None, "nothing learned, nothing to say");
        let now = crate::book::now();
        let direction = book.direction();
        book.save.journey_of(direction).learn("hello", Grade::Good, now);
        let days = |text: String| text.chars().filter(char::is_ascii_digit).collect::<String>().parse::<i64>().ok();
        let good = days(until(&book).unwrap());
        assert!(good.is_some_and(|n| (2..9).contains(&n)), "{good:?}");
        // One that was missed is due in minutes, but nobody is called back on the same day.
        book.save.journey_of(direction).learn("sea", Grade::Again, now);
        let text = until(&book).unwrap();
        assert!(text.contains("tomorrow"), "{text}");
        let late = Now { secs: now.secs - 30 * 86_400, day: now.day - 30 };
        book.save.journey_of(direction).learn("boat", Grade::Good, late);
        assert!(until(&book).unwrap().contains("tomorrow"));
    }

    #[test]
    fn only_words_that_were_met_are_counted() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        let stop = stop_of("u01", &book).unwrap();
        let direction = book.direction();
        assert_eq!(met(&stop, &book), None);
        // The test was passed, and all of its words are booked by that.
        let journey = book.save.journey_of(direction);
        journey.finish("u01", CHECKPOINT);
        journey.passed.insert("u01".into(), 90);
        stop.words.iter().for_each(|w| journey.learn(&w.id, Grade::Good, crate::book::now()));
        assert_eq!(met(&stop, &book), None, "who played no stage won nothing here");
        book.save.journey_of(direction).finish("u01", 0);
        let first = met(&stop, &book).unwrap();
        assert_eq!((first.len(), first[0].as_str()), (stop.new_words(0).len(), "ol\u{e1}"));
        (1..CHECKPOINT).for_each(|s| _ = book.save.journey_of(direction).finish("u01", s));
        assert_eq!(met(&stop, &book).unwrap().len(), stop.words.len());
    }

    #[test]
    fn every_unit_ends_with_what_it_promised() {
        for direction in falatide_core::Direction::all() {
            let mut book = Book::open(&Args { auto: true, ..default() });
            (book.save.settings.from, book.save.settings.to) = (direction.from(), direction.to());
            for stop in stops(a1(), direction) {
                let goals = goals(&stop, &book);
                assert_eq!(goals.lines().count(), stop.units.len());
                assert!(stop_of(stop.id, &book).is_some_and(|s| !s.words.is_empty()));
            }
        }
    }
}
