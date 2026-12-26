// SPDX-License-Identifier: Apache-2.0
//! The course as a whole: size, coverage, and each language kept to itself.

use falatide_core::{
    content::{a1, interface, spoken, Skill, Text},
    fsrs::Grade,
    path::{open_stops, stops, Game, CHECKPOINT, PASS, STAGES},
    progress::{Now, Save, Tally},
    rng::Rng,
    round::{count_due, Maker, Round},
    Direction, Lang,
};
use std::collections::{BTreeMap, BTreeSet};

fn now(day: i64, secs: i64) -> Now {
    Now { secs: day * 86_400 + 36_000 + secs, day }
}

#[test]
fn the_course_is_complete() {
    let course = a1();
    assert_eq!(course.units.len(), 24);
    assert!((680..=780).contains(&course.words().count()), "{} words", course.words().count());
    let points: BTreeSet<_> = course.lines().filter_map(|l| l.point.as_deref()).collect();
    assert!((60..=80).contains(&points.len()), "{} points", points.len());
    for (i, unit) in course.units.iter().enumerate() {
        assert_eq!(unit.id, format!("u{:02}", i + 1), "units are in order");
        assert!(unit.notices.iter().any(|n| n.heard) && unit.notices.iter().any(|n| !n.heard), "{}", unit.id);
    }
}

/// Which units teach a can-do and which checkpoints ask for its skill.
fn coverage() -> BTreeMap<&'static str, (Skill, Vec<&'static str>, Vec<&'static str>)> {
    let direction = Direction::DEFAULT;
    let all = stops(a1(), direction);
    let mut out: BTreeMap<&str, _> =
        a1().can_do.iter().map(|c| (c.id.as_str(), (c.skill, Vec::new(), Vec::new()))).collect();
    for (at, stop) in all.iter().enumerate() {
        let journey = Default::default();
        let mut maker =
            Maker { course: a1(), stops: &all, direction, journey: &journey, now: now(1, 0), rng: Rng::new(1) };
        let test: Vec<Skill> = maker.stage(at, CHECKPOINT).tasks.iter().map(|t| t.skill()).collect();
        for id in &stop.units[0].can_do {
            let (skill, taught, tested) = out.get_mut(id.as_str()).expect("a known can-do");
            taught.push(stop.id);
            if test.contains(skill) {
                tested.push(stop.id);
            }
        }
    }
    out
}

#[test]
fn every_can_do_is_taught_and_tested_as_the_table_says() {
    let mut table = String::from(
        "# What the A1 course covers\n\nEach statement says what a learner can do at A1, in our own words after the CEFR. \
         A test keeps this table true.\n\n| | Skill | Can do | Taught in | Tested in the harbour test of |\n| --- | --- | --- | --- | --- |\n",
    );
    for (id, (skill, taught, tested)) in coverage() {
        assert!(!taught.is_empty(), "{id} is taught nowhere");
        assert_eq!(taught, tested, "{id} is not tested everywhere it is taught");
        let text = &a1().can_do.iter().find(|c| c.id == id).unwrap().text.en;
        table += &format!("| {id} | {skill:?} | {text} | {} | {} |\n", taught.join(", "), tested.join(", "));
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/can-do.md");
    if std::env::var_os("UPDATE_DOCS").is_some() {
        std::fs::write(path, &table).unwrap();
    }
    let written = std::fs::read_to_string(path).unwrap_or_default().replace('\r', "");
    assert!(written == table, "docs/can-do.md is out of date: run the tests once with UPDATE_DOCS=1");
}

/// The texts of the course and the interface in one language, with a name to find them by: those
/// shown and spoken, or with `all` every accepted answer too.
fn texts(lang: Lang, all: bool) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut add = |id: &str, text: &Text| {
        let count = if all { usize::MAX } else { 1 };
        out.extend(text.all(lang).take(count).map(|t| (id.to_string(), t.to_string())))
    };
    for unit in &a1().units {
        spoken(unit).iter().for_each(|(id, text)| add(id, text));
        for text in [&unit.title, &unit.goal, &unit.story, &unit.talk.title, &unit.letter.title] {
            add(&unit.id, text);
        }
        unit.letter.lines.iter().for_each(|t| add(&unit.id, t));
        for notice in &unit.notices {
            [&notice.ask, &notice.right].into_iter().chain(&notice.wrong).for_each(|t| add(&notice.id, t));
        }
    }
    a1().can_do.iter().for_each(|c| add(&c.id, &c.text));
    let source = include_str!("../../../content/interface.toml");
    for key in source.lines().filter_map(|l| l.strip_prefix('"')?.split('"').next()) {
        out.push((key.to_string(), interface(key, lang).unwrap().to_string()));
    }
    out
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !(c.is_alphanumeric() || c == '-')).map(str::to_string).collect()
}

