// SPDX-License-Identifier: Apache-2.0
//! What all exercises share. A round goes from task to task: something new is shown, a question is asked,
//! an exercise gives the answer, and everybody hears, sees and feels what became of it.
//!
//! An exercise is one file with one plugin. It listens to three events and sends one:
//! - [`Asked`]: a task of its kind begins. It puts its things there, marked with [`OfTask`].
//! - [`Give`]: sent by the exercise with what the player does.
//! - [`Came`]: what became of the answer. After a near miss the task stays open.
//! - [`Helped`]: the player asked for help, and this is it.
//!
//! Its other systems run while [`Exercise`] is its own.

use crate::{
    args::Args,
    book::{Book, now},
    camera::{Eye, Gaze, Shot},
    cards,
    faults::Covers,
    finale::{self, Resting},
    how::{ShowHow, is_new},
    insets::Insets,
    keyboard, labels,
    onward::Onward,
    paint::Colour,
    parts,
    person::{Cast, Mood, Person, joy, tall},
    pictures::{Picture, Pictures},
    pieces,
    stage::{Built, Here, PLACES, Trip, chapter, host},
    talk::{Named, Spoken},
    things::{Flies, Things},
    touch::{Touchable, covers},
    ui::{self, CORAL, Fonts, Free, INK, Moves, PAPER, QUIET, SEA, SUN, Tap, label, paper},
    voice::{self, Effect, Say, Unheard},
    wall,
    warm::{Lifted, STUCK, Shaders},
    way,
};
use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};
use falatide_core::{
    Direction, Lang, card,
    content::{Hint, Line, Who, Word, a1, blank, interface},
    mix::is_spelling,
    path::{self, CHECKPOINT, STAGES, all_stops, stops},
    play::{Answer, Ask, Feel, Mark, Moment, Note, Outcome, Play, Slip},
    progress::{Journey, Save},
    rng::Rng,
    round::{Cue, Maker, Meet, Round, Task, pieces},
    voice::changes,
};
use std::f32::consts::PI;

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scene {
    #[default]
    Loading,
    /// The grey harbour, and a girl who waves.
    Arrival,
    /// The units of a place and their stages.
    Way,
    Round,
    /// Everything has its colour back.
    Festival,
    /// The badges.
    Wall,
}

/// What is played at this moment of a round.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Exercise {
    /// Something new is shown, or nothing is going on.
    #[default]
    None,
    /// Bottles in the water, each with a word.
    Catch,
    /// Things or boards with words on a table, where there is no water.
    Take,
    Lookout,
    Counter,
    Odd,
    Causeway,
    Talk,
    Echo,
    Letter,
}

impl Exercise {
    fn of(task: &Task, water: bool) -> Self {
        match task {
            // Beside the water a word is found by its meaning on bottles, and by its spelling on boards.
            Task::Pick { .. } if water && !is_spelling(task) => Exercise::Catch,
            Task::Pick { .. } => Exercise::Take,
            Task::Find { .. } => Exercise::Lookout,
            Task::Serve { .. } => Exercise::Counter,
            Task::Odd { .. } => Exercise::Odd,
            Task::Build { .. } => Exercise::Causeway,
            Task::Say { .. } => Exercise::Echo,
            Task::Write { .. }
            | Task::Fill { .. }
            | Task::Notice { .. }
            | Task::Sentence { .. }
            | Task::Reply { .. } => Exercise::Letter,
        }
    }

    /// Exercises without a scene are left out of rounds until they have one.
    pub fn is_made(self) -> bool {
        match self {
            Exercise::Catch => true,
            _ => crate::things::are_there(),
        }
    }
}

/// What a round is played for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// The stop, by its first unit, and the stage.
    Stage(&'static str, usize),
    Tide,
    Exam,
}

impl Goal {
    pub fn of(round: &Round) -> Self {
        match round.at {
            Some((stop, stage)) => Goal::Stage(stop, stage),
            None if round.game == path::Game::Exam => Goal::Exam,
            None => Goal::Tide,
        }
    }

    /// Where it is played: every stage in the place of its unit, because that is what it paints. Old words come to where
    /// the player is, and the exam is in the harbour.
    pub fn place(self, book: &Book) -> &'static str {
        match self {
            Goal::Stage(stop, _) => PLACES[chapter(stop)],
            Goal::Tide => way::next_stage(book).map_or(PLACES[0], |id| PLACES[chapter(id)]),
            Goal::Exam => PLACES[0],
        }
    }
}

/// Starts a round, at its place. One that was cut off goes on where it was.
#[derive(Event, Clone, Copy, Debug)]
pub struct Begin(pub Goal);

/// A task begins. What it is stands in [`Running`].
#[derive(Event, Clone, Copy, Debug)]
pub struct Asked(pub Exercise);

/// The player answers.
#[derive(Event, Clone, Debug)]
pub struct Give(pub Answer);

/// Somebody shows a new word.
#[derive(Event, Clone, Copy, Debug)]
pub struct Met(pub &'static Word);

/// What became of the answer.
#[derive(Event, Clone, Debug)]
pub struct Came {
    pub answer: Answer,
    pub outcome: Outcome,
}

/// Help that the player asked for.
#[derive(Event, Clone, Debug)]
pub struct Helped(pub Note);

/// Belongs to the open scene and goes with it.
#[derive(Component)]
pub struct Only(pub Scene);

/// Goes when the next task begins.
#[derive(Component)]
pub struct OfTask;

/// A task as it was asked.
#[derive(Clone, Debug)]
pub struct Question {
    pub task: Task,
    /// A clip to play, and a text to show.
    pub hear: Option<String>,
    pub read: Option<String>,
    /// What is read is to be said as it stands there, and not its meaning.
    pub aloud: bool,
    /// The player speaks first, and then hears this clip.
    pub model: Option<String>,
    /// Whom a sentence is for, where that settles what is right.
    pub hint: Option<Hint>,
    /// Seconds until the time is up.
    pub seconds: Option<f32>,
    pub second_try: bool,
}

#[cfg(test)]
impl Question {
    pub fn of(task: Task) -> Self {
        Question {
            task,
            hear: None,
            read: None,
            aloud: false,
            model: None,
            hint: None,
            seconds: None,
            second_try: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    /// Somebody says a new word and what it means.
    Meet,
    /// A page about grammar waits to be read.
    Tip,
    /// The page before a part of the exam.
    Pause,
    /// What the unit that begins will teach.
    Goal,
    /// The things of the task come.
    #[default]
    Coming,
    /// The player's turn.
    Open,
    /// What became of the answer is shown.
    Told,
    /// The piece that is being painted, where the round does not show it.
    Look,
}

/// The round that is played.
#[derive(Resource)]
pub struct Running {
    pub play: Option<Play>,
    pub question: Option<Question>,
    pub exercise: Exercise,
    pub step: Step,
    /// Seconds in the present step.
    pub t: f32,
    /// Seconds until the player's turn, and until the next task. An exercise may take longer.
    pub comes: f32,
    /// How long the task has waited for somebody who is still on the way.
    late: f32,
    /// The first task of a round is known but not shown yet.
    pub held: bool,
    pub stays: f32,
    /// Which task of the round it is.
    pub at: usize,
    /// Who is there, and whose voice is heard. Nobody moves the mouth for the player.
    pub roles: Roles,
    /// The shape of the screen, width by height.
    pub shape: f32,
    /// How far the camera hole and the bars reach in, in units of the interface, and the same only for a phone held
    /// sideways.
    pub free: Insets,
    room: Vec2,
    pub low: Option<Insets>,
    /// How large the screen was when the task began, and for how long it has had another size.
    size: Vec2,
    turned: f32,
    /// The very first round, in which nothing hurries.
    pub fresh: bool,
    /// Nothing was pressed for a while, and what is asked was said once more.
    nudged: bool,
    /// Words met in this round.
    pub met: Vec<&'static Word>,
    /// The game of the round before, which the rules ask for.
    pub last: Option<path::Game>,
    /// A clip that can be heard again although no task plays it.
    pub clip: Option<String>,
    /// The scene has its own button for help, and says when it was pressed.
    pub own_help: bool,
    /// Plays by itself, and badly.
    pub clumsy: bool,
    /// What the end of this round leads to, if not to the page with all stages.
    pub then: Option<Goal>,
    /// The scene says what is asked, and shows what became of it.
    pub own_ask: bool,
    pub asks_help: bool,
    said: bool,
    /// What the unit will teach was shown.
    promised: bool,
    /// Whether the first task was asked for. A round in the same place has no curtain that would tell.
    pub began: bool,
    /// How much of the place had its colour before this round.
    pub before: f32,
    /// The eye went to the piece in this round.
    looked: bool,
    /// In a talk somebody is about to say the next line.
    pub next: bool,
    /// The picture of an ending is taken. It is laid out anew by itself when the window changes.
    pub pictured: bool,
}

/// The window has another size while the picture of an ending is there.
#[derive(Event)]
pub struct Turned;

impl Default for Running {
    fn default() -> Self {
        Running {
            play: None,
            question: None,
            exercise: Exercise::None,
            step: Step::Coming,
            t: 0.0,
            comes: 1.2,
            late: 0.0,
            held: false,
            stays: 1.9,
            at: 0,
            roles: Roles::of(None, Who::Lia),
            shape: 0.44,
            free: Insets::default(),
            room: Vec2::new(390.0, 845.0),
            low: None,
            size: Vec2::ZERO,
            turned: 0.0,
            fresh: false,
            nudged: false,
            met: vec![],
            last: None,
            clip: None,
            own_help: false,
            clumsy: false,
            then: None,
            own_ask: false,
            asks_help: false,
            said: false,
            promised: false,
            began: false,
            before: 0.0,
            looked: false,
            next: false,
            pictured: false,
        }
    }
}

/// Seconds that a round stands still at most once somebody has answered.
const SHORT: f32 = 1.5;

impl Running {
    pub fn task(&self) -> Option<&Task> {
        self.question.as_ref().map(|q| &q.task)
    }

    /// Whether the player may act.
    pub fn is_open(&self) -> bool {
        self.step == Step::Open
    }

    /// Whether the round stands still in this picture, because somebody who is needed has not come yet or something
    /// cannot be seen yet. Then it is as if no time had gone by.
    pub fn waits(&mut self, come: bool, seconds: f32) -> bool {
        let begins = match self.step {
            _ if self.held => 0.0,
            _ if self.said => return false,
            Step::Meet => 0.5,
            Step::Coming => self.comes - 0.5,
            _ => return false,
        };
        // After the first answer nobody waits long: who is late comes while the round goes on.
        let most = if self.at == 0 { STUCK } else { SHORT };
        if come || self.t < begins || self.late > most {
            return false;
        }
        self.late += if self.at == 0 { seconds.min(0.1) } else { seconds };
        self.t = begins;
        true
    }

    /// How much of the time is left, 1 to 0. None without a limit.
    pub fn left(&self) -> Option<f32> {
        let limit = self.question.as_ref()?.seconds?;
        Some(if self.step == Step::Open { (1.0 - self.t / limit).clamp(0.0, 1.0) } else { 1.0 })
    }

    /// How large the screen is, in units of the interface: as when the task began.
    pub fn screen(&self) -> Vec2 {
        self.room
    }

    /// How somebody is glad. A tall one would jump up to a camera hole, and laughs instead.
    pub fn cheer(&self, who: Who, act: &'static str) -> &'static str {
        if self.free.top > 10.0 && self.shape < 1.2 && tall(who) > 1.5 { "laugh" } else { act }
    }

    /// Takes the size of the window for what is laid out now.
    fn measures(&mut self, window: Option<&Window>, unit: f32, insets: &Insets) {
        self.shape = window.map_or(0.44, |w| w.width() / w.height().max(1.0));
        self.free = window.map_or_else(Insets::default, |w| insets.units(w, unit));
        self.low = window.filter(|w| labels::is_low(w.size() / unit)).map(|_| self.free);
        self.room = window.map_or(self.room, |w| w.size() / unit);
        (self.size, self.turned) = (window.map_or(self.size, |w| w.size()), 0.0);
    }

    /// Lays the task out once more, as when the screen was turned.
    pub fn anew(&mut self) {
        self.size = Vec2::ONE;
    }

    /// A round that plays by itself makes one mistake, so that it is seen too. A clumsy one knows one thing in three.
    pub fn errs(&self) -> bool {
        if self.clumsy {
            return self.at % 3 != 1;
        }
        self.at == 2 && self.question.as_ref().is_some_and(|q| !q.second_try)
    }

    /// Takes what the rules ask for next. False when the round is over.
    fn open(&mut self, water: bool, hears: impl Fn(&str) -> bool, save: &Save) -> bool {
        (self.t, self.said, self.question, self.exercise) = (0.0, false, None, Exercise::None);
        (self.clip, self.own_help, self.own_ask, self.next) = (None, false, false, false);
        self.pictured = false;
        (self.comes, self.stays, self.late) = (1.2, 1.9, 0.0);
        let Some(play) = &mut self.play else { return false };
        self.at = play.progress().0;
        // No time runs out before somebody knows what there is to do, nor in the very first round.
        self.fresh = save.journey().is_none_or(Journey::is_fresh);
        let exercise = if let Moment::Task(ask) = play.now() { Exercise::of(ask.task, water) } else { Exercise::Talk };
        self.next = matches!(play.now(), Moment::Talk(_));
        play.calm = save.settings.calm || self.fresh || is_new(save, exercise);
        self.nudged = false;
        play.silent = false;
        play.silent = matches!(play.now(), Moment::Task(Ask { hear: Some(id), .. }) if !hears(&id));
        match play.now() {
            Moment::Meet(Meet::Word { .. }) => self.step = Step::Meet,
            Moment::Meet(Meet::Tip(_)) => self.step = Step::Tip,
            Moment::Task(ask) => {
                self.step = Step::Coming;
                self.exercise = Exercise::of(ask.task, water);
                self.question = Some(Question {
                    task: ask.task.clone(),
                    hear: ask.hear,
                    read: ask.read,
                    aloud: ask.aloud,
                    model: ask.model,
                    hint: ask.hint,
                    seconds: ask.seconds.map(|s| s as f32),
                    second_try: ask.second_try,
                });
            }
            Moment::Talk(_) => (self.step, self.exercise) = (Step::Coming, Exercise::Talk),
            Moment::Pause(_) => self.step = Step::Pause,
            Moment::Done => return false,
        }
        true
    }
}

pub struct FramePlugin;

impl Plugin for FramePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Scene>()
            .init_state::<Exercise>()
            .init_resource::<Running>()
            .init_resource::<Anew>()
            .init_resource::<Audible>()
            .add_observer(begin)
            .add_observer(give)
            .add_observer(speak)
            .add_systems(Update, start.run_if(resource_added::<Built>))
            .add_systems(PostUpdate, wakes.run_if(in_state(Scene::Round)))
            .add_systems(OnEnter(Scene::Round), enter)
            .add_systems(OnExit(Scene::Round), leave)
            .add_systems(
                Update,
                (
                    (unheard, audible, listen, run, sinks, level, veils).chain().run_if(in_state(Scene::Round)),
                    (bubble, dots, part_name, aside, nudge).chain(),
                ),
            );
        for s in [Scene::Arrival, Scene::Way, Scene::Round, Scene::Festival, Scene::Wall] {
            app.add_systems(OnExit(s), move |mut commands: Commands, all: Query<(Entity, &Only)>| {
                all.iter().filter(|(_, o)| o.0 == s).for_each(|(e, _)| commands.entity(e).try_despawn());
            });
        }
    }
}

pub fn tr(book: &Book, key: &str) -> &'static str {
    interface(key, book.from()).unwrap_or_default()
}

fn start(
    mut commands: Commands,
    mut next: ResMut<NextState<Scene>>,
    mut colour: ResMut<Colour>,
    here: Res<Here>,
    args: Res<Args>,
    mut resting: ResMut<Resting>,
) {
    if matches!(args.page.as_deref(), Some("wall" | "badge" | "sheet")) {
        commands.trigger(wall::Visit(Scene::Way));
        return;
    }
    resting.0 = args.page.as_deref() == Some("rest");
    if matches!(args.page.as_deref(), Some("end" | "result" | "pause" | "lines" | "exam")) {
        next.set(Scene::Festival);
        return;
    }
    if args.life.is_some_and(|life| life >= 1.0) {
        (colour.lamps, colour.dusk) = (1.0, 0.85);
        next.set(Scene::Festival);
        return;
    }
    if let Some(goal) = named(&args, here.place) {
        commands.trigger(Begin(goal));
        return;
    }
    next.set(if args.page.as_deref() == Some("way") { Scene::Way } else { Scene::Arrival });
}

/// The round that the command line asks for.
fn named(args: &Args, place: &str) -> Option<Goal> {
    let game = args.game.as_deref().map(str::to_lowercase);
    match game.as_deref() {
        Some("tide") => return Some(Goal::Tide),
        Some("exam") => return Some(Goal::Exam),
        None if args.unit.is_none() && args.stage.is_none() => return None,
        _ => {}
    }
    let all = stops(a1(), falatide_core::Direction::DEFAULT);
    let here = |id: &str| args.unit.as_deref().map_or(PLACES[chapter(id)] == place, |u| u == id);
    let is = |g: path::Game| game.as_deref().is_none_or(|name| format!("{g:?}").to_lowercase() == name);
    let near = all.iter().filter(|s| here(s.id)).chain(all.iter().filter(|_| args.unit.is_none()));
    near.filter_map(|s| {
        let games = s.games();
        let stage = args.stage.map(|n| n.clamp(1, STAGES) - 1).or_else(|| games.iter().position(|g| is(*g)))?;
        is(games[stage]).then_some(Goal::Stage(s.id, stage))
    })
    .next()
}

/// How much of a place has its colour: the curve over all that its stages have painted, finished or not. It is all that
/// the picture shows, everywhere, and it never falls: words may be forgotten, and what was painted stays.
pub fn life(save: &Save, place: &str) -> f32 {
    if pieces::of(place).is_empty() {
        return together(&painted(save, place));
    }
    let shares = pieces::Plan::of(save, place).shares();
    shares.iter().sum::<f32>() / shares.len() as f32
}

/// How much each stage of a place has painted, in the order of play.
pub fn painted(save: &Save, place: &str) -> Vec<f32> {
    save.journey().map_or(vec![], |j| painted_by(j, save.direction(), place))
}

pub fn painted_by(journey: &Journey, direction: Direction, place: &str) -> Vec<f32> {
    let all = all_stops(direction);
    all.iter().filter(|s| PLACES[chapter(s.id)] == place).flat_map(|s| s.pieces(journey)).collect()
}

/// How far the one colour of a place without numbers goes for all of its pieces.
pub fn together(pieces: &[f32]) -> f32 {
    outwards(won(pieces.iter().sum(), pieces.len()))
}

/// How much of the picture has its colour. The first stage gives a piece that everybody sees, the later ones less each,
/// and the last one the rest.
fn won(done: f32, all: usize) -> f32 {
    const FIRST: f32 = 0.125;
    let all = all as f32;
    match done {
        _ if done <= 0.0 || all <= 1.0 => 0.0,
        _ if done > all - 0.001 => 1.0,
        _ if done < 1.0 => FIRST * done,
        _ => FIRST + (1.0 - FIRST) * ((done - 1.0) / (all - 1.0)).powf(0.75),
    }
}

/// The share of the way outwards at which this much of the picture has its colour. Measured in pictures of all
/// places, which hardly differ in it.
fn outwards(seen: f32) -> f32 {
    const MEASURED: [(f32, f32); 9] = [
        // As soon as there is anything it is outside of whoever stands in the middle.
        (0.0, 0.09),
        (0.045, 0.14),
        (0.155, 0.20),
        (0.32, 0.27),
        (0.50, 0.35),
        (0.625, 0.45),
        (0.90, 0.55),
        (0.94, 0.70),
        (1.0, 1.0),
    ];
    if seen <= 0.0 {
        return 0.0;
    }
    let within = |w: &&[(f32, f32)]| seen <= w[1].0;
    MEASURED.windows(2).find(within).map_or(1.0, |w| {
        let k = (seen - w[0].0) / (w[1].0 - w[0].0);
        w[0].1 + (w[1].1 - w[0].1) * k
    })
}

/// Who stands at the two spots, and who of them speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roles {
    pub first: Who,
    pub second: Option<Who>,
    pub voice: Option<Who>,
}

