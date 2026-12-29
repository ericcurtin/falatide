// SPDX-License-Identifier: Apache-2.0
//! The rules of each exercise, as `docs/rules.md` tells them.

use falatide_core::{
    content::{a1, interface, Hint, Kind, Line, Skill, Word},
    fsrs::Grade,
    path::{stops, Game, CHECKPOINT, PASS, STAGES},
    play::{endings, Answer, End, Mark, Moment, Note, Outcome, Play, Said, Slip},
    progress::{Journey, Now, Repeats, Save},
    rng::Rng,
    round::{are_kin, count_due, is_odd_among, offers_repeat, pieces, what_next, Cue, Maker, Meet, Next, Round, Task},
    Direction, Lang,
};

const NOW: Now = Now { secs: 1_000_000, day: 11 };

fn word(id: &str) -> &'static Word {
    a1().word(id).unwrap()
}

fn line(id: &str) -> &'static Line {
    a1().lines().find(|l| l.id == id).unwrap()
}

fn hear(id: &str) -> Task {
    let options = [id, "goodbye", "please", "sea"].map(word).to_vec();
    Task::Pick { word: word(id), cue: Cue::Hear(id.into()), options, right: 0, target: false }
}

fn read(id: &str) -> Task {
    let options = ["goodbye", id, "please", "sea"].map(word).to_vec();
    Task::Pick { word: word(id), cue: Cue::Read(id.into()), options, right: 1, target: true }
}

fn build(id: &str, pieces: &str) -> Task {
    Task::Build { line: line(id), pieces: pieces.split(' ').map(String::from).collect() }
}

fn serve() -> Task {
    let order = &a1().unit("u05").unwrap().orders[2];
    Task::Serve { order, shelf: ["egg", "beer", "salad", "lemon"].map(word).to_vec() }
}

struct Table {
    play: Play,
    save: Save,
}

impl Table {
    fn new(game: Game, tasks: Vec<Task>) -> Table {
        let round = Round { game, at: None, meet: vec![], tasks, talk: None, can: vec![] };
        let save = Save::default();
        Table { play: Play::new(round, Direction::DEFAULT, &save.settings), save }
    }

    fn give(&mut self, answer: Answer) -> Outcome {
        self.after(5.0, answer)
    }

    fn after(&mut self, seconds: f32, answer: Answer) -> Outcome {
        self.play.answer(&mut self.save, answer, seconds, NOW).expect("an answer that fits")
    }

    fn lay(&mut self, places: &[usize]) -> Outcome {
        places.iter().for_each(|p| assert!(self.play.lay(*p)));
        self.give(Answer::Ready)
    }

    fn write(&mut self, text: &str) -> Outcome {
        self.give(Answer::Type(text.into()))
    }

    fn seconds(&self) -> Option<u32> {
        let Moment::Task(ask) = self.play.now() else { panic!("no task") };
        ask.seconds
    }

    fn seen(&self, key: &str) -> u32 {
        self.save.journey().and_then(|j| j.cards.get(key)).map_or(0, |c| c.seen)
    }

    fn finish(mut self) -> (Save, End) {
        let end = self.play.finish(&mut self.save, NOW).expect("everything is done");
        (self.save, end)
    }
}

fn learned(out: &Outcome) -> Vec<(&str, Grade)> {
    out.learned.iter().map(|(k, g)| (k.as_str(), *g)).collect()
}

fn text(out: &Outcome) -> &str {
    &out.answer.as_ref().unwrap().text
}

#[test]
fn a_sentence_names_the_first_wrong_piece_and_keeps_the_right_start() {
    let sentence = || build("u01-l15", "meu barco é praia o");
    let mut t = Table::new(Game::Causeway, vec![sentence(), hear("sea")]);
    let out = t.lay(&[2, 4, 1, 0]);
    assert_eq!((out.mark, out.points, out.answer), (Mark::Near, 0, None));
    assert_eq!(out.note, Some(Note::Piece { place: 2, piece: "barco".into() }));
    assert_eq!(t.play.laid(), [2, 4]);
    let out = t.lay(&[0, 1]);
    assert_eq!((out.mark, out.points, text(&out)), (Mark::Right, 5, "É o meu barco."));
    assert_eq!(learned(&out)[0], ("to-be!", Grade::Hard));
    assert!(!out.back);

    let mut t = Table::new(Game::Causeway, vec![sentence()]);
    assert_eq!(t.lay(&[2, 4]).note, Some(Note::Short));
    let out = t.lay(&[3]);
    assert_eq!((out.mark, out.back), (Mark::Wrong, true));
    assert!(out.learned.iter().all(|l| l.1 == Grade::Again));
    // It comes back once. Right then, it counts half and the cards stay as they were.
    let out = t.lay(&[2, 4, 0, 1]);
    assert_eq!((out.mark, out.points, out.learned.len()), (Mark::Right, 5, 0));
    let (_, end) = t.finish();
    assert_eq!((end.tally.half, end.tally.wrong, end.missed.contains(&"boat".into())), (1, 1, true));
}

#[test]
fn every_accepted_order_counts_and_stays_as_it_was_laid() {
    let mut t = Table::new(Game::Causeway, vec![build("u01-l03", "Marta me meu chamo o é nome")]);
    let out = t.lay(&[3, 1, 0]);
    assert_eq!(out.mark, Mark::Near, "the hyphen is part of the word: {out:?}");
    let mut t = Table::new(Game::Causeway, vec![build("u01-l03", "Marta chamo-me meu o é nome")]);
    let out = t.lay(&[1, 0]);
    let shown = out.answer.clone().unwrap();
    assert_eq!((out.mark, shown.text.as_str()), (Mark::Right, "Chamo-me Marta."));
    assert_eq!(shown.voice.as_deref(), Some("O meu nome é Marta."));
}

