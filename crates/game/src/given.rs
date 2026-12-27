// SPDX-License-Identifier: Apache-2.0
//! Until 0.1.58 the colour of a place was one circle that grew with every stage. Whoever played then keeps what they
//! saw: each piece that the circle had reached is given to them, once, and the stages that are left win the others.

use crate::{
    frame::{painted_by, together},
    paint::ALL,
    pieces::{self, MOST},
    stage::PLACES,
};
use falatide_core::{
    Direction,
    progress::{Given, Save},
};

/// No metres: the sky had a share of its colour everywhere.
const SKY: f32 = f32::INFINITY;

/// How near to each piece the circle had to come, in metres from its middle, until a tenth of the piece had its colour
/// or any spot of it that is seen in a round or on the title page. Measured once on the models, and never to be changed.
#[allow(clippy::approx_constant)]
const SEEN: [[f32; MOST]; PLACES.len()] = [
    [
        1.19, 0.6, 2.59, 0.72, 0.63, 2.45, 2.61, 3.44, 3.0, 2.82, 1.11, 0.89, 2.5, 5.81, 6.4, 1.59, 1.14, 6.91, 5.96,
        2.81, 4.11, 4.62, 12.05, SKY,
    ],
    [
        0.89, 2.36, 0.67, 0.41, 0.74, 0.85, 0.68, 3.22, 2.99, 2.65, 3.08, 2.43, 1.51, 3.39, 3.3, SKY, 4.57, 1.9, 3.54,
        4.14, 3.1, 2.58, 5.08, 1.35,
    ],
    [
        0.49, 2.0, 2.62, 1.23, 0.59, 1.0, 2.01, 0.59, 1.77, 6.67, 5.07, 0.78, 6.36, 1.61, 7.3, 5.65, 2.75, 7.39, 6.43,
        2.91, 6.79, 2.12, 3.19, 2.11,
    ],
    [
        1.34, 1.23, 0.33, 1.89, 1.71, 3.42, 0.99, 4.43, 2.07, 1.07, 2.42, 2.3, 2.86, 3.29, 4.28, SKY, 1.78, 2.96, 2.28,
        1.35, 3.59, 1.12, 0.73, 1.74,
    ],
    [
        0.22, 1.25, 0.6, 2.52, 1.88, 6.61, 7.47, 1.81, 6.9, 7.48, 1.33, 1.22, 1.21, 10.04, 2.6, 2.66, 3.87, 2.21, 3.86,
        3.06, 7.41, 2.28, 2.7, 7.46,
    ],
    [
        0.29, 2.87, 2.47, 2.23, 5.03, 1.13, 3.3, 0.61, 2.77, 2.24, 2.93, 1.96, 3.41, 2.84, 2.63, 2.43, 4.63, 6.1, 8.35,
        6.7, 2.76, 8.61, 3.91, 7.71,
    ],
    [
        0.41, 3.01, 1.9, 0.51, 0.83, 1.58, 1.89, 3.65, 3.07, 1.49, 1.53, 2.64, 3.87, 3.44, 5.63, 4.71, 4.3, 4.35, 3.98,
        3.36, 3.91, 1.51, SKY, 1.45,
    ],
    [
        0.29, 0.7, 2.07, 0.6, 5.95, 3.56, 8.82, 2.64, 1.72, 1.61, 2.78, 3.53, 11.57, 6.62, 1.4, 4.17, 2.45, 4.53, 1.93,
        2.24, 33.33, 3.28, 1.51, 7.58,
    ],
];

/// Metres that the circle came for a share. Its edge wavers a little.
fn metres(share: f32) -> f32 {
    share * (ALL * 0.62 + 1.0) - 1.0 + 0.1
}

/// Looks once at each direction of a save from before the pieces.
pub fn settle(save: &mut Save) {
    for direction in Direction::all() {
        let Some(journey) = save.journeys.get(&direction.key()).filter(|j| j.given.is_none()) else { continue };
        let all = PLACES.iter().zip(SEEN).filter_map(|(place, seen)| {
            let stages = painted_by(journey, direction, place);
            let share = together(&stages);
            let done = (0..stages.len()).filter(|n| stages[*n] >= 1.0).map(|n| 1 << n).sum();
            let sky = pieces::of(place).iter().position(|p| p.sky);
            (share > 0.0 && share < 1.0).then(|| {
                let under_the_sky = sky.is_some_and(|n| seen[n] < metres(share));
                (place.to_string(), Given { pieces: reached(sky, &seen, share), under_the_sky, done })
            })
        });
        let all = all.collect();
        save.journeys.entry(direction.key()).and_modify(|j| j.given = Some(all));
    }
}

