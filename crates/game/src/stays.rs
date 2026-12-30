// SPDX-License-Identifier: Apache-2.0
//! What is won stays won: a player goes through the harbour and into the café, through the systems of the game itself
//! and picture by picture, and in no picture has a place less colour than in the one before. Only the models, the drawing
//! and the hands of the exercises are left out.

use crate::{
    args::Args,
    arrival::ArrivalPlugin,
    book::{Book, now},
    camera::Gaze,
    download,
    festival::FestivalPlugin,
    finale::FinalePlugin,
    frame::{Begin, Controls, Exercise, FramePlugin, Give, Goal, Running, Scene, Step, life},
    insets::Insets,
    letters::{self, Row},
    paint::{self, Colour},
    parts::PartsPlugin,
    person::Cast,
    stage::{self, Built, Here, PLACES, Trip, chapter},
    start::First,
    talk::{self, Spoken},
    things::Things,
    ui::{Fonts, Tap},
    voice::{Effect, Say, Unheard},
    wall::WallPlugin,
    warm::{Lifted, Paper, Ready, Shaders},
    way::{WayPlugin, opens_in},
};
use bevy::{
    ecs::schedule::{ScheduleLabel, SingleThreadedExecutor},
    gltf::Gltf,
    input::keyboard::Key,
    prelude::*,
    state::app::StatesPlugin,
    time::TimeUpdateStrategy,
    ui::UiScale,
    window::PrimaryWindow,
};
use falatide_core::{
    content::{Who, asked},
    path::{CHECKPOINT, Game},
    play::{Answer, Moment, Play, Said},
    progress::Save,
    rng::Rng,
    round::{Round, Task, pieces},
    store::Store,
};
use std::{collections::HashMap, path::PathBuf, time::Duration};

struct Player {
    app: App,
    dir: PathBuf,
    dice: Rng,
    /// Right answers in percent.
    skill: usize,
    /// The least that each place may show.
    seen: HashMap<&'static str, f32>,
    pieces: HashMap<&'static str, [f32; paint::WAVES]>,
    pictures: usize,
    /// How often the eye went to a piece, and whether it is there.
    looks: usize,
    looking: bool,
    /// Where the game was in the last pictures, to be told when something is wrong.
    what: String,
    /// Pictures in a row that go through the course.
    row: Row,
    asked: usize,
}

fn game(dir: &std::path::Path) -> App {
    game_at(dir, None)
}

/// The same with one page open from the start.
fn game_at(dir: &std::path::Path, page: Option<&str>) -> App {
    let mut app = App::new();
    let args = Args {
        from: Some(falatide_core::Lang::En),
        to: Some(falatide_core::Lang::Pt),
        save: dir.to_str().map(String::from),
        page: page.map(String::from),
        ..default()
    };
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    app.init_asset::<Image>().init_asset::<Font>().init_asset::<Mesh>().init_asset::<Gltf>();
    app.insert_resource(Book::open(&args)).insert_resource(args);
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<Key>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Touches>()
        .init_resource::<UiScale>()
        .init_resource::<Insets>()
        .init_resource::<Gaze>()
        .init_resource::<Things>()
        .init_resource::<Shaders>()
        .init_resource::<First>()
        .init_resource::<download::Voices>()
        .add_message::<Effect>()
        .add_message::<Say>()
        .add_message::<Unheard>()
        .insert_resource(Cast::of_nobody())
        .insert_resource(Paper(std::array::from_fn(|_| default())))
        .insert_resource(Fonts { bold: default(), text: default() });
    app.world_mut().spawn((Window::default(), PrimaryWindow));
    app.add_plugins((FramePlugin, ArrivalPlugin, WayPlugin, FestivalPlugin, FinalePlugin));
    app.add_plugins((WallPlugin, PartsPlugin));
    paint::without_card(&mut app);
    stage::without_models(&mut app);
    app.insert_resource(Built);
    app.insert_resource(Ready);
    app.insert_resource(Lifted);
    // One thread, so that it can be counted who asks for the course.
    for label in [
        First.intern(),
        PreUpdate.intern(),
        StateTransition.intern(),
        Update.intern(),
        PostUpdate.intern(),
        Last.intern(),
    ] {
        app.edit_schedule(label, |s| _ = s.set_executor(SingleThreadedExecutor::new()));
    }
    app.add_systems(Last, letters::sizes);
    app
}

