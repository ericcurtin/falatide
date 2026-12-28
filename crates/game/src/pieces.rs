// SPDX-License-Identifier: Apache-2.0
//! The pieces of a place, one for each of its stages: where their colour grows from, and what moves once they are won.

use crate::{
    book::Book,
    camera::{Gaze, Lean, Shot},
    cards,
    frame::{Running, Scene, Step},
    paint::{Colour, Paint, Paints, WAVES},
    stage::{Here, PLACES, chapter},
};
use bevy::prelude::*;
use falatide_core::{
    Direction, Lang, content,
    path::all_stops,
    progress::{Given, Journey, Save},
};

/// The most pieces of a place. The shaders have room for them and for what has no number.
pub const MOST: usize = 24;

#[derive(Clone, Copy, Debug)]
pub struct Piece {
    /// From where the colour grows, how far it is to what is seen of the piece, and to its last corner.
    pub centre: Vec3,
    pub radius: f32,
    pub far: f32,
    /// The sky belongs to it. A piece that is nothing but sky has no place of its own.
    pub sky: bool,
    /// The parts that move from then on.
    pub begins: &'static [&'static str],
    /// The way of what drives or sails.
    pub path: &'static [Vec3],
    /// How the eye of its rounds is moved so that it is in the picture, on an upright and on a wide screen.
    pub leans: [Lean; 2],
    /// A look of its own, where no round can show it.
    pub looks: [Option<Shot>; 2],
    /// How it is seen beside the cards, where neither that look nor the ordinary view shows it well.
    pub cards: [Option<Shot>; 2],
}

/// The card with the result at its highest, with a long title, new words and the score: how wide and how high, and how
/// far from the lower edge of an upright screen, in points.
#[cfg(test)]
const CARD: [f32; 3] = [345.0, 420.0, 24.0];

/// The shapes of a phone and of a window. Others see a little more at the sides.
const SHAPES: [f32; 2] = [0.46, 1.6];

impl Piece {
    /// The piece beside the cards, at a spot of the free part from -1 to 1. The eye comes nearer on the line on which it sees the piece in
    /// `from` or in its own look, or a little beside it, and turns away until the piece is at its spot. A head that would
    /// be cut off by the edge above comes into the picture.
    /// Nor does the ground end in the picture.
    pub fn beside(
        &self,
        place: &str,
        from: [Shot; 2],
        spots: [Vec2; 2],
        turns: [[f32; 3]; 2],
        heads: &[Vec3],
    ) -> [Shot; 2] {
        /// The nearest and the farthest without a look, and how much farther than its own look.
        const NEAR: f32 = 5.0;
        const FAR: [f32; 2] = [7.5, 6.5];
        const BACK: [f32; 2] = [1.2, 1.1];
        /// Metres from the eye to a face.
        const CLOSE: f32 = 2.3;
        std::array::from_fn(|i| {
            let own = self.cards[i].or(self.looks[i]);
            if own.is_none() && self.is_only_sky() {
                return cards::inside(place, from[i], i);
            }
            let at = own.map_or(self.centre, |l| l.at);
            let line = at - own.unwrap_or(from[i]).eye();
            // A view that was made for the cards needs no change, for nobody either.
            let ([aside_by, down_by, back], farther, heads) = match self.cards[i] {
                Some(_) => ([0.0, 0.0, 1.0], 1.0, &[][..]),
                None => (turns[i], BACK[i], heads),
            };
            let deep =
                back * own.map_or((self.radius * 4.0).clamp(NEAR, FAR[i]).min(line.length()), |l| l.away * farther);
            let up = (crate::camera::angle(SHAPES[i]) / 2.0).tan();
            let put = |spot: Vec2, deep: f32, more: f32, flat: f32| {
                // How far the spot is from the middle, as angles.
                let (aside, above) = ((spot.x * up * SHAPES[i]).atan(), (spot.y * up).atan());
                let yaw = f32::atan2(-line.x, -line.z) + aside + aside_by + more;
                let pitch = (-line.y / line.length()).asin() + above + down_by - flat;
                Shot { yaw, pitch, ..from[i] }.put(at, spot, deep, SHAPES[i])
            };
            let cut = |shot: &Shot| {
                heads.iter().filter(|_| i == 0).any(|head| {
                    let [top, chin] =
                        [0.0, 0.75].map(|down| shot.sees(*head - Vec3::Y * down, SHAPES[i]).unwrap_or(Vec2::MAX));
                    top.x.abs() < 1.0 && top.y > 0.97 && chin.y < 1.0
                })
            };
            // Somebody right before the eye takes all of the picture.
            let covers = |shot: &Shot| {
                heads.iter().any(|head| {
                    let face = *head - Vec3::Y * 0.35;
                    let near = face.distance(shot.eye()) < CLOSE;
                    near && shot.sees(face, SHAPES[i]).is_some_and(|s| s.abs().max_element() < 1.2)
                })
            };
            let tries = [(0.0, 1.0), (0.10, 1.0), (0.20, 1.0), (0.20, 1.12), (0.28, 1.12), (0.28, 1.25), (0.28, 1.4)];
            let around = [0.0, 0.3, -0.3, 0.5, -0.5, 0.7, -0.7];
            let more = around.into_iter().find(|more| !covers(&put(spots[i], deep, *more, 0.0))).unwrap_or(0.0);
            let all = |[side, near, flat]: [f32; 3]| {
                tries.map(|(low, far)| put(spots[i] - Vec2::Y * low, deep * far * near, more + side, flat))
            };
            // Nor may somebody be left without a head because the eye was moved.
            let feet_only = |s: &Shot| {
                heads.iter().any(|head| {
                    let [top, feet] =
                        [0.0, 1.1].map(|down| s.sees(*head - Vec3::Y * down, SHAPES[i]).unwrap_or(Vec2::MAX));
                    top.y > 0.97 && feet.abs().max_element() < 1.0
                })
            };
            let inside =
                |w: [f32; 3], s: &Shot| cards::is_inside(place, w, s, i) && (w == cards::STILL || !feet_only(s));
            let best = cards::ways().find_map(|w| all(w).into_iter().find(|s| !cut(s) && !covers(s) && inside(w, s)));
            // A head may be cut before the world is.
            let good = || cards::ways().map(|w| (w, all(w)[0])).find(|(w, s)| inside(*w, s)).map(|s| s.1);
            best.or_else(good).unwrap_or(all(cards::STILL)[0])
        })
    }

