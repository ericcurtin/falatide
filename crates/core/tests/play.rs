// SPDX-License-Identifier: Apache-2.0
//! Players who give real answers to real rounds, in every direction, until the exam is passed; and
//! one who presses anything at all.

use falatide_core::{
    badges::Badge,
    content::a1,
    level::Level,
    path::{stops, Game, Stop, PASS, STAGES},
    plan::hours_done,
    play::{endings, Answer, End, Mark, Moment, Note, Outcome, Play, Said},
    progress::{Journey, Now, Points, Save},
    rng::Rng,
    round::{offers_repeat, pieces, what_next, Maker, Next, Round, Task},
    Direction,
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::atomic::Ordering::Relaxed,
};

fn now(day: i64, secs: i64) -> Now {
    Now { secs: day * 86_400 + 36_000 + secs, day }
}

fn save(direction: Direction) -> Save {
    let mut save = Save::default();
    (save.settings.from, save.settings.to) = (direction.from(), direction.to());
    save
}

fn make(all: &[Stop], save: &Save, seed: u64, at: Now, run: impl FnOnce(&mut Maker) -> Round) -> Play {
    let blank = Journey::default();
    let direction = save.direction();
    let journey = save.journey().unwrap_or(&blank);
    let mut maker = Maker { course: a1(), stops: all, direction, journey, now: at, rng: Rng::new(seed) };
    Play::new(run(&mut maker), direction, &save.settings)
}

fn plain(text: &str) -> String {
    let base = |c| match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o',
        'ú' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c => c,
    };
    text.to_lowercase().chars().map(base).collect()
}

struct Bot {
    /// Right answers in percent.
    skill: usize,
    accents: bool,
    dice: Rng,
    /// Right answers that were refused because, without accents, they are another word.
    refused: usize,
}

impl Bot {
    fn new(skill: usize) -> Bot {
        Bot { skill, accents: true, dice: Rng::new(42), refused: 0 }
    }

    fn other(&mut self, right: usize, count: usize) -> usize {
        (right + 1 + self.dice.below(count - 1)) % count
    }

    /// One step of a round. False when nothing is left to do.
    fn step(&mut self, play: &mut Play, save: &mut Save, at: Now) -> bool {
        let good = self.dice.below(100) < self.skill;
        let to = play.direction().to();
        let task = match play.now() {
            Moment::Done => return false,
            Moment::Meet(_) => return play.next(7.0),
            Moment::Pause(_) => return play.next(7.0),
            Moment::Talk(ask) if ask.choices.is_empty() => return play.next(5.0),
            Moment::Talk(ask) => {
                let count = ask.choices.len();
                let journey = save.journey().cloned().unwrap_or_default();
                let new = (0..count).find(|i| play.is_unseen(*i, &journey));
                let choice = new.unwrap_or_else(|| self.dice.below(count));
                return play.answer(save, Answer::Choose(choice), 12.0, at).is_some();
            }
            Moment::Task(ask) => ask.task.clone(),
        };
        let seconds = match &task {
            Task::Pick { .. } | Task::Find { .. } | Task::Odd { .. } => 2.0 + self.dice.below(60) as f32 / 10.0,
            Task::Write { .. } | Task::Fill { .. } | Task::Say { .. } => 10.0,
            Task::Build { .. } | Task::Serve { .. } | Task::Notice { .. } => 20.0,
            Task::Reply { .. } => 15.0,
            Task::Sentence { .. } => 30.0,
        };
        let mut typed = String::new();
        let mut choose =
            |right: usize, count: usize| Answer::Choose(if good { right } else { self.other(right, count) });
        let answer = match &task {
            Task::Pick { options, right, .. } | Task::Odd { options, right } => choose(*right, options.len()),
            Task::Notice { options, right, .. } => choose(*right, options.len()),
            Task::Reply { options, right, .. } => choose(*right, options.len()),
            Task::Find { word, among } => choose(among.iter().position(|w| w.id == word.id).unwrap(), among.len()),
            Task::Build { line, pieces: all } => {
                play.laid().to_vec().into_iter().for_each(|p| assert!(play.lift(p)));
                for piece in pieces(line.text().get(to)) {
                    let place = (0..all.len()).find(|i| all[*i] == piece && !play.laid().contains(i));
                    assert!(play.lay(place.expect("the piece is there")));
                }
                if !good {
                    // The pieces left over fit no accepted sentence.
                    let last = *play.laid().last().unwrap();
                    let left = (0..all.len()).find(|i| !play.laid().contains(i)).unwrap();
                    assert!(play.lift(last) && play.lay(left));
                }
                Answer::Ready
            }
            Task::Serve { order, shelf } => {
                for thing in play.tray().keys().copied().collect::<Vec<_>>() {
                    while play.take(thing) {}
                }
                for item in &order.items {
                    let thing = shelf.iter().position(|w| w.id == item.word).unwrap();
                    (0..item.count).for_each(|_| assert!(play.put(thing)));
                }
                if !good {
                    let thing = self.dice.below(shelf.len());
                    assert!(play.put(thing));
                }
                Answer::Ready
            }
            Task::Write { .. } | Task::Fill { .. } | Task::Sentence { .. } => {
                typed = match &task {
                    Task::Sentence { line } => {
                        let text = line.text();
                        let all: Vec<&str> = text.all(to).collect();
                        all[self.dice.below(all.len())].to_string()
                    }
                    Task::Write { word } => word.text().get(to).to_string(),
                    Task::Fill { answers, .. } => answers[self.dice.below(answers.len())].clone(),
                    _ => unreachable!(),
                };
                if !good {
                    typed = "zzz".into();
                } else if !self.accents {
                    typed = plain(&typed);
                }
                Answer::Type(typed.clone())
            }
            Task::Say { .. } => Answer::Said(if good { Said::Good } else { Said::Close }),
        };
        let out = play.answer(save, answer, seconds, at).expect("an answer that fits");
        let right = matches!(out.mark, Mark::Right | Mark::Noted);
        if good && !right {
            assert!(!self.accents && matches!(out.note, Some(Note::Another(_))), "{typed} {task:?} {out:?}");
            self.refused += 1;
        }
        assert!(good || !right || matches!(task, Task::Say { .. }), "{task:?} {out:?}");
        play.spend(3.0);
        true
    }