#[test]
fn the_counter_tells_apart_what_is_wrong() {
    let order = a1().units[4].orders.iter().find(|o| o.id == "u05-o3").unwrap();
    let shelf = ["egg", "salad", "beer", "lemon"].map(word).to_vec();
    let mut t = Table::new(Game::Counter, vec![Task::Serve { order, shelf }]);
    for thing in [0, 1, 2] {
        assert!(t.play.put(thing));
    }
    assert!(!t.play.put(4) && !t.play.take(3));
    let out = t.give(Answer::Ready);
    let id = String::from;
    let slips = vec![
        Slip::Wrong { word: id("beer") },
        Slip::Number { word: id("egg"), want: 2, got: 1 },
        Slip::Missing { word: id("lemon"), want: 1 },
    ];
    assert_eq!((out.mark, out.note), (Mark::Near, Some(Note::Tray(slips))));
    assert_eq!(out.say.as_deref(), Some("u05-o3"), "the customer repeats the order");
    // The tray stays, so only what was wrong is put right.
    assert!(t.play.take(2) && t.play.put(0) && t.play.put(3));
    let out = t.give(Answer::Ready);
    assert_eq!((out.mark, out.points), (Mark::Right, 5));
    assert_eq!(learned(&out), [("salad", Grade::Good), ("egg", Grade::Hard), ("lemon", Grade::Hard)]);
}

#[test]
fn what_was_typed_stays_when_it_is_right() {
    let task = |id| Task::Write { word: word(id) };
    let tasks = ["thank-you", "bread", "country", "boat", "boat"].map(task).to_vec();
    let mut t = Table::new(Game::Letter, tasks);
    let out = t.write("obrigada");
    assert_eq!((out.mark, text(&out), out.points), (Mark::Right, "obrigada", 10));
    assert_eq!(out.answer.unwrap().voice.as_deref(), Some("obrigado"));
    let out = t.write("PAO");
    assert_eq!((out.mark, text(&out), out.points), (Mark::Noted, "o pão", 10));
    assert_eq!((out.note.clone(), learned(&out)), (Some(Note::Spelling), vec![("bread!", Grade::Hard)]));
    // Without its accent this is another word of the course.
    let out = t.write("pais");
    assert_eq!((out.mark, out.note), (Mark::Wrong, Some(Note::Another("parents".into()))));
    let out = t.write("o barko");
    assert_eq!((out.mark, out.note), (Mark::Near, Some(Note::Start("o bar".into()))));
    let out = t.write("o barco");
    assert_eq!((out.mark, out.points), (Mark::Right, 5));
    let out = t.write("o mar");
    assert_eq!((out.mark, out.note, out.back), (Mark::Wrong, Some(Note::Another("sea".into())), true));
}

#[test]
fn a_gap_shows_the_line_as_the_player_filled_it() {
    let direction = Direction::DEFAULT;
    let mut save = Save::default();
    save.journey_mut().learn("thank-you", Grade::Good, NOW);
    let all = stops(a1(), direction);
    let blank = Journey::default();
    let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(1) };
    let fill = maker.stage(0, 6).tasks.into_iter().filter(|t| matches!(t, Task::Fill { .. })).nth(1).unwrap();
    let mut t = Table { save, ..Table::new(Game::Letter, vec![fill]) };
    let Moment::Task(ask) = t.play.now() else { panic!() };
    assert_eq!((ask.read.as_deref(), ask.seconds), (Some("I'm fine, thank you."), None));
    let out = t.write("Obrigada!");
    assert_eq!(text(&out), "Estou bem, obrigada.");
    assert_eq!(learned(&out), [("thank-you!", Grade::Good)]);
}

#[test]
fn the_odd_one_is_explained() {
    for direction in Direction::all() {
        let all = stops(a1(), direction);
        for (at, seed) in (0..all.len()).flat_map(|at| [(at, 1), (at, 2)]) {
            for stage in (0..4).filter(|s| all[at].games()[*s] == Game::Odd) {
                let blank = Journey::default();
                let rng = Rng::new(seed);
                let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng };
                for task in maker.stage(at, stage).tasks {
                    let Task::Odd { right, .. } = &task else { continue };
                    let right = *right;
                    let mut t = Table::new(Game::Odd, vec![task]);
                    let out = t.give(Answer::Choose((right + 1) % 4));
                    let Some(Note::Group(group)) = out.note else { panic!("{out:?}") };
                    for lang in Lang::ALL {
                        assert!(interface(&format!("group.{group}"), lang).is_some(), "{group} has no name");
                    }
                }
            }
        }
    }
}

/// What a word is besides its own group, and no list of answers tells.
const ALSO: [(&str, &str); 24] = [
    ("orange", "colour"),
    ("language", "body"),
    ("sock", "number"),
    ("boat", "vehicle"),
    ("ship", "shore"),
    ("ship", "travel-place"),
    ("plane", "trip"),
    ("to-travel", "trip"),
    ("restaurant", "building"),
    ("restaurant", "workplace"),
    ("musician", "music"),
    ("teacher", "school-thing"),
    ("doctor", "illness"),
    ("hospital", "illness"),
    ("money", "paying"),
    ("card", "shopping"),
    ("to-turn", "direction"),
    ("birthday", "time"),
    ("idea", "mind"),
    ("true", "how"),
    ("happy", "feel"),
    ("clock", "furniture"),
    ("cake", "party"),
    ("candle", "lamp-room"),
];

#[test]
fn a_polite_word_is_no_greeting_but_a_greeting_is_polite() {
    let greetings = ["hello", "goodbye", "good-morning", "good-afternoon", "good-night", "see-you-later"];
    for polite in ["please", "thank-you", "youre-welcome", "sorry"] {
        for greeting in greetings {
            assert!(is_odd_among(word(polite), word(greeting)), "{polite} among {greeting}");
            assert!(!is_odd_among(word(greeting), word(polite)), "{greeting} among {polite}");
        }
        for both in ["welcome", "nice-to-meet-you"] {
            assert!(!is_odd_among(word(polite), word(both)) && !is_odd_among(word(both), word(polite)), "{both}");
        }
    }
    assert!(is_odd_among(word("he"), word("portuguese")) && !is_odd_among(word("portuguese"), word("he")));
    // One word can be doubtful while its group is not.
    assert!(is_odd_among(word("milk"), word("beach")) && !is_odd_among(word("water"), word("beach")));
    assert!(is_odd_among(word("shirt"), word("box")) && !is_odd_among(word("shirt"), word("bag")));
    assert!(is_odd_among(word("grey"), word("drum")) && !is_odd_among(word("grey"), word("light")));
    assert!(is_odd_among(word("stop"), word("spring")) && !is_odd_among(word("station"), word("spring")));
}

