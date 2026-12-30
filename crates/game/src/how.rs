// SPDX-License-Identifier: Apache-2.0
//! What there is to do, in one short line beside the one who stands there. It comes with the first task of each
//! exercise and stays until one was right. After that it is behind the button with the question mark.

use crate::{
    args::Args,
    arrival::in_two,
    book::Book,
    faults::{Covers, Part, Parts},
    frame::{Came, Exercise, OfTask, Running, Scene, Step, tr},
    labels::is_low,
    ui::{self, Fonts, INK, Moves, PAPER, label, paper},
    voice,
};
use bevy::prelude::*;
use falatide_core::{
    path::Game,
    play::{Mark, Moment},
    progress::Save,
    round::Task,
};

pub struct HowPlugin;

impl Plugin for HowPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(show)
            .add_observer(followed)
            .add_systems(Update, (first, place).chain().run_if(in_state(Scene::Round)));
    }
}

/// Shows what there is to do in the task that is open.
#[derive(Event, Clone, Copy, Debug)]
pub struct ShowHow;

#[derive(Component, Default)]
pub struct How {
    /// It says why nothing is heard.
    why: bool,
    /// Where it is, as soon as there is a place for it.
    at: Option<Vec2>,
    /// Where the faces were when they last moved, and for how long they have been still since then.
    faces: Vec<Vec2>,
    still: f32,
    /// For how long something has been lying under it.
    covers: f32,
    /// Seconds in which it waits for them. Somebody who never stands still does not keep it away.
    waits: f32,
    /// It has become narrower to stand beside a sheet.
    narrow: bool,
}

/// So long nobody moves on the screen before the line comes, for else it lies over somebody who is still on the way.
const STILL: f32 = 0.2;
/// What stays under it for longer than this does not only pass.
const PASSES: f32 = 0.5;
const LONGEST: f32 = 1.5;
/// So long it waits in a talk for a place that is on nobody.
const GLIDES: f32 = 2.5;

impl How {
    /// Whether everybody stands where they will stay.
    fn is_calm(&mut self, others: &[Part], dt: f32) -> bool {
        let now: Vec<Vec2> = others.iter().filter(|p| p.what == "face").map(|p| p.at.center()).collect();
        let moved = now.len() != self.faces.len() || now.iter().zip(&self.faces).any(|(a, b)| a.distance(*b) > 4.0);
        if moved {
            (self.faces, self.still) = (now, 0.0);
        }
        self.still += dt;
        self.waits += dt;
        self.still >= STILL || self.waits > LONGEST
    }
}

/// The line of an exercise, as named in the interface. The crab asks its own question.
fn key(exercise: Exercise, hears: bool, water: bool) -> Option<&'static str> {
    Some(match exercise {
        Exercise::None | Exercise::Odd => return None,
        Exercise::Catch if hears => "how.catch",
        Exercise::Catch => "how.catch.read",
        Exercise::Take => "how.take",
        Exercise::Lookout if hears => "how.lookout",
        Exercise::Lookout => "how.lookout.read",
        Exercise::Counter if hears => "how.counter",
        Exercise::Counter => "how.counter.read",
        Exercise::Causeway if water => "how.causeway",
        Exercise::Causeway => "how.causeway.table",
        Exercise::Talk => "how.talk",
        Exercise::Echo => "how.echo",
        Exercise::Letter => "how.letter",
    })
}

/// Whether the player still has to find out how an exercise goes. Until then no time runs out.
pub fn is_new(save: &Save, exercise: Exercise) -> bool {
    !save.told.contains(&name(exercise))
}

/// Under this name a save knows that the player was told about reading what is not heard.
const SILENT: &str = "silent";
/// The same for what shows the time.
const TIME: &str = "time";

fn name(exercise: Exercise) -> String {
    format!("{exercise:?}").to_lowercase()
}

/// The line that says once why nothing is heard: the voices are off, or somebody has none yet in this language. In a talk
/// that is the one who speaks or the player, whose choices have no button to listen then.
pub fn unheard(book: &Book, running: &Running) -> Option<&'static str> {
    let play = running.play.as_ref()?;
    let hears = |id: &str| voice::hears(&book.save, id);
    let silent = match play.now() {
        Moment::Talk(ask) => !hears(&ask.clip) || ask.choices.iter().any(|c| !hears(&c.clip)),
        _ => play.silent,
    };
    let why = if book.save.settings.voices { "how.missing" } else { "how.silent" };
    (silent && !book.save.told.contains(SILENT)).then_some(why)
}

