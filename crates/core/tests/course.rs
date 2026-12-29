// SPDX-License-Identifier: Apache-2.0
//! The course as a whole: size, coverage, and each language kept to itself.

use falatide_core::{
    content::{a1, interface, pieces, spoken, Skill, Text, Who},
    exam::stock,
    forms::shows,
    path::{stops, CHECKPOINT, STAGES},
    progress::{Journey, Now},
    rng::Rng,
    round::{Maker, Meet},
    Direction, Lang,
};
use std::collections::{BTreeMap, BTreeSet};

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
        let mut maker = Maker {
            course: a1(),
            stops: &all,
            direction,
            journey: &journey,
            now: Now { secs: 86_400, day: 1 },
            rng: Rng::new(1),
        };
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
         A test keeps this table true.\n\nThe exam asks for all of them \
         every time. The last two columns say with how many tasks, and how many there are to choose from.\n\n\
         | | Skill | Can do | Taught in | Tested in the harbour test of | In each exam | There are |\n\
         | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for (id, (skill, taught, tested)) in coverage() {
        assert!(!taught.is_empty(), "{id} is taught nowhere");
        assert_eq!(taught, tested, "{id} is not tested everywhere it is taught");
        let text = &a1().can_do.iter().find(|c| c.id == id).unwrap().text.en;
        let ((each, there), taught, tested) =
            (stock(a1(), Direction::DEFAULT, id), taught.join(", "), tested.join(", "));
        // Three exams in a row can ask for different things.
        assert!(each > 0 && there >= 3 * each, "{id}: {there} for {each} in each exam");
        table += &format!("| {id} | {skill:?} | {text} | {taught} | {tested} | {each} | {there} |\n");
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/can-do.md");
    if std::env::var_os("UPDATE_DOCS").is_some() {
        std::fs::write(path, &table).unwrap();
    }
    let written = std::fs::read_to_string(path).unwrap_or_default().replace('\r', "");
    assert!(written == table, "docs/can-do.md is out of date: run the tests once with UPDATE_DOCS=1");
}

const PLACES: [&str; 8] = ["harbour", "cafe", "market", "house", "station", "school", "townhall", "island"];

/// A place has three units of eight stages, and each stage wins one piece of it.
#[test]
fn every_stage_of_a_place_wins_a_piece_with_a_name_and_a_line() {
    let source = include_str!("../../../content/a1/pieces.toml");
    for heading in source.lines().filter_map(|l| l.strip_prefix('[')) {
        let place = heading.split('.').next().unwrap();
        assert!(PLACES.contains(&place), "there is no place {place}");
    }
    for place in PLACES {
        assert_eq!(pieces(place).len(), 3 * STAGES, "{place}");
        // The table of the models gives the same stages their parts and cameras.
        let table = format!("{}/../../tools/models/places/{place}.toml", env!("CARGO_MANIFEST_DIR"));
        let table = std::fs::read_to_string(table).unwrap_or_default();
        let numbers: Vec<_> = table.lines().filter_map(|l| l.strip_prefix("[piece.")?.strip_suffix(']')).collect();
        let wanted: Vec<_> = (1..=pieces(place).len()).map(|n| n.to_string()).collect();
        assert!(numbers.is_empty() || numbers == wanted, "{place}: {numbers:?} in the table of the models");
        for lang in Lang::ALL {
            let mut seen = BTreeSet::new();
            for (i, piece) in pieces(place).iter().enumerate() {
                let (name, line) = (piece.name.get(lang), piece.line.get(lang));
                let at = format!("{} {place}.{}: {name}: {line}", lang.key(), i + 1);
                assert!((3..=26).contains(&name.chars().count()) && !name.ends_with('.'), "{at}");
                assert!((15..=42).contains(&line.chars().count()) && line.ends_with(['.', '!', '?']), "{at}");
                assert!(piece.name.all(lang).count() == 1 && piece.line.all(lang).count() == 1, "{at}: one text only");
                assert!(seen.insert(name) && seen.insert(line), "{at} is there twice");
            }
        }
    }
}