/// Nobody is told that a right answer is wrong: the crab never sets a word among three that it could belong to, by its
/// other meanings or by the same word in another place of the course, in any language.
#[test]
fn the_odd_one_is_odd_in_every_language() {
    // Without the article, which is the first word of a noun everywhere but in English.
    let bare = |word: &Word, text: &str, lang: Lang| {
        let noun = word.kind == Kind::Noun && lang != Lang::En;
        text.split_once(' ').filter(|_| noun).map_or(text, |(_, rest)| rest).to_lowercase()
    };
    let grouped = || a1().words().filter_map(|w| Some((w, w.group.as_deref()?)));
    let mut both: Vec<String> = Vec::new();
    for (odd, own) in grouped() {
        for (word, group) in grouped().filter(|(w, _)| is_odd_among(odd, w)) {
            for lang in Lang::ALL {
                let shown = bare(odd, odd.text().get(lang), lang);
                if word.text().all(lang).any(|t| bare(word, t, lang) == shown) {
                    both.push(format!("{} ({own}) is also {} ({group}) in {}: {shown}", odd.id, word.id, lang.key()));
                }
            }
        }
    }
    for (id, group) in ALSO {
        let own = word(id).group.as_deref().unwrap();
        assert!(grouped().any(|(_, g)| g == group), "there is no group {group}");
        if own != group && !are_kin(own, group) {
            both.push(format!("{id} ({own}) is also {group}"));
        }
    }
    assert!(both.is_empty(), "{both:#?}");
    for direction in Direction::all() {
        let all = stops(a1(), direction);
        let blank = Journey::default();
        for (at, seed) in (0..all.len()).flat_map(|at| (0..20).map(move |s| (at, s))) {
            for stage in (0..4).filter(|s| all[at].games()[*s] == Game::Odd) {
                let rng = Rng::new(seed);
                let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng };
                let tasks = maker.stage(at, stage).tasks;
                let odd: Vec<_> = tasks.iter().filter(|t| matches!(t, Task::Odd { .. })).collect();
                // The contrast course begins with too few words for it.
                let enough = odd.len() >= 2 || direction.is_contrast();
                assert!(enough, "{} {}: only {} for the crab", direction.key(), all[at].id, odd.len());
                for task in odd {
                    let Task::Odd { options, right } = task else { continue };
                    let others = options.iter().filter(|w| w.id != options[*right].id);
                    assert!(others.clone().all(|w| is_odd_among(options[*right], w)), "{task:?}");
                    // Three verbs and a noun: then the noun is the odd one.
                    assert_ne!(others.filter(|w| w.kind == options[*right].kind).count(), 2, "{task:?}");
                }
            }
        }
    }
}

#[test]
fn every_ending_of_every_talk_can_be_seen() {
    for unit in &a1().units {
        let mut save = Save::default();
        let count = endings(&unit.id, &unit.talk, &Journey::default()).len();
        for times in 1..=count {
            let round = Round {
                game: Game::Talk,
                at: Some((&unit.id, 4)),
                meet: vec![],
                tasks: vec![],
                talk: Some((&unit.id, &unit.talk)),
                can: vec![],
            };
            let mut play = Play::new(round, Direction::DEFAULT, &save.settings);
            let mut ended = None;
            while let Moment::Talk(ask) = play.now() {
                if ask.choices.is_empty() {
                    assert!(play.finish(&mut save, NOW).is_none(), "the ending is read first");
                    assert!(play.next(3.0));
                    continue;
                }
                let journey = save.journey().cloned().unwrap_or_default();
                let new = (0..ask.choices.len()).find(|i| play.is_unseen(*i, &journey)).expect("one leads on");
                let out = play.answer(&mut save, Answer::Choose(new), 5.0, NOW).unwrap();
                assert!(ended.is_none() && out.mark == Mark::Right && out.say.is_some());
                ended = out.ending;
            }
            assert!(ended.is_some() && play.finish(&mut save, NOW).is_some());
            let seen = endings(&unit.id, &unit.talk, save.journey().unwrap());
            assert_eq!(seen.iter().filter(|e| e.2).count(), times, "{}", unit.id);
        }
        assert!(save.journey().unwrap().finished(&unit.id, 4));
    }
}