    fn is_only_sky(&self) -> bool {
        self.sky && self.centre == Vec3::ZERO
    }
}

/// From the text files of the places. A radius of 3.14 metres is no circle.
#[allow(clippy::approx_constant)]
const ALL: &[(&str, &[Piece])] = include!(concat!(env!("OUT_DIR"), "/pieces.rs"));

/// The pieces of a place, or nothing where its surfaces have no numbers yet.
pub fn of(place: &str) -> &'static [Piece] {
    ALL.iter().find(|p| p.0 == place).map_or(&[], |p| p.1)
}

/// Which stage of a place wins which of its pieces, and how much of each is won.
pub struct Plan {
    /// The stages in the order of play, and how much each has painted.
    stages: Vec<(&'static str, usize, f32)>,
    /// The stages that win something, and the pieces of each. The last of them is told.
    wins: Vec<(usize, Vec<usize>)>,
    /// What an old save brought along.
    given: Option<Given>,
    sky: Option<usize>,
}

impl Plan {
    pub fn of(save: &Save, place: &str) -> Plan {
        let blank = Journey::default();
        let journey = save.journey().unwrap_or(&blank);
        let all = all_stops(save.direction()).iter().filter(|s| PLACES[chapter(s.id)] == place);
        let stages: Vec<_> = all
            .flat_map(|s| s.pieces(journey).into_iter().enumerate().map(move |(n, share)| (s.id, n, share)))
            .collect();
        let given = journey.given.as_ref().and_then(|g| g.get(place)).filter(|g| g.inside.len() == MOST).cloned();
        let wins = match &given {
            Some(g) => {
                let open = (0..stages.len()).filter(|n| g.done >> n & 1 == 0);
                open.zip(&g.wins).map(|(n, all)| (n, all.iter().map(|p| usize::from(*p)).collect())).collect()
            }
            // Between the two kinds of Portuguese a place has a third of the stages, and each wins three.
            None => {
                let each = MOST / stages.len().max(1);
                (0..stages.len()).map(|n| (n, (n * each + 1..=(n + 1) * each).collect())).collect()
            }
        };
        Plan { stages, wins, given, sky: of(place).iter().position(|p| p.sky).map(|n| n + 1) }
    }