/// The line of the task that is open. Not every letter wants to be answered in writing.
fn own(running: &Running, hears: bool, water: bool) -> Option<&'static str> {
    if matches!(running.task(), Some(Task::Notice { .. })) {
        return Some(if hears { "how.letter.hear" } else { "how.letter.read" });
    }
    // The water rises with the time, and it stands still where there is no limit.
    key(running.exercise, hears, water && (running.exercise != Exercise::Causeway || running.left().is_some()))
}

/// What to show for the task that is open: how the exercise goes, or what kind of round this is.
fn line(book: &Book, running: &Running, water: bool, long: bool) -> Option<&'static str> {
    let game = running.play.as_ref().map(|p| p.round().game)?;
    if game == Game::Exam {
        return None;
    }
    let hears = running.question.as_ref().is_some_and(|q| q.hear.is_some());
    if long || is_new(&book.save, running.exercise) {
        return own(running, hears, water);
    }
    if let Some(why) = unheard(book, running) {
        return Some(why);
    }
    // What the emptying colour means, with the first task that has a limit.
    if running.left().is_some() && !book.save.told.contains(TIME) {
        return Some("how.time");
    }
    match game {
        Game::Checkpoint if !book.save.told.contains("checkpoint") => Some("how.checkpoint"),
        Game::HighTide if !book.save.told.contains("tide") => Some("how.tide"),
        _ => None,
    }
}

/// With the first task of its kind, as soon as all of it is there.
fn first(
    mut commands: Commands,
    running: Res<Running>,
    mut book: ResMut<Book>,
    args: Res<Args>,
    fonts: Res<Fonts>,
    here: Res<crate::stage::Here>,
    all: Query<(Entity, &How)>,
    mut done: Local<Option<(usize, Exercise, bool)>>,
) {
    // In a talk one thing can be said with the bubble, and another one when there is something to choose.
    let talks = running.exercise == Exercise::Talk;
    let now = (running.at, running.exercise, talks && running.is_open());
    if running.exercise == Exercise::None || !running.began {
        *done = None;
        return;
    }
    // A talk asks for something once somebody has spoken.
    let soon = if running.exercise == Exercise::Echo { 0.6 } else { running.comes - 0.4 };
    let speaks = talks && running.step == Step::Coming && running.clip.is_some();
    let ready = running.is_open() || running.step == Step::Coming && running.t > soon || speaks;
    // What there is to choose is more important than why nothing is heard, which has been read by then.
    let old = all.iter().find(|(_, h)| talks && h.why && running.is_open() && is_new(&book.save, Exercise::Talk));
    if !ready || *done == Some(now) || !all.is_empty() && old.is_none() {
        return;
    }
    *done = Some(now);
    if let Some((e, _)) = old {
        commands.entity(e).despawn();
        book.save.told.insert(SILENT.into());
    }
    let key = if speaks { unheard(&book, &running) } else { line(&book, &running, here.has_water(), args.long) };
    if let Some(key) = key {
        spawn(&mut commands, &fonts, &book, key, talks.then(|| running.screen()));
    }
}

fn show(
    _: On<ShowHow>,
    mut commands: Commands,
    running: Res<Running>,
    book: Res<Book>,
    fonts: Res<Fonts>,
    here: Res<crate::stage::Here>,
    all: Query<(), With<How>>,
) {
    let hears = running.question.as_ref().is_some_and(|q| q.hear.is_some());
    if let (true, Some(key)) = (all.is_empty(), own(&running, hears, here.has_water())) {
        let talk = (running.exercise == Exercise::Talk).then(|| running.screen());
        spawn(&mut commands, &fonts, &book, key, talk);
    }
}

/// How high a line of two rows is. In a talk on a short phone it is smaller.
pub fn high(screen: Vec2) -> f32 {
    if is_short(screen) { 50.0 } else { 64.0 }
}