/// Words that belong to one variety and would be foreign in the other.
const ONLY_BRAZIL: &str =
    "ônibus trem celular banheiro geladeira sorvete suco açougue xícara terno suéter tela esporte \
    registro fato contato aterrissar cadê bala pedágio carona esmalte grampeador gramado moça garoto garota \
    time gol goleiro torcida econômico acadêmico gênero fenômeno abridor café-da-manhã polonês \
    Amazônia aeromoça bonde calcinha privada descarga usuário mouse planejar parada";
const ONLY_PORTUGAL: &str = "autocarro comboio telemóvel pequeno-almoço frigorífico gelado gelados sumo sumos talho chávena camisola \
    ecrã desporto registo facto contacto aterrar rapariga raparigas portagem boleia agrafador relvado equipa golo guarda-redes \
    económico académico género fenómeno receção talvez-não paragem ti contigo vós peão autoclismo utilizador \
    percebes percebo miúdo miúda miúdos fixe ementa hospedeira bué";
const NOT_SPAIN: &str =
    "celular computadora jugo papa papas carro auto boleto manejar manejo platicar chévere lindo-día ustedes \
    departamento refrigerador lentes camarón durazno banqueta";
const NOT_BRITISH: &str =
    "color colors favorite neighbor theater center gray apartment sidewalk cookie faucet pants sneakers \
    elevator vacation traveling traveled program mom fries";

/// Words with a second meaning that both varieties share.
const SHARED: [&str; 5] = ["fato", "parada", "bala", "tela", "time"];

fn leaks(lang: Lang, all: bool, banned: &str) -> Vec<String> {
    let banned: BTreeSet<&str> = banned.split_whitespace().filter(|w| !SHARED.contains(w)).collect();
    let hit = |text: &str| words(text).into_iter().find(|w| banned.contains(w.as_str()));
    texts(lang, all)
        .iter()
        .filter_map(|(id, t)| hit(t).map(|w| format!("{} {id}: \"{w}\" in: {t}", lang.key())))
        .collect()
}

fn none(found: Vec<String>) {
    assert!(found.is_empty(), "{} found\n{}", found.len(), found.join("\n"));
}

#[test]
fn european_portuguese_has_no_brazilian_words() {
    none(leaks(Lang::Pt, true, ONLY_BRAZIL));
    // People say "você" in Portugal too, so it is accepted, but the course does not teach it.
    none(leaks(Lang::Pt, false, "você"));
}

#[test]
fn brazilian_portuguese_has_no_european_words() {
    none(leaks(Lang::Br, true, ONLY_PORTUGAL));
    // Many Brazilians say "tu" or "teu", so both are accepted, but the course teaches "você".
    none(leaks(Lang::Br, false, "tu teu tua teus tuas"));
}

#[test]
fn spanish_is_from_spain_and_english_is_british() {
    // Only what is taught: an American spelling is not a mistake.
    none([leaks(Lang::Es, false, NOT_SPAIN), leaks(Lang::En, false, NOT_BRITISH)].concat());
}

const ESTAR: [&str; 7] = ["estou", "estás", "está", "estamos", "estão", "estava", "estavam"];