impl Roles {
    /// Single words have the voice of Lia, who comes along everywhere. Everything else has the voice of the one
    /// who says it in the course, and nobody lends a voice to somebody who is not there.
    fn of(task: Option<&Task>, home: Who) -> Self {
        let voice = match task {
            Some(Task::Serve { order, .. }) => Some(order.who),
            Some(Task::Build { line, .. } | Task::Say { line }) => line.who,
            Some(Task::Notice { .. }) => None,
            Some(Task::Reply { reply, .. }) => a1().line(&reply.hear).and_then(|l| l.who),
            _ => Some(Who::Lia),
        };
        let voice = voice.filter(|w| *w != Who::You);
        let guest = voice.filter(|w| *w != home);
        let lia = Some(Who::Lia).filter(|w| *w != home);
        // At the counter she makes room for the customer.
        let second = if matches!(task, Some(Task::Serve { .. })) { guest } else { guest.or(lia) };
        Roles { first: home, second, voice }
    }

    /// In a talk the one who begins it stays, and others come to say their lines.
    fn talk(play: &Play) -> Option<Self> {
        let first = play.round().talk?.1.steps.first()?.who;
        let who = if let Moment::Talk(ask) = play.now() { ask.step.who } else { first };
        Some(Roles { first, second: Some(who).filter(|w| *w != first), voice: Some(who) })
    }

    /// Who receives what the player has found: the one who asked for it, and whether at the second spot.
    pub fn taker(&self) -> (bool, Who) {
        match self.second {
            Some(who) if self.voice == Some(who) => (true, who),
            _ => (false, self.first),
        }
    }

    pub fn all(&self) -> Vec<(bool, Who)> {
        [Some((false, self.first)), self.second.map(|w| (true, w))].into_iter().flatten().collect()
    }
}

fn with_maker<T>(save: &Save, seed: u64, run: impl FnOnce(&mut Maker) -> T) -> T {
    let direction = save.direction();
    let blank = Journey::default();
    let journey = save.journey().unwrap_or(&blank);
    run(&mut Maker { course: a1(), stops: all_stops(direction), direction, journey, now: now(), rng: Rng::new(seed) })
}

/// A new round without the tasks that have no scene yet.
fn made(save: &Save, goal: Goal, seed: u64, water: bool) -> Option<Round> {
    let mut round = with_maker(save, seed, |maker| {
        let round = match goal {
            Goal::Stage(stop, stage) => {
                let at = maker.stops.iter().position(|s| s.units.iter().any(|u| u.id == stop))?;
                maker.stage(at, stage)
            }
            Goal::Tide => maker.high_tide(),
            Goal::Exam => maker.exam(),
        };
        Some(maker.voiced(round, |id| voice::hears(save, id)))
    })?;
    round.tasks.retain(|t| Exercise::of(t, water).is_made());
    round.talk = round.talk.filter(|_| Exercise::Talk.is_made());
    (!round.tasks.is_empty() || round.talk.is_some()).then_some(round)
}

/// The things that a round shows.
fn needs(round: &Round) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for meet in &round.meet {
        if let Meet::Word { word, .. } = meet {
            out.extend(word.drawn.then_some(word.id.as_str()));
        }
    }
    for task in &round.tasks {
        match task {
            Task::Pick { word, options, .. } => {
                out.extend(options.iter().chain([word]).filter(|w| w.drawn).map(|w| w.id.as_str()));
            }
            Task::Find { among, .. } => out.extend(among.iter().map(|w| w.id.as_str())),
            Task::Odd { options, .. } => out.extend(options.iter().filter(|w| w.drawn).map(|w| w.id.as_str())),
            Task::Serve { shelf, .. } => out.extend(shelf.iter().map(|w| w.id.as_str())),
            _ => {}
        }
    }
    if let Some((_, talk)) = round.talk {
        out.extend(crate::shows::in_talk(talk));
    }
    out
}

/// The player gives up the exam that waits for a new one. It goes only once the new one is there.
#[derive(Resource, Default)]
pub struct Anew(pub bool);

fn begin(
    on: On<Begin>,
    mut book: ResMut<Book>,
    mut anew: ResMut<Anew>,
    mut running: ResMut<Running>,
    mut trip: ResMut<Trip>,
    mut things: ResMut<Things>,
    mut cast: ResMut<Cast>,
    mut here: ResMut<Here>,
    args: Res<Args>,
    server: Res<AssetServer>,
) {
    let anew = std::mem::take(&mut anew.0) && on.0 == Goal::Exam;
    if trip.busy() {
        return;
    }
    let goal = on.0;
    let direction = book.direction();
    let own = match goal {
        Goal::Exam => book.save.open_exam(direction).filter(|_| !anew),
        Goal::Stage(id, CHECKPOINT) => book.save.open_test(direction, id),
        _ => None,
    };
    // Versions up to 0.1.80 kept the test of a unit as any other round.
    let fits = |p: &Play| p.direction() == direction && Goal::of(p.round()) == goal;
    let kept =
        own.cloned().or_else(|| if book.save.round.as_ref().is_some_and(fits) { book.save.round.take() } else { None });
    // Recordings may be gone since then, or voices switched off.
    let kept = kept.and_then(|p| {
        let seed = now().secs as u64;
        with_maker(&book.save, seed, |maker| p.refit(maker, |id| voice::hears(&book.save, id)))
    });
    let kept = kept.map(|mut p| {
        p.somebody_is_there();
        p
    });
    let to = if args.place.is_some() { here.place } else { goal.place(&book) };
    let new = || {
        let seed = if args.auto { 7 } else { now().secs as u64 };
        let mut round = made(&book.save, goal, seed, to == PLACES[0])?;
        if args.long {
            longest(&mut round, &book);
        }
        Some(Play::new(round, direction, &book.save.settings))
    };
    let Some(play) = kept.or_else(new) else {
        warn!("nothing to play yet for {goal:?}");
        return;
    };
    if anew {
        book.save.drop_exam(direction);
        book.save.keep_open(&play);
        book.keep();
    }
    things.fetch(&server, needs(play.round()));
    let guests = play.round().tasks.iter().filter_map(|t| Roles::of(Some(t), host(to)).second);
    // Whoever talks to the player, and the player in a picture of it.
    let talk = play.round().talk.map(|t| t.1.steps.iter().map(|s| s.who).chain([Who::You]));
    cast.fetch(&server, guests.chain(talk.into_iter().flatten()), to);
    let alone = Roles::talk(&play).filter(|_| play.round().tasks.is_empty()).map(|r| r.first);
    let before = life(&book.save, to);
    let last = Some(play.round().game);
    *running = Running { play: Some(play), before, last, clumsy: args.clumsy, ..default() };
    trip.go(&here, to, Scene::Round);
    trip.behind = running.play.as_ref().is_none_or(|p| p.round().game != path::Game::Talk);
    trip.alone = alone;
    if here.place == to {
        (here.behind, here.alone) = (trip.behind, alone);
        alone.into_iter().for_each(|who| cast.ask(who, None));
    }
}

/// The longest texts of the course on everything, to see whether they fit.
fn longest(round: &mut Round, book: &Book) {
    if let Some(tasks) = longest_lines(round.game, book) {
        round.meet.clear();
        round.tasks = tasks;
        return;
    }
    let order = round.tasks.iter().find_map(|t| if let Task::Serve { order, .. } = t { Some(*order) } else { None });
    let all = a1().units.iter().flat_map(|u| &u.orders);
    // Bottles have a round of their own. At a table everything comes.
    let bottles = round.game == path::Game::Catch;
    let (finds, odds) = (!bottles, !bottles);
    let order = order.or_else(|| all.max_by_key(|o| o.text().get(book.to()).len()).filter(|_| !bottles));
    round.meet.clear();
    round.tasks.clear();
    // The longest first, those that can be drawn or all of them.
    let sorted = |lang: Lang, drawn: bool| {
        let mut all: Vec<&'static Word> = a1().words().filter(|w| w.drawn || !drawn).collect();
        all.sort_by_key(|w| std::cmp::Reverse(w.text().get(lang).chars().count()));
        all
    };
    let game = round.game;
    let special = finds || odds || order.is_some();
    for (show, drawn) in [(false, false), (true, false), (false, true), (true, true)] {
        if drawn && game == path::Game::Catch {
            continue;
        }
        let all = sorted(if show { book.to() } else { book.from() }, drawn);
        for (i, four) in all.chunks(4).take(if special { 2 } else { 5 }).enumerate() {
            let (right, word) = (i % 4, four[i % 4]);
            let cue = Cue::Hear(word.id.clone());
            round.tasks.push(Task::Pick { word, cue, options: four.to_vec(), right, target: show });
        }
    }
    for drawn in [false, true] {
        let all = sorted(book.to(), drawn);
        if odds {
            let four = |(i, f): (usize, &[&'static Word])| Task::Odd { options: f.to_vec(), right: i % 4 };
            round.tasks.extend(all.chunks(4).take(3).enumerate().map(four));
        }
        if finds && drawn {
            round.tasks.extend(all.chunks(8).take(3).map(|f| Task::Find { word: f[3], among: f.to_vec() }));
        }
        if let (Some(order), true) = (order, drawn) {
            let own = order.items.iter().filter_map(|i| a1().word(&i.word));
            let shelf = own.chain(all.iter().copied()).take(6).collect();
            round.tasks.push(Task::Serve { order, shelf });
        }
    }
}

/// The same for exercises with whole sentences. A talk stays as it is, for each has its own long lines.
fn longest_lines(game: path::Game, book: &Book) -> Option<Vec<Task>> {
    const FEW: usize = 6;
    let (from, to) = (book.from(), book.to());
    let count = |t: &str| std::cmp::Reverse(t.chars().count());
    let mut lines: Vec<_> = a1().lines().collect();
    lines.sort_by_key(|l| count(l.text().get(to)));
    Some(match game {
        path::Game::Talk => Vec::new(),
        path::Game::Echo => lines.into_iter().take(FEW).map(|line| Task::Say { line }).collect(),
        path::Game::Causeway => {
            // Three that do not belong come with each, and all of them in another order.
            let more: Vec<String> = pieces(lines[FEW].text().get(to));
            let build = |line: &'static Line| {
                let mut all = pieces(line.text().get(to));
                all.extend(more.iter().filter(|p| !all.contains(p)).take(3).cloned().collect::<Vec<_>>());
                let half = all.len() / 2;
                all.rotate_left(half);
                Task::Build { line, pieces: all }
            };
            lines.into_iter().take(FEW).map(build).collect()
        }
        path::Game::Letter => {
            let mut notices: Vec<_> = a1().units.iter().flat_map(|u| &u.notices).collect();
            notices.sort_by_key(|n| count(&format!("{}{}{}", n.text.get(to), n.ask.get(from), n.right.get(from))));
            let read = notices.into_iter().take(FEW).enumerate().map(|(i, notice)| {
                let mut options: Vec<_> = notice.wrong.iter().collect();
                options.insert(i % 3, &notice.right);
                Task::Notice { notice, options, right: i % 3 }
            });
            let mut words: Vec<_> = a1().words().filter(|w| w.text().get(to).chars().count() <= 24).collect();
            words.sort_by_key(|w| count(w.text().get(to)));
            let mut gaps: Vec<_> = a1().units.iter().flat_map(|u| &u.letter.lines).collect();
            gaps.sort_by_key(|t| count(t.get(to)));
            let fill = |text| {
                let (before, answers, after) = blank(text, to)?;
                Some(Task::Fill { text, before, answers, after })
            };
            let words = words.into_iter().take(FEW).map(|word| Task::Write { word });
            read.chain(words).chain(gaps.into_iter().filter_map(fill).take(FEW)).collect()
        }
        _ => return None,
    })
}

/// How bright the lamps burn by day. Whoever has asked old words back sees them lit for the rest of that day. In the light
/// of the sun they need more than in the evening.
pub fn lamps(book: &Book) -> f32 {
    if book.save.journey().is_some_and(|j| j.repeats.are_done(now())) { 1.8 } else { 0.0 }
}

fn enter(
    mut commands: Commands,
    (fonts, pictures, book): (Res<Fonts>, Res<Pictures>, Res<Book>),
    here: Res<Here>,
    trip: Res<Trip>,
    mut colour: ResMut<Colour>,
    mut running: ResMut<Running>,
    mut gaze: ResMut<Gaze>,
) {
    gaze.want = here.shot("wide");
    (colour.lamps_want, colour.dusk_want) = (lamps(&book), 0.0);
    // Behind the curtain nobody sees it change.
    if trip.curtain() > 0.0 {
        (colour.lamps, colour.dusk) = (colour.lamps_want, 0.0);
    }
    running.step = Step::Coming;
    running.exercise = Exercise::None;
    // Two quick presses of the large button enter it twice, and the first one may have begun already.
    (running.began, running.held, running.promised) = (false, false, false);
    (running.said, running.t) = (false, 0.0);
    board(&mut commands, &fonts, &pictures, &running);
}

fn leave(mut next: ResMut<NextState<Exercise>>, mut commands: Commands, all: Query<Entity, With<OfTask>>) {
    next.set(Exercise::None);
    all.iter().for_each(|e| commands.entity(e).try_despawn());
}

/// Leads out of a round.
#[derive(Component)]
pub struct Out;

/// What the buttons at the bottom of a round do.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Wish {
    Again,
    Slowly,
    Help,
}