fn is_short(screen: Vec2) -> bool {
    screen.x < screen.y && screen.y < 760.0
}

fn spawn(commands: &mut Commands, fonts: &Fonts, book: &Book, key: &str, talk: Option<Vec2>) {
    // Held sideways there is room for one row between a bubble and the choices.
    let (wide, size, edge) = match talk {
        Some(s) if is_low(s) => (520.0, 15.0, 7.0),
        Some(s) if is_short(s) => (300.0, 15.0, 7.0),
        _ => (300.0, 18.0, 10.0),
    };
    // On a short phone in two rows that are about as long.
    let text = tr(book, key);
    let text = if talk.is_some_and(is_short) { in_two(text) } else { text.into() };
    let why = matches!(key, "how.missing" | "how.silent");
    let node = Node {
        position_type: PositionType::Absolute,
        max_width: px(wide),
        padding: UiRect::axes(px(16), px(edge)),
        border_radius: BorderRadius::all(px(18)),
        ..default()
    };
    let look = (Moves::up(0.1), ui::unseen(), paper(INK), GlobalZIndex(3), Visibility::Hidden);
    commands
        .spawn((OfTask, How { why, ..default() }, Covers("how"), look, node))
        .with_child((label(ui::whole(&text), &fonts.bold, size, PAPER), TextLayout::justify(Justify::Center)));
}

/// Once something was right the line is not needed any more, nor is that kind of round new.
fn followed(on: On<Came>, running: Res<Running>, mut book: ResMut<Book>, mut all: Query<(&How, &mut Moves)>) {
    let known = !is_new(&book.save, running.exercise);
    let silent = running.play.as_ref().is_some_and(|p| p.silent) && !book.save.told.contains(SILENT);
    if matches!(on.outcome.mark, Mark::Wrong | Mark::Near) {
        // What the time is needs no right answer, and after a mistake it would lie over the word that was asked for.
        if known && !silent && running.left().is_some() && book.save.told.insert(TIME.into()) {
            all.iter_mut().for_each(|(_, mut m)| (m.leaving, m.t) = (true, 0.0));
        }
        return;
    }
    // What had no room at this step of a talk is still to be said.
    if running.exercise == Exercise::Talk && !all.is_empty() && all.iter().all(|(h, _)| h.at.is_none()) {
        all.iter_mut().for_each(|(_, mut m)| (m.leaving, m.t) = (true, 0.0));
        return;
    }
    // A talk is at its next step already, so what was shown counts.
    let why = running.exercise == Exercise::Talk && all.iter().any(|(h, _)| h.why);
    all.iter_mut().for_each(|(_, mut m)| (m.leaving, m.t) = (true, 0.0));
    let was_new = book.save.told.insert(name(running.exercise));
    let play = running.play.as_ref();
    if why && book.save.told.insert(SILENT.into()) {
        return;
    }
    if !was_new && play.is_some_and(|p| p.silent) && book.save.told.insert(SILENT.into()) {
        return;
    }
    if !was_new && running.left().is_some() && book.save.told.insert(TIME.into()) {
        return;
    }
    let game = play.map(|p| p.round().game);
    let round = match game {
        // Its own line comes after those of its exercises.
        Some(Game::Checkpoint) if !was_new => "checkpoint",
        Some(Game::HighTide) if !was_new => "tide",
        _ => return,
    };
    book.save.told.insert(round.into());
}

