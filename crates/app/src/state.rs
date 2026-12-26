// SPDX-License-Identifier: Apache-2.0
//! The running game: the save, the open screen and the round in play.

use crate::{
    options::{Options, Theme},
    sound::{self, Effect},
};
use dioxus::{core::spawn_forever, prelude::*};
use falatide_core::{
    content::{a1, Ending},
    path::{open_stops, stops, Game, Stop, CHECKPOINT, PASS, STAGES},
    progress::{sample, Look, Now, Report, Save, Tally},
    rng::Rng,
    round::{grade, Cue, Maker, Meet, Round, Task},
    store::Store,
    Direction, Lang,
};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    First,
    Town,
    Practise,
    Album,
    Me,
    Play,
    Done,
}

impl Screen {
    pub const TABS: [(Screen, &'static str); 4] = [
        (Screen::Town, "tab.town"),
        (Screen::Practise, "tab.practise"),
        (Screen::Album, "tab.album"),
        (Screen::Me, "tab.me"),
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The name of the game and how it is played.
    Intro,
    Meet(usize),
    Task(usize),
    Talk,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub right: bool,
    /// The spelling with its accents, when they were left out.
    pub note: Option<String>,
    /// Caught at the last moment.
    pub near: bool,
    /// Time ran out.
    pub late: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Play {
    pub round: Round,
    pub phase: Phase,
    pub combo: u32,
    pub tally: Tally,
    pub verdict: Option<Verdict>,
    /// Tasks before any were asked again.
    pub planned: usize,
    pub ending: Option<Ending>,
    began: Instant,
    shown: Instant,
}

/// What the last round came to.
#[derive(Clone, Debug, PartialEq)]
pub struct Done {
    pub game: Game,
    pub at: Option<(&'static str, usize)>,
    pub tally: Tally,
    pub report: Report,
    /// Percent right in a checkpoint or exam.
    pub percent: Option<u8>,
    pub ending: Option<Ending>,
}

#[derive(Clone, Copy)]
pub struct App {
    pub save: Signal<Save>,
    pub screen: Signal<Screen>,
    pub play: Signal<Option<Play>>,
    pub done: Signal<Option<Done>>,
    /// The stop shown on the map.
    pub stop: Signal<usize>,
    pub leaving: Signal<bool>,
    pub save_failed: Signal<bool>,
    /// A theme given at start, which is not saved.
    pub theme: Signal<Option<Theme>>,
    pub stops: Memo<Vec<Stop>>,
    writer: Signal<Arc<Mutex<Store>>>,
}

pub fn now() -> Now {
    let local = chrono::Local::now();
    Now::at(local.timestamp(), i64::from(local.offset().local_minus_utc()))
}

impl App {
    pub fn create(options: &Options) -> App {
        let direction = Direction::new(options.from.unwrap_or(Lang::En), options.to.unwrap_or(Lang::Pt));
        let direction = direction.unwrap_or(Direction::DEFAULT);
        let (store, save) = match options.sample {
            Some(count) => (Store::memory(), sample(direction, &stops(a1(), direction), count, now())),
            None => {
                let store = Store::at(options.data_dir.clone().unwrap_or_else(crate::files::data_dir));
                let save = store.load();
                (store, save)
            }
        };
        let started = save.started;
        let save = Signal::new(save);
        let stops = Memo::new(move || {
            let settings = save.read().settings.clone();
            stops(a1(), Direction::new(settings.from, settings.to).unwrap_or(Direction::DEFAULT))
        });
        let mut app = App {
            save,
            screen: Signal::new(if started { Screen::Town } else { Screen::First }),
            play: Signal::new(None),
            done: Signal::new(None),
            stop: Signal::new(0),
            leaving: Signal::new(false),
            save_failed: Signal::new(false),
            theme: Signal::new(options.theme),
            stops,
            writer: Signal::new(Arc::new(Mutex::new(store))),
        };
        app.stop.set(app.open_stops() - 1);
        match (options.play, options.screen.as_deref()) {
            (Some((stop, stage)), _) if stop < app.stops.peek().len() && stage < STAGES => app.play_stage(stop, stage),
            (_, Some("practise")) => app.screen.set(Screen::Practise),
            (_, Some("album")) => app.screen.set(Screen::Album),
            (_, Some("me")) => app.screen.set(Screen::Me),
            (_, Some("tide")) => app.play_tide(),
            (_, Some("exam")) => app.play_exam(),
            _ => {}
        }
        app
    }

    pub fn look(&self) -> Look {
        match *self.theme.read() {
            Some(Theme::Light) => Look::Light,
            Some(Theme::Dark) => Look::Dark,
            None => self.save.read().settings.look,
        }
    }

    pub fn open_stops(&self) -> usize {
        let save = self.save.peek();
        save.journey().map_or(1, |j| open_stops(&self.stops.peek(), j))
    }

    /// Changes the save and writes it to disk without holding the screen up.
    pub fn change(&mut self, change: impl FnOnce(&mut Save)) {
        let mut copy = self.save.with_mut(|save| {
            change(save);
            // The number is set here, so writes that overtake each other are told apart.
            save.writes += 1;
            save.clone()
        });
        let (writer, mut failed) = (self.writer.peek().clone(), self.save_failed);
        spawn_forever(async move {
            let written = tokio::task::spawn_blocking(move || {
                copy.writes -= 1;
                writer.lock().is_ok_and(|store| store.save(&mut copy).is_ok())
            });
            let ok = written.await.unwrap_or(false);
            if *failed.peek() == ok {
                failed.set(!ok);
            }
        });
    }

    pub fn go(&mut self, screen: Screen) {
        sound::stop();
        self.screen.set(screen);
    }

    fn make(&self, make: impl FnOnce(&mut Maker) -> Round) -> Round {
        let save = self.save.peek();
        let stops = self.stops.peek();
        let (blank, now) = (Default::default(), now());
        let journey = save.journey().unwrap_or(&blank);
        let rng = Rng::new(now.secs as u64 ^ save.writes << 32);
        make(&mut Maker { course: a1(), stops: &stops, direction: save.direction(), journey, now, rng })
    }

    pub fn play_stage(&mut self, stop: usize, stage: usize) {
        let round = self.make(|m| m.stage(stop, stage));
        self.begin(round);
    }

    pub fn play_tide(&mut self) {
        let round = self.make(|m| m.high_tide());
        self.begin(round);
    }

    pub fn play_exam(&mut self) {
        let round = self.make(|m| m.exam());
        self.begin(round);
    }

    pub fn begin(&mut self, round: Round) {
        self.leaving.set(false);
        self.play.set(Some(Play {
            planned: round.tasks.len(),
            round,
            phase: Phase::Intro,
            combo: 0,
            tally: Tally::default(),
            verdict: None,
            ending: None,
            began: Instant::now(),
            shown: Instant::now(),
        }));
        self.screen.set(Screen::Play);
    }

    /// Books an answer to the open task.
    pub fn answer(&mut self, verdict: Verdict) {
        let now = now();
        let mut effects = Effect::Wrong;
        let mut learned = Vec::new();
        {
            let mut play = self.play.write();
            let Some(play) = play.as_mut() else { return };
            let Phase::Task(i) = play.phase else { return };
            if play.verdict.is_some() {
                return;
            }
            let task = play.round.tasks[i].clone();
            let quick = play.shown.elapsed() < Duration::from_secs(4);
            for key in task.keys() {
                let save = self.save.peek();
                let card = save.journey().and_then(|j| j.cards.get(&key));
                // A sentence shows the use of words, but one slip in it does not condemn them all.
                let whole = !matches!(task, Task::Build { .. } | Task::Say { .. });
                if whole || verdict.right || key.starts_with('#') {
                    learned
                        .push((key, grade(verdict.right, verdict.note.is_some(), quick, card.map_or(0, |c| c.seen))));
                }
                play.tally.reviewed += u32::from(card.is_some_and(|c| c.due <= now.secs));
            }
            if verdict.right {
                play.combo += 1;
                play.tally.right += 1;
                play.tally.combo = play.tally.combo.max(play.combo);
                let heard =
                    matches!(&task, Task::Pick { cue: Cue::Hear(_), .. } | Task::Find { .. } | Task::Serve { .. });
                play.tally.heard += u32::from(heard || matches!(&task, Task::Notice { notice, .. } if notice.heard));
                play.tally.typed += u32::from(matches!(task, Task::Write { .. } | Task::Fill { .. }));
                effects = Effect::Right(play.combo);
            } else {
                play.combo = 0;
                play.tally.wrong += 1;
                // Asked once more at the end, except in tests.
                let test = matches!(play.round.game, Game::Checkpoint | Game::Exam);
                if !test && i < play.planned {
                    play.round.tasks.push(task);
                }
            }
            play.verdict = Some(verdict);
        }
        self.effect(effects);
        self.save.with_mut(|save| {
            let journey = save.journey_mut();
            learned.iter().for_each(|(key, grade)| journey.learn(key, *grade, now));
        });
    }

    pub fn effect(&self, effect: Effect) {
        if self.save.peek().settings.effects {
            sound::effect(effect);
        }
    }

    /// Plays a clip of the learned language.
    pub fn say(&self, id: &str, slow: bool) {
        let save = self.save.peek();
        if save.settings.voices {
            sound::say(save.settings.to, id, slow || save.settings.slow);
        }
    }

    /// Whether the player can hear voices, so a clip can stand for its text.
    pub fn hears(&self) -> bool {
        let save = self.save.read();
        save.settings.voices && sound::has_voice(save.settings.to)
    }

    /// Moves on from the introduction, a new word or an answered task.
    pub fn next(&mut self) {
        let finished = {
            let mut play = self.play.write();
            let Some(play) = play.as_mut() else { return };
            let after_meet = if play.round.talk.is_some() { Phase::Talk } else { Phase::Task(0) };
            let next = match play.phase {
                Phase::Intro if play.round.meet.is_empty() => after_meet,
                Phase::Intro => Phase::Meet(0),
                Phase::Meet(i) => {
                    if let Some(Meet::Word { .. }) = play.round.meet.get(i) {
                        play.tally.met += 1;
                    }
                    if i + 1 < play.round.meet.len() {
                        Phase::Meet(i + 1)
                    } else {
                        after_meet
                    }
                }
                Phase::Task(i) => Phase::Task(i + 1),
                Phase::Talk => Phase::Task(usize::MAX),
            };
            play.phase = next;
            play.verdict = None;
            play.shown = Instant::now();
            matches!(next, Phase::Task(i) if i >= play.round.tasks.len())
        };
        if finished {
            self.finish();
        }
    }

    fn finish(&mut self) {
        let Some(mut play) = self.play.write().take() else { return };
        // A phone left lying around does not count as study.
        let most = 45 * (play.round.tasks.len() + play.round.meet.len() + 8) as u64;
        play.tally.seconds = play.began.elapsed().as_secs().min(most) as u32;
        let now = now();
        let (game, tally) = (play.round.game, play.tally.clone());
        let percent = (tally.right * 100).checked_div(tally.right + tally.wrong).map(|p| p as u8);
        let percent = percent.filter(|_| matches!(game, Game::Checkpoint | Game::Exam));
        let passed = percent.is_none_or(|p| p >= PASS);
        let mut report = None;
        self.change(|save| {
            let journey = save.journey_mut();
            let mut first = false;
            if let (Some((unit, stage)), true) = (play.round.at, passed) {
                first = journey.finish(unit, stage);
                if stage == CHECKPOINT {
                    let best = journey.passed.entry(unit.into()).or_default();
                    *best = (*best).max(percent.unwrap_or(0));
                }
            }
            if let (Game::Exam, Some(p)) = (game, percent) {
                journey.exam = Some(journey.exam.unwrap_or(0).max(p));
            }
            report = Some(save.finish_round(&tally, first, now));
        });
        let Some(report) = report else { return };
        self.effect(if passed { Effect::Win } else { Effect::Splash });
        self.done.set(Some(Done { game, at: play.round.at, tally, report, percent, ending: play.ending }));
        self.stop.set(self.open_stops() - 1);
        self.go(Screen::Done);
    }

    /// Notes how a conversation ended.
    pub fn end_talk(&mut self, unit: &str, step: &str, ending: Ending) {
        if let Some(play) = self.play.write().as_mut() {
            play.ending = Some(ending);
        }
        let key = format!("{unit}-{step}");
        self.save.with_mut(|save| {
            save.journey_mut().endings.insert(key);
        });
    }

    /// Counts a choice in a conversation as something said.
    pub fn said(&mut self) {
        let mut play = self.play.write();
        if let Some(play) = play.as_mut() {
            play.combo += 1;
            play.tally.right += 1;
            play.tally.combo = play.tally.combo.max(play.combo);
        }
    }

    pub fn leave(&mut self) {
        self.leaving.set(false);
        self.play.set(None);
        // Answers given so far are kept.
        self.change(|_| {});
        self.go(Screen::Town);
    }

    /// The system Back button and Escape. Returns false when there is nowhere to go back to.
    pub fn back(&mut self) -> bool {
        let screen = *self.screen.peek();
        match screen {
            Screen::Play => {
                let asking = *self.leaving.peek();
                self.leaving.set(!asking);
                true
            }
            Screen::Town | Screen::First => false,
            _ => {
                self.go(Screen::Town);
                true
            }
        }
    }
}
