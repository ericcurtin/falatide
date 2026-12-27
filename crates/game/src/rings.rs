// SPDX-License-Identifier: Apache-2.0
//! What the town sounds like once it is won: a bell when its piece comes back, and then now and then, softly. Words come
//! first: nothing rings while somebody speaks, while a word is asked by ear or while the player says one. The gramophone
//! plays for longer than a word leaves it, so it waits until no round is played.

use crate::{
    book::Book,
    camera::Gaze,
    frame::{Exercise, Running, Scene, Step},
    moves,
    paint::Colour,
    pieces::{self, Begins},
    sound::{Passing, Playing, Sound},
    stage::{Here, Sways},
    voice::{Effect, Effects, Speech},
};
use bevy::{
    audio::{Decodable, Source},
    prelude::*,
};

struct Bell {
    place: &'static str,
    /// The number of its piece.
    piece: usize,
    /// Nothing for the record of the gramophone.
    what: Option<Effect>,
    /// Seconds between two times, and from the arrival to the first.
    every: f32,
    comes: f32,
    /// How loud it is when it is won, and later.
    loud: [f32; 2],
    /// It rings when the tram sets off.
    drives: bool,
}

const fn bell(place: &'static str, piece: usize, what: Effect, every: f32) -> Bell {
    let drives = matches!(what, Effect::Tram);
    Bell { place, piece, what: Some(what), every, comes: every * 0.35, loud: [FIRST, LATER], drives }
}

const BELLS: [Bell; 6] = [
    bell("harbour", 16, Effect::Tram, 50.0),
    bell("cafe", 24, Effect::Till, 60.0),
    bell("school", 16, Effect::School, 80.0),
    bell("townhall", 16, Effect::Tower, 90.0),
    // Somebody buys a ticket.
    Bell { loud: [0.35, 0.09], ..bell("station", 1, Effect::Bell, 75.0) },
    Bell { place: "house", piece: 20, what: None, every: 150.0, comes: 12.0, loud: [0.40, 0.17], drives: false },
];
/// The place and the piece of the running water.
const FOUNTAIN: (&str, usize) = ("station", 15);

/// How loud it is when it is won, and later.
const FIRST: f32 = 0.55;
const LATER: f32 = 0.13;
/// Seconds after the last word before anything may ring, and after the piece is won.
const PAUSE: f32 = 1.6;
const AFTER_WIN: f32 = 2.4;

pub struct RingsPlugin;

impl Plugin for RingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Turn>().add_systems(
            Update,
            (ring, fade, water, fish)
                .run_if(resource_exists::<Here>)
                .run_if(resource_exists::<Effects>)
                .run_if(resource_exists::<Sound>),
        );
    }
}

/// When it rings next in the place that is seen.
#[derive(Resource, Default, Debug)]
struct Turn {
    place: &'static str,
    won: bool,
    first: bool,
    left: f32,
    count: u32,
}

impl Turn {
    /// How loud something rings now, if it does. `starts` is whether what it hangs on does something at this moment.
    fn next(
        &mut self,
        bell: Option<&Bell>,
        place: &'static str,
        whole: bool,
        quiet: bool,
        starts: bool,
        dt: f32,
    ) -> Option<f32> {
        let bell = bell?;
        if self.place != place {
            // Whoever comes to a place that is won already hears it after a while.
            *self = Turn { place, won: whole, left: bell.comes, ..default() };
        }
        if whole && !self.won {
            (self.first, self.left) = (true, if bell.drives { 0.0 } else { AFTER_WIN });
        }
        self.won = whole;
        self.left -= dt;
        if !quiet {
            self.left = self.left.max(PAUSE);
        }
        if !whole || self.left > 0.0 || !starts {
            return None;
        }
        self.count += 1;
        // Never like a clock.
        self.left = bell.every * [1.0, 1.35, 0.85, 1.2][self.count as usize % 4];
        Some(bell.loud[usize::from(!std::mem::take(&mut self.first))])
    }
}

/// Whether nobody listens to a word or says one.
fn is_quiet(scene: Scene, r: &Running, speaks: bool) -> bool {
    let by_ear = r.question.as_ref().is_some_and(|q| q.hear.is_some()) && r.step != Step::Told;
    let speaking = matches!(r.exercise, Exercise::Echo | Exercise::Talk);
    let meets = matches!(r.step, Step::Meet | Step::Coming);
    !speaks && (scene != Scene::Round || !(by_ear || speaking || meets))
}

/// Something that rings: how loud it should be, and is.
#[derive(Component)]
struct Rings {
    want: f32,
    now: f32,
    place: &'static str,
}