/// Looks for a place beside the head that covers nothing, and for another one when something comes there.
fn place(
    time: Res<Time>,
    running: Res<Running>,
    parts: Parts,
    mut all: Query<(&mut How, &mut Node, &mut Visibility, &ComputedNode, &Children)>,
    mut texts: Query<&mut TextFont>,
) {
    for (mut how, mut node, mut seen, size, words) in &mut all {
        let size = size.size() * size.inverse_scale_factor();
        let Some((others, screen)) = parts.all().filter(|_| size.x > 1.0) else { continue };
        let others: Vec<Part> = others.into_iter().filter(|p| p.what != "how").map(with_hat).collect();
        if !how.is_calm(&others, time.delta_secs()) {
            // Whoever moves behind it now would be covered until it has found another place.
            let faces: Vec<Part> = others.iter().filter(|p| p.what == "face").cloned().collect();
            let covers = how.at.is_none_or(|at| cost(&faces, Rect::from_corners(at, at + size)) > 0.0);
            if covers {
                how.at = None;
                seen.set_if_neq(Visibility::Hidden);
            }
            continue;
        }
        if how.at.is_some() {
            how.waits = 0.0;
        }
        // In a talk all of somebody is seen.
        let talks = running.exercise == Exercise::Talk;
        let long = if talks { LONG } else { COAT };
        let look = || best(&others, size, parts.inside(screen, EDGE), long);
        let coats: Vec<Rect> = others.iter().filter(|p| p.what == "face").map(|p| below(p.at, long)).collect();
        let wears = |own: Rect| coats.iter().any(|c| c.intersect(own).size().min_element() > 0.0);
        if let Some(at) = how.at {
            // Words fly by below it, and it does not make room for each of them. What can be pressed comes to stay.
            let own = Rect::from_corners(at, at + size);
            let passes = |p: &Part| matches!(p.what, "word" | "thing" | "face");
            let (flies, stays): (Vec<Part>, Vec<Part>) = others.iter().cloned().partition(passes);
            how.covers = if cost(&flies, own) > 0.0 { how.covers + time.delta_secs() } else { 0.0 };
            if how.covers < PASSES && cost(&stays, own) == 0.0 {
                // It leaves a coat once there is room, but it does not go from one to another.
                let at = Some(own).filter(|o| talks && wears(*o)).map(|_| look());
                let Some(at) = at.filter(|a| !wears(Rect::from_corners(*a, *a + size))) else { continue };
                how.at = Some(at);
                (node.left, node.top) = (px(at.x), px(at.y));
                continue;
            }
        }
        how.covers = 0.0;
        let at = look();
        let room = beside(&others, Rect::from_corners(at, at + size), parts.inside(screen, EDGE));
        if let Some(room) = room.filter(|_| is_low(screen) && !how.narrow) {
            // With the next picture it has its new size, and then it looks for its place.
            (how.narrow, how.at) = (true, None);
            narrow(&mut node, words.iter().next().and_then(|e| texts.get_mut(e).ok()), room);
            seen.set_if_neq(Visibility::Hidden);
            continue;
        }
        // The eye may still glide, and there is more room soon.
        if talks && how.at.is_none() && how.waits < GLIDES && wears(Rect::from_corners(at, at + size)) {
            continue;
        }
        // Held sideways a late step of a talk may leave no room, and then it waits for the next one.
        let own = Rect::from_corners(at, at + size);
        let says = |p: &&Part| matches!(p.what, "bubble" | "choice");
        if talks && is_low(screen) && others.iter().filter(says).any(|p| p.at.intersect(own).size().min_element() > 1.0)
        {
            how.at = None;
            seen.set_if_neq(Visibility::Hidden);
            continue;
        }
        // Where nothing is better it stays, or it would jump to and fro.
        if how.at != Some(at) {
            how.at = Some(at);
            (node.left, node.top) = (px(at.x), px(at.y));
        }
        seen.set_if_neq(Visibility::Inherited);
    }
}

/// How much room there is to the left of the sheet that lies under a line, if that is enough for one.
fn beside(others: &[Part], own: Rect, free: Rect) -> Option<f32> {
    let sheet = others.iter().find(|p| p.what == "sheet" && !p.at.inflate(7.0).intersect(own).is_empty())?;
    Some(sheet.at.min.x - 8.0 - free.min.x).filter(|room| *room >= LEAST)
}

/// So wide a line is at least.
const LEAST: f32 = 150.0;

/// More rows of smaller letters.
fn narrow(node: &mut Node, text: Option<Mut<TextFont>>, wide: f32) {
    (node.max_width, node.padding) = (px(wide), UiRect::axes(px(12), px(7)));
    if let Some(mut text) = text {
        text.font_size = FontSize::Px(15.0);
    }
}

/// A face with hair, hat and chin.
pub fn with_hat(part: Part) -> Part {
    if part.what != "face" {
        return part;
    }
    let (at, size) = (part.at, part.at.size());
    let min = at.min - Vec2::new(size.x * 0.35, size.y * 0.75);
    Part { at: Rect::from_corners(min, at.max + size * Vec2::new(0.35, 0.45)), ..part }
}