/// The large button. The water in it falls while time goes by.
#[derive(Component)]
struct Level;

#[derive(Component)]
struct Dot(usize);

/// Free at both ends of the row of dots.
const SIDE: f32 = 12.0;

/// How wide their row is at most on a phone held sideways, and how many of them stand in one there.
const LOW_ROW: f32 = 175.5;
const IN_A_ROW: usize = 14;
/// The arrow that leads out, and the gap after it.
const ARROW: f32 = 36.0;
const AFTER: f32 = 6.0;

/// How wide the arrow and the dots are on every other wide screen.
pub const DOTS: f32 = ARROW + AFTER + 330.0;

/// Where what lies at the bottom of a phone held sideways ends, seen from the left.
pub const LOW_END: f32 = labels::LEFT + ARROW + AFTER + LOW_ROW + 0.5;

/// Holds the dots.
#[derive(Component)]
struct Row;

/// Goes on to the next thing.
#[derive(Component)]
pub struct GoOn;

/// Holds the dots and the buttons, and how far they are out of the picture, from 0 to 1.
#[derive(Component, Default)]
pub struct Controls(pub f32);

/// On a wide screen they move to the corner, because what can be touched reaches down to the edge in the middle.
fn aside(windows: Query<&Window, With<PrimaryWindow>>, ui: Res<UiScale>, mut all: Query<&mut Node, With<Controls>>) {
    let Ok(w) = windows.single() else { return };
    let (side, margin) = match labels::aside(w.size() / ui.0) {
        Some(left) => (AlignItems::FlexStart, px(left)),
        None => (AlignItems::Center, px(0)),
    };
    for mut n in &mut all {
        if n.align_items != side {
            (n.align_items, n.margin.left) = (side, margin);
        }
    }
}

/// While the eye is at a piece in the middle of a round nothing can be pressed, and the buttons would lie over the faces
/// at the edge of that picture. They leave it, and come back with the next task.
fn sinks(
    time: Res<Time>,
    running: Res<Running>,
    windows: Query<&Window, With<PrimaryWindow>>,
    (ui, insets): (Res<UiScale>, Res<Insets>),
    mut all: Query<(&mut Controls, &mut UiTransform)>,
) {
    /// Seconds for the whole way, and before they come back: the eye has to leave first.
    const LONG: f32 = 0.3;
    const LATER: f32 = 0.35;
    /// Higher than the highest of them with its shadow.
    const HIGH: f32 = 165.0;
    let looks = running.step == Step::Look;
    for (mut own, mut place) in &mut all {
        if !looks && (own.0 == 0.0 || running.t < LATER) {
            continue;
        }
        let step = time.delta_secs() / LONG;
        own.0 = (own.0 + if looks { step } else { -step }).clamp(0.0, 1.0);
        let below = windows.single().map_or(0.0, |w| insets.units(w, ui.0).bottom);
        let k = own.0 * own.0 * (3.0 - 2.0 * own.0);
        place.set_if_neq(UiTransform::from_translation(Val2::px(0.0, k * (HIGH + below))));
    }
}