    fn play(&mut self, mut play: Play, save: &mut Save, at: Now) -> (Play, End) {
        while self.step(&mut play, save, at) {}
        let end = play.finish(save, at).expect("everything is done");
        (play, end)
    }
}

struct Finished {
    save: Save,
    days: i64,
    exams: u32,
    /// Harbour tests that were not passed, by their stop.
    failed: Vec<&'static str>,
    refused: usize,
    /// Rounds, and the tasks and seconds in them.
    rounds: u32,
    tasks: usize,
    seconds: u32,
}

/// Plays until the exam is passed, eight rounds a day.
fn play_through(direction: Direction, mut bot: Bot) -> Finished {
    let all = stops(a1(), direction);
    let mut save = save(direction);
    let (mut exams, mut failed, mut last) = (0, Vec::new(), None);
    let (mut rounds, mut tasks) = (0, 0);
    for day in 0..500 {
        for sitting in 0..8 {
            let at = now(day, sitting * 1200);
            let blank = Journey::default();
            let journey = save.journey().unwrap_or(&blank);
            // Old words are played whenever they are offered.
            let next = match offers_repeat(&all, journey, at) {
                true => Next::HighTide,
                false => what_next(&all, journey, at, last),
            };
            let play = make(&all, &save, bot.dice.roll(), at, |maker| maker.next(next));
            last = Some(play.round().game);
            let (play, end) = bot.play(play, &mut save, at);
            (rounds, tasks) = (rounds + 1, tasks + play.progress().1);
            let test = play.round().at.filter(|_| play.round().game == Game::Checkpoint && !end.passed);
            failed.extend(test.map(|(stop, _)| stop));
            exams += u32::from(play.round().game == Game::Exam);
            if end.exam.is_some() && end.passed {
                let seconds = save.days.values().map(|d| d.seconds).sum();
                return Finished { save, days: day + 1, exams, failed, refused: bot.refused, rounds, tasks, seconds };
            }
        }
    }
    panic!("{} was not finished in 500 days", direction.key());
}

/// How much of the words would still be there a week after the last round, in percent.
fn kept(end: &Finished) -> f64 {
    let journey = end.save.journey().unwrap();
    let later = now(end.days + 6, 0);
    let known: Vec<f64> =
        journey.cards.keys().filter(|k| !k.starts_with('#')).map(|k| journey.recall(k, later)).collect();
    known.iter().sum::<f64>() / known.len() as f64 * 100.0
}