    fn whole(&self) -> &[u8] {
        self.given.as_ref().map_or(&[], |g| &g.whole)
    }

    /// The numbers of the pieces that a stage wins, from 1 as in the files. The last one is told.
    pub fn numbers(&self, unit: &str, stage: usize) -> Vec<usize> {
        let at = self.stages.iter().position(|s| (s.0, s.1) == (unit, stage)).unwrap_or(0);
        self.numbers_at(at)
    }

    fn numbers_at(&self, at: usize) -> Vec<usize> {
        if let Some((_, all)) = self.wins.iter().find(|w| w.0 == at) {
            return all.clone();
        }
        // It was done before the pieces and has won its own, if that was in the circle, or else another that was.
        let own = at * MOST / self.stages.len() + 1;
        let whole = self.whole();
        let other = || whole.get(at * whole.len() / self.stages.len()).map_or(own, |n| usize::from(*n));
        vec![if whole.contains(&(own as u8)) { own } else { other() }]
    }

    /// How much of each piece has its colour. What the circle shows of a piece counts as soon as it is begun, so that
    /// its first step is seen.
    pub fn shares(&self) -> Vec<f32> {
        (1..=MOST).map(|n| self.share(n)).collect()
    }

    fn share(&self, n: usize) -> f32 {
        if self.whole().contains(&(n as u8)) {
            return 1.0;
        }
        let own = self.wins.iter().filter(|w| w.1.contains(&n)).map(|w| self.stages[w.0].2);
        let (sum, count) = own.fold((0.0, 0), |(sum, count), share| (sum + share, count + 1));
        let won = sum / count.max(1) as f32;
        let given = self.given.as_ref();
        match won {
            _ if won >= 1.0 => 1.0,
            _ if self.sky == Some(n) => given.map_or(won, |g| g.sky + (1.0 - g.sky) * won),
            _ if won <= 0.0 => 0.0,
            _ => given.map_or(won, |g| g.inside[n - 1] + (1.0 - g.inside[n - 1]) * won),
        }
    }

    /// The same for what stands in the place. The sky was a little blue before what belongs to it was won.
    pub fn of_things(&self) -> Vec<f32> {
        let mut all = self.shares();
        if let (Some(n), Some(g)) = (self.sky, &self.given)
            && all[n - 1] <= g.sky
        {
            all[n - 1] = 0.0;
        }
        all
    }

    /// The circle of an old save: its middle and how far it had come. Otherwise it is nowhere.
    pub fn circle(&self) -> Vec4 {
        self.given.as_ref().map_or(NOWHERE, |g| Vec4::from_array(g.circle))
    }