#[test]
fn time_limits_stop_for_those_who_want_calm_or_are_away() {
    let mut t = Table::new(Game::Catch, vec![hear("hello"), hear("crab"), hear("boat"), read("shell")]);
    let fast = t.seconds().unwrap();
    t.play.slow = true;
    assert!(t.seconds().unwrap() > fast);
    t.play.calm = true;
    assert_eq!(t.seconds(), None);
    assert!(t.play.answer(&mut t.save, Answer::TimeOut, 99.0, NOW).is_none(), "no time to run out");
    (t.play.calm, t.play.slow) = (false, false);
    assert!(t.after(fast as f32 - 0.5, Answer::Choose(0)).just_in_time);
    t.play.touch();
    assert!(t.give(Answer::TimeOut).back);
    assert!(t.seconds().is_some(), "who touches something is there");
    assert!(t.give(Answer::TimeOut).back);
    assert_eq!(t.seconds(), None, "nobody is there");
    t.give(Answer::Choose(1));
    assert!(t.seconds().is_some());

    // Whoever comes back is there, and a save that says otherwise is not believed.
    let mut t = Table::new(Game::Catch, vec![hear("hello"), hear("crab"), hear("boat"), read("shell")]);
    t.give(Answer::TimeOut);
    assert!(t.play.is_left_alone() && t.seconds().is_none());
    let saved = serde_json::to_value(&t.play).unwrap();
    assert_eq!(saved["away"], 2, "older versions want to read it");
    let again: Play = serde_json::from_value(saved).unwrap();
    assert!(!again.is_left_alone());
    t.play.somebody_is_there();
    assert!(t.seconds().is_some());

    // Nor does it go on at a tray or a sentence that nobody touched, whatever is said about them.
    for (game, task) in [(Game::Causeway, build("u01-l15", "é o meu barco sim")), (Game::Counter, serve())] {
        let mut t = Table::new(game, vec![task, hear("crab")]);
        t.give(Answer::TimeOut);
        assert!(t.play.is_left_alone() && t.seconds().is_none());
    }

    // What is laid when the time runs out still counts.
    let mut t = Table::new(Game::Causeway, vec![build("u01-l15", "é o meu barco sim")]);
    (0..4).for_each(|p| assert!(t.play.lay(p)));
    let out = t.give(Answer::TimeOut);
    assert_eq!((out.mark, out.just_in_time, out.points), (Mark::Right, true, 10));
}

/// Whoever puts the phone down in a test loses nothing. The task that nobody touched waits, and nothing is said about its
/// answer. Once somebody touched it, it is over when its time is.
#[test]
fn a_test_waits_for_who_walked_away() {
    for game in [Game::Exam, Game::Checkpoint] {
        for task in [build("u01-l15", "é o meu barco sim"), serve(), hear("crab")] {
            let mut t = Table::new(game, vec![task, read("shell")]);
            while t.play.next(0.0) {}
            let (all, before) = (t.seconds().unwrap(), t.save.clone());
            for _ in 0..3 {
                assert!(t.play.answer(&mut t.save, Answer::TimeOut, 99.0, NOW).is_none());
                assert!(t.play.is_left_alone() && t.seconds().is_none() && t.play.results().is_empty());
                assert_eq!((t.play.progress().0, t.play.tally().wrong), (0, 0));
                // Also when it was left and opened again.
                t.play.somebody_is_there();
                assert_eq!(t.seconds(), Some(all));
            }
            assert_eq!(t.save.xp, before.xp);
            t.play.touch();
            let out = t.play.answer(&mut t.save, Answer::TimeOut, 99.0, NOW).expect("it was touched");
            assert_eq!((out.mark, t.play.results().len(), t.play.is_left_alone()), (Mark::Wrong, 1, false));
        }
    }
}

/// The result names what there is most to learn in, of the parts that count: one, or all that share the last place, and nothing
/// where all of them are as good as each other. In both kinds of exam.
#[test]
fn the_result_names_the_weakest_parts() {
    use Skill::{Interaction, Listening, Reading, Speaking, Writing};
    let level = Direction::DEFAULT;
    let between = Direction::new(Lang::Pt, Lang::Br).unwrap();
    // So many tasks of a part are wrong.
    let weakest = |direction: Direction, wrong: &[(Skill, usize)]| {
        let mut save = Save::default();
        (save.settings.from, save.settings.to) = (direction.from(), direction.to());
        let (all, blank) = (stops(a1(), direction), Journey::default());
        let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(3) };
        let mut play = Play::new(maker.exam(), direction, &save.settings);
        let mut left: Vec<(Skill, usize)> = wrong.to_vec();
        while play.now() != Moment::Done {
            if play.next(0.0) {
                continue;
            }
            let Moment::Task(ask) = play.now() else { unreachable!() };
            let (task, skill) = (ask.task.clone(), play.round().skill(play.progress().0).unwrap());
            let right = right_answer(&mut play, &task, direction.to());
            let miss = left.iter_mut().find(|l| l.0 == skill && l.1 > 0).map(|l| l.1 -= 1).is_some();
            let answer = match right {
                _ if !miss => right,
                Answer::Choose(n) => Answer::Choose((n + 1) % 3),
                Answer::Type(_) => Answer::Type("xyz".into()),
                Answer::Said(_) => Answer::Said(Said::Close),
                Answer::Ready | Answer::TimeOut => {
                    play.laid().to_vec().into_iter().for_each(|p| _ = play.lift(p));
                    let tray: Vec<usize> = play.tray().keys().copied().collect();
                    tray.into_iter().for_each(|t| while play.take(t) {});
                    Answer::Ready
                }
            };
            play.answer(&mut save, answer, 5.0, NOW).unwrap();
        }
        assert!(left.iter().all(|l| l.1 == 0), "{left:?}");
        play.finish(&mut save, NOW).unwrap().exam.unwrap().weakest
    };
    for (wrong, want) in [
        (&[][..], &[][..]),
        (&[(Listening, 1), (Reading, 1), (Interaction, 1), (Writing, 1)], &[]),
        (&[(Listening, 1)], &[Listening]),
        (&[(Listening, 1), (Reading, 1), (Interaction, 1), (Writing, 2)], &[Writing]),
        (&[(Reading, 2), (Writing, 2), (Listening, 1)], &[Reading, Writing]),
        (&[(Reading, 1), (Interaction, 1), (Writing, 1)], &[Reading, Interaction, Writing]),
        // It is judged by the player.
        (&[(Speaking, 4)], &[]),
        (&[(Speaking, 4), (Reading, 1)], &[Reading]),
    ] {
        assert_eq!(weakest(level, wrong), want, "{wrong:?}");
    }
    for (wrong, want) in [
        (&[][..], &[][..]),
        (&[(Listening, 2), (Writing, 2), (Interaction, 2)], &[]),
        (&[(Interaction, 1)], &[Interaction]),
        (&[(Listening, 3), (Writing, 3), (Interaction, 1)], &[Listening, Writing]),
    ] {
        assert_eq!(weakest(between, wrong), want, "{wrong:?}");
    }
}

