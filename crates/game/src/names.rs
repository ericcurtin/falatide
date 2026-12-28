// SPDX-License-Identifier: Apache-2.0
//! Where the names of things go, so that they cover nothing that somebody has to see, read or touch.

use crate::touch::Hangs;
use bevy::{platform::collections::HashMap, prelude::*};

/// How much it matters that a name leaves something free.
pub const FACE: f32 = 12.0;
pub const BUBBLE: f32 = 12.0;
pub const BUTTONS: f32 = 12.0;
pub const NAME: f32 = 10.0;
pub const THING: f32 = 12.0;
/// The same once one was taken.
pub const TOLD: f32 = 0.7;
/// The thing that was meant, once that is told.
pub const MEANT: f32 = 12.0;
/// Its own thing is still known when the name lies on a part of it.
const OWN: f32 = 1.0;
/// So near a name belongs to its thing, and so much each step further away costs.
const NEAR: f32 = 22.0;
const FAR: f32 = 160.0;
/// A name stays where it is for so much, for the eye never stands still.
const STAYS: f32 = 400.0;

/// A name, the thing it belongs to, and what both cover.
#[derive(Clone, Copy, Debug)]
pub struct Named {
    pub tag: Entity,
    pub on: Entity,
    pub own: Rect,
    pub size: Vec2,
    pub hangs: Hangs,
}

/// Something that names leave free: what it covers, how much it matters, and which thing it is.
#[derive(Clone, Copy, Debug)]
pub struct Keeps {
    pub at: Rect,
    pub weight: f32,
    pub of: Option<Entity>,
}

/// Long ones in two rows that are about as long, so that the name is not wider than it has to be.
pub fn narrow(text: &str) -> String {
    const LONG: usize = 17;
    let row = |line: &str| {
        let half = line.len() / 2;
        let gaps = line.match_indices(' ').map(|g| g.0);
        match gaps.min_by_key(|g| g.abs_diff(half)).filter(|_| line.chars().count() > LONG) {
            Some(at) => format!("{}\n{}", &line[..at], &line[at + 1..]),
            None => line.to_string(),
        }
    };
    text.lines().map(row).collect::<Vec<_>>().join("\n")
}

/// The place of a name that has no other: written on its thing, or at its corner.
pub fn fixed(hangs: Hangs, own: Rect, size: Vec2) -> Option<Vec2> {
    match hangs {
        Hangs::Inside => Some(own.center()),
        Hangs::Corner => Some(own.max - size / 2.0),
        Hangs::Over | Hangs::Below | Hangs::Tick => None,
    }
}

