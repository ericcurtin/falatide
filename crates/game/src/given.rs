// SPDX-License-Identifier: Apache-2.0
//! Until 0.1.57 the colour of a place was one circle that grew with every stage. Whoever played then keeps that circle:
//! nothing in it is ever grey again. Pieces that lie in it are won already, and the stages that are left win the others,
//! first those that change most in the picture.

use crate::{
    circle::{HEARTS, PIECES, SKIES, Seen},
    frame::{painted_by, together},
    paint::ALL,
    pieces::{self, MOST},
    stage::PLACES,
};
use falatide_core::{
    Direction,
    progress::{Given, Save},
};

/// So much of a piece is in the circle when it counts as won, or less if its own stage was done.
const WHOLE: f32 = 0.75;
const WHOLE_IF_DONE: f32 = 0.5;
/// A stage changes at least so much of the picture, in percent.
const LEAST: f32 = 1.2;

/// So many stages have a piece of their own, wherever that is possible.
const NEXT: usize = 6;

/// Metres from the edge of the circle in which the colours are pale.
const PALE: f32 = 0.22;
/// No part of a later piece is smaller than that, in percent of the title page, while an earlier one can be shared.
const SMALL: f32 = 1.5;

/// Looks once at each direction of a save from before the pieces.
pub fn settle(save: &mut Save) {
    for direction in Direction::all() {
        let Some(journey) = save.journeys.get(&direction.key()).filter(|j| j.given.is_none()) else { continue };
        let all = (0..PLACES.len()).filter_map(|p| {
            let stages = painted_by(journey, direction, PLACES[p]);
            let share = together(&stages);
            (share > 0.0 && share < 1.0).then(|| (PLACES[p].to_string(), given(p, &stages, share)))
        });
        let all = all.collect();
        save.journeys.entry(direction.key()).and_modify(|j| j.given = Some(all));
    }
}

fn given(p: usize, stages: &[f32], share: f32) -> Given {
    // As far as the version before let it come.
    let metres = share * (ALL * 0.62 + 1.0) - 1.0;
    let sky = pieces::of(PLACES[p]).iter().position(|p| p.sky);
    let is_done = |n: &usize| stages[*n] >= 1.0;
    let mut all = Given {
        circle: [HEARTS[p][0], HEARTS[p][1], HEARTS[p][2], metres],
        // It was only whole at the very end, so there is always something left to win.
        sky: ((metres + 1.0) / (ALL * 0.62)).clamp(0.0, 0.95),
        done: (0..stages.len()).filter(is_done).map(|n| 1 << n).sum(),
        inside: PIECES[p].iter().map(|s| s.inside(metres)).collect(),
        ..Given::default()
    };
    let least = |n: usize| if is_done(&(n * stages.len() / MOST)) { WHOLE_IF_DONE } else { WHOLE };
    let (whole, left): (Vec<usize>, Vec<usize>) =
        (0..MOST).filter(|n| sky != Some(*n)).partition(|n| all.inside[*n] >= least(*n));
    all.whole = whole.into_iter().map(|n| n as u8 + 1).collect();
    let count = stages.len() - (0..stages.len()).filter(is_done).count();
    // At the edge of the circle the colours are pale, and there is still much to win.
    let bright: Vec<f32> = PIECES[p].iter().map(|s| s.inside(metres - PALE)).collect();
    all.wins = shared_out(&PIECES[p], &bright, left, sky.map(|n| (n, SKIES[p] * (1.0 - all.sky))), count);
    all
}