#[test]
fn a_round_moves_a_card_up_only_once() {
    let mut t = Table::new(Game::Catch, vec![hear("hello"), hear("hello"), hear("hello"), read("hello")]);
    assert_eq!(learned(&t.give(Answer::Choose(0))), [("hello", Grade::Good)]);
    assert!(t.give(Answer::Choose(0)).learned.is_empty());
    assert_eq!(learned(&t.give(Answer::Choose(2))), [("hello", Grade::Again)]);
    // Producing a word is a card of its own.
    assert_eq!(learned(&t.give(Answer::Choose(1))), [("hello!", Grade::Good)]);
    assert!(t.give(Answer::Choose(3)).learned.is_empty(), "the missed one came back, turned");
    assert_eq!((t.seen("hello"), t.seen("hello!")), (2, 1));

    let mut t = Table::new(Game::Catch, vec![hear("crab"), hear("sea")]);
    for _ in 0..3 {
        t.save.journey_mut().learn("crab", Grade::Good, NOW);
    }
    assert_eq!(learned(&t.after(1.0, Answer::Choose(0))), [("crab", Grade::Easy)]);
    assert!(matches!(t.play.help(), Some(Note::Not(n)) if n != 0));
    let out = t.give(Answer::Choose(0));
    assert_eq!((out.points, out.combo, learned(&out)), (5, 1, vec![("sea", Grade::Hard)]));
}

#[test]
fn speaking_is_judged_by_the_player_and_costs_nothing() {
    let say = || Task::Say { line: line("u01-l15") };
    let mut t = Table::new(Game::Checkpoint, vec![say(), say(), say(), hear("sea")]);
    assert_eq!(t.give(Answer::Said(Said::Good)).points, t.give(Answer::Said(Said::Close)).points);
    let out = t.give(Answer::Said(Said::Skipped));
    assert_eq!((out.mark, out.points, out.combo, out.back), (Mark::Skipped, 0, 2, false));
    t.give(Answer::Choose(0));
    assert_eq!(t.finish().1.percent, Some(100));
}

/// The right answer in a test. What has to be laid or put on the tray is there then.
fn right_answer(play: &mut Play, task: &Task, to: Lang) -> Answer {
    match task {
        Task::Pick { right, .. } => Answer::Choose(*right),
        Task::Notice { right, .. } | Task::Reply { right, .. } => Answer::Choose(*right),
        Task::Sentence { line } => Answer::Type(line.text().get(to).into()),
        Task::Serve { order, shelf } => {
            for item in &order.items {
                let place = shelf.iter().position(|w| w.id == item.word).unwrap();
                (0..item.count).for_each(|_| assert!(play.put(place)));
            }
            Answer::Ready
        }
        Task::Build { line, pieces } => {
            for piece in falatide_core::round::pieces(line.text().get(to)) {
                let free = (0..pieces.len()).find(|p| pieces[*p] == piece && !play.laid().contains(p));
                play.lay(free.unwrap());
            }
            Answer::Ready
        }
        Task::Write { word } => Answer::Type(word.text().get(to).into()),
        Task::Fill { answers, .. } => Answer::Type(answers[0].clone()),
        Task::Say { .. } => Answer::Said(Said::Good),
        other => panic!("{other:?}"),
    }
}

/// The test of the first place, answered right except for the tasks `miss` picks.
fn test_of(at: usize, exam: bool, miss: impl Fn(usize, &Task) -> bool) -> (Save, End) {
    let mut save = Save::default();
    let direction = Direction::DEFAULT;
    let all = stops(a1(), direction);
    let blank = Journey::default();
    let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(3) };
    let round = if exam { maker.exam() } else { maker.stage(at, CHECKPOINT) };
    let mut play = Play::new(round, direction, &save.settings);
    for i in 0.. {
        let task = match play.now() {
            Moment::Task(ask) => ask.task.clone(),
            Moment::Pause(_) => {
                play.next(0.0);
                continue;
            }
            Moment::Done => break,
            other => panic!("nothing new in a test: {other:?}"),
        };
        let answer = right_answer(&mut play, &task, Lang::Pt);
        let answer = match answer {
            Answer::Choose(right) if miss(i, &task) => Answer::Choose((right + 1) % 3),
            Answer::Type(_) if miss(i, &task) => Answer::Type("xyz".into()),
            Answer::Ready if miss(i, &task) => {
                match play.laid().first().copied() {
                    Some(first) => _ = play.lift(first),
                    None => _ = play.take(*play.tray().keys().next().unwrap()),
                }
                Answer::Ready
            }
            right => right,
        };
        let out = play.answer(&mut save, answer, 5.0, NOW).unwrap();
        assert!(!out.back, "a test asks once");
        if exam {
            assert!(out.mark != Mark::Near && play.help().is_none());
        } else if out.mark == Mark::Near {
            play.answer(&mut save, Answer::Ready, 5.0, NOW).unwrap();
        }
    }
    let end = play.finish(&mut save, NOW).unwrap();
    (save, end)
}

#[test]
fn who_knows_a_place_may_go_straight_to_its_test() {
    let first = &stops(a1(), Direction::DEFAULT)[0];
    assert!(first.is_open(&Journey::default(), CHECKPOINT));
    let (save, end) = test_of(0, false, |i, _| i == 0);
    let journey = save.journey().unwrap();
    assert!(end.passed && end.percent.unwrap() >= PASS && journey.passed.contains_key(first.id));
    // Every word gets a card, so that it is asked for later. The missed one is still new.
    let unknown: Vec<_> = first.words.iter().filter(|w| !journey.knows(&w.id)).map(|w| w.id.clone()).collect();
    assert_eq!((unknown.len(), &unknown), (1, &end.missed));
    assert_eq!(what_next(&stops(a1(), Direction::DEFAULT), journey, NOW, None), Next::Stage(1, 0));

    let (save, end) = test_of(0, false, |i, t| i < 12 && !matches!(t, Task::Say { .. }));
    let journey = save.journey().unwrap();
    assert!(!end.passed && journey.passed.is_empty() && journey.stages.is_empty() && !end.missed.is_empty());
    assert!(end.missed.iter().all(|id| !journey.knows(id)), "words never taught are still taught");
}

