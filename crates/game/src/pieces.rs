// SPDX-License-Identifier: Apache-2.0
//! The pieces of a place, one for each of its stages: where their colour grows from, and what moves once they are won.

use crate::{
    camera::{Gaze, Lean, Shot},
    frame::{Running, Scene, Step},
    paint::{Colour, Paint, Paints},
    stage::{Here, PLACES, chapter},
};
use bevy::prelude::*;
use falatide_core::{
    Direction,
    content::a1,
    path::{STAGES, Stop, stops},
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
    /// How the eye of its rounds is moved so that it is in the picture, on an upright and on a wide screen.
    pub leans: [Lean; 2],
    /// A look of its own, where no round can show it.
    pub looks: [Option<Shot>; 2],
}

impl Piece {
    /// The piece alone, at a spot of the picture from -1 to 1, seen as in `from` or as in its own look.
    /// Its own look may be taken from `back` times as far away.
    pub fn seen(&self, from: [Shot; 2], spots: [Vec2; 2], back: f32) -> [Shot; 2] {
        // The shapes of a phone and of a window. Others see a little more at the sides.
        const SHAPES: [f32; 2] = [0.46, 1.6];
        const NEAR: f32 = 0.9;
        std::array::from_fn(|i| {
            let own = self.looks[i];
            if own.is_none() && self.sky && self.centre == Vec3::ZERO {
                return from[i];
            }
            // What lies low is seen from above, or whatever stands before it hides it.
            let steep = from[i].pitch.max(0.34 - 0.12 * self.centre.y);
            let shot = own.unwrap_or(Shot { pitch: steep, ..from[i] });
            let deep = if own.is_some() { shot.away * back } else { (self.radius * 3.6).clamp(5.5, from[i].away) };
            let mut shot = shot.put(own.map_or(self.centre, |l| l.at), spots[i], deep, SHAPES[i]);
            // The world ends behind the player.
            if own.is_none() {
                shot.at.z = shot.at.z.min(NEAR);
            }
            shot
        })
    }
}

/// From the text files of the places. A radius of 3.14 metres is no circle.
#[allow(clippy::approx_constant)]
const ALL: &[(&str, &[Piece])] = include!(concat!(env!("OUT_DIR"), "/pieces.rs"));

/// The pieces of a place, or nothing where its surfaces have no numbers yet.
pub fn of(place: &str) -> &'static [Piece] {
    ALL.iter().find(|p| p.0 == place).map_or(&[], |p| p.1)
}

/// The numbers of the pieces that a stage wins, the first and the last, from 1 as in the files. Between the two kinds of
/// Portuguese a place has a third of the stages, and each of them wins three.
pub fn numbers(direction: Direction, unit: &str, stage: usize) -> [usize; 2] {
    let mine: Vec<Stop> = stops(a1(), direction).into_iter().filter(|s| chapter(s.id) == chapter(unit)).collect();
    let each = MOST / (mine.len() * STAGES).max(1);
    let at = mine.iter().position(|s| s.id == unit).unwrap_or(0) * STAGES + stage;
    [at * each + 1, (at + 1) * each]
}

/// The shares of the pieces from those of the stages.
pub fn shares(stages: &[f32]) -> Vec<f32> {
    (0..MOST).map(|n| stages.get(n * stages.len() / MOST).copied().unwrap_or(0.0)).collect()
}

/// Where a new piece is seen after its stage, above the card or beside it, and on the way page between the cards and
/// the button or beside them.
pub const AFTER: [Vec2; 2] = [Vec2::new(0.0, 0.1), Vec2::new(-0.2, 0.0)];
pub const ON_THE_WAY: [Vec2; 2] = [Vec2::new(0.0, -0.42), Vec2::new(0.35, 0.0)];

/// What the round paints, by its numbers. The eye goes to the last of them.
pub fn at_stake(running: &Running) -> Option<([usize; 2], &'static Piece)> {
    let play = running.play.as_ref()?;
    let (unit, stage) = play.round().at?;
    let numbers = numbers(play.direction(), unit, stage);
    of(PLACES[chapter(unit)]).get(numbers[1] - 1).map(|p| (numbers, p))
}

/// In a round the eye leans so that the piece is in the picture, and what will come back shimmers.
fn lean(
    running: Res<Running>,
    scene: Res<State<Scene>>,
    here: Res<Here>,
    mut gaze: ResMut<Gaze>,
    mut colour: ResMut<Colour>,
) {
    let stake = at_stake(&running).filter(|_| *scene.get() == Scene::Round);
    let stake = stake.filter(|_| {
        running.play.as_ref().and_then(|p| p.round().at).is_some_and(|a| PLACES[chapter(a.0)] == here.place)
    });
    let still = matches!(running.step, Step::Look | Step::Goal);
    gaze.lean = stake.filter(|_| !still).map_or([Lean::NONE; 2], |s| s.1.leans);
    colour.bypass_change_detection().expect(stake.map(|s| s.0));
}

