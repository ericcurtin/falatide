// SPDX-License-Identifier: Apache-2.0
//! The materials of the world, and the colour that comes back to it.

use crate::{
    args::Args,
    book::Book,
    frame::{painted, together},
    pieces::{self, MOST, NOWHERE, Piece},
    small,
    stage::Here,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::ImageLoaderSettings,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use falatide_core::Direction;

/// One for each piece of a place, and first the one for what has no number.
pub const WAVES: usize = MOST + 1;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Paint {
    #[uniform(0)]
    pub waves: [Vec4; WAVES],
    #[uniform(0)]
    pub look: Vec4,
    #[uniform(0)]
    pub piece: Vec4,
    /// The bits of what is being won, and since when it shimmers.
    #[uniform(0)]
    pub next: Vec4,
    /// What an old save brought along: a middle, and metres around it.
    #[uniform(0)]
    pub circle: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub light: Option<Handle<Image>>,
    #[texture(3)]
    pub lamps: Option<Handle<Image>>,
}

impl Paint {
    /// Nothing has its colour.
    pub fn grey() -> Self {
        let look = Vec4::new(-1.0, 0.0, 0.0, 0.0);
        Self {
            waves: [Vec4::ZERO; WAVES],
            look,
            piece: Vec4::ZERO,
            next: Vec4::ZERO,
            circle: NOWHERE,
            light: None,
            lamps: None,
        }
    }

    /// Whether the card has to be told nothing new. Things without baked light are compared.
    pub fn shows_the_same(&self, other: &Self) -> bool {
        let all = |p: &Self| (p.waves, p.look, p.piece, p.next, p.circle);
        all(self) == all(other)
    }
}

impl Material for Paint {
    fn fragment_shader() -> ShaderRef {
        "embedded://falatide_game/shaders/paint.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Water {
    #[uniform(0)]
    pub waves: [Vec4; WAVES],
    #[uniform(0)]
    pub look: Vec4,
    #[uniform(0)]
    pub next: Vec4,
    /// What an old save brought along: a middle, and metres around it.
    #[uniform(0)]
    pub circle: Vec4,
    #[uniform(0)]
    pub rings: [Vec4; 4],
}

impl Material for Water {
    fn fragment_shader() -> ShaderRef {
        "embedded://falatide_game/shaders/water.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Sky {
    #[uniform(0)]
    pub look: Vec4,
}

impl Material for Sky {
    fn fragment_shader() -> ShaderRef {
        "embedded://falatide_game/shaders/sky.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Glass {
    #[uniform(0)]
    pub look: Vec4,
}

impl Material for Glass {
    fn fragment_shader() -> ShaderRef {
        "embedded://falatide_game/shaders/glass.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Shade {
    #[uniform(0)]
    pub look: Vec4,
}

impl Material for Shade {
    fn fragment_shader() -> ShaderRef {
        "embedded://falatide_game/shaders/shade.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// How much of the place has its colour back. That is never an effect: it is what the save says was painted, and only
/// this module moves it. So no scene can lend colour, and nobody has to take it back.
#[derive(Resource, Clone, Debug)]
pub struct Colour {
    /// The pieces of the place, if its surfaces have numbers.
    pieces: &'static [Piece],
    /// Where each wave spreads from: first the one for what has no number.
    from: [Vec3; WAVES],
    /// Metres each has come, and where it is heading.
    now: [f32; WAVES],
    want: [f32; WAVES],
    /// Lamps, 0 to 1.
    pub lamps: f32,
    pub lamps_want: f32,
    /// From day, 0, to evening, 1.
    pub dusk: f32,
    pub dusk_want: f32,
    pub rings: [Vec4; 4],
    next: usize,
    /// The place that is seen, in the languages that are learned.
    of: Option<(Direction, &'static str)>,
    /// How far the colour was seen in each place, so that nothing is less when somebody comes back.
    seen: Vec<((Direction, &'static str), [f32; WAVES])>,
    /// The opening at the very first start: the town before the tide.
    before_the_tide: bool,
    /// What shines: how far out it begins or the bits of its pieces, and for how long already.
    shine: Option<(f32, f32, f32)>,
    /// The bits of what is being won, and since when that is known.
    coming: Option<(f32, Option<f32>)>,
    /// What an old save brought along.
    circle: Vec4,
}

/// Far enough to reach everything.
pub const ALL: f32 = 26.0;

/// Metres of a piece that the first right answer paints at least.
const FIRST: f32 = 0.3;

/// Seconds for which a new piece shines.
const SHINES: f32 = 1.8;

impl Default for Colour {
    fn default() -> Self {
        Self {
            pieces: &[],
            from: [Vec3::ZERO; WAVES],
            now: [-1.0; WAVES],
            want: [-1.0; WAVES],
            lamps: 0.0,
            lamps_want: 0.0,
            dusk: 0.0,
            dusk_want: 0.0,
            rings: [Vec4::ZERO; 4],
            next: 0,
            of: None,
            seen: vec![],
            before_the_tide: false,
            shine: None,
            coming: None,
            circle: NOWHERE,
        }
    }
}

impl Colour {
    /// A ring on the water.
    pub fn ring(&mut self, at: Vec3, strength: f32) {
        self.rings[self.next] = Vec4::new(at.x, at.z, strength, 0.001);
        self.next = (self.next + 1) % 4;
    }

    /// How many metres of colour a share is, from 0 for grey to 1 for the last corner.
    fn reach(share: f32) -> f32 {
        if share >= 1.0 { ALL } else { share * (ALL * 0.62 + 1.0) - 1.0 }
    }

    /// The same for one piece. The first right answer is seen, and only a whole piece has its last corner.
    pub fn reach_of(p: &Piece, share: f32) -> f32 {
        match share {
            _ if share <= 0.0 => -1.0,
            _ if share >= 1.0 => p.far + 1.0,
            _ => FIRST + share * p.radius,
        }
    }

    /// How far a wave goes when all of it is won.
    fn full(&self, wave: usize) -> f32 {
        if wave == 0 { ALL } else { self.pieces.get(wave - 1).map_or(0.0, |p| p.far + 1.0) }
    }

    /// Whether it is this place that is seen.
    pub fn is_of(&self, place: &str) -> bool {
        self.of.is_some_and(|of| of.1 == place)
    }

    /// Whether all of a piece has been seen to come.
    pub fn whole(&self, piece: usize) -> bool {
        self.now[piece] >= self.full(piece) - 0.25
    }

    /// The new pieces shine once, by their bits. In a place without numbers it is all that is beyond a share.
    pub fn shine(&mut self, share: f32, new: f32) {
        self.shine = Some((Self::reach(share), if self.pieces.is_empty() { 0.0 } else { new }, 0.0));
    }

    /// At the very first start the town is whole until the tide comes. Nothing has been won then.
    pub fn show_before_the_tide(&mut self) {
        self.before_the_tide = true;
    }

    #[cfg(test)]
    pub fn is_before_the_tide(&self) -> bool {
        self.before_the_tide
    }

    /// What [`Colour::share`] says when all of this has come.
    #[cfg(test)]
    pub fn shown_for(&self, share: f32) -> f32 {
        if self.pieces.is_empty() { Self::part(Self::reach(share)) } else { share }
    }

    /// The tide takes a share of the way. True once it has all that it can take.
    pub fn ebb(&mut self, share: f32) -> bool {
        let mut left = 0.0_f32;
        for (now, want) in self.now.iter_mut().zip(self.want) {
            *now += (want - *now) * share;
            left = left.max(*now - want);
        }
        if left < 0.05 {
            (self.now, self.before_the_tide) = (self.want, false);
        }
        !self.before_the_tide
    }

    /// The place that is seen has these shares, one for each stage, and what has no number spreads from the heart.
    fn hold(&mut self, of: (Direction, &'static str), heart: Vec3, all: f32, shares: &[f32], circle: Vec4) {
        self.circle = circle;
        self.pieces = pieces::of(of.1);
        let first = if self.pieces.is_empty() || all >= 1.0 { Self::reach(all) } else { all * ALL * 0.62 - 1.0 };
        (self.from[0], self.want[0]) = (heart, first);
        for (n, p) in self.pieces.iter().enumerate() {
            let share = shares.get(n).copied().unwrap_or(0.0);
            (self.from[n + 1], self.want[n + 1]) = (p.centre, Self::reach_of(p, share));
        }
        if self.of != Some(of) {
            self.of = Some(of);
            let seen = self.seen.iter().find(|s| s.0 == of).map_or(self.want, |s| s.1);
            self.now = std::array::from_fn(|i| seen[i].min(self.want[i]));
        }
    }

    /// All of these shares at once.
    #[cfg(test)]
    pub fn hold_for_test(&mut self, place: &'static str, shares: &[f32]) {
        self.hold((Direction::DEFAULT, place), Vec3::ZERO, 0.0, shares, NOWHERE);
        self.now = self.want;
    }

    /// One picture later.
    fn step(&mut self, dt: f32) {
        for i in 0..WAVES {
            let (now, want) = (self.now[i], self.want[i]);
            self.now[i] = if self.before_the_tide {
                if now > want { now } else { self.full(i) }
            } else {
                let left = (want - now).max(0.0);
                now + left.min(dt * (1.2 + left * 1.1))
            };
        }
        if let Some(of) = self.of.filter(|_| !self.before_the_tide) {
            match self.seen.iter_mut().find(|s| s.0 == of) {
                Some(s) => s.1 = std::array::from_fn(|i| s.1[i].max(self.now[i])),
                None => self.seen.push((of, self.now)),
            }
        }
        if let Some((_, _, t)) = &mut self.shine {
            *t += dt;
        }
        self.shine = self.shine.filter(|s| s.2 < SHINES);
    }

    /// This piece is being won. What is still grey of it shimmers, so that one knows what will come back.
    pub fn expect(&mut self, pieces: f32) {
        if self.coming.map_or(0.0, |c| c.0) != pieces {
            self.coming = (pieces > 0.0).then_some((pieces, None));
        }
    }

    /// From where the colour of a piece spreads, and how far it has come.
    pub fn wave(&self, piece: usize) -> Vec4 {
        self.from[piece].extend(self.now[piece])
    }

    pub fn circle(&self) -> Vec4 {
        self.circle
    }

    /// Its number and since when it shimmers. The card works out how much, so that nothing is sent to it in every picture.
    fn next(&self) -> Vec4 {
        self.coming.map_or(Vec4::ZERO, |(n, since)| Vec4::new(n, since.unwrap_or(0.0), 0.0, 0.0))
    }

    /// From where on something shines, how much, and the numbers of its pieces.
    fn piece(&self) -> Vec4 {
        self.shine.map_or(Vec4::ZERO, |(from, new, t)| {
            Vec4::new(from, (t / SHINES * std::f32::consts::PI).sin().max(0.0), new, 0.0)
        })
    }

    /// The share of each wave, first that of what has no number.
    #[cfg(test)]
    pub fn shares(&self) -> [f32; WAVES] {
        self.parts(&self.now)
    }

    /// 0 while all is grey, 1 when everything is back.
    pub fn share(&self) -> f32 {
        self.mean(&self.now)
    }

    /// The share that it is on its way to.
    pub fn heading(&self) -> f32 {
        self.mean(&self.want)
    }

    fn parts(&self, metres: &[f32; WAVES]) -> [f32; WAVES] {
        std::array::from_fn(|i| match i.checked_sub(1).map(|n| self.pieces.get(n)) {
            None => Self::part(metres[0]),
            Some(Some(p)) if p.sky => Self::part(metres[0]),
            Some(p) => p.map_or(0.0, |p| ((metres[i] - FIRST) / p.radius).clamp(0.0, 1.0)),
        })
    }

    fn mean(&self, metres: &[f32; WAVES]) -> f32 {
        let all = self.parts(metres);
        if self.pieces.is_empty() { all[0] } else { all[1..].iter().sum::<f32>() / self.pieces.len() as f32 }
    }

    /// The sky has no surface with a number, only a share.
    fn sky(&self) -> f32 {
        Self::part(self.now[0])
    }

    fn part(metres: f32) -> f32 {
        ((metres + 1.0) / (ALL * 0.62)).clamp(0.0, 1.0)
    }
}

/// The shared materials. Every kind of thing has one, so that things of a kind are drawn together.
#[derive(Resource, Clone)]
pub struct Paints {
    /// Scenery with baked light.
    pub place: Handle<Paint>,
    /// Things that stand in the scenery and take the colour of the wave.
    pub things: Handle<Paint>,
    /// People and what is in play always have their colour.
    pub alive: Handle<Paint>,
    pub water: Handle<Water>,
    pub sky: Handle<Sky>,
    pub glass: Handle<Glass>,
}

/// The colour alone, with nothing to paint: for tests of the whole game without a graphics card.
#[cfg(test)]
pub fn without_card(app: &mut App) {
    app.init_asset::<Paint>().init_asset::<Water>().init_asset::<Sky>().init_resource::<Colour>();
    app.insert_resource(Paints {
        place: default(),
        things: default(),
        alive: default(),
        water: default(),
        sky: default(),
        glass: default(),
    });
    app.add_systems(PostUpdate, (hold, spread).chain());
}

pub struct PaintPlugin;

impl Plugin for PaintPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/paint.wesl");
        embedded_asset!(app, "shaders/water.wesl");
        embedded_asset!(app, "shaders/sky.wesl");
        embedded_asset!(app, "shaders/glass.wesl");
        embedded_asset!(app, "shaders/shade.wesl");
        app.init_resource::<Colour>()
            .add_plugins((
                MaterialPlugin::<Paint>::default(),
                MaterialPlugin::<Water>::default(),
                MaterialPlugin::<Sky>::default(),
                MaterialPlugin::<Glass>::default(),
                MaterialPlugin::<Shade>::default(),
            ))
            .add_plugins(pieces::PiecesPlugin)
            .add_systems(PostUpdate, (hold, spread).chain());
    }
}

pub fn make(
    server: &AssetServer,
    paints: &mut Assets<Paint>,
    waters: &mut Assets<Water>,
    skies: &mut Assets<Sky>,
    glasses: &mut Assets<Glass>,
    place: &str,
) -> Paints {
    let map = |name| light_map(server, place, name);
    Paints {
        place: paints.add(Paint { light: map("light"), lamps: map("lamps"), ..Paint::grey() }),
        things: paints.add(Paint::grey()),
        alive: paints.add(Paint { look: Vec4::X, ..Paint::grey() }),
        water: waters.add(Water {
            waves: [Vec4::ZERO; WAVES],
            look: Vec4::new(-1.0, 0.0, 0.0, 0.0),
            next: Vec4::ZERO,
            circle: NOWHERE,
            rings: [Vec4::ZERO; 4],
        }),
        sky: skies.add(Sky { look: Vec4::ZERO }),
        glass: glasses.add(Glass { look: Vec4::ZERO }),
    }
}

fn light_map(server: &AssetServer, place: &str, name: &str) -> Option<Handle<Image>> {
    // Numbers and not colours, so they are read as they are. Only the graphics card needs them, so the other
    // memory is given back.
    let raw = |s: &mut ImageLoaderSettings| {
        s.is_srgb = false;
        s.asset_usage = RenderAssetUsages::RENDER_WORLD;
    };
    let path = format!("models/{place}-{name}");
    Some(if small::maps() {
        server.load(path + ".astc")
    } else {
        server.load_builder().with_settings(raw).load(path + ".png")
    })
}

/// Gives the scenery the baked light of another place, and lets go of the one before.
pub fn light(server: &AssetServer, paints: &mut Assets<Paint>, all: &Paints, place: &str) {
    if let Some(mut p) = paints.get_mut(&all.place) {
        (p.light, p.lamps) = (light_map(server, place, "light"), light_map(server, place, "lamps"));
    }
}

/// Whether the baked light has arrived. A place without any is shown all the same.
pub fn lit(server: &AssetServer, paints: &Assets<Paint>, all: &Paints) -> bool {
    let there = |h: &Handle<Image>| {
        let state = server.load_state(h);
        state.is_loaded() || state.is_failed()
    };
    paints.get(&all.place).is_none_or(|p| p.light.iter().chain(&p.lamps).all(there))
}

/// The one hand on the colour: what the save says of the place that is seen.
fn hold(book: Option<Res<Book>>, here: Option<Res<Here>>, args: Option<Res<Args>>, mut colour: ResMut<Colour>) {
    let (Some(book), Some(here)) = (book, here) else { return };
    let of = (book.direction(), here.place);
    if !(book.is_changed() || here.is_changed() || colour.of != Some(of)) {
        return;
    }
    // Pictures of a place can be asked for on the command line.
    let least = args.and_then(|a| a.life).unwrap_or(0.0);
    let stages = painted(&book.save, here.place);
    let all = together(&stages).max(least);
    let plan = pieces::Plan::of(&book.save, here.place);
    let raise = |mut all: Vec<f32>| {
        all.iter_mut().enumerate().for_each(|(n, s)| *s = s.max((least * MOST as f32 - n as f32).clamp(0.0, 1.0)));
        all
    };
    // In a place with pieces nothing is without a number, and the first wave is the sky's.
    let sky = pieces::of(here.place).iter().position(|p| p.sky).map(|n| raise(plan.shares())[n]);
    let shares = raise(plan.of_things());
    let all = sky.unwrap_or(all);
    colour.bypass_change_detection().hold(of, here.heart(), all, &shares, plan.circle());
}

/// Lets the colour run towards where it is heading and tells the materials, only while it moves.
pub fn spread(
    time: Res<Time>,
    all: Option<Res<Paints>>,
    mut colour: ResMut<Colour>,
    mut paints: ResMut<Assets<Paint>>,
    mut waters: ResMut<Assets<Water>>,
    mut skies: ResMut<Assets<Sky>>,
    mut told: Local<Option<([f32; WAVES], [f32; 15])>>,
) {
    let Some(all) = all else { return };
    let dt = time.delta_secs();
    let c = colour.bypass_change_detection();
    c.step(dt);
    if let Some((_, since)) = &mut c.coming {
        // The clock of the shaders.
        since.get_or_insert(time.elapsed_secs_wrapped());
    }
    c.lamps += (c.lamps_want - c.lamps) * (dt * 2.0).min(1.0);
    let step = c.dusk_want - c.dusk;
    c.dusk += step.signum() * step.abs().min(dt * 0.45);
    let mut rings = false;
    for r in c.rings.iter_mut().filter(|r| r.w > 0.0) {
        r.w += dt;
        rings = true;
        if r.w > 1.6 {
            *r = Vec4::ZERO;
        }
    }
    let piece = c.piece();
    let heart = c.from[0];
    let next = c.next();
    let rest = [
        c.lamps, c.dusk, piece.x, piece.y, piece.z, piece.w, heart.x, heart.y, heart.z, next.x, next.y, c.circle.x,
        c.circle.y, c.circle.z, c.circle.w,
    ];
    let differ = |a: &[f32], b: &[f32]| a.iter().zip(b).any(|(a, b)| (a - b).abs() > 0.002);
    let moved = told.is_none_or(|t| differ(&t.0, &c.now) || differ(&t.1, &rest));
    let waves = std::array::from_fn(|i| c.from[i].extend(c.now[i]));
    if (moved || rings)
        && let Some(mut w) = waters.get_mut(&all.water)
    {
        (w.waves, w.rings, w.next, w.circle) = (waves, c.rings, next, c.circle);
        (w.look.y, w.look.z) = (c.lamps, c.dusk);
    }
    if !moved {
        return;
    }
    *told = Some((c.now, rest));
    for (h, lamps) in [(&all.place, c.lamps), (&all.things, c.lamps), (&all.alive, c.lamps)] {
        if let Some(mut p) = paints.get_mut(h) {
            p.waves = waves;
            (p.look.y, p.look.z) = (lamps, c.dusk);
            (p.piece, p.next, p.circle) = (piece, next, c.circle);
        }
    }
    if let Some(mut s) = skies.get_mut(&all.sky) {
        s.look = Vec4::new(c.sky(), c.dusk, 0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_take_turns() {
        let mut c = Colour::default();
        (0..5).for_each(|i| c.ring(Vec3::new(i as f32, 0.0, 0.0), 1.0));
        assert_eq!(c.rings.map(|r| r.x), [4.0, 1.0, 2.0, 3.0]);
        assert_eq!(c.share(), 0.0);
        c.now[0] = ALL;
        assert_eq!(c.share(), 1.0);
    }
}