/// Dots and buttons at the bottom, so that nothing covers the place.
fn board(commands: &mut Commands, fonts: &Fonts, pictures: &Pictures, running: &Running) {
    let count = running.play.as_ref().map_or(0, |p| p.progress().1);
    // Held sideways they are laid anew at once.
    let (gap, widest, size, _) = room_for(count, None);
    let whole = Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::ColumnReverse,
        align_items: AlignItems::Center,
        ..default()
    };
    commands
        .spawn((Only(Scene::Round), Free, Controls::default(), UiTransform::default(), whole, Pickable::IGNORE))
        .with_children(|p| {
            // Keys lead out of a round too, but not everybody has them.
            let out = |p: &mut ChildSpawnerCommands| {
                let round = Node {
                    width: px(ARROW),
                    height: px(ARROW),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(ARROW / 2.0)),
                    ..default()
                };
                p.spawn((Out, Tap::default(), Moves::up(0.2), ui::unseen(), paper_button(PAPER), round))
                    .with_child((pictures.show(Picture::Arrow, false, 17.0), UiTransform::from_rotation(Rot2::PI)));
            };
            let foot = Node {
                // As high as the row, and the arrow reaches over it.
                height: px(if count > 0 { 26 } else { 0 }),
                margin: UiRect::bottom(px(if count > 0 { 12 } else { 0 })),
                column_gap: px(AFTER),
                align_items: AlignItems::Center,
                ..default()
            };
            p.spawn((foot, Pickable::IGNORE)).with_children(|p| {
                if count > 0 {
                    out(p);
                }
                p.spawn((
                    (Row, Level, BackgroundGradient::default()),
                    Moves::up(0.2),
                    ui::unseen(),
                    paper(PAPER),
                    Node {
                        min_height: px(26),
                        padding: UiRect::axes(px(SIDE), px(if is_exam(running) { 4 } else { 7 })),
                        align_items: AlignItems::Center,
                        column_gap: px(gap),
                        max_width: px(widest),
                        border_radius: BorderRadius::all(px(13)),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    if is_exam(running) {
                        // So many dots would have no room. The name of the part and a number say more.
                        p.spawn((PartName, label("", &fonts.bold, 15.0, INK), TextLayout::no_wrap()));
                    } else {
                        (0..count).for_each(|i| _ = p.spawn(dot(i, size)));
                    }
                });
            });
            p.spawn((
                Node {
                    margin: UiRect::bottom(px(11)),
                    column_gap: px(14),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|p| {
                // A talk is not counted and has no row.
                if count == 0 {
                    out(p);
                }
                for (wish, size, colour) in
                    [(Wish::Help, 54.0, PAPER), (Wish::Again, 72.0, SEA), (Wish::Slowly, 54.0, PAPER)]
                {
                    let mut e = p.spawn((
                        (wish, Covers("button")),
                        Tap::default(),
                        Moves::up(0.5),
                        ui::unseen(),
                        paper_button(colour),
                        Node {
                            display: Display::None,
                            width: px(size),
                            height: px(size),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: px(size * 0.05),
                            border_radius: BorderRadius::all(px(size / 2.0)),
                            ..default()
                        },
                    ));
                    if wish == Wish::Again {
                        e.insert((Level, BackgroundGradient::default()));
                    }
                    e.with_children(|p| {
                        // A little sound wave, and a snail for the slow one.
                        let bars: &[f32] = match wish {
                            Wish::Again => &[0.14, 0.30, 0.44, 0.26, 0.14],
                            Wish::Slowly => {
                                p.spawn(pictures.show(Picture::Snail, false, 40.0));
                                &[]
                            }
                            Wish::Help => {
                                p.spawn(label("?", &fonts.bold, 25.0, INK));
                                &[]
                            }
                        };
                        let all = Node {
                            position_type: PositionType::Absolute,
                            width: percent(100),
                            height: percent(100),
                            border_radius: BorderRadius::all(px(size / 2.0)),
                            ..default()
                        };
                        p.spawn((Veil, all, BackgroundColor(PAPER.with_alpha(0.0)), ZIndex(1), Pickable::IGNORE));
                        for h in bars {
                            p.spawn((
                                BackgroundColor(PAPER),
                                Node {
                                    width: px(size * 0.065),
                                    height: px(size * h),
                                    border_radius: BorderRadius::all(px(4)),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                        }
                    });
                }
            });
        });
}

/// How wide the row of dots may be on a phone held sideways: it ends before the keys of a letter.
fn low_row(screen: Vec2, free: Insets) -> f32 {
    let from = free.left + labels::LEFT + ARROW + AFTER;
    LOW_ROW.min(screen.x - free.right - keyboard::BESIDE - from - 6.0)
}

/// The gap between so many dots, how wide their row may be, how large each of them is, and in how many rows they stand.
/// The exam has thirty. On a phone held sideways, where a row is so wide as is said, they stand in two if there are many,
/// so that words have the room beside them.
fn room_for(count: usize, low: Option<f32>) -> (f32, f32, f32, usize) {
    if let Some(wide) = low {
        let of = |rows: usize| {
            let row = count.div_ceil(rows).max(1);
            let gap = if row > IN_A_ROW { 2.0 } else { 3.0 };
            let size =
                ((wide - 2.0 * SIDE - gap * (row - 1) as f32) / row as f32).min(if rows > 2 { 8.0 } else { 10.0 });
            // No wider than these need, so that all rows have as many, and a little more, or the last one might not fit.
            (gap, row as f32 * (size + gap) - gap + 2.0 * SIDE + 0.5, size, rows)
        };
        // A ring keeps its hole.
        let fits = |r: &(f32, f32, f32, usize)| if r.3 == 1 { count <= IN_A_ROW && r.2 >= 7.0 } else { r.2 >= 5.5 };
        return [of(1), of(2)].into_iter().find(fits).unwrap_or(of(3));
    }
    let (gap, widest) = match count {
        0..=14 => (6.0, 290.0),
        15..=22 => (4.0, 330.0),
        23..=27 => (3.0, 330.0),
        _ => (2.0, 330.0),
    };
    let all = widest - 2.0 * SIDE - gap * count.saturating_sub(1) as f32;
    (gap, widest, (all / count.max(1) as f32).min(12.0), 1)
}

fn dot(i: usize, size: f32) -> impl Bundle {
    (
        Dot(i),
        BackgroundColor(QUIET.with_alpha(0.22)),
        BorderColor::all(Color::NONE),
        Node { width: px(size), height: px(size), border_radius: BorderRadius::all(px(6)), ..default() },
    )
}

/// Whatever is touched or pressed shows that somebody is there. If the clock stood still it goes again, with all of its time,
/// and what was asked by ear is said once more.
fn wakes(
    mut running: ResMut<Running>,
    (mouse, touches, keys): (Res<ButtonInput<MouseButton>>, Res<Touches>, Res<ButtonInput<KeyCode>>),
    taps: Query<&Tap>,
    book: Res<Book>,
    mut say: MessageWriter<Say>,
) {
    let any = mouse.get_just_pressed().len() > 0
        || touches.iter_just_pressed().next().is_some()
        || keys.get_just_pressed().len() > 0;
    if !any || running.play.is_none() {
        return;
    }
    let r = &mut *running;
    let Some(play) = &mut r.play else { return };
    let alone = play.is_left_alone();
    // The press that gave an answer, or went on from a page, does not belong to the task after it.
    if r.step == Step::Open || r.step == Step::Coming && r.t > 0.0 {
        play.touch();
    } else {
        play.somebody_is_there();
    }
    if !alone {
        return;
    }
    // An answer has been taken by now, and then the next task has its time anyway.
    if matches!(r.step, Step::Coming | Step::Open)
        && let (Moment::Task(ask), Some(q)) = (play.now(), &mut r.question)
    {
        q.seconds = ask.seconds.map(|s| s as f32);
        if r.step == Step::Open {
            r.t = 0.0;
            // Unless a button does it, or something else, already.
            let hear = q.hear.clone().filter(|id| !taps.iter().any(|t| t.hit) && voice::hears(&book.save, id));
            hear.into_iter().for_each(|id| _ = say.write(Say { lang: book.to(), id, slow: false }));
        }
    }
}

/// The part of the exam in the place of the dots, such as "Reading 3 / 12".
#[derive(Component)]
struct PartName;

fn part_name(
    running: Res<Running>,
    book: Res<Book>,
    mut names: Query<&mut Text, With<PartName>>,
    mut rows: Query<&mut Node, With<Row>>,
) {
    let (Ok(mut name), Some(play)) = (names.single_mut(), &running.play) else { return };
    // The page before a part says it larger.
    let display = if running.step == Step::Pause { Display::None } else { Display::Flex };
    rows.iter_mut().filter(|n| n.display != display).for_each(|mut n| n.display = display);
    // An exam that goes on is where it was, also before its first task is asked for.
    let task = if running.began { running.at } else { play.progress().0 };
    let Some((skill, at, all)) = parts::place(play.round(), task) else { return };
    let text = format!("{} {at} / {all}", tr(&book, &format!("skill.{skill:?}").to_lowercase()));
    if name.0 != text {
        name.0 = text;
    }
}

/// One dot for each task, with those that come back at the end of the row.
fn dots(
    mut commands: Commands,
    running: Res<Running>,
    (windows, ui, insets): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>, Res<Insets>),
    mut rows: Query<(Entity, &mut Node), With<Row>>,
    mut all: Query<(&Dot, &mut Node, &mut BackgroundColor, &mut BorderColor), Without<Row>>,
) {
    let (Some(play), Ok((row, mut node))) = (&running.play, rows.single_mut()) else { return };
    if is_exam(&running) {
        return;
    }
    let results = play.results();
    let (done, count) = play.progress();
    // A talk is not counted.
    let display = if count == 0 { Display::None } else { Display::Flex };
    if node.display != display {
        node.display = display;
    }
    // What was missed comes again, so there are more and more.
    let low = windows.single().ok().filter(|w| labels::is_low(w.size() / ui.0));
    let low = low.map(|w| low_row(w.size() / ui.0, insets.units(w, ui.0)));
    let (gap, widest, size, in_rows) = room_for(count, low);
    if (node.column_gap, node.max_width) != (px(gap), px(widest)) {
        (node.column_gap, node.max_width) = (px(gap), px(widest));
        (node.row_gap, node.flex_wrap) = (px(3), if in_rows > 1 { FlexWrap::Wrap } else { FlexWrap::NoWrap });
    }
    for (d, mut node, mut c, mut edge) in &mut all {
        // The first tries come first in both. What came back has only been done or not.
        let colour = match results.get(d.0) {
            Some(r) if r.credit == Some(0) => CORAL,
            Some(_) => SEA,
            None if d.0 < done => SEA.with_alpha(0.6),
            None => QUIET.with_alpha(0.22),
        };
        // What was missed is a ring, for those who do not see the colours.
        let missed = colour == CORAL;
        c.set_if_neq(BackgroundColor(if missed { PAPER } else { colour }));
        edge.set_if_neq(BorderColor::all(if missed { colour } else { Color::NONE }));
        // Only a ring has an edge: a dot with one would be small, and gone where many share the row.
        let thick = UiRect::all(px(if missed { size / 4.0 } else { 0.0 }));
        if node.border != thick {
            node.border = thick;
        }
        if node.width != px(size) {
            (node.width, node.height) = (px(size), px(size));
        }
    }
    let there = all.iter().count();
    if there > 0 && there < count {
        commands.entity(row).with_children(|p| (there..count).for_each(|i| _ = p.spawn(dot(i, size))));
    }
}

pub fn paper_button(c: Color) -> impl Bundle {
    (BackgroundColor(c), BoxShadow::new(Color::srgba(0.07, 0.09, 0.22, 0.30), px(0), px(6), px(-1), px(14)))
}

pub fn big_button(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, wait: f32) {
    p.spawn((
        GoOn,
        Tap::default(),
        Moves::up(wait),
        ui::unseen(),
        paper_button(SUN),
        Node {
            min_height: px(64),
            padding: UiRect::axes(px(44), px(14)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(32)),
            ..default()
        },
    ))
    .with_child(label(text, &fonts.bold, 21.0, INK));
}

/// The whole screen, with its parts at the top and at the bottom.
pub fn whole(align_items: AlignItems) -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween,
        align_items,
        ..default()
    }
}

/// Lies over a button that cannot be pressed for a while.
#[derive(Component)]
struct Veil;

/// Between two lines of a talk the buttons get pale, but slowly: most of the time the next one comes at once.
fn veils(time: Res<Time>, running: Res<Running>, mut all: Query<&mut BackgroundColor, With<Veil>>) {
    const PALE: f32 = 0.55;
    let want = if running.next && running.t > 0.3 { PALE } else { 0.0 };
    for mut c in &mut all {
        let now = c.0.alpha();
        if now != want {
            let next = now + (want - now) * (time.delta_secs() * 7.0).min(1.0);
            c.0.set_alpha(if (next - want).abs() < 0.01 { want } else { next });
        }
    }
}

/// What can be heard of the line that is open. It is looked up once for each line, and again when other voices have come or they
/// are switched on or off.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
struct Audible {
    clip: Option<String>,
    now: Option<(bool, Lang, u32)>,
    again: bool,
    /// It has a slow reading of its own, and not only the usual one.
    slowly: bool,
}

impl Audible {
    fn look(&mut self, clip: Option<&str>, has: impl Fn(&str) -> bool, has_slow: impl Fn(&str) -> bool) {
        self.clip = clip.map(String::from);
        self.again = clip.is_some_and(has);
        self.slowly = self.again && clip.is_some_and(has_slow);
    }
}

fn audible(running: Res<Running>, book: Res<Book>, mut all: ResMut<Audible>) {
    let clip = running.question.as_ref().and_then(|q| q.hear.as_deref()).or(running.clip.as_deref());
    let now = Some((book.save.settings.voices, book.to(), changes()));
    if all.clip.as_deref() != clip || all.now != now {
        all.now = now;
        all.look(clip, |id| voice::hears(&book.save, id), |id| voice::hears_slowly(&book.save, id));
    }
}

/// The buttons at the bottom: hear it again, slowly, or get help.
fn listen(
    mut commands: Commands,
    mut running: ResMut<Running>,
    book: Res<Book>,
    audible: Res<Audible>,
    keys: Res<ButtonInput<KeyCode>>,
    mut buttons: Query<(&Wish, &Tap, &mut Node, &mut Visibility)>,
    mut say: MessageWriter<Say>,
    mut effects: MessageWriter<Effect>,
) {
    let open = matches!(running.step, Step::Coming | Step::Open);
    // No button for what nobody has recorded.
    let (again, slowly) = (audible.again, audible.slowly);
    // An order that is read already needs no help to be read.
    let is_read = !again && matches!(running.task(), Some(Task::Serve { .. }));
    let talks = running.exercise == Exercise::Talk && running.clip.is_some();
    let mut wish = None;
    for (w, tap, mut node, mut seen) in &mut buttons {
        // Until the next line of a talk they stay as they are, and nobody can press them.
        if running.next {
            continue;
        }
        let show = match w {
            Wish::Again => again,
            Wish::Slowly => slowly,
            // The raft and the eye are still on their way to each other, and there is nothing to help with yet.
            Wish::Help if running.exercise == Exercise::Causeway && running.step == Step::Coming => false,
            // There is none in the exam.
            Wish::Help if running.own_help || is_read => false,
            Wish::Help => talks || running.task().is_some() && !is_exam(&running),
        };
        // The place of the slow one stays free, or the others would go to and fro between two lines.
        let place = show || *w == Wish::Slowly && again;
        let display = if place { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        seen.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
        if tap.hit && show {
            wish = Some(*w);
        }
    }
    // Keys for computers: R to repeat, S for slowly, H for help.
    let by_key = [(KeyCode::KeyR, Wish::Again), (KeyCode::KeyS, Wish::Slowly), (KeyCode::KeyH, Wish::Help)];
    // Where words are typed these are letters.
    let by_key = by_key.iter().filter(|_| !running.own_help).find(|(k, _)| keys.just_pressed(*k)).map(|k| k.1);
    let asked = std::mem::take(&mut running.asks_help).then_some(Wish::Help);
    let by_key = by_key.filter(|w| *w != Wish::Slowly || slowly);
    let wish = wish.or(by_key).or(asked).filter(|_| !running.next);
    if wish == Some(Wish::Help) && !is_exam(&running) {
        commands.trigger(ShowHow);
    }
    match (wish, audible.clip.as_ref().filter(|_| again)) {
        (Some(Wish::Help), _) if talks => {
            effects.write(Effect::Tap);
            commands.trigger(Helped(Note::Order));
        }
        (Some(Wish::Help), _) if open => {
            if let Some(note) = running.play.as_mut().and_then(Play::help) {
                effects.write(Effect::Tap);
                let task = running.task().cloned();
                if let Some((text, meaning)) = task.and_then(|t| in_words(&book, &note, &t)) {
                    commands.trigger(Speak { text, meaning, ..default() });
                }
                commands.trigger(Helped(note));
            }
        }
        (Some(w @ (Wish::Again | Wish::Slowly)), Some(id)) => {
            say.write(Say { lang: book.to(), id: id.clone(), slow: w == Wish::Slowly });
        }
        _ => {}
    }
}

pub fn is_exam(running: &Running) -> bool {
    running.play.as_ref().is_some_and(|p| p.is_exam())
}

/// The time that is left, as water in the large button. Where nothing can be heard the row of dots empties instead.
fn level(
    running: Res<Running>,
    mut all: Query<(&mut BackgroundGradient, Has<Row>), With<Level>>,
    again: Query<(&Wish, &Node)>,
    mut shown: Local<(i32, bool)>,
) {
    let left = (running.left().unwrap_or(1.0) * 72.0).round() as i32;
    let hears = again.iter().any(|(w, n)| *w == Wish::Again && n.display != Display::None);
    let same = std::mem::replace(&mut *shown, (left, hears)) == (left, hears);
    for (mut g, row) in &mut all {
        if same && !g.0.is_empty() {
            continue;
        }
        let line = percent(left as f32 / 0.72);
        let stops = |full: Color, empty: Color, line| vec![ColorStop::new(full, line), ColorStop::new(empty, line)];
        let water = Color::srgb(0.46, 0.72, 0.70);
        let soon = left < 14;
        g.0 = vec![match row {
            false => LinearGradient::to_top(stops(SEA, if soon { CORAL } else { water }, line)).into(),
            true if hears || left == 72 => LinearGradient::to_right(stops(PAPER, PAPER, line)).into(),
            true => LinearGradient::to_right(stops(if soon { SUN } else { crate::way::DONE }, PAPER, line)).into(),
        }];
    }
}

/// After so many seconds without an answer the first round helps by itself.
const IDLE: f32 = 9.0;

/// The button to hear it again moves until it was pressed or something was answered.
fn nudge(
    time: Res<Time>,
    running: Res<Running>,
    mut buttons: Query<(&Wish, &Tap, &mut UiTransform)>,
    mut on: Local<bool>,
) {
    let was = *on;
    *on = running.nudged
        && running.is_open()
        && !buttons.iter().any(|b| *b.0 == Wish::Again && b.1.hit)
        && (was || running.t < IDLE + 0.5);
    if *on || was {
        let size = if *on { 1.05 + (time.elapsed_secs() * 4.0).sin() * 0.07 } else { 1.0 };
        buttons.iter_mut().filter(|b| *b.0 == Wish::Again).for_each(|mut b| b.2.scale = Vec2::splat(size));
    }
}

/// Seconds for a look at the piece between two tasks.
const LOOKS: f32 = 1.7;

/// Where no round can show the piece, the eye goes there once between two tasks, when half of it is painted.
fn looks(r: &mut Running, book: &Book, place: &str, wide: bool) -> Option<Shot> {
    // A test paints nine tenths until it is passed.
    const HALF: f32 = 0.44;
    // In a talk nobody turns away from who speaks. The piece is seen at its end.
    if r.step != Step::Told || r.looked || r.exercise == Exercise::Talk {
        return None;
    }
    let (unit, stage) = r.play.as_ref()?.round().at?;
    let shot = pieces::at_stake(r, &book.save).filter(|_| PLACES[chapter(unit)] == place)?.1.looks[usize::from(wide)]?;
    let share = book.save.journey()?.painted(unit, stage);
    r.looked = share >= HALF;
    (HALF..0.85).contains(&share).then(|| cards::inside(place, shot, usize::from(wide)))
}

/// Whether the place can be seen, with nothing before it any more.
pub fn may_begin(trip: &Trip, lifted: bool) -> bool {
    lifted && !trip.busy()
}

pub fn run(
    mut commands: Commands,
    time: Res<Time>,
    args: Res<Args>,
    mut running: ResMut<Running>,
    mut book: ResMut<Book>,
    (here, trip, lifted): (Res<Here>, Res<Trip>, Option<Res<Lifted>>),
    (shaders, server): (Res<Shaders>, Res<AssetServer>),
    fonts: Res<Fonts>,
    (mut cast, mut gaze): (ResMut<Cast>, ResMut<Gaze>),
    (mut scene, mut exercise, playing): (ResMut<NextState<Scene>>, ResMut<NextState<Exercise>>, Res<State<Exercise>>),
    mut say: MessageWriter<Say>,
    mut people: Query<&mut Person>,
    (old, said): (Query<Entity, Or<(With<OfTask>, With<Bubble>)>>, Query<Entity, Or<(With<Spoken>, With<Named>)>>),
    (windows, ui, insets): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>, Res<Insets>),
    (pressed, keys): (Query<&Tap, With<GoOn>>, Res<ButtonInput<KeyCode>>),
    onward: Onward,
) {
    let r = &mut *running;
    // The first task waits for the mist and the curtain.
    if r.play.is_none() || !may_begin(&trip, lifted.is_some()) {
        (r.began, r.held) = (false, false);
        return;
    }
    r.t += time.delta_secs();
    let mut first = !std::mem::replace(&mut r.began, true);
    // Nobody says anything before they have come and all of it can be seen, and no time goes by.
    let come = cast.has_come(people.iter(), &server) && shaders.ready();
    if !first && r.waits(come, time.delta_secs()) {
        return;
    }
    if first
        && !std::mem::replace(&mut r.promised, true)
        && let Some(stop) = opens(r, &book)
    {
        (r.step, r.t) = (Step::Goal, 0.0);
        gaze.want = here.shot("wide");
        promise(&mut commands, &fonts, &book, &stop);
        return;
    }
    let mut on = first;
    // Somebody turned the phone or pulled at the window: the same task is laid out anew once that is over.
    let size = windows.single().map_or(r.size, |w| w.size());
    let other = r.size != Vec2::ZERO && ((size - r.size).abs() / r.size.max(Vec2::ONE)).max_element() > 0.06;
    r.turned = if other { r.turned + time.delta_secs() } else { 0.0 };
    let open = matches!(r.step, Step::Coming | Step::Open | Step::Tip | Step::Meet | Step::Pause);
    if r.turned > 0.3 && open && !on && !r.held {
        if r.pictured {
            r.measures(windows.single().ok(), ui.0, &insets);
            commands.trigger(Turned);
            return;
        }
        // It is said once more, and what was talked about comes once more.
        said.iter().for_each(|e| commands.entity(e).try_despawn());
        on = true;
    }
    match r.step {
        _ if on || r.held => {}
        Step::Goal => {
            on = r.t > 5.0 || onward.wants(r.t);
            first = on;
        }
        Step::Meet if r.t > 0.5 && !r.said => {
            r.said = true;
            if let Some(Moment::Meet(Meet::Word { word, .. })) = r.play.as_ref().map(Play::now) {
                if !r.met.iter().any(|w| w.id == word.id) {
                    r.met.push(word);
                }
                say.write(Say { lang: book.to(), id: word.id.clone(), slow: true });
                let text = word.text();
                commands.trigger(Speak {
                    text: text.get(book.to()).into(),
                    meaning: text.get(book.from()).into(),
                    ..default()
                });
                speaks(&mut people, &here, r.roles, Mood::Glad);
            }
        }
        Step::Meet if r.t > if r.fresh { 4.5 } else { 3.0 } || onward.wants_after(0.5, r.t) => {
            let t = r.t;
            on = r.play.as_mut().is_some_and(|p| p.next(t));
        }
        Step::Tip | Step::Pause => {
            let yes = pressed.iter().any(|t| t.hit) || keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]);
            if yes || args.auto && args.hands.is_none() && r.t > 3.5 {
                let t = r.t;
                on = r.play.as_mut().is_some_and(|p| p.next(t));
            }
        }
        Step::Coming if r.t > r.comes - 0.5 && !r.said => {
            r.said = true;
            if r.own_ask {
                return;
            }
            ask(&mut commands, r, &book, &here, &mut say, &mut people);
        }
        Step::Coming if r.t > r.comes => (r.step, r.t) = (Step::Open, 0.0),
        Step::Open if r.left().is_some_and(|l| l <= 0.0) => commands.trigger(Give(Answer::TimeOut)),
        // Who does nothing in the first round may not have heard it, or not know that it can be heard again.
        Step::Open if r.fresh && !r.nudged && r.t > IDLE => {
            r.nudged = true;
            if let Some(id) = r.question.as_ref().and_then(|q| q.hear.clone()).filter(|id| voice::hears(&book.save, id))
            {
                say.write(Say { lang: book.to(), id, slow: false });
            }
        }
        // What is there leaves as it always does, only earlier. A talk has its own pace.
        Step::Told if r.stays < f32::MAX && onward.wants(r.t) => r.stays = r.stays.min(r.t + 0.3),
        Step::Look => on = r.t > LOOKS,
        Step::Told if r.t > r.stays => {
            let t = r.t;
            r.play.iter_mut().for_each(|p| p.spend(t));
            on = true;
        }
        _ => {}
    }
    if !on && !r.held {
        return;
    }
    if !r.held {
        old.iter().for_each(|e| commands.entity(e).try_despawn());
        if let Some(look) = looks(r, &book, here.place, windows.iter().any(|w| w.width() > w.height() * 1.2)) {
            (r.step, r.t) = (Step::Look, 0.0);
            gaze.want = [look; 2];
            return;
        }
        if !r.open(here.has_water(), |id| voice::hears(&book.save, id), &book.save) {
            scene.set(Scene::Festival);
            return;
        }
        r.roles = match &r.play {
            Some(play) if r.exercise == Exercise::Talk => Roles::talk(play),
            _ => None,
        }
        .unwrap_or_else(|| Roles::of(r.task(), host(here.place)));
        r.measures(windows.single().ok(), ui.0, &insets);
        cast.ask(r.roles.first, r.roles.second);
        people.iter_mut().for_each(|mut p| (p.look, p.mood) = (None, Mood::Calm));
        if first {
            // Everybody comes before the first task of a round is shown.
            r.held = true;
            gaze.want = here.talk(&r.roles.all(), None, r.shape, r.free.top);
            return;
        }
    }
    (r.held, r.t) = (false, 0.0);
    // The same one again is no change, or it would tidy up in the middle of its work.
    if *playing.get() != r.exercise {
        exercise.set(r.exercise);
    }
    let low = windows.single().is_ok_and(|w| labels::is_low(w.size() / ui.0));
    let high = windows.single().map_or(845.0, |w| w.height() / ui.0);
    if r.step == Step::Tip
        && let Some(Moment::Meet(Meet::Tip(point))) = r.play.as_ref().map(Play::now)
        && !tip(
            &mut commands,
            &fonts,
            &book,
            point,
            (r.shape > 1.2, low, high < 760.0),
            (is_under(r.shape * high, r.free), r.shape * high - r.free.left - r.free.right),
        )
    {
        // Not every point is explained to everybody.
        r.play.as_mut().map(|p| p.next(0.0));
        r.began = false;
        return;
    }
    if r.step == Step::Pause
        && let Some(play) = &r.play
        && let Moment::Pause(part) = play.now()
    {
        let screen = Vec2::new(r.shape * high, high);
        let what = (part.part - 1, part.tasks);
        parts::pause(&mut commands, &fonts, &book, what, &parts::of(play.round()), screen, Scene::Round);
    }
    if r.exercise != Exercise::None {
        commands.trigger(Asked(r.exercise));
    } else {
        let mut shown = None;
        if let Some(Moment::Meet(Meet::Word { word, .. })) = r.play.as_ref().map(Play::now) {
            shown = word.drawn.then(|| here.show());
            commands.trigger(Met(word));
        }
        gaze.want = here.talk(&r.roles.all(), shown, r.shape, r.free.top);
        if r.step == Step::Tip {
            // Whoever tells it is above the card, or beside it.
            let ((second, who), wide) = (r.roles.taker(), r.shape > 1.2);
            let top = |(second, who)| here.stand(second, who).translation + Vec3::Y * (tall(who) + 0.03);
            let head = if low {
                // Both of them, for the card would lie on the other one.
                let all: Vec<Vec3> = r.roles.all().into_iter().map(top).collect();
                let high = all.iter().map(|h| h.y).fold(f32::MIN, f32::max);
                (all.iter().sum::<Vec3>() / all.len() as f32).with_y(high)
            } else {
                top((second, who))
            };
            let screen = Vec2::new(windows.single().map_or(r.shape * 390.0, |w| w.width() / ui.0), high);
            let (spot, deep) = match () {
                () if low => (beside_card(screen, r.low.unwrap_or_default()), 5.4),
                () if wide => (Vec2::new(-0.42, 0.36), 4.6),
                () if high < 760.0 => (Vec2::new(0.0, 1.0 - 2.0 * (r.free.top + 14.0).max(40.0) / high), 6.2),
                () => (Vec2::new(0.0, 1.0 - 2.0 * (r.free.top + 14.0).max(84.0) / high), 4.9),
            };
            gaze.hold(here.shot("talk")[usize::from(wide)], head, spot, deep, r.shape);
        }
    }
    // The game may be closed at any time.
    if let Some(play) = &r.play {
        book.save.keep_open(play);
    }
}