/// The gramophone plays, and the band of the town steps back.
#[derive(Component)]
pub struct Record;

/// Whether the gramophone may play: its waltz is longer than any pause of a round.
fn has_time(scene: Scene) -> bool {
    !matches!(scene, Scene::Loading | Scene::Round)
}

fn ring(
    mut commands: Commands,
    time: Res<Time>,
    (here, colour, book): (Res<Here>, Res<Colour>, Res<Book>),
    (scene, running, speech): (Res<State<Scene>>, Res<Running>, Res<Speech>),
    (all, sources, sound): (Res<Effects>, Res<Assets<AudioSource>>, Res<Sound>),
    trams: Query<(&Sways, &Begins)>,
    mut turn: ResMut<Turn>,
) {
    // Before its colours are known, everything would seem to be won a moment later.
    if !colour.is_of(here.shown) {
        return;
    }
    let bell = BELLS.iter().find(|b| b.place == here.shown);
    let dt = time.delta_secs();
    let starts = bell.is_some_and(|b| {
        if b.what.is_none() {
            return has_time(*scene.get());
        }
        !b.drives || trams.iter().any(|(s, part)| *s == Sways::Rides && moves::sets_off(part.since, dt))
    });
    let whole = bell.is_some_and(|b| colour.whole(b.piece));
    let quiet = book.save.settings.effects && is_quiet(*scene.get(), &running, speech.busy());
    let Some(loud) = turn.next(bell, here.shown, whole, quiet, starts, dt) else { return };
    debug!("{} rings at {loud}, {:?}", here.shown, scene.get());
    let what = bell.and_then(|b| b.what);
    let source = what.map_or(all.record(), |what| all.find(what)).and_then(|h| sources.get(h));
    if let Some(playing) = source.and_then(|s| sound.play(s.decoder(), loud)) {
        let mut e = commands.spawn((Passing, playing, Rings { want: loud, now: loud, place: here.shown }));
        if what.is_none() {
            e.insert(Record);
        }
    }
}