    /// The piece that was won last.
    pub fn newest(&self) -> Option<usize> {
        let won = |n: &usize| self.stages[*n].2 >= 1.0;
        let mut last = (0..self.stages.len()).rev().filter(won).filter_map(|n| self.numbers_at(n).pop());
        last.find(|n| self.share(*n) >= 1.0)
    }
}

/// A circle without anything in it.
pub const NOWHERE: Vec4 = Vec4::new(0.0, 0.0, 0.0, -9.0);

/// Pieces as one number for the shaders: a bit for each, from the second on. A float holds 24 of them exactly.
pub fn bits(pieces: &[usize]) -> f32 {
    pieces.iter().fold(0u32, |all, n| all | 1 << n) as f32
}

/// What is said of a piece: its line once it is won, and until then its name and how far it is.
pub fn told(place: &str, number: usize, share: f32, lang: Lang) -> Option<String> {
    let own = content::pieces(place).get(number.checked_sub(1)?)?;
    if share >= 1.0 {
        return Some(own.line.get(lang).into());
    }
    let mut name = own.name.get(lang).chars();
    let name: String = name.next().into_iter().flat_map(char::to_uppercase).chain(name).collect();
    Some(format!("{name} \u{b7} {:.0} %", share * 100.0))
}

/// Where a new piece is seen with the result, above the card or beside it, at the end of a unit between its two cards,
/// and on the way page between the cards and the button or beside them.
pub const AFTER: [Vec2; 2] = [Vec2::new(0.0, 0.44), Vec2::new(-0.30, 0.0)];
pub const AT_THE_END: [Vec2; 2] = [Vec2::new(0.0, 0.22), Vec2::new(-0.30, 0.0)];
pub const ON_THE_WAY: [Vec2; 2] = [Vec2::new(0.0, -0.42), Vec2::new(0.35, 0.0)];

/// What the round paints, by its numbers. The eye goes to the last of them.
pub fn at_stake(running: &Running, save: &Save) -> Option<(Vec<usize>, &'static Piece)> {
    let play = running.play.as_ref()?;
    let (unit, stage) = play.round().at?;
    let numbers = Plan::of(save, PLACES[chapter(unit)]).numbers(unit, stage);
    of(PLACES[chapter(unit)]).get(numbers.last()? - 1).map(|p| (numbers, p))
}

/// In a round the eye leans so that the piece is in the picture, and what will come back shimmers.
fn lean(
    running: Res<Running>,
    scene: Res<State<Scene>>,
    here: Res<Here>,
    book: Res<Book>,
    mut gaze: ResMut<Gaze>,
    mut colour: ResMut<Colour>,
    mut known: Local<Option<(Stake, Option<(f32, [Lean; 2])>)>>,
) {
    let at = running.play.as_ref().filter(|_| *scene.get() == Scene::Round).and_then(|p| {
        let (unit, stage) = p.round().at?;
        (PLACES[chapter(unit)] == here.place).then_some((unit, stage, p.direction()))
    });
    // It stays the same for a whole round, and to find it takes longer than all else in this picture.
    let stake = match &*known {
        Some((k, stake)) if *k == at => *stake,
        _ => {
            let stake = at.and_then(|_| at_stake(&running, &book.save)).map(|s| (bits(&s.0), s.1.leans));
            *known = Some((at, stake));
            stake
        }
    };
    let still = matches!(running.step, Step::Look | Step::Goal);
    gaze.lean = stake.filter(|_| !still).map_or([Lean::NONE; 2], |s| s.1);
    colour.bypass_change_detection().expect(stake.map_or(0.0, |s| s.0));
}

/// The unit and the stage that are played, and the languages.
type Stake = Option<(&'static str, usize, Direction)>;

/// Belongs to a piece and moves once it is won. Until then it has the colour that it would have at home, wherever a
/// scene takes it.
#[derive(Component, Clone, Debug)]
pub struct Begins {
    pub piece: usize,
    pub home: Transform,
    /// How much it moves by now, 0 to 1.
    pub grown: f32,
    /// Seconds since it was won, or since the place was built.
    pub since: f32,
    /// It has moved and was lost again, so it is on its way home.
    returns: bool,
    /// The paint of its own while it is away from home and unfinished.
    own: Option<Handle<Paint>>,
}

impl Begins {
    pub fn find(place: &str, name: &str, home: Transform) -> Option<Self> {
        let piece = of(place).iter().position(|p| p.begins.contains(&name))? + 1;
        Some(Self { piece, home, grown: 0.0, since: 0.0, returns: false, own: None })
    }
}

impl Begins {
    /// A part of a part that moves by itself.
    pub fn arm(name: &str, home: Transform) -> Option<Self> {
        name.ends_with("-arm").then(|| ALL.iter().find_map(|(place, _)| Self::find(place, name, home)))?
    }
}

/// Where a wave is for something that has been moved: as far from each of its corners as at home.
fn along(wave: Vec4, home: &Transform, now: &Transform) -> Vec4 {
    let moved = now.to_matrix() * home.to_matrix().inverse();
    let size = now.scale.x / home.scale.x.max(1e-6);
    moved.transform_point3(wave.truncate()).extend(wave.w * size)
}

/// One picture closer to home, and at home in the end.
fn homewards(now: &Transform, home: &Transform, dt: f32) -> Transform {
    let step = (dt * 3.0).min(1.0);
    let next = Transform {
        translation: now.translation.lerp(home.translation, step),
        rotation: now.rotation.slerp(home.rotation, step),
        scale: now.scale.lerp(home.scale, step),
    };
    let left = next.translation.distance(home.translation) + next.rotation.angle_between(home.rotation);
    if left < 0.02 { *home } else { next }
}

/// Gives each part of a piece its paint. What is won has all of its colour, wherever it is.
fn paint(
    time: Res<Time>,
    colour: Res<Colour>,
    all: Option<Res<Paints>>,
    mut paints: ResMut<Assets<Paint>>,
    mut parts: Query<(Entity, &mut Begins, &mut Transform)>,
    children: Query<&Children>,
    mut meshes: Query<&mut MeshMaterial3d<Paint>>,
) {
    let Some(all) = all else { return };
    let (waves, circle) = paints.get(&all.things).map_or(([Vec4::ZERO; WAVES], NOWHERE), |p| (p.waves, p.circle));
    for (e, mut part, mut now) in &mut parts {
        let whole = colour.whole(part.piece);
        let grown = if whole { (part.grown + time.delta_secs() * 0.8).min(1.0) } else { 0.0 };
        if whole {
            (part.grown, part.since, part.returns) = (grown, part.since + time.delta_secs(), false);
        } else if part.grown > 0.0 {
            // The tide of the first start takes it back. Where it stayed it would need a paint of its own for ever.
            (part.grown, part.returns) = (0.0, true);
        }
        if part.returns {
            *now = homewards(&now, &part.home, time.delta_secs());
            part.returns = *now != part.home;
        }
        let near = now.translation.distance(part.home.translation) < 0.02;
        // As long as nothing of it has its colour, it is grey wherever it is.
        let grey = waves[part.piece].w <= 0.0 && circle.w <= 0.0;
        let to = if whole {
            all.alive.clone()
        } else if near || grey {
            all.things.clone()
        } else {
            let mut own = paints.get(&all.things).cloned().unwrap_or_else(Paint::grey);
            own.waves[part.piece] = along(own.waves[part.piece], &part.home, &now);
            own.circle = along(own.circle, &part.home, &now);
            match &part.own {
                Some(h) => {
                    let same = paints.get(h).is_some_and(|p| p.shows_the_same(&own));
                    if !same && let Some(mut p) = paints.get_mut(h) {
                        *p = own;
                    }
                    h.clone()
                }
                None => part.own.insert(paints.add(own)).clone(),
            }
        };
        for c in children.iter_descendants(e) {
            if let Ok(mut m) = meshes.get_mut(c)
                && m.0 != to
            {
                m.0 = to.clone();
            }
        }
    }
}

pub struct PiecesPlugin;

impl Plugin for PiecesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, lean.run_if(resource_exists::<Here>));
        app.add_systems(PostUpdate, paint.after(crate::paint::spread).before(TransformSystems::Propagate));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::person::tall;
    use falatide_core::content::Who;