impl Player {
    fn new(name: &str, skill: usize) -> Player {
        let dir = std::env::temp_dir().join(format!("falatide-stays-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let app = game(&dir);
        Player {
            app,
            dir,
            dice: Rng::new(5),
            skill,
            seen: HashMap::new(),
            pieces: HashMap::new(),
            pictures: 0,
            looks: 0,
            looking: false,
            what: String::new(),
            row: Row::default(),
            asked: 0,
        }
    }

    fn get<R: Resource>(&self) -> &R {
        self.app.world().resource::<R>()
    }

    fn save(&self) -> &Save {
        &self.get::<Book>().save
    }

    fn scene(&self) -> Scene {
        *self.get::<State<Scene>>().get()
    }

    /// One picture, and a strict look at it.
    fn picture(&mut self) {
        let before = asked::count_here().0;
        self.app.update();
        self.pictures += 1;
        // The test asks as well, between two pictures.
        let (after, who) = asked::count_here();
        self.asked += after - before;
        assert!(
            !self.row.is_too_long(self.asked, 8),
            "the course is searched in every picture: {who:?}, {}",
            self.what
        );
        self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        self.app.world_mut().resource_mut::<ButtonInput<Key>>().reset_all();
        let (place, scene) = (self.get::<Here>().place, self.scene());
        let looking = scene == Scene::Round && self.get::<Running>().step == Step::Look;
        self.looks += usize::from(looking && !self.looking);
        self.looking = looking;
        if looking && self.get::<Running>().t > 0.5 {
            let mut all = self.app.world_mut().query::<&Controls>();
            assert!(all.iter(self.app.world()).all(|c| c.0 == 1.0), "the buttons lie over a look at a piece");
        }
        let share = self.get::<Colour>().share();
        if self.get::<Colour>().is_before_the_tide() {
            // The one exception: nothing has been won yet.
            assert!(self.save().journey().is_none_or(|j| j.stages.is_empty() && j.parts.is_empty()));
            return;
        }
        let least = self.seen.get(place).copied().unwrap_or(0.0);
        assert!(
            share >= least - 1e-5,
            "picture {}: {place} falls from {least} to {share}, {scene:?} {}",
            self.pictures,
            self.what
        );
        self.seen.insert(place, share);
        // Nor does any single piece.
        let pieces = self.get::<Colour>().shares();
        let old = self.pieces.insert(place, pieces).unwrap_or_default();
        for (n, (old, new)) in old.iter().zip(pieces).enumerate() {
            assert!(new >= old - 1e-5, "picture {}: piece {n} of {place} falls from {old} to {new}", self.pictures);
        }
        // A stage is played where its piece is.
        let at = self.get::<Running>().play.as_ref().and_then(|p| p.round().at);
        if let (Scene::Round, false, Some((id, _))) = (scene, self.get::<Trip>().busy(), at) {
            assert_eq!(place, PLACES[chapter(id)], "{id}");
        }
        // Nothing is lent: no more than what is won.
        let most = life(self.save(), place);
        assert!(
            share <= self.get::<Colour>().shown_for(most) + 1e-4,
            "{place} shows {share} and has won {most}, {scene:?}"
        );
    }

    fn press(&mut self, key: KeyCode) {
        self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
    }

    /// The right answer, or one that is not, for whatever is asked.
    fn answer(&mut self) {
        let good = self.dice.below(100) < self.skill;
        let world = self.app.world_mut();
        let mut running = world.resource_mut::<Running>();
        let Some(play) = running.play.as_mut() else { return };
        let to = play.direction().to();
        let talk = match play.now() {
            Moment::Talk(ask) => Some(ask.choices.len()),
            _ => None,
        };
        if let Some(count) = talk {
            if count == 0 {
                // The ending has been read.
                play.next(5.0);
                (running.step, running.t, running.stays) = (Step::Told, 1.0, 0.0);
                return;
            }
            let n = self.dice.below(count);
            world.trigger(Give(Answer::Choose(n)));
            let mut running = world.resource_mut::<Running>();
            running.stays = 0.5;
            return;
        }
        let Moment::Task(ask) = play.now() else { return };
        let task = ask.task.clone();
        let choose = |right: usize, count: usize| Answer::Choose(if good { right } else { (right + 1) % count.max(1) });
        let answer = match &task {
            Task::Pick { options, right, .. } | Task::Odd { options, right } => choose(*right, options.len()),
            Task::Notice { options, right, .. } => choose(*right, options.len()),
            Task::Find { word, among } => choose(among.iter().position(|w| w.id == word.id).unwrap(), among.len()),
            Task::Build { line, pieces: all } => {
                play.laid().to_vec().into_iter().for_each(|p| _ = play.lift(p));
                let right = pieces(line.text().get(to));
                for piece in right.iter().take(if good { usize::MAX } else { 1 }) {
                    let at = (0..all.len()).find(|i| all[*i] == *piece && !play.laid().contains(i));
                    play.lay(at.unwrap());
                }
                Answer::Ready
            }
            Task::Serve { order, shelf } => {
                for item in order.items.iter().take(if good { usize::MAX } else { 0 }) {
                    let thing = shelf.iter().position(|w| w.id == item.word).unwrap();
                    while play.tray().get(&thing).copied().unwrap_or(0) < item.count && play.put(thing) {}
                }
                Answer::Ready
            }
            Task::Write { word } if good => Answer::Type(word.text().get(to).into()),
            Task::Fill { answers, .. } if good => Answer::Type(answers[0].clone()),
            Task::Reply { options, right, .. } => choose(*right, options.len()),
            Task::Sentence { line } if good => Answer::Type(line.text().get(to).into()),
            Task::Write { .. } | Task::Fill { .. } | Task::Sentence { .. } => Answer::Type("zzz".into()),
            Task::Say { .. } => Answer::Said(if good { Said::Good } else { Said::Close }),
        };
        world.trigger(Give(answer));
    }

    /// Goes on in the round that is open until it is over or so many answers were given. True at its end.
    fn round(&mut self, most: usize) -> bool {
        let mut answers = 0;
        for n in 0..6_000 {
            if self.scene() == Scene::Festival {
                return true;
            }
            let r = self.get::<Running>();
            let what = format!("{:?} {:?} {:?}", r.play.as_ref().and_then(|p| p.round().at), r.exercise, r.step);
            let (open, tip, waits) = (
                r.is_open() && r.exercise != Exercise::None && r.t > 0.2,
                matches!(r.step, Step::Tip | Step::Pause),
                r.exercise == Exercise::None && n % 9 == 0,
            );
            self.what = what;
            if self.scene() == Scene::Round && open {
                if answers == most {
                    return false;
                }
                answers += 1;
                self.answer();
            } else if tip || waits {
                self.press(KeyCode::Enter);
            }
            self.picture();
        }
        panic!("a round without an end: {}", self.what);
    }

    /// Presses the large button until a round begins, and says which.
    fn on(&mut self) -> Goal {
        for n in 0..4000 {
            if self.scene() == Scene::Round && self.get::<Running>().play.is_some() && !self.get::<Trip>().busy() {
                return Goal::of(self.get::<Running>().play.as_ref().map(Play::round).unwrap());
            }
            if n % 12 == 11 && self.scene() != Scene::Round {
                self.press(KeyCode::Enter);
            }
            self.picture();
        }
        panic!("the large button leads nowhere from {:?}", self.scene());
    }

    fn begin(&mut self, goal: Goal) {
        self.app.world_mut().trigger(Begin(goal));
        for _ in 0..200 {
            self.picture();
            if self.scene() == Scene::Round && !self.get::<Trip>().busy() {
                return;
            }
        }
        panic!("{goal:?} does not begin");
    }

    /// How many bubbles of somebody who speaks there are.
    fn said(&mut self) -> usize {
        self.app.world_mut().query::<&Spoken>().iter(self.app.world()).count()
    }

    fn rest(&mut self, pictures: usize) {
        (0..pictures).for_each(|_| self.picture());
    }

    /// The game is closed without a word and started again from what is on the disk.
    fn restart(&mut self) {
        self.get::<Book>().finish();
        let before = self.save().clone();
        self.app = game(&self.dir);
        let (Some(old), Some(new)) = (before.journey(), self.save().journey()) else { return };
        assert_eq!((&old.stages, &old.passed), (&new.stages, &new.passed));
        for (unit, parts) in &old.parts {
            for (stage, part) in parts.iter().enumerate() {
                assert!((new.painted(unit, stage) - old.painted(unit, stage)).abs() < 1e-5, "{unit} {stage}: {part}");
            }
        }
        self.what = "after a restart".into();
        // The first thing that is seen is the place of what comes next, as it was.
        self.rest(12);
        assert_eq!(self.get::<Here>().place, opens_in(self.get::<Book>()));
        self.app.world_mut().resource_mut::<Running>().play = None;
    }

    /// Presses the button with these words.
    fn tap(&mut self, words: &str) {
        let world = self.app.world_mut();
        let texts: Vec<Entity> =
            world.query::<(&Text, &ChildOf)>().iter(world).filter(|t| t.0.0 == words).map(|t| t.1.parent()).collect();
        let button = texts.into_iter().find(|e| world.get::<Tap>(*e).is_some());
        let button = button.unwrap_or_else(|| panic!("there is no button {words:?}"));
        world.get_mut::<Tap>(button).unwrap().hit = true;
        self.picture();
        if let Some(mut tap) = self.app.world_mut().get_mut::<Tap>(button) {
            tap.hit = false;
        }
        self.rest(2);
    }

    fn escape(&mut self) {
        self.app.world_mut().resource_mut::<ButtonInput<Key>>().press(Key::Escape);
        self.what = "after leaving".into();
        self.rest(20);
        assert_eq!(self.scene(), Scene::Way);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Two presses of the large button, however close to each other, are one round that begins. While the trip to the place
/// lasts, the second one is not heard. Just after it a round is begun once more, in the scene that has been entered already.
#[test]
fn a_round_that_is_begun_twice_begins() {
    for after in 0..4 {
        let mut p = Player::new(&format!("twice{after}"), 90 + after);
        p.rest(40);
        let goal = p.on();
        p.escape();
        p.app.world_mut().trigger(Begin(goal));
        while p.get::<Trip>().busy() {
            p.picture();
        }
        p.rest(after);
        p.app.world_mut().trigger(Begin(goal));
        p.what = format!("{after} pictures after the first");
        assert!(!p.round(2));
    }
}

#[test]
fn over_a_whole_place_no_picture_has_less_colour_than_the_one_before() {
    let mut p = Player::new("whole", 80);
    p.rest(40);
    let mut starts = vec![];
    let mut stages = 0;
    for n in 0..80 {
        let goal = p.on();
        let Goal::Stage(id, stage) = goal else {
            assert_eq!(goal, Goal::Tide);
            assert!(p.round(usize::MAX));
            p.rest(30);
            continue;
        };
        if id == "u04" && stage == 2 {
            break;
        }
        let at = p.save().journey().map_or(0.0, |j| j.painted(id, stage));
        if at == 0.0 {
            starts.push(life(p.save(), "harbour"));
        }
        // Now and then somebody leaves in the middle, by the button or by closing the game.
        if n % 4 == 1 && !p.round(4) {
            let part = p.save().journey().map_or(0.0, |j| j.painted(id, stage));
            assert!(part > at || p.skill < 100, "{id} {stage}: {at} {part}");
            if n % 8 == 1 {
                p.escape()
            } else {
                p.restart()
            }
            let kept = p.save().journey().map_or(0.0, |j| j.painted(id, stage));
            assert!((kept - part).abs() < 1e-5, "what was painted is kept: {part} {kept}");
            continue;
        }
        assert!(p.round(usize::MAX));
        p.rest(30);
        let done = p.save().journey().unwrap().finished(id, stage);
        assert!(done || stage == CHECKPOINT, "{id} {stage}");
        stages += usize::from(done);
        // The place is whole only when its last stage is done.
        let whole = p.save().journey().is_some_and(|j| ["u01", "u02", "u03"].iter().all(|u| j.passed.contains_key(*u)));
        assert_eq!(life(p.save(), "harbour") >= 1.0, whole, "{id} {stage}");
        if n % 7 == 3 {
            p.restart();
        }
    }
    assert!(stages >= 25, "{stages}");
    assert_eq!(life(p.save(), "harbour"), 1.0);
    assert!(
        starts.windows(2).take(23).all(|w| w[1] > w[0]),
        "each stage begins in more colour than the one before: {starts:?}"
    );
    assert!(p.seen["cafe"] >= 2.0 / 24.0, "the café has begun: {:?}", p.seen);
    // Playing something again, and old words, change nothing.
    let before = p.save().journey().unwrap().clone();
    for goal in [Goal::Stage("u01", 0), Goal::Tide, Goal::Stage("u02", 4)] {
        p.begin(goal);
        assert!(p.round(usize::MAX), "{goal:?}");
        p.rest(30);
    }
    let after = p.save().journey().unwrap();
    assert_eq!((&after.stages, &after.parts), (&before.stages, &before.parts));
    println!("{} pictures", p.pictures);
}

/// The file with the voices is gone in the middle of a question: it is read, and can be answered.
#[test]
fn what_cannot_be_played_is_read() {
    let mut p = Player::new("unheard", 100);
    p.rest(40);
    p.on();
    let mut read = 0;
    for _ in 0..12 {
        let q = p.get::<Running>().question.clone();
        let heard = q.as_ref().filter(|q| q.read.is_none()).and_then(|q| q.hear.clone());
        if let (Some(id), Step::Open) = (heard, p.get::<Running>().step) {
            p.app.world_mut().write_message(Unheard("another".into()));
            p.picture();
            assert_eq!(p.get::<Running>().question.as_ref().unwrap().hear.as_ref(), Some(&id));
            p.app.world_mut().write_message(Unheard(id));
            p.picture();
            let r = p.get::<Running>();
            let q = r.question.as_ref().unwrap();
            assert!(q.hear.is_none() && q.read.as_ref().is_some_and(|t| !t.is_empty()), "{q:?}");
            assert!(r.t < 0.6, "the time begins again");
            read += 1;
        }
        if p.round(1) {
            break;
        }
    }
    // Without voices in the program everything is read from the start.
    assert!(read > 0 || !falatide_core::voice::pack(falatide_core::Lang::Pt).is_some_and(|v| v.has("hello")));
}

/// The rest of the voices is offered after the result has been read, and not on it. The way comes after the answer.
#[test]
fn the_voices_have_a_card_of_their_own() {
    let mut p = Player::new("voices", 100);
    p.rest(40);
    p.on();
    assert!(p.round(usize::MAX));
    p.rest(20);
    p.app.world_mut().spawn(crate::festival::AsksNext);
    p.press(KeyCode::Enter);
    p.rest(8);
    let left = p.app.world_mut().query::<&crate::festival::AsksNext>().iter(p.app.world()).count();
    assert_eq!((p.scene(), left), (Scene::Festival, 0), "the question comes first");
    p.press(KeyCode::Enter);
    p.rest(8);
    assert_eq!(p.scene(), Scene::Way);
}

#[test]
fn a_failed_test_keeps_what_it_painted_and_a_passed_one_paints_all_of_its_unit() {
    let mut p = Player::new("test", 55);
    p.rest(40);
    p.begin(Goal::Stage("u01", CHECKPOINT));
    assert!(p.round(usize::MAX));
    p.rest(30);
    let j = p.save().journey().unwrap();
    assert!(!j.passed.contains_key("u01"), "this one had to fail");
    let part = j.painted("u01", CHECKPOINT);
    assert!((0.2..=0.9).contains(&part), "{part}");
    let failed = life(p.save(), "harbour");
    p.restart();
    p.skill = 100;
    p.begin(Goal::Stage("u01", CHECKPOINT));
    assert!(p.round(usize::MAX));
    p.rest(30);
    let j = p.save().journey().unwrap();
    assert!(j.passed.contains_key("u01"));
    assert!(life(p.save(), "harbour") > failed && life(p.save(), "harbour") < 1.0);
}

#[test]
fn every_right_answer_paints_a_step_and_a_mistake_takes_none() {
    let mut p = Player::new("steps", 100);
    p.rest(40);
    let mut before = 0.0;
    p.begin(Goal::Stage("u01", 0));
    let mut steps = vec![];
    while !p.round(1) {
        let now = p.save().journey().map_or(0.0, |j| j.painted("u01", 0));
        steps.push(now - before);
        before = now;
        // Every second one is wrong.
        p.skill = if p.skill == 100 { 0 } else { 100 };
    }
    assert!(steps.iter().all(|s| *s >= 0.0) && steps.iter().filter(|s| **s > 0.01).count() > 4, "{steps:?}");
    assert_eq!(p.save().journey().unwrap().painted("u01", 0), 1.0);
}

#[test]
fn an_old_save_shows_what_it_always_showed() {
    let dir = std::env::temp_dir().join(format!("falatide-stays-old-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // Three stages done, and nothing known of parts.
    let old = r#"{"writes":9,"started":true,"settings":{"from":"en","to":"pt"},"journeys":{"en-pt":{"stages":{"u01":7}}},"xp":300}"#;
    let mut save: Save = serde_json::from_str(old).unwrap();
    assert!(save.journey().unwrap().parts.is_empty());
    // It keeps what the circle showed, and wins the rest.
    crate::given::settle(&mut save);
    let third = life(&save, "harbour");
    save.journey_mut().given = None;
    assert!((5.0 / 24.0..12.0 / 24.0).contains(&third), "{third}");
    Store::at(&dir).save(&mut save).unwrap();
    let mut p = Player {
        app: game(&dir),
        dir,
        dice: Rng::new(1),
        skill: 100,
        seen: HashMap::new(),
        pieces: HashMap::new(),
        pictures: 0,
        looks: 0,
        looking: false,
        what: String::new(),
        row: Row::default(),
        asked: 0,
    };
    p.rest(30);
    assert!((p.seen["harbour"] - p.get::<Colour>().shown_for(third)).abs() < 1e-3, "{:?}", p.seen);
    // The water, the crab, the bakery, the hut, the plants and the signs. The boat keeps what the circle shows.
    assert_eq!(p.pieces["harbour"][1..8], [1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0]);
    assert_eq!((p.save().xp, p.on()), (300, Goal::Stage("u01", 3)));
    let _ = now();
}

/// Where no round can show the piece, the eye goes there once, at the half, and not where the round shows it already. The window
/// of the tests is a wide one.
#[test]
fn the_eye_goes_to_a_piece_that_no_round_shows() {
    for (stage, most) in [(0, 0), (6, 1)] {
        let mut p = Player::new(&format!("looks-{stage}"), 100);
        while p.get::<Colour>().is_before_the_tide() || p.pictures < 9 {
            p.picture();
        }
        (0..stage).for_each(|s| _ = p.app.world_mut().resource_mut::<Book>().save.journey_mut().finish("u01", s));
        assert_eq!(p.on(), Goal::Stage("u01", stage));
        assert!(p.round(usize::MAX));
        assert_eq!(p.looks, most, "stage {}", stage + 1);
        p.rest(20);
        assert_eq!(p.get::<Colour>().shares()[stage + 1], 1.0);
    }
}

/// Somebody turns the phone while a line is said: it is said once more, and never stands there twice. While the picture of
/// an ending is there nothing begins anew.
#[test]
fn nothing_that_was_said_stays_when_the_window_turns() {
    let mut p = Player::new("turns", 100);
    // The task is open and waits for its first answer.
    assert!(!p.round(0));
    let speaks = |p: &mut Player| {
        let world = p.app.world_mut();
        let (fonts, book) = (Fonts { bold: default(), text: default() }, world.resource::<Book>());
        let (mut queue, save) = (bevy::ecs::world::CommandQueue::default(), &book.save.settings);
        assert_ne!(save.from, save.to);
        let mut commands = Commands::new(&mut queue, world);
        talk::speak(&mut commands, &fonts, book, (Who::Lia, false), ("Olá!", "Hello!"), false, talk::LINE);
        queue.apply(world);
        p.said()
    };
    let turn = |p: &mut Player, wide: f32, high: f32| {
        let mut all = p.app.world_mut().query::<&mut Window>();
        all.single_mut(p.app.world_mut()).unwrap().resolution.set(wide, high);
        p.rest(3);
    };
    assert_eq!(speaks(&mut p), 1);
    p.rest(3);
    assert_eq!(p.said(), 1, "it stays as long as nobody turns anything");
    turn(&mut p, 500.0, 1000.0);
    assert_eq!(p.said(), 0);
    assert!(!p.round(0));
    p.app.world_mut().resource_mut::<Running>().pictured = true;
    assert_eq!(speaks(&mut p), 1);
    turn(&mut p, 1000.0, 500.0);
    assert_eq!((p.said(), p.get::<Running>().is_open(), p.get::<Running>().shape), (1, true, 2.0));
}

/// What is done of an exam is kept in a break, also when the game is closed in it. At its end there is a badge, which is set
/// into the wall once, and who fails gets none.
#[test]
fn the_exam_waits_in_a_break_and_gives_its_badge_once() {
    for (name, skill) in [("exam", 100), ("exam-again", 0)] {
        let mut p = Player::new(name, skill);
        p.rest(40);
        p.begin(Goal::Exam);
        assert!(!p.round(14), "it has more than one part");
        let at = p.get::<Running>().at;
        assert_eq!(at, 14);
        p.escape();
        let left = |p: &Player| p.save().open_exam(falatide_core::Direction::DEFAULT).map(|e| e.progress().0);
        assert_eq!(left(&p), Some(at));
        p.restart();
        assert_eq!(left(&p), Some(at), "it was on the disk");
        // Another round in between takes nothing from it.
        p.begin(Goal::Stage("u01", 0));
        p.round(2);
        p.escape();
        assert_eq!(left(&p), Some(at), "it waits as long as it takes");
        p.begin(Goal::Exam);
        // How large its parts are depends on the voices that are there.
        let count = |task: usize| {
            let round = p.get::<Running>().play.as_ref().unwrap().round();
            let (_, at, all) = crate::parts::place(round, task).unwrap();
            format!(" {at} / {all}")
        };
        let (count, first) = (count(at), count(0));
        assert_ne!(count, first);
        let world = p.app.world_mut();
        let says = world.query::<&Text>().iter(world).any(|t| t.0.ends_with(&count));
        assert!(says, "it says {count} from the start");
        p.rest(8);
        assert_eq!(p.get::<Running>().at, at, "it goes on where it was");
        assert!(p.round(usize::MAX));
        assert_eq!(left(&p), None);
        let passed = skill == 100;
        assert_eq!(p.save().badges_won().len(), usize::from(passed));
        p.rest(20);
        p.press(KeyCode::Enter);
        p.rest(8);
        assert_eq!(p.scene(), if passed { Scene::Wall } else { Scene::Way });
        if passed {
            p.rest(40);
            p.press(KeyCode::Enter);
            p.rest(8);
            assert_eq!((p.scene(), p.save().badge_to_show()), (Scene::Way, None));
        }
    }
}

/// Whoever asks for a new exam while one waits loses it only when the new one begins, and not by looking, by going back or
/// by pressing the large button.
#[test]
fn an_exam_that_waits_is_lost_only_when_a_new_one_begins() {
    use falatide_core::{Direction, Lang, content::interface};
    for direction in [Direction::DEFAULT, Direction::new(Lang::Pt, Lang::Br).unwrap()] {
        let mut p = Player::new(&format!("anew-{}", direction.key()), 100);
        p.rest(40);
        {
            let mut book = p.app.world_mut().resource_mut::<Book>();
            (book.save.settings.from, book.save.settings.to) = (direction.from(), direction.to());
        }
        p.begin(Goal::Exam);
        assert!(!p.round(5), "{}", direction.key());
        p.escape();
        let left = |p: &Player| p.save().open_exam(direction).map(|e| e.progress().0);
        assert_eq!(left(&p), Some(5));
        let ask = |p: &mut Player| {
            crate::way::ask_for_a_new_exam(p.app.world_mut());
            p.rest(8);
            let text = interface("exam.ask.anew", direction.from()).unwrap();
            let there = p.app.world_mut().query::<&Text>().iter(p.app.world()).any(|t| t.0 == text);
            assert!(there, "it says what is lost");
        };
        ask(&mut p);
        assert_eq!(left(&p), Some(5), "nothing is lost by looking");
        p.tap(interface("back", direction.from()).unwrap());
        assert_eq!((p.scene(), left(&p)), (Scene::Way, Some(5)));
        // The large button, and Enter with it, leads back as well.
        ask(&mut p);
        p.press(KeyCode::Enter);
        p.rest(2);
        assert_eq!((p.scene(), left(&p)), (Scene::Way, Some(5)));
        // One more press goes on with it.
        p.begin(Goal::Exam);
        p.rest(8);
        assert_eq!(p.get::<Running>().at, 5);
        p.escape();
        ask(&mut p);
        p.tap(interface("exam.anew", direction.from()).unwrap());
        for _ in 0..80 {
            if p.scene() == Scene::Round && !p.get::<Trip>().busy() {
                break;
            }
            p.picture();
        }
        p.rest(8);
        assert_eq!((p.scene(), left(&p)), (Scene::Round, Some(0)), "the new one is there");
        p.escape();
        p.restart();
        assert_eq!(left(&p), Some(0));
    }
}

/// Every button of every page that has to do with the exam and the badges does something when it is pressed. A page that
/// goes away by itself, as for a player without hands, would hide that.
#[test]
fn every_button_of_the_new_pages_does_something() {
    /// All that can be read, and what is chosen.
    fn seen(p: &mut Player) -> String {
        let settings = format!("{:?} {:?}", p.scene(), p.save().settings);
        let world = p.app.world_mut();
        let all: Vec<String> = world.query::<&Text>().iter(world).map(|t| t.0.clone()).collect();
        settings + &all.join("|")
    }
    /// The words on each button, and nothing for one with a picture.
    fn buttons(p: &mut Player) -> Vec<(Entity, String)> {
        let world = p.app.world_mut();
        let texts: HashMap<Entity, String> =
            world.query::<(&Text, &ChildOf)>().iter(world).map(|(t, c)| (c.parent(), t.0.clone())).collect();
        let mut all = world.query_filtered::<Entity, With<Tap>>();
        all.iter(world).map(|e| (e, texts.get(&e).cloned().unwrap_or_default())).collect()
    }
    // What is chosen already stays so.
    let chosen = ["A1", "20"];
    let mut count = 0;
    for page in ["wall", "badge", "sheet", "pause", "exam", "lines", "plan"] {
        let open = |n: usize| {
            let mut p = Player::new(&format!("buttons-{page}-{n}"), 100);
            p.app = game_at(&p.dir, Some(page));
            p.rest(44);
            p
        };
        let all = buttons(&mut open(0)).len();
        assert!(all > 0, "{page} has no button");
        for n in 0..all {
            let mut p = open(n + 1);
            let before = seen(&mut p);
            let (button, words) = buttons(&mut p)[n].clone();
            p.app.world_mut().get_mut::<Tap>(button).unwrap().hit = true;
            p.picture();
            if let Some(mut tap) = p.app.world_mut().get_mut::<Tap>(button) {
                tap.hit = false;
            }
            p.rest(6);
            assert!(seen(&mut p) != before || chosen.contains(&words.as_str()), "{page}: {words:?} does nothing");
            count += 1;
        }
    }
    assert!(count > 20, "{count}");
}

/// Somebody who has played before is in an exam, and its first task waits with its clock. It has sentences to lay only, for what
/// is asked by ear depends on the voices that are there.
fn at_a_clock(name: &str) -> Player {
    let mut p = Player::new(name, 100);
    p.rest(40);
    // Nothing hurries in the very first round, nor where it was not read yet how an exercise goes.
    p.begin(Goal::Stage("u01", 0));
    assert!(p.round(usize::MAX));
    p.rest(20);
    let direction = falatide_core::Direction::DEFAULT;
    let all = crate::laid::exam(direction).1.into_iter();
    let tasks: Vec<Task> = all.filter(|t| matches!(t, Task::Build { .. })).take(4).collect();
    assert_eq!(tasks.len(), 4);
    let can = vec!["I2"; tasks.len()];
    let round = Round { game: Game::Exam, at: None, meet: Vec::new(), tasks, talk: None, can };
    let mut book = p.app.world_mut().resource_mut::<Book>();
    book.save.told.insert("causeway".into());
    let play = Play::new(round, direction, &book.save.settings);
    book.save.keep_open(&play);
    p.begin(Goal::Exam);
    for _ in 0..200 {
        let r = p.get::<Running>();
        if r.is_open() && r.left().is_some() {
            return p;
        }
        assert!(!r.is_open(), "a sentence without a clock");
        if r.step == Step::Pause {
            p.press(KeyCode::Enter);
        }
        p.picture();
    }
    panic!("{:?} {:?}", p.get::<Running>().step, p.get::<Running>().question.is_some());
}

/// Whoever puts the phone down in an exam loses nothing. The task stays, without a word about its answer, and the clock stands
/// still. It goes again for who presses something, leaves and comes back, or starts the game again.
#[test]
fn who_walks_away_from_an_exam_loses_nothing() {
    let clock = |p: &Player| p.get::<Running>().question.as_ref().and_then(|q| q.seconds);
    let alone = |p: &Player| p.get::<Running>().play.as_ref().is_some_and(Play::is_left_alone);
    let done = |p: &Player| p.get::<Running>().play.as_ref().map_or(0, |p| p.results().len());
    let click = |p: &mut Player| {
        p.app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        p.picture();
        p.app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset_all();
    };
    let mut p = at_a_clock("walks-away");
    let (at, before) = (p.get::<Running>().at, done(&p));
    // A quarter of an hour.
    let nobody = |p: &mut Player| {
        p.rest(3_600);
        assert!(alone(p) && p.get::<Running>().is_open() && clock(p).is_none());
        assert_eq!((p.get::<Running>().at, done(p)), (at, before));
    };
    nobody(&mut p);
    p.escape();
    p.begin(Goal::Exam);
    assert!(!alone(&p));
    nobody(&mut p);
    p.restart();
    p.begin(Goal::Exam);
    assert!(!alone(&p));
    nobody(&mut p);
    // A press that answers nothing is enough, and gives all of the time.
    click(&mut p);
    assert!(!alone(&p) && clock(&p).is_some());
    assert!(p.get::<Running>().t < 0.5 && p.get::<Running>().at == at);
    // From now on it counts: one task is lost, and the next one waits.
    p.rest(3_600);
    assert!(alone(&p) || clock(&p).is_none());
    assert_eq!(done(&p), before + 1);
}

/// The press that answers a task is none for the task after it.
#[test]
fn an_answer_does_not_touch_the_next_task() {
    let mut p = at_a_clock("next-task");
    let before = p.get::<Running>().play.as_ref().unwrap().results().len();
    p.answer();
    p.press(KeyCode::KeyA);
    p.picture();
    p.rest(3_600);
    let play = p.get::<Running>().play.as_ref().unwrap();
    assert_eq!(play.results().len(), before + 1, "the next one still waits");
}

/// Out of a round with the arrow and into it again: it goes on where it was. The test of a unit waits also when something else
/// is played in between, or the game is closed.
#[test]
fn a_round_goes_on_after_the_arrow() {
    let mut p = Player::new("arrow", 100);
    p.rest(40);
    let at = |p: &Player| p.get::<Running>().play.as_ref().unwrap().results().len();
    let (stage, test) = (Goal::Stage("u01", 1), Goal::Stage("u02", CHECKPOINT));
    p.begin(stage);
    p.round(3);
    let done = at(&p);
    assert!(done > 0);
    p.escape();
    p.begin(stage);
    assert_eq!(at(&p), done);
    p.escape();
    p.begin(test);
    p.round(4);
    let tested = at(&p);
    assert!(tested > 0);
    p.escape();
    p.begin(stage);
    assert_eq!(at(&p), done, "a test takes the place of no other round");
    assert!(p.round(usize::MAX));
    p.rest(20);
    p.restart();
    p.begin(test);
    assert_eq!(at(&p), tested);
    assert!(p.round(usize::MAX));
    let open = p.save().open_test(falatide_core::Direction::DEFAULT, "u02");
    assert!(open.is_none() && p.save().round.is_none());
}