#[test]
fn what_is_happening_now_is_said_as_each_country_says_it() {
    let mut found = Vec::new();
    for (id, text) in texts(Lang::Pt, true) {
        let w = words(&text);
        if w.windows(2).any(|p| ESTAR.contains(&p[0].as_str()) && p[1].ends_with("ndo") && p[1] != "quando") {
            found.push(format!("pt {id}: {text}"));
        }
    }
    for (id, text) in texts(Lang::Br, true) {
        let w = words(&text);
        let infinitive = |s: &str| ["ar", "er", "ir"].iter().any(|e| s.ends_with(e));
        if w.windows(3).any(|p| ESTAR.contains(&p[0].as_str()) && p[1] == "a" && infinitive(&p[2])) {
            found.push(format!("br {id}: {text}"));
        }
    }
    none(found);
}

/// Plays rounds until the exam is passed: 88% right, two sittings a day.
fn play_through(direction: Direction) -> (Save, i64) {
    let all = stops(a1(), direction);
    let mut save = Save::default();
    (save.settings.from, save.settings.to) = (direction.from(), direction.to());
    let mut dice = Rng::new(42);
    for day in 0..400 {
        for sitting in 0..8 {
            let at = now(day, sitting * 1200);
            let blank = Default::default();
            let journey = save.journey().unwrap_or(&blank).clone();
            let open = open_stops(&all, &journey) - 1;
            let mut maker =
                Maker { course: a1(), stops: &all, direction, journey: &journey, now: at, rng: Rng::new(dice.roll()) };
            let done = all.iter().all(|s| s.is_passed(&journey));
            let round: Round = if count_due(&all, &journey, at) >= 14 {
                maker.high_tide()
            } else if done {
                maker.exam()
            } else {
                maker.stage(open, all[open].next_stage(&journey).unwrap_or(CHECKPOINT))
            };
            let mut tally = Tally { met: round.meet.len() as u32, ..Tally::default() };
            for task in &round.tasks {
                let right = dice.below(100) < 88;
                for key in task.keys() {
                    save.journey_mut().learn(&key, if right { Grade::Good } else { Grade::Again }, at);
                }
                *(if right { &mut tally.right } else { &mut tally.wrong }) += 1;
            }
            tally.combo = tally.right / 2;
            tally.seconds =
                7 * round.tasks.len() as u32 + 8 * round.meet.len() as u32 + if round.talk.is_some() { 90 } else { 0 };
            let percent = (tally.right * 100 / (tally.right + tally.wrong).max(1)) as u8;
            let passed = percent >= PASS;
            let mut first = false;
            if let Some((stop, stage)) = round.at {
                if stage != CHECKPOINT || passed {
                    first = save.journey_mut().finish(stop, stage);
                    if stage == CHECKPOINT {
                        save.journey_mut().passed.insert(stop.into(), percent);
                    }
                }
            }
            save.finish_round(&tally, first, at);
            if round.game == Game::Exam && passed {
                save.journey_mut().exam = Some(percent);
                return (save, day + 1);
            }
        }
    }
    panic!("{} was not finished in 400 days", direction.key());
}

#[test]
fn a_player_finishes_a1() {
    let (save, days) = play_through(Direction::DEFAULT);
    let journey = save.journey().unwrap();
    assert_eq!(journey.words(), a1().words().count(), "every word was practised");
    assert!(journey.stages.values().all(|bits| *bits == (1 << STAGES) - 1));
    assert_eq!(save.streak.days as i64, days);
    let hours = falatide_core::plan::hours_done(&save);
    println!("finished in {days} days and {hours:.0} hours");
    assert!((10.0..90.0).contains(&hours), "{hours} hours");
}

#[test]
fn the_contrast_course_is_shorter_and_can_be_finished() {
    let (save, days) = play_through(Direction::new(Lang::Br, Lang::Pt).unwrap());
    let (_, full) = play_through(Direction::new(Lang::En, Lang::Br).unwrap());
    let words = save.journey().unwrap().words();
    println!("contrast: {words} words in {days} days, full course {full} days");
    assert!(days < full && words < 400);
}