    #[test]
    fn a_numbered_place_has_a_piece_for_each_stage() {
        for place in PLACES {
            let all = of(place);
            assert!(all.is_empty() || all.len() == MOST, "{place}: {}", all.len());
            for p in all {
                assert!(p.radius > 0.2 && p.far >= p.radius, "{place}: {p:?}");
            }
        }
        assert_eq!(of("harbour").len(), MOST);
        let new = Plan::of(&Save::default(), "harbour");
        assert_eq!([new.numbers("u01", 0), new.numbers("u02", 0), new.numbers("u03", 7)], [vec![1], vec![9], vec![24]]);
    }

    /// After a stage and on the way page the piece is in the free part of the picture, and the eye stays in the world.
    #[test]
    fn a_new_piece_is_in_the_picture() {
        let here = Here::at("harbour");
        for (from, spots) in [("end", AFTER), ("end", AT_THE_END), ("title", ON_THE_WAY)] {
            for (n, p) in of("harbour").iter().enumerate().filter(|p| !p.1.sky) {
                for (i, shape) in [0.46, 1.6].into_iter().enumerate() {
                    let all = here.shot(from);
                    let turns = [0, 1].map(|w| crate::cards::turn("harbour", n + 1, w));
                    let heads = [here.stand(false, Who::Lia).translation + Vec3::Y * tall(Who::Lia)];
                    let shot = p.beside("harbour", all, spots, turns, &heads)[i];
                    let at = p.cards[i].or(p.looks[i]).map_or(p.centre, |l| l.at);
                    let at = shot.sees(at, shape).unwrap_or(Vec2::MAX);
                    assert!(at.abs().max_element() < 0.85, "{from} {} {i}: {at}", n + 1);
                    // It is where nothing lies over it: above the card, or left of it.
                    let free = spots != AFTER || is_free(at, i);
                    assert!(free, "{from} {} {i}: {at}", n + 1);
                    let eye = shot.eye();
                    assert!(eye.y > 0.4 && eye.z < 11.5, "{from} {} {i}: {eye}", n + 1);
                }
            }
        }
    }