/// The stop that begins with this round.
fn opens(r: &Running, book: &Book) -> Option<path::Stop> {
    let play = r.play.as_ref()?;
    let (id, stage) = play.round().at?;
    let new = !book.save.journey().is_some_and(|j| j.finished(id, 0) || j.passed.contains_key(id));
    let begins = stage == 0 && play.progress().0 == 0 && play.tally().met == 0;
    (new && begins).then(|| finale::stop_of(id, book)).flatten()
}

/// What the player will be able to do, in the words that the end of the unit takes up again.
fn promise(commands: &mut Commands, fonts: &Fonts, book: &Book, stop: &path::Stop) {
    let all = Node {
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::End,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let card = Node {
        max_width: px(340),
        // Above the dots.
        margin: UiRect::bottom(px(70)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::axes(px(24), px(16)),
        row_gap: px(6),
        border_radius: BorderRadius::all(px(28)),
        ..default()
    };
    commands.spawn((OfTask, Free, all, GlobalZIndex(4), Pickable::IGNORE)).with_children(|p| {
        p.spawn((Moves::up(0.2), ui::unseen(), paper(PAPER), card)).with_children(|p| {
            p.spawn(label(tr(book, "unit.soon"), &fonts.bold, 15.0, SEA));
            let size = if stop.units.len() > 1 { 17.0 } else { 21.0 };
            p.spawn((label(finale::goals(stop, book), &fonts.bold, size, INK), TextLayout::justify(Justify::Center)));
        });
    });
}

/// Whom the sentence to lay is for, if that has to be known.
pub fn whom(book: &Book, question: &Question) -> String {
    let hint = question.hint.filter(|_| matches!(question.task, Task::Build { .. }));
    hint.map_or(String::new(), |h| tr(book, &format!("hint.{h:?}").to_lowercase()).into())
}

/// Says or shows what is asked.
fn ask(
    commands: &mut Commands,
    r: &Running,
    book: &Book,
    here: &Here,
    say: &mut MessageWriter<Say>,
    people: &mut Query<&mut Person>,
) {
    let Some(q) = &r.question else { return };
    if let Some(id) = q.hear.clone() {
        say.write(Say { lang: book.to(), id, slow: book.save.settings.slow });
    } else if let Some(text) = q.read.clone() {
        commands.trigger(Speak { text, meaning: whom(book, q), ..default() });
    } else if let Task::Odd { .. } = q.task {
        commands.trigger(Speak { text: tr(book, "how.odd").into(), small: true, ..default() });
    }
    speaks(people, here, r.roles, Mood::Calm);
}

/// What was to be heard and cannot be played after all is read, and the time for the answer begins again.
fn unheard(
    mut commands: Commands,
    mut news: MessageReader<Unheard>,
    mut running: ResMut<Running>,
    book: Res<Book>,
    here: Res<Here>,
    mut say: MessageWriter<Say>,
    mut people: Query<&mut Person>,
) {
    for Unheard(id) in news.read() {
        let r = &mut *running;
        let (Some(play), Some(q), Step::Coming | Step::Open) = (&mut r.play, &mut r.question, r.step) else { continue };
        if q.hear.as_ref() != Some(id) {
            continue;
        }
        play.silent = true;
        // A line to repeat is there to be read already.
        let Moment::Task(Ask { hear: None, read, seconds, .. }) = play.now() else { continue };
        (q.hear, q.read, q.seconds) = (None, read, seconds.map(|s| s as f32));
        if r.step == Step::Open {
            r.t = 0.0;
        }
        if r.said && !r.own_ask {
            ask(&mut commands, r, &book, &here, &mut say, &mut people);
        }
    }
}

/// One speaks to the player, and the other one looks at who speaks.
fn speaks(people: &mut Query<&mut Person>, here: &Here, roles: Roles, mood: Mood) {
    let (second, who) = roles.taker();
    let face = here.stand(second, who).translation + Vec3::Y * tall(who) * 0.75;
    for mut p in people.iter_mut() {
        p.speaks = roles.voice == Some(p.who);
        p.look = (roles.voice.is_some() && !p.speaks).then_some(face);
        if p.look.is_some() {
            p.act = Some("listen");
        }
        p.mood = mood;
    }
}

/// The text of the clip that a task plays.
fn said(task: &Task) -> Option<falatide_core::content::Text> {
    match task {
        Task::Pick { word, .. } | Task::Find { word, .. } => Some(word.text()),
        Task::Serve { order, .. } => Some(order.text()),
        Task::Say { line } => Some(line.text()),
        Task::Notice { notice, .. } => Some(notice.text.clone()),
        Task::Reply { reply, .. } => a1().line(&reply.hear).map(|l| l.text()),
        _ => None,
    }
}

/// An ending such as -as stays on one line. The font has no hyphen that never breaks, so a joiner that nobody sees
/// follows the plain one.
fn joined(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut before = ' ';
    for c in text.chars() {
        out.push(c);
        if c == '-' && !before.is_alphanumeric() {
            out.push('\u{2060}');
        }
        before = c;
    }
    out
}

/// A text is measured in the width it has, but laid out in whole pixels. A line that just fits is broken then, and the
/// last one has no room on its card.
const AS_MEASURED: LayoutConfig = LayoutConfig { use_rounding: false };

/// The rule is large, and an example stands apart with its meaning below it. The point of an example and the words that
/// a sentence names are strong and coloured.
fn part(p: &mut ChildSpawnerCommands, fonts: &Fonts, part: &card::Part) {
    let write = |p: &mut ChildSpawnerCommands, text: &card::Pieces, size: f32| {
        p.spawn((label("", &fonts.text, size, INK), AS_MEASURED)).with_children(|p| {
            for (words, point) in text {
                let (f, colour) = if *point { (&fonts.bold, SEA) } else { (&fonts.text, INK) };
                p.spawn((TextSpan::new(joined(words)), ui::font(f, size), TextColor(colour)));
            }
        });
    };
    let (text, meaning) = match part {
        card::Part::Rule(text) => return write(p, text, 19.0),
        card::Part::More(text) => return write(p, text, 15.0),
        card::Part::Example { text, meaning } => (text, meaning),
    };
    let node = Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::new(px(12), px(10), px(6), px(7)),
        border: UiRect::left(px(4)),
        border_radius: BorderRadius::all(px(8)),
        ..default()
    };
    let look = (BackgroundColor(crate::way::OPEN), BorderColor::all(SEA), Pickable::IGNORE);
    p.spawn((node, look)).with_children(|p| {
        write(p, text, 17.0);
        if !meaning.is_empty() {
            p.spawn((label(joined(meaning), &fonts.text, 15.0, QUIET), AS_MEASURED));
        }
    });
}

/// How wide a card is on a phone held sideways, and how far from the right edge.
const LOW_CARD: f32 = 640.0;
const LOW_SIDE: f32 = 12.0;

/// How wide a card is there, with so much room for it: the narrowest low window has less than usual.
fn low_card(across: f32) -> f32 {
    LOW_CARD.min(across - 2.0 * LOW_SIDE)
}

/// Whether a phone held sideways has so little room beside a card that people stand below it.
fn is_under(wide: f32, free: Insets) -> bool {
    wide - free.left - free.right - LOW_CARD - LOW_SIDE < 170.0
}

/// Where the heads of those who tell something go on such a phone, from -1 to 1: beside the card, or at its left below it.
fn beside_card(screen: Vec2, free: Insets) -> Vec2 {
    let (x, top) = if is_under(screen.x, free) {
        (free.left + 122.0, 268.0)
    } else {
        ((free.left + screen.x - free.right - LOW_CARD - LOW_SIDE) / 2.0, 125.0)
    };
    Vec2::new(x / screen.x * 2.0 - 1.0, 1.0 - top / screen.y * 2.0)
}

/// How many parts of a card stand in its left half, below the title, so that both halves are about as high.
fn half_of(title: &str, parts: &[card::Part]) -> usize {
    // A letter is about half as wide as it is high, and a half has room for so much.
    const WIDE: f32 = 286.0;
    let high = |letters: usize, size: f32| (letters as f32 * size * 0.52 / WIDE).ceil() * size * 1.2;
    let count = |text: &card::Pieces| text.iter().map(|t| t.0.chars().count()).sum::<usize>();
    let all: Vec<f32> = parts
        .iter()
        .map(|p| match p {
            card::Part::Rule(text) => high(count(text), 19.0),
            card::Part::More(text) => high(count(text), 15.0),
            card::Part::Example { text, meaning } => {
                high(count(text), 17.0) + high(meaning.chars().count(), 15.0) + 13.0
            }
        })
        .map(|h| h + 6.0)
        .collect();
    let head = 24.0 + high(title.chars().count(), 21.0);
    let higher = |n: &usize| (head + all[..*n].iter().sum::<f32>()).max(all[*n..].iter().sum());
    // The rule stays with its title.
    (1..=parts.len()).min_by(|a, b| higher(a).total_cmp(&higher(b))).unwrap_or(parts.len())
}

/// A page about how the language works. False if there is none for this player.
fn tip(
    commands: &mut Commands,
    fonts: &Fonts,
    book: &Book,
    point: &str,
    (wide, low, short): (bool, bool, bool),
    // Below the card stand people, and it has so much room.
    (under, across): (bool, f32),
) -> bool {
    let Some(note) = a1().note(point, book.direction()) else { return false };
    let all = Node {
        width: percent(100),
        height: percent(100),
        // Below the face of the one who tells it, or beside it.
        align_items: if wide { AlignItems::End } else { AlignItems::Center },
        justify_content: match wide {
            true if low && under => JustifyContent::Start,
            true => JustifyContent::Center,
            false => JustifyContent::End,
        },
        flex_direction: FlexDirection::Column,
        row_gap: px(14),
        ..default()
    };
    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(14),
        margin: UiRect {
            right: if low {
                px(LOW_SIDE)
            } else if wide {
                percent(5)
            } else {
                px(0)
            },
            top: px(if low && under { 8 } else { 0 }),
            ..default()
        },
        ..default()
    };
    commands.spawn((OfTask, Free, all, GlobalZIndex(4), Pickable::IGNORE)).with_children(|p| {
        p.spawn((column, Pickable::IGNORE)).with_children(|p| {
            p.spawn((
                Covers("sheet"),
                Moves::up(0.2),
                ui::unseen(),
                paper(PAPER),
                Node {
                    width: px(if low { low_card(across) } else { 350.0 }),
                    flex_direction: if low { FlexDirection::Row } else { FlexDirection::Column },
                    justify_content: JustifyContent::SpaceBetween,
                    padding: if low {
                        UiRect::axes(px(22), px(14))
                    } else {
                        UiRect::axes(px(24), px(if short { 13 } else { 20 }))
                    },
                    border_radius: BorderRadius::all(px(28)),
                    ..default()
                },
            ))
            .with_children(|p| {
                let of_a_kind = |low: bool| Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(if short { 6 } else { 9 }),
                    flex_basis: if low { percent(48) } else { Val::Auto },
                    ..default()
                };
                let parts = note.parts();
                // A phone held sideways has two halves for them.
                let first = if low { half_of(&note.title, &parts) } else { parts.len() };
                p.spawn((of_a_kind(low), Pickable::IGNORE)).with_children(|p| {
                    p.spawn(label(tr(book, "tip"), &fonts.bold, 15.0, SEA));
                    let title = label(joined(&note.title), &fonts.bold, if short { 21.0 } else { 25.0 }, INK);
                    p.spawn((title, AS_MEASURED));
                    parts[..first].iter().for_each(|t| part(p, fonts, t));
                });
                if low {
                    p.spawn((of_a_kind(low), Pickable::IGNORE))
                        .with_children(|p| parts[first..].iter().for_each(|t| part(p, fonts, t)));
                }
            });
            big_button(p, fonts, tr(book, "go-on"), 0.9);
            // Room for the dots.
            p.spawn(Node { height: px(34), ..default() });
        });
    });
    true
}