/// Belongs to a piece and moves once it is won. Until then it has the colour that it would have at home, wherever a
/// scene takes it.
#[derive(Component, Clone, Debug)]
pub struct Begins {
    pub piece: usize,
    pub home: Transform,
    /// How much it moves by now, 0 to 1.
    pub grown: f32,
    /// The paint of its own while it is away from home and unfinished.
    own: Option<Handle<Paint>>,
}

impl Begins {
    pub fn find(place: &str, name: &str, home: Transform) -> Option<Self> {
        let piece = of(place).iter().position(|p| p.begins.contains(&name))? + 1;
        Some(Self { piece, home, grown: 0.0, own: None })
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

/// Gives each part of a piece its paint. What is won has all of its colour, wherever it is.
fn paint(
    time: Res<Time>,
    colour: Res<Colour>,
    all: Option<Res<Paints>>,
    mut paints: ResMut<Assets<Paint>>,
    mut parts: Query<(Entity, &mut Begins, &Transform)>,
    children: Query<&Children>,
    mut meshes: Query<&mut MeshMaterial3d<Paint>>,
) {
    let Some(all) = all else { return };
    for (e, mut part, now) in &mut parts {
        let whole = colour.whole(part.piece);
        let grown = if whole { (part.grown + time.delta_secs() * 0.8).min(1.0) } else { 0.0 };
        if grown != part.grown {
            part.grown = grown;
        }
        let near = now.translation.distance(part.home.translation) < 0.02;
        let to = if whole {
            all.alive.clone()
        } else if near {
            all.things.clone()
        } else {
            let mut own = paints.get(&all.things).cloned().unwrap_or_else(Paint::grey);
            own.waves[part.piece] = along(own.waves[part.piece], &part.home, now);
            match &part.own {
                Some(h) => {
                    if let Some(mut p) = paints.get_mut(h) {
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
        let usual = |unit, stage| numbers(Direction::DEFAULT, unit, stage);
        assert_eq!(
            [usual("u01", 0), usual("u02", 0), usual("u03", 7), usual("u04", 1)],
            [[1; 2], [9; 2], [24; 2], [2; 2]]
        );
    }

    /// Whatever somebody learns, all stages of a place together win all of its pieces, and each of them once.
    #[test]
    fn no_piece_stays_grey_in_any_direction() {
        for direction in Direction::all() {
            let all = stops(a1(), direction);
            for place in 0..PLACES.len() {
                let mine: Vec<_> = all.iter().filter(|s| chapter(s.id) == place).collect();
                let won: Vec<usize> = mine
                    .iter()
                    .flat_map(|s| (0..STAGES).map(|stage| numbers(direction, s.id, stage)))
                    .flat_map(|[a, b]| a..=b)
                    .collect();
                assert_eq!(won, (1..=MOST).collect::<Vec<_>>(), "{direction:?} {place}");
                // And the shares go to the same pieces.
                let mut stages = vec![0.0; mine.len() * STAGES];
                stages[STAGES - 1] = 1.0;
                let [a, b] = numbers(direction, mine[0].id, STAGES - 1);
                for (n, share) in shares(&stages).into_iter().enumerate() {
                    assert_eq!(share == 1.0, (a..=b).contains(&(n + 1)), "{direction:?} {n}");
                }
            }
        }
    }

    /// After a stage and on the way page the piece is in the free part of the picture, and the eye stays in the world.
    #[test]
    fn a_new_piece_is_in_the_picture() {
        let here = Here::at("harbour");
        for (from, spots, back) in [("end", AFTER, 1.0), ("title", ON_THE_WAY, 1.4)] {
            for (n, p) in of("harbour").iter().enumerate().filter(|p| !p.1.sky) {
                for (i, shape) in [0.46, 1.6].into_iter().enumerate() {
                    let shot = p.seen(here.shot(from), spots, back)[i];
                    let at = shot.sees(p.looks[i].map_or(p.centre, |l| l.at), shape).unwrap_or(Vec2::MAX);
                    assert!(at.abs().max_element() < 0.85, "{from} {} {i}: {at}", n + 1);
                    let eye = shot.eye();
                    assert!(eye.y > 0.4 && eye.z < 11.5, "{from} {} {i}: {eye}", n + 1);
                }
            }
        }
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
        assert_eq!(at(&mut app, 0.5, home).0, all.things);
        assert_eq!(at(&mut app, 1.0, raft).0, all.alive);
        assert_eq!(at(&mut app, 1.0, home).0, all.alive);
    }
}