/// The texts of the course and the interface in one language, with a name to find them by: those
/// shown and spoken, or with `all` every accepted answer too.
/// Somebody of the town signs a notice, says a name first, or is asked about: "What is Bruno out of?" Then `who` says it,
/// because it is read in that voice.
#[test]
fn a_notice_that_somebody_says_has_that_speaker() {
    let people = [
        (Who::Marta, "Marta"),
        (Who::Bruno, "Bruno"),
        (Who::Rosa, "Rosa"),
        (Who::Lia, "Lia"),
        (Who::Nuno, "Nuno"),
        (Who::Teo, "Teo"),
    ];
    for notice in a1().units.iter().flat_map(|u| &u.notices) {
        let (text, ask) = (notice.text.get(Lang::En), notice.ask.get(Lang::En));
        for (who, name) in people {
            let says = ["I'm", "it's", "this is", "My name is"].iter().any(|s| text.contains(&format!("{s} {name}")));
            let asked = notice.heard && ask.contains(name) && !text.contains(name);
            if says || asked || text.ends_with(name) {
                assert_eq!(notice.who, Some(who), "{}", notice.id);
            }
        }
    }
}

/// Words that every sentence of their unit says in another way, such as `last` in "no ano passado". Their cards show none.
const WITHOUT: [(Lang, &str); 4] = [
    (Lang::En, "well grandfather"),
    (Lang::Pt, "last to-love"),
    (Lang::Br, "that bag vegetable help to-think soon last to-love"),
    (Lang::Es, "dinner twenty to-watch last to-love"),
];

#[test]
fn the_sentence_on_a_card_holds_its_word() {
    let word = |id: &str| a1().words().find(|w| w.id == id).unwrap();
    assert!(shows(word("to-wear"), "Ele usa roupa velha.", Lang::Pt));
    assert!(!shows(word("to-wear"), "Que tamanho vestes?", Lang::Pt));
    assert!(shows(word("to-cost"), "¿Cuánto cuesta esto?", Lang::Es));
    assert!(!shows(word("this"), "Quanto custa isto?", Lang::Pt));
    assert!(!shows(word("this"), "Onde está a chave?", Lang::Pt));
    let mut found = Vec::new();
    for (lang, _) in WITHOUT {
        let mut none = Vec::new();
        for unit in &a1().units {
            for word in &unit.words {
                let mut lines = unit.lines.iter().filter(|l| l.uses.contains(&word.id));
                if !lines.any(|l| shows(word, l.text().get(lang), lang)) {
                    none.push(word.id.as_str());
                }
            }
        }
        found.push((lang, none.join(" ")));
    }
    assert_eq!(found, WITHOUT.map(|(lang, ids)| (lang, ids.to_string())));
    let journey = Journey::default();
    for direction in Direction::all() {
        let all = stops(a1(), direction);
        let now = Now { secs: 0, day: 0 };
        let mut maker = Maker { course: a1(), stops: &all, direction, journey: &journey, now, rng: Rng::new(1) };
        for (at, stage) in (0..all.len()).flat_map(|at| (0..STAGES).map(move |s| (at, s))) {
            for meet in maker.stage(at, stage).meet {
                let Meet::Word { word, line: Some(line) } = meet else { continue };
                let text = line.text().get(direction.to()).to_string();
                assert!(shows(word, &text, direction.to()), "{} {}: {text}", direction.key(), word.id);
            }
        }
    }
}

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
    for notice in &a1().exam.notices {
        let asked = [&notice.text, &notice.ask, &notice.right].into_iter().chain(&notice.wrong);
        asked.for_each(|t| add(&notice.id, t));
    }
    for letter in &a1().exam.letters {
        [&letter.title].into_iter().chain(&letter.lines).for_each(|t| add("exam", t));
    }
    a1().can_do.iter().for_each(|c| add(&c.id, &c.text));
    for (place, piece) in PLACES.iter().flat_map(|p| pieces(p).iter().map(move |piece| (p, piece))) {
        [&piece.name, &piece.line].into_iter().for_each(|t| add(place, t));
    }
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