/// A word that begins makes a bell that still rings go away softly. So does another place, or a round for the gramophone.
fn fade(
    mut commands: Commands,
    time: Res<Time>,
    (here, scene, running, speech): (Res<Here>, Res<State<Scene>>, Res<Running>, Res<Speech>),
    mut all: Query<(Entity, &mut Rings, &Playing, Has<Record>)>,
) {
    let quiet = is_quiet(*scene.get(), &running, speech.busy());
    for (e, mut r, playing, record) in &mut all {
        if r.want > 0.0 && quiet && r.place == here.shown && (!record || has_time(*scene.get())) {
            continue;
        }
        r.want = 0.0;
        r.now = step(r.now, 0.0, time.delta_secs());
        playing.set(r.now);
        if r.now <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

/// Quickly away and slowly back.
fn step(now: f32, want: f32, dt: f32) -> f32 {
    let next = now + (want - now) * (dt * if want < now { 9.0 } else { 1.2 }).min(1.0);
    if want <= 0.0 && next < 0.003 { 0.0 } else { next }
}

/// The jetty of the harbour: now and then a fish comes up beside it.
const JETTY: (&str, usize) = ("harbour", 11);
/// Where, one after the other, and seconds between two of them.
const FISH: [Vec3; 3] = [Vec3::new(0.9, 0.0, 2.4), Vec3::new(-0.1, 0.0, 2.8), Vec3::new(1.5, 0.0, 2.6)];
const SELDOM: f32 = 11.0;

fn fish(time: Res<Time>, here: Res<Here>, mut colour: ResMut<Colour>, mut wait: Local<f32>, mut count: Local<usize>) {
    let (place, piece) = JETTY;
    if here.shown != place || !colour.is_of(place) || !colour.whole(piece) {
        *wait = 2.5;
        return;
    }
    *wait -= time.delta_secs();
    if *wait <= 0.0 {
        let at = FISH[*count % FISH.len()];
        debug!("a fish comes up at {at}");
        colour.bypass_change_detection().ring(at, 0.35);
        *count += 1;
        *wait = SELDOM * [1.0, 1.6, 0.8][*count % 3];
    }
}

/// The running water.
#[derive(Component)]
struct Water(f32);

/// How loud water is from so many metres away.
fn from_afar(metres: f32) -> f32 {
    0.26 * (1.0 - (metres - 3.0) / 9.0).clamp(0.12, 1.0)
}

fn water(
    mut commands: Commands,
    time: Res<Time>,
    (here, colour, book, gaze): (Res<Here>, Res<Colour>, Res<Book>, Res<Gaze>),
    (scene, running, speech): (Res<State<Scene>>, Res<Running>, Res<Speech>),
    (all, sources, sound): (Res<Effects>, Res<Assets<AudioSource>>, Res<Sound>),
    mut old: Query<(Entity, &mut Water, &Playing)>,
) {
    let (place, piece) = FOUNTAIN;
    let runs = here.shown == place && colour.is_of(place) && colour.whole(piece) && book.save.settings.effects;
    let far = pieces::of(place).get(piece - 1).map_or(f32::MAX, |p| p.centre.distance(gaze.now.eye()));
    let want = match () {
        () if !runs || !is_quiet(*scene.get(), &running, false) => 0.0,
        () if speech.busy() => from_afar(far) * 0.2,
        () => from_afar(far),
    };
    if let Ok((e, mut water, playing)) = old.single_mut() {
        let next = step(water.0, want, time.delta_secs());
        if (next - water.0).abs() > 0.0005 {
            water.0 = next;
            playing.set(next);
        }
        if !runs && water.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    } else if runs
        && let Some(source) = all.fountain().and_then(|h| sources.get(h))
        && let Some(playing) = sound.play(source.decoder().repeat_infinite(), 0.0)
    {
        commands.spawn((Water(0.0), playing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use falatide_core::{Lang, content};

    #[test]
    fn every_bell_hangs_at_its_piece() {
        let all = BELLS.iter().map(|b| (b.place, b.piece)).chain([FOUNTAIN]);
        for ((place, piece), word) in all.zip(["tram", "till", "bell", "bell", "ticket", "gramophone", "fountain"]) {
            let name = content::pieces(place)[piece - 1].name.get(Lang::En);
            assert!(name.contains(word), "{place} {piece} is {name}");
        }
    }

    #[test]
    fn a_bell_rings_when_it_is_won_and_then_seldom_and_softly() {
        for bell in &BELLS {
            let mut turn = Turn::default();
            let mut heard = vec![];
            for i in 0..6000 {
                let t = i as f32 * 0.1;
                // Something drives off every eleven seconds.
                let starts = !bell.drives || i % 110 == 20;
                if let Some(loud) = turn.next(Some(bell), bell.place, t > 30.0, true, starts, 0.1) {
                    heard.push((t, loud));
                }
            }
            assert!(heard[0].0 > 30.0 && heard[0].0 < 45.0 && heard[0].1 == bell.loud[0], "{heard:?}");
            assert!((4..14).contains(&heard.len()), "{heard:?}");
            assert!(heard.windows(2).all(|w| w[1].0 - w[0].0 > 35.0 && w[1].1 == bell.loud[1]), "{heard:?}");
            // Whoever comes later is not greeted by it.
            let mut turn = Turn::default();
            let first = (0..900).find(|_| turn.next(Some(bell), bell.place, true, true, true, 0.1).is_some());
            assert!(first.is_some_and(|i| i > 100), "{first:?}");
        }
    }

    #[test]
    fn nothing_rings_into_a_word() {
        let bell = &BELLS[1];
        let mut turn = Turn::default();
        for i in 0..3000 {
            assert_eq!(turn.next(Some(bell), bell.place, i > 10, false, true, 0.1), None);
        }
        // Not in the moment in which the word is over either.
        let first = (0..300).find(|_| turn.next(Some(bell), bell.place, true, true, true, 0.1).is_some());
        assert!(first.is_some_and(|i| i as f32 * 0.1 > PAUSE - 0.3), "{first:?}");

        let mut r = Running::default();
        r.step = Step::Open;
        assert!(
            is_quiet(Scene::Round, &r, false) && !is_quiet(Scene::Round, &r, true) && !is_quiet(Scene::Way, &r, true)
        );
        r.exercise = Exercise::Echo;
        assert!(!is_quiet(Scene::Round, &r, false), "somebody says a word now");
        r.exercise = Exercise::Odd;
        r.step = Step::Meet;
        assert!(!is_quiet(Scene::Round, &r, false), "a new word is said");
    }

    #[test]
    fn what_fades_ends_in_silence_and_water_is_softer_from_afar() {
        let (mut now, mut seconds) = (FIRST, 0.0);
        while now > 0.0 {
            (now, seconds) = (step(now, 0.0, 0.016), seconds + 0.016);
        }
        assert!((0.2..1.0).contains(&seconds), "{seconds}");
        assert!(from_afar(3.0) > from_afar(8.0) && from_afar(8.0) > from_afar(40.0) && from_afar(40.0) > 0.0);
    }
}