/// What everybody who finishes has done, whatever the way.
fn check(direction: Direction, end: &Finished, name: &str) {
    let key = direction.key();
    let journey = end.save.journey().unwrap();
    let hours = hours_done(&end.save);
    let kept = kept(end);
    let (rounds, tasks) = (f64::from(end.rounds), end.tasks as f64);
    println!(
        "{key} {name}: {} rounds, {:.1} tasks and {:.1} minutes each, {kept:.1}% kept after a week",
        end.rounds,
        tasks / rounds,
        f64::from(end.seconds) / 60.0 / rounds
    );
    println!(
        "{key} {name}: {} days, {hours:.0} hours, {} words, {} tests failed, exam {}% at try {}, {} refused",
        end.days,
        journey.words(),
        end.failed.len(),
        journey.exam.unwrap(),
        end.exams,
        end.refused
    );
    for stop in stops(a1(), direction) {
        assert!(stop.words.iter().all(|w| journey.knows(&w.id)), "{key} {}: a word was never practised", stop.id);
        assert_eq!(journey.stages[stop.id], (1 << STAGES) - 1, "{key} {}", stop.id);
        assert!(journey.passed[stop.id] >= PASS, "{key} {}", stop.id);
        let practised = |p: &&str| journey.knows(&format!("#{p}"));
        assert!(direction.is_contrast() || stop.points().iter().all(practised), "{key} {}", stop.id);
        assert!(stop.units.iter().any(|u| endings(&u.id, &u.talk, journey).iter().any(|e| e.2)), "{key} {}", stop.id);
    }
    assert!(journey.exam.unwrap() >= PASS);
    let won = end.save.badges_won();
    assert_eq!(won.len(), 1, "{key}: one exam, one badge");
    assert_eq!((won[0].0, won[0].1.from), (Badge::of(direction, Level::A1), direction.from()));
    assert_eq!((Some(won[0].1.percent), won[0].1.shown), (journey.exam, false));
    assert_eq!(end.save.streak.days as i64, end.days);
    let (hours_ok, days_ok) = if direction.is_contrast() { (2.0..20.0, 5..30) } else { (12.0..90.0, 30..120) };
    assert!(hours_ok.contains(&hours) && days_ok.contains(&end.days), "{key} {name}: {hours} hours, {} days", end.days);
}

#[test]
fn a_good_player_finishes_a1_in_every_direction() {
    let days = |contrast| -> Vec<i64> {
        std::thread::scope(|scope| {
            let runs: Vec<_> = Direction::all()
                .filter(|d| d.is_contrast() == contrast)
                .map(|d| scope.spawn(move || (d, play_through(d, Bot::new(88)))))
                .collect();
            let ends = runs.into_iter().map(|r| r.join().unwrap());
            ends.map(|(d, end)| (check(d, &end, "good"), end.days).1).collect()
        })
    };
    let (full, contrast) = (days(false), days(true));
    assert_eq!((full.len(), contrast.len()), (10, 2));
    assert!(contrast.iter().max() < full.iter().min(), "the contrast course is shorter");
}

/// One player says little, because luck decides a lot. This plays many and prints the median and the range, to compare
/// two versions of the course: `cargo test -p falatide-core --test play crowd -- --ignored --nocapture`.
/// To them every word is as hard as any other, so they measure rules and lengths, not whether a unit is hard to learn.
#[test]
#[ignore = "takes minutes and only prints"]
fn how_a_crowd_of_players_fares() {
    const PLAYERS: u64 = 40;
    for key in ["en-pt", "en-es", "pt-br"] {
        let direction = Direction::all().find(|d| d.key() == key).unwrap();
        for (name, skill) in [("weak", 70), ("good", 88)] {
            let next = std::sync::atomic::AtomicU64::new(0);
            let play = || {
                let seeds = std::iter::from_fn(|| Some(next.fetch_add(1, Relaxed)).filter(|s| *s < PLAYERS));
                seeds.map(|s| play_through(direction, Bot { dice: Rng::new(s), ..Bot::new(skill) })).collect::<Vec<_>>()
            };
            let ends: Vec<Finished> = std::thread::scope(|scope| {
                let runs: Vec<_> = (0..8).map(|_| scope.spawn(play)).collect();
                runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
            });
            let spread = |of: &dyn Fn(&Finished) -> f64| {
                let mut all: Vec<f64> = ends.iter().map(of).collect();
                all.sort_by(f64::total_cmp);
                let mean = all.iter().sum::<f64>() / all.len() as f64;
                let (low, high) = (all[0], all[all.len() - 1]);
                format!(
                    "{:.1} ({low:.1} to {high:.1}, mean {mean:.1})",
                    (all[(all.len() - 1) / 2] + all[all.len() / 2]) / 2.0
                )
            };
            println!("{key} {name}: tests failed {}", spread(&|e| e.failed.len() as f64));
            println!("{key} {name}: tries for the exam {}", spread(&|e| f64::from(e.exams)));
            println!("{key} {name}: days {}", spread(&|e| e.days as f64));
            println!("{key} {name}: percent kept {}", spread(&kept));
            let mut at: BTreeMap<&str, u32> = BTreeMap::new();
            ends.iter().flat_map(|e| &e.failed).for_each(|stop| *at.entry(stop).or_default() += 1);
            println!("{key} {name}: failed in {at:?}");
        }
    }
}