#[test]
fn nothing_fades_on_the_day_it_was_learned() {
    let all = stops(a1(), Direction::DEFAULT);
    let mut journey = Journey::default();
    for word in all[0].words.iter().chain(&all[1].words) {
        journey.learn(&word.id, Grade::Again, NOW);
    }
    // All of them are due after minutes, and a round of the same day may ask for them.
    let evening = Now { secs: NOW.secs + 3_600, ..NOW };
    assert!(journey.is_due("hello", evening) && !journey.is_fading("hello", evening));
    assert_eq!(count_due(&all, &journey, evening), 0);
    assert_ne!(what_next(&all, &journey, evening, None), Next::HighTide);
    let mut maker = Maker {
        course: a1(),
        stops: &all,
        direction: Direction::DEFAULT,
        journey: &journey,
        now: evening,
        rng: Rng::new(1),
    };
    let known = |t: &Task| matches!(t, Task::Pick { word, .. } if all[..2].iter().any(|s| s.words.iter().any(|w| w.id == word.id)));
    assert!(maker.stage(2, 0).tasks.iter().filter(|t| known(t)).count() >= 4, "it comes again in the rounds");
    let morning = Now { secs: NOW.secs + 40_000, day: NOW.day + 1 };
    assert_eq!(count_due(&all, &journey, morning), all[0].words.len() + all[1].words.len());
    assert_eq!(what_next(&all, &journey, morning, None), Next::HighTide);
}

#[test]
fn old_words_come_first_once_a_day_and_then_as_an_offer() {
    let all = stops(a1(), Direction::DEFAULT);
    let mut journey = Journey::default();
    all[..3].iter().flat_map(|s| &s.words).for_each(|w| journey.learn(&w.id, Grade::Good, NOW));
    let day = |n: i64| Now { secs: NOW.secs + n * 86_400, day: NOW.day + n };
    let is_first = |j: &Journey, n| what_next(&all, j, day(n), None) == Next::HighTide;
    assert!(is_first(&journey, 9) && !journey.repeats.are_done(day(9)));
    journey.repeats = Repeats { on: day(9).day, ..Repeats::default() };
    assert!(journey.repeats.are_done(day(9)) && !journey.repeats.are_done(day(10)));
    assert!(!is_first(&journey, 9) && !offers_repeat(&all, &journey, day(9)), "once was enough");
    assert!(!is_first(&journey, 10), "never twice without a stage between");
    journey.repeats.stages = 1;
    assert!(is_first(&journey, 10) && !is_first(&journey, 9));
    assert!(!offers_repeat(&all, &journey, day(9)));
    journey.repeats.known.insert(day(8).day, (15, 20));
    assert!(offers_repeat(&all, &journey, day(9)), "whoever forgets a lot is asked after each stage");
    journey.repeats.known.insert(day(8).day, (16, 20));
    assert!(!offers_repeat(&all, &journey, day(9)));
    journey.repeats.stages = 2;
    assert!(offers_repeat(&all, &journey, day(9)) && !is_first(&journey, 9));
}

/// Whoever plays a whole unit in one evening meets no sentence more often than three times, and the test asks for what
/// did not come yet, as far as there is any.
#[test]
fn an_evening_does_not_repeat_itself() {
    for direction in Direction::all().filter(|d| !d.is_contrast()) {
        let (all, to) = (stops(a1(), direction), direction.to());
        for (at, seed) in (0..all.len()).flat_map(|at| (1..4).map(move |s| (at, s))) {
            let mut journey = Journey::default();
            for stage in 0..STAGES {
                let mut maker = Maker {
                    course: a1(),
                    stops: &all,
                    direction,
                    journey: &journey,
                    now: NOW,
                    rng: Rng::new(seed * 100 + stage as u64),
                };
                let round = maker.stage(at, stage);
                let of = |t: &Task| t.sentence(to);
                let name = format!("{} {} {stage}", direction.key(), all[at].id);
                if stage == CHECKPOINT {
                    // Two sentences of those that were practised and two others, and what is said is new.
                    let long = |l: &&Line| pieces(l.text().get(to)).len() >= 3;
                    let came = |t: &Task| of(t).is_some_and(|s| journey.times(&s, NOW) > 0);
                    let there = |old: bool| {
                        let lines = all[at].lines.iter().copied().filter(long);
                        lines.filter(|l| came(&Task::Say { line: l }) == old).count()
                    };
                    let is_build = |t: &&Task| matches!(t, Task::Build { .. });
                    let built = |old: bool| round.tasks.iter().filter(is_build).filter(|t| came(t) == old).count();
                    for old in [true, false] {
                        let (n, of) = (built(old), there(old));
                        assert!(n >= of.min(2), "{name}: {n} of {of}, practised: {old}");
                    }
                    assert_eq!(built(true) + built(false), 4, "{name}");
                }
                for task in &round.tasks {
                    of(task).into_iter().for_each(|s| journey.say(s, NOW));
                    task.keys().iter().for_each(|k| journey.learn(k, Grade::Good, NOW));
                }
                let most = journey.said.iter().max_by_key(|s| s.1);
                assert!(most.is_none_or(|(_, n)| *n <= 3), "{name}: {most:?}");
            }
        }
    }
}

#[test]
fn high_tide_shows_only_what_was_taught() {
    for direction in Direction::all().filter(|d| !d.is_contrast()) {
        let all = stops(a1(), direction);
        let mut journey = Journey::default();
        all[..4].iter().flat_map(|s| &s.words).for_each(|w| journey.learn(&w.id, Grade::Good, NOW));
        let now = Now { secs: NOW.secs + 9 * 86_400, day: NOW.day + 9 };
        let taught = |w: &Word| all[..4].iter().any(|s| s.units.iter().any(|u| u.words.iter().any(|x| x.id == w.id)));
        for seed in 0..20 {
            let mut maker = Maker { course: a1(), stops: &all, direction, journey: &journey, now, rng: Rng::new(seed) };
            for task in maker.high_tide().tasks {
                let shown = match &task {
                    Task::Pick { options, .. } => options.clone(),
                    Task::Find { among, .. } => among.clone(),
                    _ => vec![],
                };
                for word in shown {
                    assert!(taught(word), "{} {}", direction.key(), word.id);
                }
            }
        }
    }
}