fn give(
    on: On<Give>,
    mut commands: Commands,
    mut running: ResMut<Running>,
    mut book: ResMut<Book>,
    mut people: Query<&mut Person>,
    mut effects: MessageWriter<Effect>,
    mut say: MessageWriter<Say>,
) {
    let r = &mut *running;
    if r.step != Step::Open {
        return;
    }
    let (Some(play), t) = (&mut r.play, r.t) else { return };
    let Some(outcome) = play.answer(&mut book.save, on.0.clone(), t, now()) else {
        // In a test the task waits for who walked away.
        if let Some(q) = r.question.as_mut().filter(|_| play.is_left_alone()) {
            q.seconds = None;
        }
        return;
    };
    book.save.keep_open(play);
    book.keep();
    debug!("{} answers are kept", play.results().len());
    if r.exercise == Exercise::Talk {
        // Nothing is right or wrong. The scene shows where it leads, and says when that is over.
        (r.step, r.t, r.stays) = (Step::Told, 0.0, f32::MAX);
        commands.trigger(Came { answer: on.0.clone(), outcome });
        return;
    }
    let right = matches!(outcome.mark, Mark::Right | Mark::Noted);
    let near = outcome.mark == Mark::Near;
    r.t = 0.0;
    if near {
        // The task stays open, and the time starts anew.
        if let Some(q) = &mut r.question {
            q.second_try = true;
        }
    } else {
        r.step = Step::Told;
        r.stays = if right { 1.9 } else { 2.9 };
    }
    if right {
        effects.write(Effect::Right(outcome.combo.saturating_sub(1)));
    } else if outcome.mark != Mark::Skipped {
        effects.write(if near { Effect::Near } else { Effect::Wrong });
    }
    let two = people.iter().count() > 1;
    for mut p in &mut people {
        p.mood = match outcome.feel {
            Feel::Glad => Mood::Glad,
            Feel::Wow => Mood::Wow,
            Feel::Calm => Mood::Calm,
            Feel::Sorry => Mood::Sorry,
        };
        // The one who asked is the happiest about it, and the other one shares it.
        let own = p.second == r.roles.taker().0;
        p.act = Some(match (right, near) {
            // Hands reach for what comes, and now and then there is a cheer.
            (true, _) if own && r.exercise != Exercise::Catch && !outcome.combo.is_multiple_of(3) => "take",
            (true, _) if own => r.cheer(p.who, joy(p.second, two)),
            (true, _) => "nod",
            (_, true) => "shake-head",
            _ if own => "think",
            _ => "sorry",
        });
        p.speaks = r.roles.voice == Some(p.who);
    }
    if let Some(id) = outcome.say.clone() {
        say.write(Say { lang: book.to(), id, slow: false });
    }
    let task = r.question.as_ref().map(|q| q.task.clone());
    let note = outcome.note.as_ref().zip(task.as_ref()).and_then(|(n, t)| in_words(&book, n, t));
    match (&outcome.answer, note) {
        _ if r.own_ask => {}
        (Some(a), note) => {
            let (text, mut meaning) = (a.text.clone(), a.meaning.clone());
            // What was just read as the question is not said again, where there is hardly room above two heads.
            if matches!(task, Some(Task::Build { .. })) && text.len() + meaning.len() > 90 {
                meaning.clear();
            }
            // What another word means is written on the thing itself, and beside the right sentence nothing is wrong.
            let other = matches!(outcome.note, Some(Note::Another(_) | Note::Piece { .. }));
            let more = note.filter(|_| !other).map(|n| n.0);
            let more = more.or_else(|| a.voice.as_ref().map(|v| tr(&book, "note.voice").replace("{text}", v)));
            r.stays += if more.is_some() { 1.6 } else { 0.0 };
            let known = matches!(task, Some(Task::Build { .. }));
            commands.trigger(Speak { text, meaning, more, known, ..default() });
        }
        (None, Some((text, meaning))) => {
            commands.trigger(Speak {
                text,
                meaning,
                small: true,
                more: Some(tr(&book, "try.second").into()),
                ..default()
            });
        }
        _ => {}
    }
    commands.trigger(Came { answer: on.0.clone(), outcome });
}

/// A note as the player reads it: a line, and one below it.
pub fn in_words(book: &Book, note: &Note, task: &Task) -> Option<(String, String)> {
    let word = |id: &str| a1().word(id).map_or(String::new(), |w| w.text().get(book.to()).to_string());
    let say = |key: &str, name: &str, value: &str| tr(book, key).replace(&format!("{{{name}}}"), value);
    let one = |text: String| Some((text, String::new()));
    match note {
        Note::Spelling => one(tr(book, "accents").into()),
        Note::Another(id) => {
            let meaning = a1().word(id).map_or(String::new(), |w| w.text().get(book.from()).to_string());
            one(say("note.another", "word", &word(id)).replace("{meaning}", &meaning))
        }
        Note::Group(name) => one(say("note.group", "group", tr(book, &format!("group.{name}")))),
        Note::Piece { piece, .. } => one(say("note.piece", "piece", piece)),
        Note::Short => one(tr(book, "note.short").into()),
        Note::Tray(slips) => one(match slips.first()? {
            Slip::Wrong { word: id } => say("tray.wrong", "word", &word(id)),
            Slip::Number { word: id, .. } => say("tray.number", "word", &word(id)),
            Slip::Missing { .. } => tr(book, "tray.missing").into(),
        }),
        Note::Start(text) => Some((format!("{text}\u{2026}"), tr(book, "note.typo").into())),
        Note::Order => said(task).map(|t| (t.get(book.to()).to_string(), String::new())),
        Note::Next(_) | Note::Not(_) => None,
    }
}

/// Puts a speech bubble at the head of a person, in place of the one before.
#[derive(Event, Clone, Debug, Default)]
pub struct Speak {
    pub text: String,
    pub meaning: String,
    /// A line at the end, in the colour of notes.
    pub more: Option<String>,
    /// Who says it, if not the one whose voice is heard in this task.
    pub who: Option<Who>,
    /// For whole sentences of the interface.
    pub small: bool,
    /// Its meaning was just read as the question, so it can go where there is no room.
    pub known: bool,
}

/// What a bubble says that was just read.
#[derive(Component)]
struct Known;

#[derive(Component)]
pub struct Bubble {
    who: Option<Who>,
    /// How often it had to become flatter, because it covered a face.
    flat: usize,
    /// Seconds in which it covers one.
    covers: f32,
}

fn speak(
    on: On<Speak>,
    mut commands: Commands,
    fonts: Res<Fonts>,
    running: Res<Running>,
    old: Query<Entity, With<Bubble>>,
) {
    old.iter().for_each(|e| commands.entity(e).try_despawn());
    if on.text.is_empty() {
        return;
    }
    let place = Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..default() };
    commands
        .spawn((
            Only(Scene::Round),
            Bubble { who: on.who.or(running.roles.voice), flat: 0, covers: 0.0 },
            // Moved without a new layout, because the eye never stands still.
            UiTransform::default(),
            place,
            GlobalZIndex(3),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                Moves::up(0.15),
                ui::unseen(),
                paper(PAPER),
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(18), px(11)),
                    // Long ones get wider, or they would be too high for the room over a head.
                    max_width: px(if on.text.len() > 44 || on.text.len() + on.meaning.len() > 70 { 340 } else { 270 }),
                    row_gap: px(2),
                    border_radius: BorderRadius { bottom_left: px(5).into(), ..BorderRadius::all(px(22)) },
                    ..default()
                },
            ))
            .with_children(|p| {
                let size = match on.text.chars().count() {
                    _ if on.small => 18.0,
                    0..=26 => 25.0,
                    27..=44 => 21.0,
                    _ => 18.0,
                };
                p.spawn(label(ui::whole(&on.text), &fonts.bold, size, INK));
                if !on.meaning.is_empty() {
                    let mut meaning = p.spawn(label(ui::whole(&on.meaning), &fonts.text, 17.0, QUIET));
                    if on.known {
                        meaning.insert(Known);
                    }
                }
                if let Some(more) = &on.more {
                    p.spawn(label(ui::whole(more), &fonts.bold, 15.0, SEA));
                }
            });
        });
}

/// What is said stays beside the head of who says it.
fn bubble(
    (ui, insets): (Res<UiScale>, Res<Insets>),
    here: Res<Here>,
    windows: Query<&Window, With<PrimaryWindow>>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    people: Query<&Person>,
    things: Query<(&Touchable, &GlobalTransform), Without<Flies>>,
    time: Res<Time>,
    mut all: Query<(&mut Bubble, &mut UiTransform, &ComputedNode, &Children)>,
    mut papers: Query<(&mut Node, &Children), With<Moves>>,
    mut texts: Query<&mut TextFont>,
    mut known: Query<&mut Node, (With<Known>, Without<Moves>)>,
) {
    if all.is_empty() {
        return;
    }
    let (Ok(w), Ok(eye)) = (windows.single(), eye.single()) else { return };
    let screen = w.size() / ui.0;
    let free = insets.units(w, ui.0).inside(screen, 10.0);
    // Heads with their hats, which nothing may cover.
    let head = |p: &Person| {
        let at = here.stand(p.second, p.who).translation + Vec3::Y * (tall(p.who) - 0.26);
        covers(at, Vec2::new(0.24, 0.29), eye, w.size(), ui.0)
    };
    let heads: Vec<Rect> = people.iter().filter_map(head).collect();
    let things: Vec<Rect> = things.iter().filter_map(|(t, at)| t.covers(at, eye, w.size(), ui.0)).collect();
    for (mut b, mut n, size, inside) in &mut all {
        let who = people.iter().find(|p| Some(p.who) == b.who).or_else(|| people.iter().find(|p| !p.second));
        let Some(own) = who.and_then(head) else { continue };
        let size = size.size() * size.inverse_scale_factor();
        let at = beside(own, size, &heads, &things, free);
        n.translation = Val2::px(at.x, at.y);
        let own = Rect::from_corners(at, at + size);
        let on_face = heads.iter().any(|h| own.intersect(*h).size().min_element() > 2.0);
        b.covers = if on_face && size.x > 1.0 { b.covers + time.delta_secs() } else { 0.0 };
        if b.covers < 0.1 {
            continue;
        }
        // Where even small letters have no room, what was just read goes.
        let short = over_the_short(&heads, free);
        if b.flat >= if short.is_some() { 2 } else { FLAT.len() } {
            let lines = inside.iter().filter_map(|e| papers.get(e).ok()).flat_map(|p| p.1.iter());
            for line in lines {
                if let Ok(mut node) = known.get_mut(line) {
                    node.display = Display::None;
                }
            }
            continue;
        }
        // Too high for the room over the heads: wider, and then with smaller letters. Held sideways a phone has no room
        // over them, but beside them.
        let side = beside_all(&heads, free).filter(|_| labels::is_low(screen)).filter(|_| b.flat < 2);
        // Below a camera hole there is no room over a tall one, but over whoever is not as tall.
        let side = side.or(short.filter(|_| b.flat < 2));
        let (wide, letters) = side.map_or(FLAT[b.flat], |s| (s, [18.0, 15.0][b.flat]));
        (b.flat, b.covers) = (b.flat + 1, 0.0);
        for e in inside.iter() {
            let Ok((mut node, lines)) = papers.get_mut(e) else { continue };
            node.max_width = px(wide.min(free.width()));
            node.padding = UiRect::axes(px(16), px(8));
            for line in lines.iter() {
                if let Ok(mut font) = texts.get_mut(line)
                    && let FontSize::Px(now) = font.font_size
                    && now > letters
                {
                    font.font_size = FontSize::Px(if now > 17.0 { letters } else { 15.0 });
                }
            }
        }
    }
}

/// How wide a bubble may be beside all heads on a phone held sideways, on the side that has more room.
fn beside_all(heads: &[Rect], free: Rect) -> Option<f32> {
    let (from, to) = heads.iter().fold((f32::MAX, 0.0_f32), |a, h| (a.0.min(h.min.x), a.1.max(h.max.x)));
    let room = (from - free.min.x).max(free.max.x - to) - 8.0;
    (room >= 170.0).then_some(room.min(340.0))
}

/// How wide a bubble may be beside a head that reaches up to the free edge, over the others.
fn over_the_short(heads: &[Rect], free: Rect) -> Option<f32> {
    /// Of two lines over a head, and of three small ones.
    const LEAST: [f32; 2] = [72.0, 80.0];
    let tall = heads.iter().min_by(|a, b| a.min.y.total_cmp(&b.min.y)).filter(|h| h.min.y - free.min.y < LEAST[0])?;
    let sides = [(free.min.x, tall.min.x - 4.0), (tall.max.x + 4.0, free.max.x)];
    let clear = |(from, to): &(f32, f32)| {
        heads.iter().filter(|h| h.max.x > *from && h.min.x < *to).all(|h| h.min.y - free.min.y > LEAST[1])
    };
    let wide = sides.iter().filter(|s| clear(s)).map(|(from, to)| to - from).fold(0.0, f32::max);
    (wide >= 165.0).then_some(wide.min(340.0))
}

/// How wide a bubble may be that covers a face, and how large its letters are, step by step.
const FLAT: [(f32, f32); 3] = [(350.0, 21.0), (370.0, 18.0), (460.0, 15.0)];