#[test]
fn a_weak_player_finishes_a1_too() {
    let end = play_through(Direction::DEFAULT, Bot::new(70));
    check(Direction::DEFAULT, &end, "weak");
}

#[test]
fn a_player_without_accents_finishes_a1() {
    let end = play_through(Direction::DEFAULT, Bot { accents: false, ..Bot::new(88) });
    check(Direction::DEFAULT, &end, "without accents");
    let typed: u32 = end.save.days.values().map(|d| d.typed).sum();
    assert!(end.refused * 50 < typed as usize, "{} of {typed} refused", end.refused);
}

/// Presses anything: answers of every kind, fitting or not, with the game sent away now and then.
fn press_anything(play: Play, save: &mut Save, dice: &mut Rng, at: Now) {
    let mut play = play;
    let tasks = play.round().tasks.len();
    let (mut points, mut answers, mut presses) = (0, 0, 0);
    while play.now() != Moment::Done {
        presses += 1;
        assert!(presses < 60_000, "a round without an end: {:?}", play.now());
        let near = |dice: &mut Rng| dice.below(9);
        let out: Option<Outcome> = match dice.below(16) {
            0..=2 => play.answer(save, Answer::Choose(near(dice)), dice.below(30) as f32, at),
            3 => play.answer(save, Answer::Ready, -1.0, at),
            4 => {
                let unit = dice.pick(&a1().units).unwrap();
                let typed = ["", " ", "¿?", "🦀", "o", "a\u{301}"].map(String::from).into_iter();
                let words = unit.words.iter().take(9).map(|w| w.text().get(save.settings.to).to_string());
                let typed: Vec<String> = typed.chain(words).collect();
                play.answer(save, Answer::Type(dice.pick(&typed).unwrap().clone()), f32::NAN, at)
            }
            5 => {
                let said = [Said::Good, Said::Close, Said::Skipped][dice.below(3)];
                play.answer(save, Answer::Said(said), 4.0, at)
            }
            6 => play.answer(save, Answer::TimeOut, f32::INFINITY, at),
            7..=9 => (play.lay(near(dice)), None).1,
            10 => (play.lift(near(dice)), None).1,
            11 | 12 => (play.put(near(dice)), None).1,
            13 => (play.take(near(dice)), None).1,
            14 => (play.next(2.0), None).1,
            _ if dice.below(4) == 0 => (play.help(), None).1,
            _ => {
                if dice.below(8) == 0 {
                    let text = serde_json::to_string(&play).unwrap();
                    let back: Play = serde_json::from_str(&text).unwrap();
                    // Whoever opens a save is there. All the rest stays as it was.
                    play.somebody_is_there();
                    assert_eq!(back, play);
                    play = back;
                }
                None
            }
        };
        if let Some(out) = out {
            answers += 1;
            points += out.points;
            assert_eq!(out.answer.is_none(), out.mark == Mark::Near);
            assert!(out.answer.is_none_or(|a| !a.text.is_empty() && !a.meaning.is_empty()));
            assert!(out.mark != Mark::Near || out.learned.is_empty());
        }
    }
    let talk = play.round().talk.map_or(0, |(_, t)| t.steps.len());
    assert!(answers <= 4 * tasks + talk, "{answers} answers to {tasks} tasks");
    assert_eq!(play.results().len(), tasks);
    let end = play.finish(save, at).unwrap();
    let sum = Points::of(&end.tally, false);
    assert_eq!(points, sum.right, "the points add up");
    assert!(end.percent.is_none_or(|p| p <= 100) && play.finish(save, at).is_none(), "booked once");
}

#[test]
fn anything_may_be_pressed_at_any_time() {
    let run = |direction: Direction| {
        let all = stops(a1(), direction);
        let mut save = save(direction);
        let mut dice = Rng::new(9);
        for (i, at) in (0..all.len()).enumerate() {
            for stage in 0..STAGES {
                save.settings.calm = dice.below(3) == 0;
                let play = make(&all, &save, dice.roll(), now(i as i64, 0), |m| m.stage(at, stage));
                press_anything(play, &mut save, &mut dice, now(i as i64, stage as i64 * 900));
            }
        }
        for seed in 0..4 {
            let at = now(60 + seed, 0);
            for round in [|m: &mut Maker| m.high_tide(), |m: &mut Maker| m.exam(), |m: &mut Maker| m.adrift()] {
                let play = make(&all, &save, seed as u64, at, round);
                press_anything(play, &mut save, &mut dice, at);
            }
        }
    };
    std::thread::scope(|scope| Direction::all().for_each(|d| _ = scope.spawn(move || run(d))));
}