#[test]
fn the_exam_needs_every_skill() {
    let (save, end) = test_of(0, true, |_, _| false);
    let exam = end.exam.unwrap();
    assert_eq!((exam.percent, exam.weakest, exam.repeat.len(), end.passed), (100, vec![], 0, true));
    assert_eq!((exam.skills.len(), save.journey().unwrap().exam), (5, Some(100)));

    // Half of the writing and more is wrong: 83% in all, and still not enough.
    let (save, end) = test_of(0, true, |i, t| t.skill() == Skill::Writing && i % 3 != 0);
    let exam = end.exam.unwrap();
    assert!(exam.percent >= PASS && !end.passed, "{exam:?}");
    assert_eq!((exam.weakest, save.journey().unwrap().exam), (vec![Skill::Writing], None));
    assert!(end.badge.is_none() && save.badges_won().is_empty());
    assert!((1..=3).contains(&exam.repeat.len()));

    let (_, end) = test_of(0, true, |i, _| i % 3 == 0);
    assert!(!end.passed && end.percent.unwrap() < PASS);
}

#[test]
fn new_things_come_right_before_they_are_needed() {
    let direction = Direction::DEFAULT;
    let all = stops(a1(), direction);
    let blank = Journey::default();
    for stage in 0..STAGES {
        let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(5) };
        let round = maker.stage(3, stage);
        let (count, tasks) = (round.meet.len(), round.tasks.len());
        let mut save = Save::default();
        let mut play = Play::new(round, direction, &save.settings);
        let (mut met, mut last) = (Vec::new(), None);
        assert_eq!(play.progress(), (0, tasks));
        while let Moment::Meet(_) | Moment::Task(_) = play.now() {
            match play.now() {
                Moment::Meet(meet) => {
                    last = if let Meet::Word { word, .. } = meet { Some(word.id.clone()) } else { None };
                    met.extend(last.clone());
                    play.next(1.0);
                }
                Moment::Task(ask) => {
                    let keys = ask.task.keys();
                    if let Some(id) = last.take() {
                        assert!(keys.iter().any(|k| k.trim_end_matches('!') == id), "{id} before {keys:?}");
                    }
                    play.calm = false;
                    let wrong =
                        [Answer::TimeOut, Answer::Type("xyz".into()), Answer::Said(Said::Good), Answer::Choose(0)];
                    assert!(
                        wrong.into_iter().any(|a| play.answer(&mut save, a, 1.0, NOW).is_some()) || {
                            play.answer(&mut save, Answer::Ready, 1.0, NOW).is_some()
                        }
                    );
                }
                _ => unreachable!(),
            }
        }
        assert!(met.len() <= count);
    }
}

/// Every card once, in the stage of its words and after them, in all directions. A card about nothing new, as between
/// the two kinds of Portuguese, comes right before a sentence that shows its point.
#[test]
fn a_grammar_card_comes_with_its_words() {
    for direction in Direction::all() {
        let all = stops(a1(), direction);
        let blank = Journey::default();
        let mut shown: Vec<&str> = Vec::new();
        for (at, stage) in (0..all.len()).flat_map(|at| (0..STAGES).map(move |s| (at, s))) {
            let mut maker = Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(3) };
            let mut play = Play::new(maker.stage(at, stage), direction, &Save::default().settings);
            let mut save = Save::default();
            (save.settings.from, save.settings.to) = (direction.from(), direction.to());
            let mut met: Vec<&str> = (0..stage).flat_map(|s| all[at].new_words(s)).map(|w| w.id.as_str()).collect();
            let mut waits = false;
            let mut shows: Vec<&str> = Vec::new();
            let mut early: Vec<(&str, String)> = Vec::new();
            let mut after_card = false;
            loop {
                match play.now() {
                    Moment::Meet(Meet::Word { word, .. }) => {
                        met.push(word.id.as_str());
                        waits = true;
                    }
                    Moment::Meet(Meet::Tip(point)) => {
                        let name = format!("{} {} {stage}: {point}", direction.key(), all[at].id);
                        assert!(!waits, "{name} stands between a new word and its task");
                        assert!(!after_card, "{name} comes right after another card");
                        after_card = true;
                        assert!(!shown.contains(point), "{name} twice");
                        shown.push(point);
                        let about = all[at].units.iter().find_map(|u| u.about.get(*point)).expect(&name);
                        let new = |w: &&String| all[at].words.iter().any(|x| x.id == **w);
                        let new: Vec<&String> = about.iter().filter(new).collect();
                        // A sentence can need the card before all its words have been met.
                        if !new.iter().all(|w| met.contains(&w.as_str())) {
                            early.push((point, name.clone()));
                        }
                        let now = |w: &&String| all[at].new_words(stage).iter().any(|x| x.id == **w);
                        assert!(new.is_empty() || new.iter().any(now), "{name} is too late");
                        if new.is_empty() {
                            shows.push(point);
                            let on = all[at].shown(point, direction);
                            let there = |t: &Task| matches!(t, Task::Build { line, .. } if on.contains(line));
                            assert!(play.round().tasks.iter().any(there), "{name} has no sentence");
                        }
                    }
                    Moment::Task(ask) => {
                        (waits, after_card) = (false, false);
                        let needs = |p: &str| ask.task.keys().contains(&format!("#{p}"));
                        for (point, name) in early.drain(..) {
                            assert!(needs(point), "{name} is too early");
                        }
                        // Nobody lays "Do que gostas?" before the card about "gostar de".
                        for key in ask.task.keys() {
                            let Some(point) = key.strip_prefix('#') else { continue };
                            let there = shown.contains(&point) || a1().note(point, direction).is_none();
                            assert!(
                                there,
                                "{} {} {stage}: {point} is asked before its card",
                                direction.key(),
                                all[at].id
                            );
                        }
                        for point in shows.drain(..) {
                            let next = ask.task.keys();
                            assert!(next.contains(&format!("#{point}")), "{point} is not what comes next");
                        }
                        let any = [Answer::Choose(0), Answer::Type("x".into()), Answer::Said(Said::Good)];
                        let any = any.into_iter().chain([Answer::TimeOut, Answer::Ready]);
                        assert!(any.into_iter().any(|a| play.answer(&mut save, a, 1.0, NOW).is_some()));
                        continue;
                    }
                    _ => break,
                }
                play.next(1.0);
            }
        }
        let cards = a1().units.iter().flat_map(|u| u.about.keys());
        let mut want: Vec<&str> = cards.map(String::as_str).filter(|p| a1().note(p, direction).is_some()).collect();
        want.sort_unstable();
        shown.sort_unstable();
        assert_eq!(shown, want, "{}", direction.key());
    }
}