/// Which of the pieces that are left each of so many stages wins. The sky comes at the end of the place.
fn shared_out(
    seen: &[Seen; MOST],
    inside: &[f32],
    mut left: Vec<usize>,
    sky: Option<(usize, f32)>,
    stages: usize,
) -> Vec<Vec<u8>> {
    // Most people hold their phone upright.
    let changes = |n: usize| (seen[n].title[0] + seen[n].title[1] / 10.0) * (1.0 - inside[n]);
    left.sort_by(|a, b| changes(*b).total_cmp(&changes(*a)));
    left.extend(sky.map(|s| s.0));
    // What each group changes in the picture that shows most of it, and how many stages it takes.
    let most = |n: usize| match sky {
        Some((s, change)) if s == n => change,
        _ => seen[n].most * (1.0 - inside[n]),
    };
    let mut groups: Vec<(Vec<usize>, f32, usize)> = left.iter().map(|n| (vec![*n], most(*n), 1)).collect();
    let small = |g: &[(Vec<usize>, f32, usize)]| (0..g.len()).min_by(|a, b| g[*a].1.total_cmp(&g[*b].1)).unwrap_or(0);
    while groups.len() > stages.max(1) || groups.len() > 1 && groups[small(&groups)].1 < LEAST {
        // The smallest one goes along with the next smallest, and the larger one of them is told.
        let at = small(&groups);
        let (mut with, change, _) = groups.remove(at);
        let to = small(&groups);
        with.extend(&groups[to].0);
        groups[to] = (with, groups[to].1 + change, 1);
    }
    // Whatever is shared is large on the title page, so that each part of it is seen. The next stages have a piece each,
    // unless the others would be cut too small.
    let shown = |g: &(Vec<usize>, f32, usize)| {
        let one = |n: &usize| if sky.is_some_and(|s| s.0 == *n) { most(*n) } else { changes(*n) };
        g.0.iter().map(one).sum::<f32>() / g.2 as f32
    };
    for _ in groups.len()..stages {
        let largest =
            |from: usize| (from..groups.len()).max_by(|a, b| shown(&groups[*a]).total_cmp(&shown(&groups[*b])));
        let at =
            largest(NEXT).filter(|n| shown(&groups[*n]) / (groups[*n].2 + 1) as f32 * groups[*n].2 as f32 >= SMALL);
        if let Some(n) = at.or_else(|| largest(0)) {
            groups[n].2 += 1;
        }
    }
    let wins = |(all, _, times): (Vec<usize>, f32, usize)| {
        std::iter::repeat_n(all.iter().map(|n| *n as u8 + 1).collect::<Vec<u8>>(), times)
    };
    groups.into_iter().flat_map(wins).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        frame::life,
        pieces::{Plan, bits},
        stage::chapter,
    };
    use falatide_core::{
        content::a1,
        path::{STAGES, stops},
        progress::Journey,
    };

    /// A save of 0.1.57: the first stages of a place are done, and nothing is known of pieces.
    fn old(direction: Direction, place: usize, done: usize) -> (Save, Vec<(&'static str, usize)>) {
        let mut save = Save { started: true, ..Save::default() };
        (save.settings.from, save.settings.to) = (direction.from(), direction.to());
        let all = stops(a1(), direction);
        let mine = all.iter().filter(|s| chapter(s.id) == place).flat_map(|s| (0..STAGES).map(|n| (s.id, n)));
        let mine: Vec<_> = mine.collect();
        let mut journey = Journey::default();
        mine.iter().take(done).for_each(|(unit, stage)| _ = journey.finish(unit, *stage));
        save.journeys.insert(direction.key(), journey);
        (save, mine)
    }

    #[test]
    fn the_old_circle_stays_and_every_stage_left_changes_the_picture() {
        let mut small = vec![];
        for direction in Direction::all() {
            for (p, place) in PLACES.iter().enumerate() {
                for done in [0, 1, 3, 5, 8, 12, 16, 20, 23] {
                    let (mut save, mine) = old(direction, p, done);
                    if done >= mine.len() {
                        continue;
                    }
                    let share = together(&painted_by(save.journey().unwrap(), direction, place));
                    settle(&mut save);
                    let what = format!("{direction:?} {place} {done}");
                    let circle = Plan::of(&save, place).circle();
                    let before = Plan::of(&save, place).shares();
                    if done == 0 {
                        assert!(circle.w < -1.0 && before.iter().all(|s| *s == 0.0), "{what}: nothing for who is new");
                    } else {
                        // The shader keeps all of it, so it is the same circle as before.
                        assert_eq!(circle.to_array()[..3], HEARTS[p], "{what}");
                        assert!((circle.w - (share * (ALL * 0.62 + 1.0) - 1.0)).abs() < 1e-5, "{what}");
                    }
                    // Whoever stops and comes back finds the same.
                    let kept: Save = serde_json::from_slice(&serde_json::to_vec(&save).unwrap()).unwrap();
                    assert_eq!(Plan::of(&kept, place).shares(), before, "{what}");
                    let given = save.journey().unwrap().given.as_ref().unwrap().get(*place).cloned();
                    let mut last = before;
                    let (mut sum, mut changes) = (0.0, vec![]);
                    for (unit, stage) in &mine[done..] {
                        let numbers = Plan::of(&save, place).numbers(unit, *stage);
                        save.journey_mut().finish(unit, *stage);
                        settle(&mut save);
                        let now = Plan::of(&save, place).shares();
                        assert!(now.iter().zip(&last).all(|(a, b)| a >= b), "{what}: {unit} {stage} takes something");
                        for n in 1..=MOST {
                            assert_eq!(now[n - 1] > last[n - 1], numbers.contains(&n), "{what}: {unit} {stage}, {n}");
                        }
                        if let Some(g) = &given {
                            // In percent of the picture that shows most of it.
                            let sky = pieces::of(place).iter().position(|p| p.sky);
                            let grey = |n: usize| if sky == Some(n) { SKIES[p] } else { PIECES[p][n].most };
                            let inside = |n: usize| PIECES[p][n].inside(g.circle[3] - PALE);
                            // A share counts from what one sees of the piece already.
                            let won = |n: usize, s: f32| {
                                if g.inside[n] < 1.0 { ((s - g.inside[n]) / (1.0 - g.inside[n])).max(0.0) } else { 1.0 }
                            };
                            let from =
                                |n: usize, s: f32| if sky == Some(n) { s } else { won(n, s) * (1.0 - inside(n)) };
                            let change: f32 = (0..MOST).map(|n| grey(n) * (from(n, now[n]) - from(n, last[n]))).sum();
                            sum += change;
                            changes.push((change, format!("{what}: {unit} {stage} {numbers:?}")));
                        }
                        last = now;
                    }
                    // Late in a place there may be too little left for all.
                    let least = (sum / changes.len().max(1) as f32 * 0.5).min(1.0);
                    small.extend(
                        changes
                            .into_iter()
                            .filter(|c| c.0 < least)
                            .map(|(c, what)| format!("{what} {c:.2} of {least:.2}")),
                    );
                    assert!(last.iter().all(|s| *s == 1.0) && life(&save, place) == 1.0, "{what}: {last:?}");
                }
            }
        }
        assert!(small.is_empty(), "{} stages change too little:\n{}", small.len(), small.join("\n"));
    }

    /// The very case of a player: three stages in the harbour.
    #[test]
    fn after_three_stages_of_the_harbour_nearly_every_stage_has_a_piece() {
        let (mut save, mine) = old(Direction::DEFAULT, 0, 3);
        settle(&mut save);
        let plan = Plan::of(&save, "harbour");
        let shares = plan.shares();
        let whole: Vec<usize> = (1..=MOST).filter(|n| shares[n - 1] >= 1.0).collect();
        assert!(whole == [1, 2, 3, 4, 5, 7, 12], "{whole:?}");
        let mut next: Vec<usize> = mine[3..].iter().filter_map(|(u, s)| plan.numbers(u, *s).pop()).collect();
        assert_eq!((next.len(), next.last()), (21, Some(&24)));
        next.dedup();
        assert!(next.len() >= 15, "{next:?}");
        // On a phone each of the next stages changes what one sees at once.
        for (unit, stage) in &mine[3..8] {
            let n = plan.numbers(unit, *stage).pop().unwrap() - 1;
            let grey = 1.0 - PIECES[0][n].inside(plan.circle().w - PALE);
            assert!(PIECES[0][n].title[0] * grey > 1.2, "{unit} {stage}: {}", n + 1);
        }
    }

    /// What each stage wins, for a table of what it changes: `cargo test -- --ignored --nocapture wins_of`.
    #[test]
    #[ignore]
    fn wins_of_old_saves() {
        for (p, done) in [(0, 3), (0, 5), (0, 8), (0, 11), (1, 3), (1, 8)] {
            let (mut save, _) = old(Direction::DEFAULT, p, done);
            settle(&mut save);
            let given = &save.journey().unwrap().given.as_ref().unwrap()[PLACES[p]];
            println!("WINS {}", serde_json::json!([PLACES[p], done, given.circle, given.sky, given.whole, given.wins]));
        }
    }

    #[test]
    fn a_float_holds_a_bit_for_each_piece() {
        let all: Vec<usize> = (1..=MOST).collect();
        assert_eq!(bits(&all) as u32, (1 << (MOST + 1)) - 2);
        all.iter().for_each(|n| assert_eq!(bits(&all[..*n]) as u32 >> n & 1, 1));
    }

    /// The file that 0.1.55 wrote after two stages. It keeps its circle, and 0.1.55 finds all that it wrote.
    #[test]
    fn a_save_of_0_1_55_keeps_its_colours() {
        let bytes = include_bytes!("../../core/tests/saves/0.1.55.json");
        let dir = std::env::temp_dir().join(format!("falatide-given-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("save.json"), bytes).unwrap();
        let args = crate::args::Args { save: dir.to_str().map(String::from), ..Default::default() };
        let book = crate::book::Book::open(&args);
        let _ = std::fs::remove_dir_all(&dir);
        let share = together(&painted_by(book.save.journey().unwrap(), Direction::DEFAULT, "harbour"));
        let circle = Plan::of(&book.save, "harbour").circle();
        assert!(share > 0.0 && (circle.w - (share * (ALL * 0.62 + 1.0) - 1.0)).abs() < 1e-5, "{circle}");
        let raw = |b: &[u8]| -> serde_json::Value { serde_json::from_slice(b).unwrap() };
        let was = raw(&bytes[bytes.iter().position(|b| *b == b'\n').unwrap() + 1..]);
        let now = raw(&serde_json::to_vec(&book.save).unwrap());
        for (name, was) in was["journeys"]["en-pt"].as_object().unwrap() {
            let now = &now["journeys"]["en-pt"][name];
            assert_eq!(was.as_object().map(|o| o.len()), now.as_object().map(|o| o.len()), "{name}");
        }
        assert_eq!(was["journeys"]["en-pt"]["stages"], now["journeys"]["en-pt"]["stages"]);
    }
}