    /// Whether a spot is above the card with the result on a phone, or left of it in a window of 1280 by 800.
    fn is_free(at: Vec2, wide: usize) -> bool {
        let [across, high, below] = CARD;
        if wide == 0 {
            at.y > 2.0 * (high + below) / 845.0 - 1.0 + 0.05
        } else {
            at.x < 0.9 - 2.0 * across / 1280.0 - 0.05
        }
    }

    /// After every stage of every place the piece is where the card leaves room, whoever stands there.
    #[test]
    fn the_card_hides_no_piece() {
        let mut bad = Vec::new();
        for place in PLACES {
            let here = Here::at(place);
            let people = [here.stand(false, Who::Lia).translation, here.stand(true, Who::Lia).translation];
            let heads = people.map(|p| p + Vec3::Y * tall(Who::Lia));
            for (n, p) in of(place).iter().enumerate().filter(|p| !p.1.is_only_sky()) {
                let turns = [0, 1].map(|w| cards::turn(place, n + 1, w));
                for heads in [&heads[..0], &heads[..1], &heads[..]] {
                    let all = p.beside(place, here.shot("end"), AFTER, turns, heads);
                    for (i, shot) in all.iter().enumerate() {
                        let at = p.cards[i].or(p.looks[i]).map_or(p.centre, |l| l.at);
                        let at = shot.sees(at, SHAPES[i]).unwrap_or(Vec2::MAX);
                        if at.abs().max_element() > 0.95 || !is_free(at, i) {
                            bad.push(format!("{place} {} {i}: {at:.2}", n + 1));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} of them\n{}", bad.len(), bad.join("\n"));
    }

    /// No camera of a piece looks past the end of the ground or the water: neither after a stage nor on the way page, nor
    /// the look in the middle of a round, on any screen.
    #[test]
    fn the_world_does_not_end_in_the_picture() {
        let mut bad = Vec::new();
        for place in PLACES {
            let here = Here::at(place);
            let mut check = |name: String, shot: &Shot, wide: usize| {
                if cards::shows_the_end(place, shot, wide) {
                    bad.push(format!(
                        "{place} {name} {wide}: eye {:.1} pitch {:.2} yaw {:.2}",
                        shot.eye(),
                        shot.pitch,
                        shot.yaw
                    ));
                }
            };
            for name in ["title", "wide", "end"] {
                here.shot(name).iter().enumerate().for_each(|(i, s)| check(name.into(), s, i));
            }
            let people = [here.stand(false, Who::Lia).translation, here.stand(true, Who::Lia).translation];
            let heads = people.map(|p| p + Vec3::Y * tall(Who::Lia));
            for (n, p) in of(place).iter().enumerate() {
                let turns = [0, 1].map(|w| cards::turn(place, n + 1, w));
                for (from, spots) in [("end", AFTER), ("end", AT_THE_END), ("title", ON_THE_WAY)] {
                    for heads in [&heads[..0], &heads[..1], &heads[..]] {
                        let all = p.beside(place, here.shot(from), spots, turns, heads);
                        all.iter().enumerate().for_each(|(i, s)| check(format!("{from} {} {}", n + 1, spots[0]), s, i));
                    }
                }
                for (i, look) in p.looks.iter().enumerate().filter_map(|(i, l)| Some((i, (*l)?))) {
                    check(format!("look {}", n + 1), &cards::inside(place, look, i), i);
                }
            }
        }
        assert!(bad.is_empty(), "{} of them\n{}", bad.len(), bad.join("\n"));
    }

    /// What moves is never less colourful than at home: not on its way, not turned, not where a scene takes it.
    #[test]
    fn a_part_keeps_the_colour_of_its_home_wherever_it_is() {
        let mut checked = 0;
        for (n, p) in of("harbour").iter().enumerate() {
            for name in p.begins {
                let home = Transform::from_translation(p.centre + Vec3::new(0.3, 0.1, -0.2));
                assert_eq!(Begins::find("harbour", name, home).unwrap().piece, n + 1);
                for share in [0.0, 0.3, 0.7, 1.0] {
                    let wave = p.centre.extend(Colour::reach_of(p, share));
                    for step in 0..40 {
                        let t = step as f32 * 0.37;
                        let now = Transform::from_xyz(t.sin() * 9.0, t.cos() * 2.0, t * 3.0 - 20.0)
                            .with_rotation(Quat::from_rotation_y(t) * Quat::from_rotation_x(t * 0.3));
                        let moved = along(wave, &home, &now);
                        for corner in [Vec3::ZERO, Vec3::X, Vec3::new(-0.4, 0.8, 0.5)] {
                            let at_home = wave.w - (home * corner).distance(wave.truncate());
                            let there = moved.w - (now * corner).distance(moved.truncate());
                            assert!((there - at_home).abs() < 1e-3, "{name} {share} {t}: {at_home} {there}");
                        }
                    }
                }
                checked += 1;
            }
        }
        assert!(checked >= 16, "{checked}");
    }

    /// The crab at the raft, before and after her stage is won, and at home again.
    #[test]
    fn a_scene_may_take_a_part_away_from_home() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        crate::paint::without_card(&mut app);
        app.add_systems(PostUpdate, paint.after(crate::paint::spread));
        let all = {
            let mut paints = app.world_mut().resource_mut::<Assets<Paint>>();
            let (things, alive) = (paints.add(Paint::grey()), paints.add(Paint { look: Vec4::X, ..Paint::grey() }));
            Paints { things, alive, ..app.world().resource::<Paints>().clone() }
        };
        app.insert_resource(all.clone());
        let home = Transform::from_xyz(0.7, 0.53, -0.13);
        let crab = app.world_mut().spawn((home, Begins::find("harbour", "crab", home).unwrap())).id();
        let claw = app.world_mut().spawn((MeshMaterial3d(all.things.clone()), ChildOf(crab))).id();
        let at = |app: &mut App, share: f32, place: Transform| {
            app.world_mut().resource_mut::<Colour>().hold_for_test("harbour", &[1.0, share]);
            *app.world_mut().get_mut::<Transform>(crab).unwrap() = place;
            app.update();
            let paint = app.world().get::<MeshMaterial3d<Paint>>(claw).unwrap().0.clone();
            let wave = app.world().resource::<Assets<Paint>>().get(&paint).unwrap().waves[2];
            (paint, wave.w - wave.truncate().distance(place.translation))
        };
        let raft = Transform::from_xyz(0.4, 0.17, 1.9);
        let (paint, there) = at(&mut app, 0.5, home);
        assert_eq!(paint, all.things);
        let (paint, away) = at(&mut app, 0.5, raft);
        assert!(paint != all.things && paint != all.alive && (away - there).abs() < 1e-3, "{there} {away}");
        assert_eq!(at(&mut app, 0.0, raft).0, all.things, "without a colour it is like all others");
        assert_eq!(at(&mut app, 0.5, home).0, all.things);
        assert_eq!(at(&mut app, 1.0, raft).0, all.alive);
        assert_eq!(at(&mut app, 1.0, home).0, all.alive);
    }

    /// At the first start all of the town moves until the tide comes.
    #[test]
    fn what_is_lost_again_goes_home() {
        let home = Transform::from_xyz(2.0, 0.5, -1.0).with_rotation(Quat::from_rotation_y(0.4));
        let mut now = Transform::from_xyz(-3.0, 1.2, 0.5).with_rotation(Quat::from_rotation_y(2.0));
        let mut last = now.translation.distance(home.translation);
        for _ in 0..180 {
            let next = homewards(&now, &home, 1.0 / 60.0);
            let left = next.translation.distance(home.translation);
            assert!(left <= last && next.translation.distance(now.translation) < 0.3, "{left}");
            (now, last) = (next, left);
        }
        assert_eq!(now, home);
    }
}