/// Where a bubble goes: to the right of the head, over it, or to the left, and if somebody is there, over all.
/// Where there is a choice it leaves the things free too.
fn beside(own: Rect, size: Vec2, heads: &[Rect], things: &[Rect], free: Rect) -> Vec2 {
    let clear = |at: &Vec2, of: &[Rect]| {
        let r = Rect::from_corners(*at, *at + size).inflate(3.0);
        let inside = at.x >= free.min.x && at.x + size.x <= free.max.x && at.y >= free.min.y;
        inside && of.iter().all(|h| r.intersect(*h).is_empty())
    };
    // Beside the head of a tall one it may be lower, but never above the edge of the screen or below a camera hole.
    let right = Vec2::new(own.max.x - 2.0, (own.min.y + own.height() * 0.30 - size.y).max(free.min.y));
    let over = Vec2::new(own.center().x - 12.0, own.min.y - size.y - 6.0);
    let left = Vec2::new(own.min.x + 2.0 - size.x, right.y);
    let fits = |at: Vec2| Vec2::new(at.x.clamp(free.min.x, (free.max.x - size.x).max(free.min.x)), at.y);
    // Over the head, but away from the neighbour.
    let aside = Vec2::new(own.center().x + 14.0 - size.x, over.y);
    let all = [right, over, fits(over), left, aside, fits(aside), fits(left)];
    let top = heads.iter().map(|h| h.min.y).fold(own.min.y, f32::min);
    let high = fits(Vec2::new(over.x, (top - size.y - 6.0).max(free.min.y)));
    // Beside the head without touching it, where nothing is free above.
    let (first, last) = heads.iter().fold((own.min.x, own.max.x), |a, h| (a.0.min(h.min.x), a.1.max(h.max.x)));
    let sides = [own.max.x + 4.0, own.min.x - 4.0 - size.x, first - 4.0 - size.x, last + 4.0];
    // Or at an edge, over somebody who is not as tall.
    let next = sides.into_iter().chain([free.min.x, free.max.x - size.x]).map(|x| Vec2::new(x, right.y));
    let next: Vec<Vec2> = next.collect();
    let found =
        all.into_iter().chain([high]).chain(next.iter().copied()).find(|at| clear(at, heads) && clear(at, things));
    let least = |at: &Vec2| {
        let r = Rect::from_corners(*at, *at + size);
        heads.iter().map(|h| r.intersect(*h)).filter(|r| !r.is_empty()).map(|r| r.size().element_product()).sum::<f32>()
    };
    found.or_else(|| all.into_iter().chain(next).find(|at| clear(at, heads))).unwrap_or_else(|| {
        let own = [high, fits(right), fits(left)];
        own.into_iter().min_by(|a, b| least(a).total_cmp(&least(b))).unwrap_or(high)
    })
}

/// From 0 to 1 and back, for what hops.
pub fn hop(k: f32) -> f32 {
    (k.clamp(0.0, 1.0) * PI).sin()
}