/// What the circle showed of each piece at a share of the place. The sky was only whole at the very end, so there is
/// always something left to win.
fn reached(sky: Option<usize>, seen: &[f32; MOST], share: f32) -> Vec<f32> {
    let of_the_sky = ((metres(share) + 0.9) / (ALL * 0.62)).clamp(0.0, 0.95);
    let one = |(n, near): (usize, &f32)| match sky == Some(n) {
        true => of_the_sky,
        false => f32::from(u8::from(*near < metres(share))),
    };
    seen.iter().enumerate().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{frame::life, pieces::Plan, stage::chapter};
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
    fn nobody_loses_what_the_circle_showed_and_every_stage_left_paints() {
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
                    let before = Plan::of(&save, place).shares();
                    let things = Plan::of(&save, place).of_things();
                    for (n, near) in SEEN[p].iter().enumerate().filter(|_| done > 0) {
                        assert!(*near >= metres(share) || things[n] == 1.0, "{what}: piece {} was in colour", n + 1);
                    }
                    let sky = pieces::of(place).iter().position(|p| p.sky).unwrap();
                    assert!(
                        done == 0 || before[sky] >= (share * 1.06).min(0.95) - 1e-3,
                        "{what}: the sky was brighter"
                    );
                    assert!(done > 0 || before.iter().all(|s| *s == 0.0), "{what}: nothing is given to who is new");
                    // Whoever stops and comes back finds the same.
                    let kept: Save = serde_json::from_slice(&serde_json::to_vec(&save).unwrap()).unwrap();
                    assert_eq!(Plan::of(&kept, place).shares(), before, "{what}");
                    let mut last = before;
                    for (unit, stage) in &mine[done..] {
                        let numbers = Plan::of(&save, place).numbers(unit, *stage);
                        save.journey_mut().finish(unit, *stage);
                        settle(&mut save);
                        let now = Plan::of(&save, place).shares();
                        assert!(now.iter().zip(&last).all(|(a, b)| a >= b), "{what}: {unit} {stage} takes something");
                        let grown: Vec<usize> =
                            (0..MOST).filter(|n| now[*n] > last[*n] + 0.02).map(|n| n + 1).collect();
                        assert!(!grown.is_empty(), "{what}: {unit} {stage} paints nothing");
                        assert_eq!([grown[0], grown[grown.len() - 1]], numbers, "{what}: {unit} {stage}");
                        last = now;
                    }
                    assert!(last.iter().all(|s| *s == 1.0) && life(&save, place) == 1.0, "{what}: {last:?}");
                }
            }
        }
    }

    /// The file that 0.1.55 wrote after two stages. It keeps all that it showed, and 0.1.55 finds all that it wrote.
    #[test]
    fn a_save_of_0_1_55_keeps_its_colours() {
        let bytes = include_bytes!("../../core/tests/saves/0.1.55.json");
        let dir = std::env::temp_dir().join(format!("falatide-given-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("save.json"), bytes).unwrap();
        let args = crate::args::Args { save: dir.to_str().map(String::from), ..Default::default() };
        let book = crate::book::Book::open(&args);
        let _ = std::fs::remove_dir_all(&dir);
        let shares = Plan::of(&book.save, "harbour").of_things();
        let share = together(&painted_by(book.save.journey().unwrap(), Direction::DEFAULT, "harbour"));
        assert!(share > 0.0);
        for (n, near) in SEEN[0].iter().enumerate() {
            assert!(*near >= metres(share) || shares[n] == 1.0, "piece {}", n + 1);
        }
        assert!([1, 2, 4, 5].iter().all(|n| shares[n - 1] == 1.0), "{shares:?}");
        let raw = |b: &[u8]| -> serde_json::Value { serde_json::from_slice(b).unwrap() };
        let was = raw(&bytes[bytes.iter().position(|b| *b == b'\n').unwrap() + 1..]);
        let now = raw(&serde_json::to_vec(&book.save).unwrap());
        for (name, was) in was["journeys"]["en-pt"].as_object().unwrap() {
            let now = &now["journeys"]["en-pt"][name];
            assert_eq!(was.as_object().map(|o| o.len()), now.as_object().map(|o| o.len()), "{name}");
        }
        assert_eq!(was["journeys"]["en-pt"]["stages"], now["journeys"]["en-pt"]["stages"]);
    }

    /// The very case of a player: three stages in the harbour. The hut, the boat and the lamps had their colour.
    #[test]
    fn three_stages_of_the_harbour_keep_the_hut_and_the_boat() {
        let (mut save, _) = old(Direction::DEFAULT, 0, 3);
        settle(&mut save);
        let shares = Plan::of(&save, "harbour").shares();
        let whole: Vec<usize> = (1..=MOST).filter(|n| shares[n - 1] >= 1.0).collect();
        assert!(whole.contains(&4) && whole.contains(&5) && whole.contains(&6), "the hut, the plants, the boat");
        assert_eq!(whole, [1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 16, 17, 20]);
        let plan = Plan::of(&save, "harbour");
        assert_eq!([0, 1, 2].map(|s| plan.numbers("u01", s)[1]), [1, 2, 3], "what is done shows its own piece");
        assert_eq!(plan.numbers("u01", 3), [8, 8], "the beach is next");
    }
}