/// The places around its thing where the middle of a name may be, and how far each is from where it belongs.
fn places(name: &Named, keeps: &[Keeps]) -> Vec<(Vec2, f32)> {
    let (r, half) = (name.own, name.size / 2.0);
    let (middle, wide) = (r.center(), r.half_size().x);
    if name.hangs == Hangs::Tick {
        let corner = |x: f32, y: f32| middle + Vec2::new(x, y) * r.half_size();
        return [(1.0, -1.0), (-1.0, -1.0), (0.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .enumerate()
            .map(|(i, (x, y))| (corner(*x, *y), i as f32 * 60.0))
            .collect();
    }
    let below = name.hangs == Hangs::Below;
    let (over, under) = (r.min.y - 3.0 - half.y, r.max.y + 1.0 + half.y);
    let mut out = Vec::new();
    // With one end at the end of its thing, or wholly beside it.
    let ends = [half.x - wide, half.x + wide];
    for x in [0.0, 14.0, 30.0, 50.0].into_iter().chain(ends.map(f32::abs)).flat_map(|x| [x, -x]) {
        let far = x.abs() * 3.0;
        out.push((Vec2::new(middle.x + x, over), far + if below { 800.0 } else { 0.0 }));
        out.push((Vec2::new(middle.x + x, under), far + if below { 0.0 } else { 600.0 }));
        if below {
            // A row lower than its neighbour.
            out.push((Vec2::new(middle.x + x, under + 32.0), far + 300.0));
        }
        // Higher over what is near it, or a little on its own thing.
        let more = if below { [under - 10.0, under - 20.0] } else { [over - 20.0, over - 40.0] };
        out.extend(more.iter().enumerate().map(|(i, y)| (Vec2::new(middle.x + x, *y), far + 200.0 * (i + 1) as f32)));
    }
    for x in [wide + 3.0 + half.x, -wide - 3.0 - half.x] {
        for y in [0.0, -14.0, 14.0, -28.0, 28.0] {
            out.push((middle + Vec2::new(x, y), 450.0 + f32::abs(y) * 3.0));
        }
    }
    // Where nothing else is free it lies on its own thing.
    for x in [0.0, ends[0].abs(), -ends[0].abs()] {
        for y in [0.0, -14.0, 14.0, -28.0, 28.0] {
            out.push((middle + Vec2::new(x, y), 900.0 + f32::abs(x) * 3.0 + f32::abs(y) * 3.0));
        }
    }
    // Just beside what is most in its way, as near to its thing as that allows.
    let base = Vec2::new(middle.x, if below { under } else { over });
    for o in keeps.iter().filter(|o| o.weight >= FACE).map(|o| o.at.inflate(2.0)) {
        let (left, right) = (o.min.x - half.x, o.max.x + half.x);
        let level = [over, under, middle.y].into_iter().flat_map(|y| [left, right].map(|x| Vec2::new(x, y)));
        let line = [o.min.y - half.y, o.max.y + half.y].map(|y| Vec2::new(middle.x, y));
        out.extend(level.chain(line).map(|at| (at, 100.0 + at.distance(base) * 4.0)));
    }
    out
}

/// How far a name is from its thing. Further away it seems to belong to another one.
fn gap(a: Rect, b: Rect) -> f32 {
    (a.min - b.max).max(b.min - a.max).max(Vec2::ZERO).length()
}

/// How much two cover each other. Even a narrow edge counts, for it cuts off what is written there.
fn on(a: Rect, b: Rect) -> f32 {
    const EDGE: f32 = 300.0;
    let both = a.inflate(1.5).intersect(b);
    if both.is_empty() {
        return 0.0;
    }
    both.size().element_product() + if both.size().min_element() > 3.0 { EDGE } else { 0.0 }
}

/// What each name covers in the end. `last` is which of its places each had before.
pub fn spread(all: &[Named], keeps: &[Keeps], free: Rect, last: &mut HashMap<Entity, usize>) -> Vec<Rect> {
    // Each place with what it costs, whatever the other names do.
    let options: Vec<Vec<(Rect, f32)>> = all
        .iter()
        .map(|name| {
            let least = free.min + name.size / 2.0;
            let most = (free.max - name.size / 2.0).max(least);
            let before = last.get(&name.tag);
            let cost = |(k, (at, far)): (usize, (Vec2, f32))| {
                let middle = at.clamp(least, most);
                let r = Rect::from_center_size(middle, name.size);
                let covers = keeps.iter().map(|o| {
                    let own = o.of == Some(name.on);
                    on(r, o.at)
                        * if own && name.hangs == Hangs::Tick {
                            0.0
                        } else if own {
                            OWN
                        } else {
                            o.weight
                        }
                });
                let stays = if before == Some(&k) { STAYS } else { 0.0 };
                let away = (gap(r, name.own) - NEAR).max(0.0) * FAR;
                (r, covers.sum::<f32>() + far + away + middle.distance(at) * 3.0 - stays)
            };
            places(name, keeps).into_iter().enumerate().map(cost).collect()
        })
        .collect();
    let best = |i: usize, others: &dyn Fn(Rect) -> f32| {
        let costs = options[i].iter().map(|(r, c)| c + others(*r)).enumerate();
        costs.min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0))
    };
    let mut chosen: Vec<usize> = (0..all.len()).map(|i| best(i, &|_| 0.0).0).collect();
    let rest = |chosen: &[usize], skip: [usize; 2], r: Rect| {
        let others = (0..all.len()).filter(|k| !skip.contains(k));
        others.map(|k| on(r, options[k][chosen[k]].0) * NAME).sum::<f32>()
    };
    for _ in 0..4 {
        for i in 0..all.len() {
            chosen[i] = best(i, &|r| rest(&chosen, [i, i], r)).0;
        }
    }
    // Where two are still in each other's way both look for a place at once.
    for (i, k) in (0..2).flat_map(|_| (0..all.len()).flat_map(|i| (0..i).map(move |k| (i, k)))) {
        if on(options[i][chosen[i]].0, options[k][chosen[k]].0) == 0.0 {
            continue;
        }
        let both = options[i].iter().enumerate().map(|(n, (r, c))| {
            let with = c + rest(&chosen, [i, k], *r);
            let (m, other) = best(k, &|o| on(*r, o) * NAME + rest(&chosen, [i, k], o));
            (n, m, with + other)
        });
        if let Some((n, m, _)) = both.min_by(|a, b| a.2.total_cmp(&b.2)) {
            (chosen[i], chosen[k]) = (n, m);
        }
    }
    last.retain(|tag, _| all.iter().any(|n| n.tag == *tag));
    last.extend(all.iter().zip(&chosen).map(|(n, k)| (n.tag, *k)));
    chosen.iter().zip(&options).map(|(k, o)| o[*k].0).collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{
        camera::Shot,
        frame,
        insets::Insets,
        labels,
        person::tall,
        stage::{Here, PLACES},
        table,
        touch::FILLS,
    };
    use falatide_core::{
        Direction, Lang,
        content::{Who, a1},
    };

    const NONE: Insets = Insets::new([0.0; 4]);
    /// In units of the interface: phones upright and held sideways, some with a camera hole, and windows of computers.
    pub const SCREENS: [(Vec2, Insets); 14] = [
        (Vec2::new(390.0, 693.0), NONE),
        (Vec2::new(390.0, 693.0), Insets::new([0.0, 26.0, 0.0, 26.0])),
        (Vec2::new(390.0, 845.0), NONE),
        (Vec2::new(390.0, 845.0), Insets::new([0.0, 59.0, 0.0, 34.0])),
        (Vec2::new(693.0, 390.0), NONE),
        (Vec2::new(867.0, 390.0), NONE),
        (Vec2::new(845.0, 390.0), Insets::new([59.0, 0.0, 59.0, 21.0])),
        (Vec2::new(611.0, 390.0), NONE),
        (Vec2::new(921.0, 638.0), NONE),
        (Vec2::new(1152.0, 602.0), NONE),
        (Vec2::new(1229.0, 606.0), NONE),
        (Vec2::new(1280.0, 700.0), NONE),
        (Vec2::new(1280.0, 800.0), NONE),
        (Vec2::new(1458.0, 820.0), NONE),
    ];

    /// In every direction: the longest drawn word, the one with the longest meaning, and a short one, with their meanings.
    pub fn words() -> Vec<(Lang, [(String, String); 3])> {
        Direction::all().map(|d| (d.to(), longest(d.to(), d.from()))).collect()
    }

    fn longest(to: Lang, from: Lang) -> [(String, String); 3] {
        let all: Vec<_> = a1().words().filter(|w| w.drawn).map(|w| w.text()).collect();
        let both = |lang: Lang, longest: bool| {
            let count = |t: &&_| falatide_core::content::Text::get(t, lang).chars().count();
            let one = if longest { all.iter().max_by_key(count) } else { all.iter().min_by_key(count) }.unwrap();
            (one.get(to).to_string(), one.get(from).to_string())
        };
        [both(to, true), both(from, true), both(to, false)]
    }

    /// How large a name gets.
    fn size(text: &str) -> Vec2 {
        let long = text.lines().map(|l| l.chars().count()).max().unwrap_or(0);
        let letters = if long > 10 { 15.0 } else { 18.0 };
        let text = narrow(text);
        let inner = labels::WIDEST - 14.0 - 24.0;
        let wide = |l: &str| l.chars().count() as f32 * letters * 0.52;
        let rows: f32 = text.lines().map(|l| (wide(l) / inner).ceil().max(1.0)).sum();
        Vec2::new(text.lines().map(wide).fold(0.0, f32::max).min(inner) + 24.0, rows * letters * 1.2 + 12.0)
    }

    /// A place as it is seen on a screen.
    pub struct Scene {
        shot: Shot,
        screen: Vec2,
        holes: Insets,
        faces: Vec<Rect>,
        heads: Vec<Rect>,
        people: Vec<(bool, Who)>,
    }

    impl Scene {
        pub fn new(here: &Here, people: &[(bool, Who)], shot: Shot, screen: Vec2, holes: Insets) -> Self {
            let mut out = Scene { shot, screen, holes, faces: vec![], heads: vec![], people: people.to_vec() };
            let at = |down: f32, (second, who): &(bool, Who)| {
                here.stand(*second, *who).translation + Vec3::Y * (tall(*who) - down)
            };
            out.faces = people.iter().filter_map(|p| out.rect(at(0.33, p), Vec2::new(0.21, 0.24))).collect();
            out.heads = people.iter().filter_map(|p| out.rect(at(0.26, p), Vec2::new(0.24, 0.29))).collect();
            out
        }

        fn rect(&self, at: Vec3, half: Vec2) -> Option<Rect> {
            let on = |p: Vec3| {
                let s = self.shot.sees(p, self.screen.x / self.screen.y)?;
                Some(Vec2::new(s.x + 1.0, 1.0 - s.y) / 2.0 * self.screen)
            };
            let middle = on(at)?;
            Some(Rect::from_center_half_size(middle, half * (on(at + self.shot.turn() * Vec3::X)?.x - middle.x)))
        }

        /// The bubble of whom says it, off the things that stand there where it can be.
        pub fn bubble(&self, text: &str, meaning: &str, who: (bool, Who)) -> impl Fn(&[Rect]) -> Rect {
            let own = self.people.iter().position(|p| *p == who).map(|i| self.heads[i]).unwrap();
            let (heads, free) = (self.heads.clone(), self.holes.inside(self.screen, 10.0));
            let (text, meaning, low) = (text.to_string(), meaning.to_string(), labels::is_low(self.screen));
            move |things| frame::bubble_of(&text, &meaning, own, &heads, things, free, low)
        }
    }

    /// What was wrong, and how often it was looked at.
    #[derive(Default)]
    pub struct Found {
        bad: Vec<String>,
        /// How often, and how deep at most.
        kinds: std::collections::BTreeMap<String, (usize, f32)>,
        count: usize,
    }

    impl Found {
        pub fn look(
            &mut self,
            scene: &Scene,
            things: &[(Vec3, f32)],
            named: &[(usize, String, Hangs)],
            bubble: impl Fn(&[Rect]) -> Rect,
            what: &str,
        ) {
            // Once it is told what was meant nothing else can be chosen any more.
            let meant = named.iter().find(|n| n.2 == Hangs::Tick).map(|n| n.0);
            let told = meant.is_some() || named.iter().any(|n| n.1.contains('\n'));
            let mut world = World::new();
            let ids: Vec<Entity> = things.iter().map(|_| world.spawn_empty().id()).collect();
            let rect = |n: usize, k: f32| {
                let (at, half) = things[n];
                scene.rect(at + Vec3::Y * half, Vec2::splat(half * k)).unwrap()
            };
            let all: Vec<Named> = named
                .iter()
                .map(|(n, text, hangs)| {
                    let size = if *hangs == Hangs::Tick {
                        Vec2::splat(30.0)
                    } else {
                        size(text) + if told { 9.0 } else { 0.0 }
                    };
                    Named { tag: world.spawn_empty().id(), on: ids[*n], own: rect(*n, 1.0), size, hangs: *hangs }
                })
                .collect();
            let whole: Vec<Rect> = (0..things.len()).map(|n| rect(n, 1.0)).collect();
            let bubble = bubble(&whole);
            let mut keeps = vec![(Keeps { at: bubble, weight: BUBBLE, of: None }, "bubble")];
            keeps.extend(scene.faces.iter().map(|f| (Keeps { at: *f, weight: FACE, of: None }, "face")));
            let keep = labels::buttons(scene.screen, scene.holes);
            keeps.extend(keep.all().map(|at| (Keeps { at, weight: BUTTONS, of: None }, "buttons")));
            keeps.extend((0..things.len()).map(|n| {
                let (weight, what) = match () {
                    () if meant == Some(n) => (MEANT, "what was meant"),
                    () if told => (TOLD, ""),
                    () => (THING, "thing"),
                };
                (Keeps { at: rect(n, FILLS), weight, of: Some(ids[n]) }, what)
            }));
            let only: Vec<Keeps> = keeps.iter().map(|k| k.0).collect();
            let spots = spread(&all, &only, scene.holes.inside(scene.screen, 6.0), &mut HashMap::default());
            self.count += 1;
            for (i, r) in spots.iter().enumerate() {
                let kind = if all[i].hangs == Hangs::Tick { "tick" } else { "name" };
                let deep = |o: &Rect| o.intersect(*r).size().min_element();
                let on = keeps.iter().filter(|(k, _)| k.of != Some(all[i].on)).map(|(k, what)| (*what, deep(&k.at)));
                let on = on.chain(spots[..i].iter().map(|o| ("name", deep(o))));
                let away = gap(*r, all[i].own);
                let on = on.chain([("nothing, far from its thing,", if away > 45.0 { away } else { 0.0 })]);
                // Beside its sign a name has an empty edge, and a tenth of a thing hides nothing of it.
                let least = |on: &str| if on == "thing" { 7.0 } else { 4.0 };
                for (on, deep) in on.filter(|(on, deep)| !on.is_empty() && *deep > least(on)) {
                    let when = if told { "told" } else { "open" };
                    let key = format!("{} {when} {kind} on {on}", scene.screen);
                    let known = self.kinds.entry(key).or_default();
                    *known = (known.0 + 1, known.1.max(deep));
                    self.bad.push(format!("{what} ({when}): {kind} on {on} by {deep} {r:?} {:?}", named[i].1));
                }
            }
        }

        /// Nothing but that in so few of the cases a name is far from its thing or on another one, once all is told.
        pub fn hardly_any(mut self, share: f32) {
            let few = |b: &String| b.contains("(told)") && !["bubble", "face"].iter().any(|w| b.contains(w));
            let far = self.bad.iter().filter(|b| few(b)).count();
            assert!((far as f32) < self.count as f32 * share, "{far} of {}", self.count);
            self.bad.retain(|b| !few(b));
            self.none();
        }

        pub fn none(&self) {
            let step = self.bad.len() / 30 + 1;
            let some: Vec<&String> = self.bad.iter().step_by(step).collect();
            assert!(self.bad.is_empty(), "{:#?} in {} pictures\n{some:#?}", self.kinds, self.count);
        }
    }

    /// The four things of the crab, before anything is chosen, and what is wrong on a counter.
    #[test]
    fn names_leave_things_free_that_can_be_chosen() {
        let (mut found, all) = (Found::default(), words());
        for (screen, holes) in SCREENS {
            let shape = screen.x / screen.y;
            for place in PLACES {
                let here = Here::at(place);
                let people = [(false, Who::Bruno), (true, Who::Lia)];
                for (spots, scale, size, sets) in [
                    (table::four(&here).to_vec(), table::LARGE, Vec2::new(0.26, 0.36), vec![vec![0, 1, 2, 3]]),
                    (table::places(&here, 8), 1.0, Vec2::new(0.24, 0.40), vec![vec![4, 5], vec![4, 7], vec![0, 1]]),
                ] {
                    let shots = table::flatter(&here, &people, (shape, holes.top), &spots, size, f32::MAX);
                    let shot = shots[usize::from(shape > 1.2)];
                    let wide = labels::aside(screen).is_some();
                    let shot = if wide { table::past_buttons(shot, screen, holes, &spots, size) } else { shot };
                    let scene = Scene::new(&here, &people, shot, screen, holes);
                    let things: Vec<_> = spots.iter().map(|s| (*s, 0.15 * scale)).collect();
                    for (i, (to, [long, other, short])) in all.iter().enumerate() {
                        let words = [if place.len() % 2 == 0 { long } else { other }, short];
                        for set in &sets {
                            let four = set.len() == 4;
                            // Before anything is chosen no meaning is there.
                            if four && all[..i].iter().any(|a| a.0 == *to) || !four && i % 3 != place.len() % 3 {
                                continue;
                            }
                            for mix in 0..words.len().pow(set.len() as u32) {
                                let word = |i: usize| words[mix / words.len().pow(i as u32) % words.len()];
                                // Nobody mixes the same word twice, but two may be as long.
                                let named: Vec<_> = set
                                    .iter()
                                    .enumerate()
                                    .map(|(i, n)| {
                                        let (word, meaning) = word(i);
                                        let text = if four { word.to_string() } else { format!("{word}\n{meaning}") };
                                        (*n, text, Hangs::Below)
                                    })
                                    .collect();
                                let bubble = scene.bubble(&long.0, &long.1, people[0]);
                                let what = format!("{screen} {} {place} {to:?} {set:?}", holes.top);
                                found.look(&scene, &things, &named, bubble, &what);
                            }
                        }
                    }
                }
            }
        }
        // Two neighbours that were both wrong, with the longest names there are.
        found.hardly_any(0.01);
    }

    #[test]
    fn names_side_by_side_do_not_cover_each_other() {
        let mut world = World::new();
        for hangs in [Hangs::Over, Hangs::Below] {
            let mut at = |x: f32, wide: f32| {
                let own = Rect::from_center_half_size(Vec2::new(x, 300.0), Vec2::splat(24.0));
                let (tag, on) = (world.spawn_empty().id(), world.spawn_empty().id());
                Named { tag, on, own, size: Vec2::new(wide, 32.0), hangs }
            };
            let all = [at(60.0, 110.0), at(150.0, 120.0), at(240.0, 90.0), at(330.0, 100.0)];
            let free = NONE.inside(Vec2::new(390.0, 845.0), 6.0);
            let mut last = HashMap::default();
            let spots = spread(&all, &[], free, &mut last);
            for i in 0..4 {
                for k in 0..i {
                    assert!(spots[i].intersect(spots[k]).is_empty(), "{i} {k} {spots:?}");
                }
            }
            // Nothing moves as long as nothing happens.
            assert_eq!(spread(&all, &[], free, &mut last), spots);
        }
    }

    #[test]
    fn a_name_never_covers_a_face() {
        let mut world = World::new();
        let face = |x: f32| Rect::from_center_half_size(Vec2::new(x, 300.0), Vec2::new(30.0, 34.0));
        let faces = [face(120.0), face(230.0)];
        let keeps = faces.map(|at| Keeps { at, weight: FACE, of: None });
        for (x, y) in [70.0, 120.0, 200.0, 260.0, 330.0].into_iter().flat_map(|x| [330.0, 370.0, 420.0].map(|y| (x, y)))
        {
            for wide in [70.0, 150.0] {
                let own = Rect::from_center_half_size(Vec2::new(x, y), Vec2::splat(24.0));
                let (tag, on) = (world.spawn_empty().id(), world.spawn_empty().id());
                let all = [Named { tag, on, own, size: Vec2::new(wide, 52.0), hangs: Hangs::Over }];
                let free = NONE.inside(Vec2::new(390.0, 845.0), 6.0);
                let own = spread(&all, &keeps, free, &mut HashMap::default())[0];
                assert!(faces.iter().all(|f| own.intersect(*f).is_empty()), "{x} {y} {wide}: {own:?}");
            }
        }
    }
}