/// New words of a stage as they are met, in all directions.
#[test]
fn new_words_come_in_the_order_of_the_course() {
    for direction in Direction::all() {
        let all = stops(a1(), direction);
        let blank = Journey::default();
        for (at, stage, seed) in (0..all.len()).flat_map(|at| (0..4).flat_map(move |s| (1..4).map(move |n| (at, s, n))))
        {
            let mut maker =
                Maker { course: a1(), stops: &all, direction, journey: &blank, now: NOW, rng: Rng::new(seed) };
            let mut play = Play::new(maker.stage(at, stage), direction, &Save::default().settings);
            let (mut met, mut save) = (Vec::new(), Save::default());
            (save.settings.from, save.settings.to) = (direction.from(), direction.to());
            loop {
                match play.now() {
                    Moment::Meet(Meet::Word { word, .. }) => met.push(word.id.as_str()),
                    Moment::Task(_) => {
                        let all =
                            [Answer::Choose(0), Answer::Type("x".into()), Answer::Said(Said::Good), Answer::TimeOut];
                        let any = all.into_iter().chain([Answer::Ready]);
                        assert!(any.into_iter().any(|a| play.answer(&mut save, a, 1.0, NOW).is_some()));
                        continue;
                    }
                    Moment::Meet(_) => {}
                    _ => break,
                }
                play.next(1.0);
            }
            let want: Vec<&str> = all[at].new_words(stage).iter().map(|w| w.id.as_str()).collect();
            assert_eq!(met, want, "{} {} {stage}", direction.key(), all[at].id);
        }
    }
    assert_eq!(stops(a1(), Direction::DEFAULT)[0].new_words(0)[0].id, "hello");
}

#[test]
fn an_open_round_is_kept_and_a_broken_one_costs_only_itself() {
    let mut t = Table::new(Game::Causeway, vec![build("u01-l15", "é o meu barco sim"), hear("sea")]);
    assert!(t.play.lay(0) && t.play.lay(1));
    t.save.xp = 77;
    t.save.round = Some(t.play.clone());
    let text = serde_json::to_string(&t.save).unwrap();
    let back: Save = serde_json::from_str(&text).unwrap();
    assert_eq!(back, t.save);
    assert_eq!(back.round.unwrap().laid(), [0, 1]);
    for (from, to) in [("u01-l15", "u99-l15"), ("\"game\":\"Causeway\"", "\"game\":7"), ("\"right\":0", "\"right\":9")]
    {
        assert!(text.contains(from), "{from}");
        let back: Save = serde_json::from_str(&text.replace(from, to)).unwrap();
        assert_eq!((back.round, back.xp), (None, 77));
    }
}

#[test]
fn a_sentence_says_whom_it_is_for_where_it_matters() {
    let hint = |from, to, id: &str| {
        let direction = Direction::new(from, to).unwrap();
        let task = Task::Build { line: line(id), pieces: pieces(line(id).text().get(to)) };
        falatide_core::round::hint(&task, direction)
    };
    let friend = a1().lines().find(|l| l.hint == Some(Hint::Friend)).unwrap();
    assert_eq!(hint(Lang::En, Lang::Pt, &friend.id), Some(Hint::Friend));
    assert_eq!(hint(Lang::Br, Lang::Es, &friend.id), Some(Hint::Friend));
    assert_eq!(hint(Lang::En, Lang::Br, &friend.id), None, "one word for both");
    assert_eq!(hint(Lang::Es, Lang::En, &friend.id), None);
    assert_eq!(hint(Lang::Es, Lang::Pt, &friend.id), None, "the prompt says it");
    let man = a1().lines().find(|l| l.hint == Some(Hint::Man)).unwrap();
    assert_eq!(hint(Lang::En, Lang::Es, &man.id), None, "there is no other ending to take");
}

#[test]
fn no_sentence_comes_before_the_card_of_its_word() {
    for direction in Direction::all() {
        let all = stops(a1(), direction);
        for (at, seed) in (0..all.len()).flat_map(|at| (0..6).map(move |s| (at, s))) {
            let mut journey = Journey::default();
            for stage in 0..4 {
                let mut maker =
                    Maker { course: a1(), stops: &all, direction, journey: &journey, now: NOW, rng: Rng::new(seed) };
                let round = maker.stage(at, stage);
                let key = format!("{} {} {}", direction.key(), all[at].id, stage + 1);
                for task in &round.tasks {
                    if let Task::Build { line, .. } = task {
                        assert!(all[at].ready(line) <= stage, "{key}: {}", line.id);
                    }
                }
                println!("LONG {key}: {}", round.tasks.len());
                all[at].new_words(stage).iter().for_each(|w| journey.learn(&w.id, Grade::Good, NOW));
            }
        }
    }
}