/// Where the bubble of an answer ends up in a test, with as much room as its text needs.
#[cfg(test)]
pub fn bubble_of(text: &str, meaning: &str, own: Rect, heads: &[Rect], things: &[Rect], free: Rect, low: bool) -> Rect {
    let rows = |text: &str, size: f32, wide: f32| (text.chars().count() as f32 * size * 0.58 / wide).ceil().max(1.0);
    let most = if text.len() > 44 || text.len() + meaning.len() > 70 { 340.0 } else { 270.0 };
    let first = match text.chars().count() {
        0..=26 => 25.0,
        27..=44 => 21.0,
        _ => 18.0,
    };
    let size = |wide: f32, letters: f32, small: f32, pad: Vec2| {
        let inner = wide - 2.0 * pad.x;
        let long = (text.chars().count() as f32 * letters).max(meaning.chars().count() as f32 * small) * 0.58;
        let high = rows(text, letters, inner) * letters + rows(meaning, small, inner) * small;
        Vec2::new(long.min(inner), high * 1.3 + 2.0) + 2.0 * pad
    };
    let short = over_the_short(heads, free);
    let side = beside_all(heads, free).filter(|_| low).or(short);
    let steps = (0..FLAT.len()).map(|i| match side {
        Some(s) if i < 2 => (s, [18.0, 15.0][i]),
        _ => FLAT[i],
    });
    let steps = steps.map(|(w, l)| size(w.min(free.width()), l.min(first), 15.0, Vec2::new(16.0, 8.0)));
    let mut all = std::iter::once(size(most, first, 17.0, Vec2::new(18.0, 11.0))).chain(steps).map(|size| {
        let at = beside(own, size, heads, things, free);
        Rect::from_corners(at, at + size)
    });
    let clear = |r: &Rect| heads.iter().all(|h| r.intersect(*h).size().min_element() <= 2.0);
    let last = all.clone().next_back().unwrap();
    all.find(clear).unwrap_or(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::play::Said;

    /// Of a screen without holes and bars.
    fn edges(screen: Vec2) -> Rect {
        Insets::default().inside(screen, 10.0)
    }

    /// The heads of these people with their hats, as large as `bubble` takes them.
    fn heads(here: &Here, people: &[(bool, Who)], shot: &Shot, screen: Vec2) -> Vec<Rect> {
        let on = |p: Vec3| shot.sees(p, screen.x / screen.y).map(|s| Vec2::new(s.x + 1.0, 1.0 - s.y) / 2.0 * screen);
        let head = |(second, who): &(bool, Who)| {
            let at = here.stand(*second, *who).translation + Vec3::Y * (tall(*who) - 0.26);
            let (middle, side) = (on(at)?, on(at + shot.turn() * Vec3::X * 0.24)?);
            let unit = (side.x - middle.x) / 0.24;
            Some(Rect::from_center_half_size(middle, Vec2::new(0.24, 0.29) * unit))
        };
        people.iter().filter_map(head).collect()
    }

    /// Phones with their holes and bars, in units of the interface: an iPhone both ways, and an Android phone with a hole.
    const PHONES: [(Vec2, [f32; 4]); 4] = [
        (Vec2::new(390.0, 845.0), [0.0, 59.0, 0.0, 34.0]),
        (Vec2::new(845.0, 390.0), [59.0, 0.0, 59.0, 21.0]),
        (Vec2::new(390.0, 845.0), [0.0, 43.0, 0.0, 26.0]),
        (Vec2::new(390.0, 693.0), [0.0, 26.0, 0.0, 26.0]),
    ];

    #[test]
    fn a_bubble_stands_below_the_camera_hole_and_covers_no_face() {
        let two = [(false, Who::Lia), (true, Who::Marta)];
        let all: [&[(bool, Who)]; 4] = [
            &[(false, Who::Lia)],
            &two,
            &[(false, Who::Bruno), (true, Who::Rosa)],
            &[(false, Who::Marta), (true, Who::Teo)],
        ];
        let mut bad = Vec::new();
        for (screen, holes) in PHONES {
            let holes = Insets::new(holes);
            let (shape, free) = (screen.x / screen.y, holes.inside(screen, 10.0));
            for (here, people) in ["harbour", "market"].map(Here::at).iter().flat_map(|h| all.map(|p| (h, p))) {
                let things = crate::table::four(here);
                let boards = crate::boards::spots(here);
                let table = |spots: &[Vec3], size| {
                    crate::table::flatter(here, people, (shape, holes.top), spots, size, f32::MAX)
                        [usize::from(shape > 1.2)]
                };
                let views = [
                    ("things", table(&things, Vec2::new(0.26, 0.42))),
                    ("boards", table(&boards, crate::boards::REACH)),
                    ("talk", here.talk(people, None, shape, holes.top)[0]),
                ];
                for (name, shot) in views {
                    let heads = heads(here, people, &shot, screen);
                    // A word, a word with its group, and a sentence.
                    for size in [Vec2::new(130.0, 74.0), Vec2::new(225.0, 95.0), Vec2::new(350.0, 95.0)] {
                        // Held sideways it is as wide as there is room beside the heads, and higher for that.
                        let most = if shape > 1.2 { beside_all(&heads, free).unwrap() } else { 350.0 };
                        let size = Vec2::new(size.x.min(most), size.y * (size.x / most).max(1.0));
                        for own in &heads {
                            let at = beside(*own, size, &heads, &[], free);
                            let r = Rect::from_corners(at, at + size);
                            let what = format!("{screen} {} {name} {people:?} {size}: {at} {heads:?}", here.place);
                            let over = heads.iter().map(|h| r.intersect(*h).size().min_element()).fold(0.0, f32::max);
                            if !(free.contains(r.min) && free.contains(r.max)) || over > 2.0 {
                                bad.push(format!("{over:.0} {what}"));
                            }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
    }

    #[test]
    fn a_question_at_the_harbour_stands_below_the_camera_hole_and_over_nobody() {
        let here = Here::at("harbour");
        for (screen, holes) in PHONES.into_iter().filter(|p| p.0.x < p.0.y) {
            let free = Insets::new(holes).inside(screen, 10.0);
            for who in [Who::Marta, Who::Teo, Who::Bruno, Who::Nuno, Who::Rosa] {
                let heads = heads(&here, &[(false, Who::Lia), (true, who)], &crate::causeway::SHOTS[0], screen);
                for line in a1().lines() {
                    // The longest of the four, in letters of 18 or 15.
                    let letters = Lang::ALL.iter().map(|l| line.text().get(*l).chars().count()).max().unwrap_or(0);
                    let high = |wide: f32, size: f32| {
                        ((letters as f32 * size * 0.52 / (wide - 32.0)).ceil() + 0.2) * size * 1.2 + 16.0
                    };
                    let most = over_the_short(&heads, free);
                    // The solution is as long, and where its meaning has no room too it goes.
                    let all = match most {
                        Some(w) => vec![Vec2::new(w, high(w, 18.0)), Vec2::new(w, high(w, 15.0))],
                        None => FLAT.map(|(w, l)| Vec2::new(w.min(free.width()), high(w.min(free.width()), l))).into(),
                    };
                    let clear = |size: &Vec2| {
                        let at = beside(heads[1], *size, &heads, &[], free);
                        let r = Rect::from_corners(at, at + *size);
                        heads.iter().all(|h| r.intersect(*h).size().min_element() <= 2.0) && r.min.y >= free.min.y
                    };
                    assert!(all.iter().any(clear), "{screen} {who:?} {}: {most:?} {all:?} {heads:?}", line.id);
                }
            }
        }
    }

    #[test]
    fn dots_are_round_and_all_of_them_have_room() {
        for count in 1..=40 {
            // The narrowest leaves this to them beside the keys.
            let narrow = low_row(Vec2::new(611.0, 390.0), Insets::default());
            assert!((140.0..150.0).contains(&narrow), "{narrow}");
            for low in [None, Some(LOW_ROW), Some(narrow)] {
                let (gap, widest, size, rows) = room_for(count, low);
                let row = count.div_ceil(rows) as f32 * (size + gap) - gap + 2.0 * SIDE;
                assert!(row <= widest + 0.01 && widest <= low.unwrap_or(330.0) + 0.51, "{count}: {row} of {widest}");
                // A ring keeps its hole.
                assert!(size >= 5.5, "{count}: {size}");
                // Of three rows none leaves the picture.
                assert!(rows as f32 * (size + 3.0) - 3.0 + 14.0 <= 44.0, "{count}: {rows} rows of {size}");
            }
        }
        assert_eq!([14, 23, 34].map(|n| room_for(n, None).2.round()), [12.0, 10.0, 7.0]);
    }

    #[test]
    fn a_card_held_sideways_has_no_empty_half() {
        for direction in falatide_core::Direction::all() {
            for note in a1().units.iter().flat_map(|u| u.about.keys()).filter_map(|id| a1().note(id, direction)) {
                let parts = note.parts();
                let left = half_of(&note.title, &parts);
                assert!(left >= 1 && (left < parts.len() || parts.len() == 1), "{}: {left}", note.title);
            }
        }
    }

    #[test]
    fn a_bubble_finds_room_beside_every_face() {
        let head = |x: f32, y: f32| Rect::from_center_half_size(Vec2::new(x, y), Vec2::new(42.0, 50.0));
        let covers = |at: Vec2, size: Vec2, heads: &[Rect]| {
            let own = Rect::from_corners(at, at + size);
            heads.iter().any(|h| own.intersect(*h).size().min_element() > 0.0)
        };
        for screen in
            [Vec2::new(390.0, 693.0), Vec2::new(390.0, 845.0), Vec2::new(867.0, 390.0), Vec2::new(1280.0, 800.0)]
        {
            for own in [head(screen.x * 0.35, 190.0), head(screen.x * 0.6, 170.0), head(60.0, 200.0)] {
                let heads = [own, head(own.center().x + 110.0, 215.0)];
                for size in [Vec2::new(200.0, 40.0), Vec2::new(270.0, 90.0), Vec2::new(350.0, 104.0)] {
                    let at = beside(own, size, &heads, &[], edges(screen));
                    assert!(!covers(at, size, &heads), "{screen} {own:?} {size}: {at}");
                    assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + size.x <= screen.x, "{screen} {size}: {at}");
                }
            }
        }
    }

    #[test]
    fn a_word_with_hyphens_is_not_broken() {
        assert_eq!(ui::whole("é cor-de-rosa - sim-"), "é cor-\u{2060}de-\u{2060}rosa -\u{2005}\u{2060}sim-");
        assert_eq!(ui::whole("The boat is eleven years old."), "The boat is eleven years\u{2005}\u{2060}old.");
        assert_eq!(ui::whole("Good afternoon!"), "Good afternoon!");
    }

    #[test]
    fn an_ending_keeps_its_hyphen() {
        assert_eq!(joined("sardinha, -as; “-ão” e bem-vindo"), "sardinha, -\u{2060}as; “-\u{2060}ão” e bem-vindo");
    }

    fn book() -> Book {
        Book::open(&Args { auto: true, ..default() })
    }

    #[test]
    fn nothing_holds_a_round_up_for_long_after_an_answer() {
        // A slow phone, and somebody who never comes.
        for frame in [0.016, 0.1, 0.4] {
            for (at, most) in [(1, SHORT + 0.5), (7, SHORT + 0.5), (0, f32::MAX)] {
                let mut r = Running { at, step: Step::Coming, comes: 1.2, ..default() };
                let (mut passed, mut stood) = (0.0, 0.0);
                while passed < 200.0 && r.t < r.comes {
                    r.t += frame;
                    passed += frame;
                    stood += if r.waits(false, frame) { frame } else { 0.0 };
                }
                assert!(stood <= most && r.t >= r.comes, "{at} {frame}: {stood}");
                assert!(at > 0 || stood >= STUCK, "the first task waits for everybody: {stood}");
            }
        }
    }

    #[test]
    fn the_command_line_finds_a_round() {
        let args = |game: &str, unit: Option<&str>, stage| Args {
            game: (!game.is_empty()).then(|| game.into()),
            unit: unit.map(String::from),
            stage,
            ..default()
        };
        assert_eq!(named(&args("", None, None), "harbour"), None);
        assert_eq!(named(&args("counter", None, None), "cafe"), Some(Goal::Stage("u04", 3)));
        assert_eq!(named(&args("lookout", None, None), "market"), Some(Goal::Stage("u07", 1)));
        assert_eq!(named(&args("", Some("u05"), Some(2)), "harbour"), Some(Goal::Stage("u05", 1)));
        assert_eq!(named(&args("exam", None, None), "harbour"), Some(Goal::Exam));
        assert_eq!(named(&args("counter", Some("u01"), None), "harbour"), None);
    }

    #[test]
    fn a_long_bubble_has_room_beside_the_heads_of_a_low_screen() {
        // Two at a table, as large as they are on 640x360 and on 800x360.
        for (screen, x) in [(Vec2::new(693.0, 390.0), 380.0), (Vec2::new(867.0, 390.0), 430.0)] {
            let head = |x: f32| Rect::from_center_half_size(Vec2::new(x, 62.0), Vec2::new(46.0, 55.0));
            let heads = [head(x - 55.0), head(x + 55.0)];
            let wide = beside_all(&heads, edges(screen)).unwrap();
            // The longest sentence in letters of 18, and what it means.
            let size = Vec2::new(
                wide,
                ((90.0 * 9.6 / (wide - 32.0)).ceil() + (90.0 * 8.0 / (wide - 32.0)).ceil()) * 21.0 + 18.0,
            );
            for own in heads {
                let at = beside(own, size, &heads, &[], edges(screen));
                let r = Rect::from_corners(at, at + size);
                assert!(heads.iter().all(|h| r.intersect(*h).is_empty()), "{screen} {size}: {at}");
                assert!(at.min_element() >= 0.0 && r.max.x <= screen.x && r.max.y < 268.0, "{screen} {size}: {at}");
            }
        }
    }

    #[test]
    fn heads_are_free_of_a_card_held_sideways() {
        let hole = Insets::new([59.0, 0.0, 59.0, 21.0]);
        for (wide, free) in [(693.0, 0.0), (760.0, 0.0), (867.0, 0.0), (844.0, 1.0)] {
            let (screen, free) = (Vec2::new(wide, 390.0), if free > 0.0 { hole } else { Insets::default() });
            let at = (beside_card(screen, free) * Vec2::new(1.0, -1.0) + 1.0) / 2.0 * screen;
            // Two of them, 0.76 m apart and 5.4 m away.
            let heads = Rect::new(at.x - 74.0, at.y, at.x + 74.0, at.y + 66.0);
            let top = if is_under(wide, free) { 8.0 } else { 0.0 };
            let card = Rect::new(wide - free.right - LOW_SIDE - LOW_CARD, top, wide, 256.0);
            assert!(
                heads.min.x >= free.left && heads.max.y < 340.0 && heads.intersect(card).is_empty(),
                "{wide}: {heads:?}"
            );
        }
    }

    #[test]
    fn a_bubble_never_covers_a_face() {
        let head = |x: f32, y: f32| Rect::from_center_half_size(Vec2::new(x, y), Vec2::new(48.0, 58.0));
        let screen = Vec2::new(390.0, 845.0);
        for size in [Vec2::new(110.0, 60.0), Vec2::new(270.0, 110.0)] {
            for heads in [
                vec![head(140.0, 260.0)],
                vec![head(140.0, 300.0), head(250.0, 240.0)],
                vec![head(260.0, 300.0), head(120.0, 250.0)],
            ] {
                let at = beside(heads[0], size, &heads, &[], edges(screen));
                let r = Rect::from_corners(at, at + size);
                assert!(heads.iter().all(|h| r.intersect(*h).is_empty()), "{size} {heads:?}: {at}");
                assert!(at.min_element() >= 10.0 && r.max.x <= 380.0, "{size}: {at}");
            }
        }
    }

    #[test]
    fn everybody_speaks_with_their_own_voice() {
        use Who::*;
        let unit = a1().unit("u05").unwrap();
        let order = |who| Task::Serve { order: unit.orders.iter().find(|o| o.who == who).unwrap(), shelf: vec![] };
        let roles = |t: &Task, home| Roles::of(Some(t), home);
        let word = Task::Write { word: &unit.words[0] };
        assert_eq!(roles(&word, Bruno), Roles { first: Bruno, second: Some(Lia), voice: Some(Lia) });
        assert_eq!(roles(&word, Lia), Roles { first: Lia, second: None, voice: Some(Lia) });
        assert_eq!(roles(&order(Nuno), Bruno), Roles { first: Bruno, second: Some(Nuno), voice: Some(Nuno) });
        assert_eq!(roles(&order(Lia), Bruno).taker(), (true, Lia));
        let own = roles(&order(Rosa), Rosa);
        assert_eq!((own.second, own.taker()), (None, (false, Rosa)), "she asks for herself, and Lia stands aside");
        let say = |who| Task::Say { line: a1().lines().find(|l| l.who == Some(who)).unwrap() };
        assert_eq!(roles(&say(Marta), Lia), Roles { first: Lia, second: Some(Marta), voice: Some(Marta) });
        assert_eq!(roles(&say(You), Bruno).voice, None, "the player speaks");
    }

    #[test]
    fn later_stages_give_a_little_less_each() {
        let steps: Vec<f32> = (1..=24).map(|n| won(n as f32, 24) - won((n - 1) as f32, 24)).collect();
        assert!(steps[0] == 0.125 && steps.windows(2).all(|w| w[1] < w[0] && w[1] > 0.02), "{steps:?}");
        assert_eq!((outwards(0.0), outwards(won(24.0, 24))), (0.0, 1.0));
        // Every tenth of a stage is a step outwards.
        let small: Vec<f32> = (0..=240).map(|n| outwards(won(n as f32 / 10.0, 24))).collect();
        assert!(small.windows(2).all(|w| w[1] > w[0]), "{small:?}");
    }

    #[test]
    fn what_was_won_stays_and_grows_with_every_stage() {
        use falatide_core::{fsrs::Grade, progress::Now};
        for to in [Lang::Pt, Lang::Br] {
            // To somebody who speaks Portuguese a place is one stop, and to the others three.
            let mut save = Save { started: true, ..Save::default() };
            save.settings.from = if to == Lang::Br { Lang::Pt } else { Lang::En };
            save.settings.to = to;
            let all = stops(a1(), save.direction());
            let mine: Vec<_> = all.iter().filter(|s| PLACES[chapter(s.id)] == "cafe").map(|s| s.id).collect();
            let mut before = life(&save, "cafe");
            assert_eq!(before, 0.0);
            let mut steps = vec![];
            for id in &mine {
                for stage in 0..STAGES {
                    save.journey_mut().finish(id, stage);
                    let now = life(&save, "cafe");
                    assert!(now > before, "{id} {stage}: {before} {now}");
                    steps.push(now - before);
                    before = now;
                }
            }
            assert_eq!(before, 1.0, "all of it at the end");
            let each = 1.0 / steps.len() as f32;
            assert!(steps.iter().all(|s| (s - each).abs() < 1e-3), "each has a piece of its own: {steps:?}");
            assert_eq!(life(&save, "harbour"), 0.0);
            // A year later everything is forgotten, and the town keeps its colour.
            let late = Now { secs: 366 * 86_400, ..now() };
            save.journey_mut().learn("coffee", Grade::Again, late);
            save.journey_mut().learn("coffee", Grade::Again, Now { secs: late.secs * 2, ..late });
            assert_eq!(life(&save, "cafe"), 1.0);
        }
    }

    #[test]
    fn every_stage_with_scenes_is_played_to_its_end() {
        let mut book = book();
        for (stop, stage) in
            [("u01", 0), ("u01", 1), ("u04", 1), ("u04", 3), ("u05", 1), ("u01", 7), ("u01", 4), ("u02", 5), ("u03", 6)]
        {
            let goal = Goal::Stage(stop, stage);
            let round = made(&book.save, goal, 3, false).unwrap();
            assert_eq!(Goal::of(&round), goal);
            let play = Some(Play::new(round, book.direction(), &book.save.settings));
            let mut r = Running { play, ..default() };
            let mut asked = 0;
            while r.open(false, |_| true, &Save::default()) {
                let play = r.play.as_mut().unwrap();
                if matches!(r.step, Step::Meet | Step::Tip) {
                    assert!(play.next(3.0));
                    continue;
                }
                asked += 1;
                assert!(r.exercise.is_made() && r.exercise != Exercise::Catch && asked < 60);
                if play.next(1.0) {
                    // The end of a talk.
                    continue;
                }
                let all = [Answer::Choose(0), Answer::Ready, Answer::Type("x".into()), Answer::Said(Said::Close)];
                let told = all.into_iter().find_map(|a| play.answer(&mut book.save, a, 2.0, now()));
                assert!(told.is_some(), "{stop} {stage}: {:?}", play.now());
            }
            assert!(asked > 2, "{stop} {stage}: {asked}");
            assert!(r.play.unwrap().finish(&mut book.save, now()).is_some());
        }
    }

    #[test]
    fn notes_are_told_in_the_language_of_the_player() {
        let book = book();
        let order = &a1().unit("u05").unwrap().orders[0];
        let task = Task::Serve { order, shelf: vec![] };
        let told = |n: Note| in_words(&book, &n, &task).unwrap().0;
        assert_eq!(told(Note::Tray(vec![Slip::Wrong { word: "boat".into() }])), "I did not ask for this: o barco");
        assert!(told(Note::Order).starts_with("Tenho sede!"));
        assert_eq!(told(Note::Group("food".into())), "The other three: food");
    }

    /// Every page about how the language works, with its button to go on.
    #[test]
    fn a_page_about_the_language_is_seen_whole() {
        let mut bad = Vec::new();
        for (screen, holes) in crate::laid::SCREENS {
            let mut app = crate::laid::app(screen, holes);
            let (wide, low) = (screen.x > screen.y * 1.2, labels::is_low(screen));
            for direction in falatide_core::Direction::all() {
                let mut book = Book::open(&Args { auto: true, ..default() });
                (book.save.settings.from, book.save.settings.to) = (direction.from(), direction.to());
                for point in a1().tips.iter().filter(|t| t.0 == direction.to()).map(|t| t.1.id.as_str()) {
                    let fonts = Fonts { bold: default(), text: default() };
                    let shape = (wide, low, screen.y < 760.0);
                    let mut commands = app.world_mut().commands();
                    if !tip(
                        &mut commands,
                        &fonts,
                        &book,
                        point,
                        shape,
                        (is_under(screen.x, holes), screen.x - holes.left - holes.right),
                    ) {
                        continue;
                    }
                    (0..2).for_each(|_| app.update());
                    let what = format!("{screen} {} {} {}", holes.top, direction.key(), point);
                    let words = crate::laid::words_cut_off(&mut app, screen, holes);
                    let found = crate::laid::cut_off(&mut app, screen, holes).into_iter().chain(words);
                    bad.extend(found.map(|b| format!("{what}: {b}")));
                    crate::laid::clear(&mut app);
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

    #[test]
    fn the_buttons_leave_the_picture_of_a_piece_and_come_back() {
        let mut app = App::new();
        app.init_resource::<Time>().init_resource::<Running>().init_resource::<UiScale>();
        app.insert_resource(Insets::new([0.0, 0.0, 0.0, 34.0])).add_systems(Update, sinks);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let e = app.world_mut().spawn((Controls::default(), UiTransform::default())).id();
        let mut after = |step: Step, seconds: f32| {
            let mut r = app.world_mut().resource_mut::<Running>();
            (r.step, r.t) = (step, 0.0);
            for _ in 0..(seconds / 0.05).round() as usize {
                app.world_mut().resource_mut::<Running>().t += 0.05;
                app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_millis(50));
                app.update();
            }
            let Val::Px(y) = app.world().get::<UiTransform>(e).unwrap().translation.y else { panic!("no pixels") };
            y
        };
        assert_eq!(after(Step::Open, 1.0), 0.0);
        assert_eq!(after(Step::Told, 1.0), 0.0);
        // Long before the look is over, and further than the buttons are high over the bar of a phone.
        assert!(after(Step::Look, 0.4) >= 34.0 + 122.0);
        assert!(after(Step::Look, LOOKS) >= 34.0 + 122.0);
        assert!(after(Step::Coming, 0.2) >= 34.0 + 122.0, "the eye is still there");
        assert_eq!(after(Step::Coming, 1.0), 0.0);
    }

    #[test]
    fn only_a_line_that_was_read_slowly_has_the_snail() {
        let (usual, slow) = (["u01-l01", "u01-l02"], ["u01-l01"]);
        let look = |clip: Option<&str>| {
            let mut all = Audible::default();
            all.look(clip, |id| usual.contains(&id), |id| slow.contains(&id));
            (all.again, all.slowly)
        };
        assert_eq!(look(Some("u01-l01")), (true, true));
        assert_eq!(look(Some("u01-l02")), (true, false));
        assert_eq!(look(Some("u01-l03")), (false, false));
        assert_eq!(look(None), (false, false));
    }

    /// Between a line with a slow reading and one without, no button moves. The place of the snail stays free, and neither a
    /// finger there nor its key says anything.
    #[test]
    fn no_button_moves_when_the_snail_goes() {
        for screen in [Vec2::new(390.0, 845.0), Vec2::new(845.0, 390.0)] {
            let mut app = crate::laid::app(screen, Insets::default());
            crate::laid::with_fingers(&mut app);
            let there = |mut all: Query<&mut Moves>| all.iter_mut().for_each(|mut m| (m.t, m.wait) = (1.0, 0.0));
            app.add_message::<Say>().add_message::<Effect>().add_systems(Update, (there, listen).chain());
            let (book, tasks) = crate::laid::exam(Direction::DEFAULT);
            let task = tasks.into_iter().find(|t| matches!(t, Task::Notice { .. })).unwrap();
            let running = crate::laid::asks(&task, Exercise::Letter);
            let fonts = Fonts { bold: default(), text: default() };
            board(&mut app.world_mut().commands(), &fonts, &Pictures::blank(), &running);
            app.insert_resource(book).insert_resource(running);
            let mut places = Vec::new();
            for slowly in [true, false, true] {
                app.insert_resource(Audible { clip: Some("one".into()), again: true, slowly, ..default() });
                (0..3).for_each(|_| app.update());
                let world = app.world_mut();
                let all: Vec<(Wish, Entity)> =
                    world.query::<(&Wish, Entity)>().iter(world).map(|(w, e)| (*w, e)).collect();
                let of = |wish: Wish| all.iter().find(|w| w.0 == wish).unwrap().1;
                places.push([Wish::Help, Wish::Again, Wish::Slowly].map(|w| crate::laid::rect(&app, of(w))));
                let seen = app.world().get::<Visibility>(of(Wish::Slowly)) != Some(&Visibility::Hidden);
                assert_eq!(seen, slowly);
                let said = |app: &mut App| {
                    let all: Vec<bool> =
                        app.world_mut().resource_mut::<Messages<Say>>().drain().map(|s| s.slow).collect();
                    all
                };
                let at = crate::laid::rect(&app, of(Wish::Slowly)).center();
                crate::laid::finger(&mut app, at);
                assert_eq!(said(&mut app), vec![true; usize::from(slowly)], "{screen} by finger");
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyS);
                app.update();
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
                assert_eq!(said(&mut app), vec![true; usize::from(slowly)], "{screen} by key");
                let at = crate::laid::rect(&app, of(Wish::Again)).center();
                crate::laid::finger(&mut app, at);
                assert_eq!(said(&mut app), [false], "{screen}");
            }
            assert!(places.iter().all(|p| *p == places[0] && p[1].size().min_element() > 60.0), "{places:?}");
        }
    }

    /// It is not looked up in every picture, but when the line is another one or the voices are switched off or on.
    #[test]
    fn what_can_be_heard_is_looked_up_once_for_each_line() {
        #[derive(Resource, Default)]
        struct Looked(usize);
        let mut app = App::new();
        let (book, _) = crate::laid::exam(Direction::DEFAULT);
        app.init_resource::<Audible>().init_resource::<Looked>().insert_resource(book).init_resource::<Running>();
        let count = |all: Res<Audible>, mut n: ResMut<Looked>| n.0 += usize::from(all.is_changed());
        app.add_systems(Update, (audible, count).chain());
        let rest = |app: &mut App| {
            (0..20).for_each(|_| app.update());
            std::mem::take(&mut app.world_mut().resource_mut::<Looked>().0)
        };
        rest(&mut app);
        assert_eq!(rest(&mut app), 0);
        app.world_mut().resource_mut::<Running>().clip = Some("u01-l01".into());
        assert_eq!(rest(&mut app), 1);
        app.world_mut().resource_mut::<Running>().clip = Some("u01-l02".into());
        assert_eq!(rest(&mut app), 1);
        let on = app.world().resource::<Book>().save.settings.voices;
        app.world_mut().resource_mut::<Book>().save.settings.voices = !on;
        assert_eq!(rest(&mut app), 1);
    }
}