/// How many tasks of each can-do one exam asks for.
const ASKED: [(&str, usize); 26] = [
    ("L1", 4),
    ("L2", 2),
    ("L3", 3),
    ("L4", 3),
    ("R1", 3),
    ("R2", 3),
    ("R3", 3),
    ("R4", 3),
    ("I1", 1),
    ("I2", 2),
    ("I3", 2),
    ("I4", 1),
    ("I5", 1),
    ("I6", 2),
    ("I7", 1),
    ("I8", 1),
    ("I9", 1),
    ("W1", 3),
    ("W2", 3),
    ("W3", 3),
    ("W4", 3),
    ("S1", 1),
    ("S2", 1),
    ("S3", 1),
    ("S4", 1),
    ("S5", 1),
];

#[test]
fn there_is_enough_of_every_can_do_for_three_exams() {
    let course = a1();
    let skill = |can: &str| course.can_do.iter().find(|c| c.id == can).unwrap().skill;
    assert_eq!(ASKED.len(), course.can_do.len());
    for (can, asked) in ASKED {
        let is = |all: &[String]| all.first().is_some_and(|c| c == can);
        let units = &course.units;
        let notices = units.iter().flat_map(|u| &u.notices).chain(&course.exam.notices).filter(|n| is(&n.can)).count();
        let orders = units.iter().flat_map(|u| &u.orders).filter(|o| is(&o.can)).count();
        let letters = units.iter().map(|u| &u.letter).chain(&course.exam.letters);
        let gaps: usize = letters.filter(|l| is(&l.can)).map(|l| l.lines.len()).sum();
        let replies = course.exam.replies.iter().filter(|r| is(&r.can)).count();
        let lines: Vec<_> = course.lines().filter(|l| l.can.iter().any(|c| c == can)).collect();
        let all = notices + orders + gaps + replies + lines.len();
        assert!(all >= 3 * asked, "{can}: {all} tasks, and one exam asks for {asked}");
        if skill(can) == Skill::Interaction {
            assert!(replies >= 3 && lines.len() >= 3, "{can}: {replies} replies and {} lines", lines.len());
            for line in lines {
                let few =
                    Lang::ALL.into_iter().find(|lang| falatide_core::round::pieces(line.text().get(*lang)).len() < 4);
                assert!(few.is_none(), "{} is too short to be put in order in {few:?}", line.id);
            }
        }
    }
}

/// What somebody gets who always takes the shortest answer (0), the middle one (1) or the longest (2), as a share. Answers of
/// one length share it.
fn by_length(asked: &[(&Text, Vec<&Text>)], lang: Lang, place: usize) -> f64 {
    let long = |t: &Text| t.get(lang).chars().count();
    let share = |(right, wrong): &(&Text, Vec<&Text>)| {
        let mut all: Vec<usize> = wrong.iter().map(|w| long(w)).chain([long(right)]).collect();
        all.sort_unstable();
        let taken = all[place];
        let same = all.iter().filter(|n| **n == taken).count();
        if long(right) == taken {
            1.0 / same as f64
        } else {
            0.0
        }
    };
    asked.iter().map(share).sum::<f64>() / asked.len() as f64
}

/// The limits of the exam rest on one in three for whoever guesses. So the length of an answer must not give it away.
#[test]
fn the_right_answer_is_not_known_by_its_length() {
    let course = a1();
    let all = || course.units.iter().flat_map(|u| &u.notices).chain(&course.exam.notices);
    let ask = |heard: bool| -> Vec<(&Text, Vec<&Text>)> {
        all().filter(|n| n.heard == heard).map(|n| (&n.right, n.wrong.iter().collect())).collect()
    };
    let lines: BTreeMap<&str, Text> = course.lines().map(|l| (l.id.as_str(), l.text())).collect();
    let replies = course.exam.replies.iter();
    let replies = replies.map(|r| (&lines[r.right.as_str()], r.wrong.iter().map(|w| &lines[w.as_str()]).collect()));
    for (name, asked) in [("heard", ask(true)), ("read", ask(false)), ("replies", replies.collect())] {
        for lang in Lang::ALL {
            for place in 0..3 {
                let share = by_length(&asked, lang, place);
                assert!(share <= 0.45, "{name} in {}, place {place} by length: {share:.2}", lang.key());
            }
        }
    }
}