/// Each right answer paints a step of the piece of its stage, a mistake paints nothing, and the piece is whole at the
/// end. What is played again paints nothing.
#[test]
fn right_answers_paint_the_piece_of_their_stage() {
    for direction in Direction::all() {
        let mut save = save(direction);
        let all = stops(a1(), direction);
        let mut bot = Bot::new(80);
        for stage in 0..STAGES - 1 {
            let play = make(&all, &save, stage as u64, now(1, 0), |m| m.stage(0, stage));
            let painted = |save: &Save| save.journey().map_or(0.0, |j| j.painted(all[0].id, stage));
            let mut play = play;
            let (mut before, mut steps) = (painted(&save), 0);
            assert_eq!(before, 0.0);
            loop {
                let right = |p: &Play| p.tally().right + p.tally().half;
                let old = right(&play);
                if !bot.step(&mut play, &mut save, now(1, 60)) {
                    break;
                }
                let new = painted(&save);
                assert_eq!(new > before, right(&play) > old, "{direction:?} {stage}: {before} {new}");
                steps += usize::from(new > before);
                before = new;
            }
            // The shortest talk has two lines.
            assert!(steps >= 2, "{direction:?} {stage}: {steps}");
            play.finish(&mut save, now(1, 600)).unwrap();
            assert_eq!(painted(&save), 1.0);
        }
        // The same again.
        let old = save.journey().unwrap().parts.clone();
        for run in [|m: &mut Maker| m.stage(0, 0), |m: &mut Maker| m.high_tide()] {
            let play = make(&all, &save, 9, now(9, 0), run);
            bot.play(play, &mut save, now(9, 0));
        }
        assert_eq!(save.journey().unwrap().parts, old);
    }
}

/// What somebody meets who makes no mistake: how often each word came again, and which rounds won a piece.
fn without_mistakes(direction: Direction) -> (Vec<(usize, &'static str)>, usize, usize) {
    let all = stops(a1(), direction);
    let (mut save, mut bot, mut last) = (save(direction), Bot::new(100), None);
    let mut again: HashMap<&'static str, usize> = HashMap::new();
    let (mut won, mut rounds) = (0, 0);
    for day in 0..12 {
        for sitting in 0..8 {
            let at = now(day, sitting * 1200);
            let blank = Journey::default();
            let journey = save.journey().unwrap_or(&blank).clone();
            let next = match offers_repeat(&all, &journey, at) {
                true => Next::HighTide,
                false => what_next(&all, &journey, at, last),
            };
            let play = make(&all, &save, bot.dice.roll(), at, |maker| maker.next(next));
            // Whoever takes the exam over and over is asked again for what it tests.
            let exam = play.round().game == Game::Exam;
            for task in play.round().tasks.iter().filter(|_| !exam) {
                if let Task::Pick { word, .. } | Task::Find { word, .. } | Task::Write { word } = task {
                    let old = journey.knows(&word.id);
                    *again.entry(word.id.as_str()).or_default() += usize::from(old);
                }
            }
            last = Some(play.round().game);
            (won, rounds) = (won + usize::from(play.round().at.is_some()), rounds + 1);
            bot.play(play, &mut save, at);
        }
    }
    // Of those that had time to come again.
    let journey = save.journey().unwrap();
    again.retain(|w, _| journey.cards[*w].learned <= now(5, 0).day);
    let mut again: Vec<(usize, &'static str)> = again.into_iter().map(|(w, n)| (n, w)).collect();
    again.sort();
    (again, won, rounds)
}

#[test]
fn no_word_comes_back_for_ever() {
    for direction in Direction::all() {
        let (again, won, rounds) = without_mistakes(direction);
        let (middle, most) = (again[again.len() / 2].0, again[again.len() - 1]);
        println!("{}: middle {middle}, most {most:?}, {won} of {rounds} rounds win a piece", direction.key());
        assert!(most.0 <= middle * 2 + 1, "{}: {most:?} and {middle} in the middle", direction.key());
        // The course between the two kinds of Portuguese is over before that.
        assert!(direction.is_contrast() || won * 100 >= rounds * 80, "{}: {won} of {rounds}", direction.key());
    }
}