/// So long is what somebody wears, for the height of a face: as far as a table, and down to the feet.
const COAT: f32 = 0.9;
pub const LONG: f32 = 1.4;

/// What somebody wears, below the face with its hair and chin.
pub fn below(face: Rect, long: f32) -> Rect {
    let size = face.size();
    Rect::new(face.min.x, face.max.y, face.max.x, face.max.y + size.y * long)
}

/// How much of the others lies below a place.
pub fn cost(others: &[Part], own: Rect) -> f32 {
    others.iter().map(|p| p.at.intersect(own)).filter(|r| !r.is_empty()).map(|r| r.size().element_product()).sum()
}

/// So far from the edges of the screen it stays.
pub const EDGE: f32 = 12.0;

/// The place of a line of this size: on nothing, and as near to a face as it can be.
pub fn best(others: &[Part], size: Vec2, free: Rect, long: f32) -> Vec2 {
    const STEP: f32 = 10.0;
    let face = others
        .iter()
        .find(|p| p.what == "face")
        .map_or(free.min + free.size() * Vec2::new(0.5, 0.3), |p| p.at.center());
    let Vec2 { x: across, y: down } = free.size() - size;
    let spots = (0..=(down / STEP).max(0.0) as usize)
        .flat_map(|j| (0..=(across / STEP).max(0.0) as usize).map(move |i| Vec2::new(i as f32, j as f32)))
        .map(|k| free.min + k * STEP);
    let coats: Vec<Rect> = others.iter().filter(|p| p.what == "face").map(|p| below(p.at, long)).collect();
    let price = |at: &Vec2| {
        let own = Rect::from_corners(*at, *at + size);
        // It is better a little further away than on somebody's coat.
        let coats: f32 = coats.iter().map(|c| c.intersect(own).size().max(Vec2::ZERO).element_product()).sum();
        cost(others, own.inflate(7.0)) * 100.0 + coats * 0.04 + own.center().distance(face)
    };
    spots.min_by(|a, b| price(a).total_cmp(&price(b))).unwrap_or(free.min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::insets::Insets;
    use falatide_core::content::interface;

    #[test]
    fn its_systems_agree_about_what_they_change() {
        let mut world = World::new();
        IntoSystem::into_system(place).initialize(&mut world);
        IntoSystem::into_system(first).initialize(&mut world);
    }

    /// On a phone held sideways the hint has only what the sheet leaves, and the head is below it.
    #[test]
    fn a_line_has_room_beside_a_sheet() {
        let part = |what, at| Part { what, of: None, at };
        let free = Rect::new(12.0, 12.0, 599.0, 378.0);
        // As it is on a screen of 611 x 390.
        let others = [
            part("face", Rect::new(155.0, 150.0, 213.0, 208.0)),
            part("sheet", Rect::new(246.0, 10.0, 597.0, 375.0)),
            part("buttons", Rect::new(24.0, 285.0, 190.0, 380.0)),
        ];
        let others: Vec<Part> = others.into_iter().map(with_hat).collect();
        let at = best(&others, Vec2::new(300.0, 63.0), free, COAT);
        let room = beside(&others, Rect::from_corners(at, at + Vec2::new(300.0, 63.0)), free).unwrap();
        assert!((200.0..230.0).contains(&room), "{room}");
        for key in ["how.letter.read", "how.letter.hear", "how.missing", "how.silent", "how.checkpoint", "how.tide"] {
            for lang in falatide_core::Lang::ALL {
                let mut app = crate::laid::app(Vec2::new(611.0, 390.0), Insets::default());
                let mut node = Node { position_type: PositionType::Absolute, ..default() };
                narrow(&mut node, None, room);
                let text = interface(key, lang).unwrap();
                let font = app.world().resource::<Fonts>().bold.clone();
                let e = app.world_mut().spawn(node).with_child(label(ui::whole(text), &font, 15.0, PAPER)).id();
                (0..2).for_each(|_| app.update());
                let size = app.world().get::<ComputedNode>(e).unwrap();
                let size = size.size() * size.inverse_scale_factor();
                let at = best(&others, size, free, COAT);
                assert!(size.x > 60.0 && size.x <= room + 0.5, "{key} {lang:?}: {size}");
                assert_eq!(cost(&others, Rect::from_corners(at, at + size)), 0.0, "{key} {lang:?}: {size} at {at}");
            }
        }
    }

    #[test]
    fn every_exercise_has_its_line() {
        use Exercise::*;
        for exercise in [Catch, Take, Lookout, Counter, Causeway, Talk, Echo, Letter] {
            for (hears, water) in [(false, false), (false, true), (true, false), (true, true)] {
                let key = key(exercise, hears, water).unwrap();
                for lang in falatide_core::Lang::ALL {
                    let text = interface(key, lang).unwrap_or_default();
                    assert!((8..75).contains(&text.chars().count()), "{key} {lang:?}: {text}");
                }
            }
        }
    }

    #[test]
    fn a_line_waits_until_nobody_moves() {
        let face = |x: f32| {
            let at = Rect::from_center_half_size(Vec2::new(x, 200.0), Vec2::splat(40.0));
            [Part { what: "face", of: None, at }]
        };
        let mut how = How::default();
        // Somebody comes in from the side, 8 units in each picture.
        assert!((0..40).all(|i| !how.is_calm(&face(i as f32 * 8.0), 1.0 / 60.0)));
        assert!((0..11).all(|_| !how.is_calm(&face(320.0), 1.0 / 60.0)));
        assert!((0..3).any(|_| how.is_calm(&face(320.0), 1.0 / 60.0)));
        // Breathing is no moving.
        assert!((0..60).all(|i| how.is_calm(&face(320.0 + (i as f32 * 0.2).sin() * 2.0), 1.0 / 60.0)));
        // And nobody keeps it away for ever.
        assert!((0..120).any(|i| How::is_calm(&mut how, &face(i as f32 * 8.0), 1.0 / 60.0)));
    }

    #[test]
    fn a_line_keeps_off_coats_and_off_the_sentence_to_come() {
        // Two behind a table on an upright phone, as in the town hall.
        let screen = Vec2::new(390.0, 845.0);
        let part = |what, r: Rect| Part { what, of: None, at: r };
        let all = [
            part("face", Rect::new(20.0, 310.0, 130.0, 430.0)),
            part("face", Rect::new(140.0, 310.0, 250.0, 430.0)),
            part("bubble", Rect::new(75.0, 215.0, 340.0, 318.0)),
            part("way", Rect::new(60.0, 560.0, 330.0, 640.0)),
            part("word", Rect::new(20.0, 645.0, 370.0, 730.0)),
            part("buttons", Rect::new(91.0, 723.0, 299.0, 845.0)),
        ];
        let size = Vec2::new(300.0, 62.0);
        let at = best(&all, size, Insets::default().inside(screen, EDGE), COAT);
        let own = Rect::from_corners(at, at + size);
        assert_eq!(cost(&all, own), 0.0, "{own:?}");
        assert!(all[..2].iter().all(|f| below(f.at, COAT).intersect(own).is_empty()), "{own:?}");
    }

    #[test]
    fn a_line_covers_nothing_and_stays_near() {
        let screen = Vec2::new(392.0, 894.0);
        let part = |what, x: f32, y: f32, w: f32, h: f32| Part {
            what,
            of: None,
            at: Rect::from_corners(Vec2::new(x, y), Vec2::new(x + w, y + h)),
        };
        let all = [
            part("face", 90.0, 200.0, 80.0, 90.0),
            part("face", 240.0, 150.0, 80.0, 90.0),
            part("bubble", 120.0, 40.0, 260.0, 60.0),
            part("word", 40.0, 420.0, 300.0, 200.0),
            part("buttons", 92.0, 772.0, 208.0, 122.0),
        ];
        let size = Vec2::new(290.0, 62.0);
        let at = best(&all, size, Insets::default().inside(screen, EDGE), COAT);
        let own = Rect::from_corners(at, at + size);
        assert_eq!(cost(&all, own), 0.0, "{own:?}");
        assert!(own.center().distance(all[0].at.center()) < 200.0, "{own:?}");
    }
}
