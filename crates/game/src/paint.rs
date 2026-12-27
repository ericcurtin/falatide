// SPDX-License-Identifier: Apache-2.0
//! The materials of the world, and the colour that comes back to it.

use crate::{args::Args, book::Book, frame::life, small, stage::Here};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::ImageLoaderSettings,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use falatide_core::Direction;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Paint {
    #[uniform(0)]
    pub wave: Vec4,
    #[uniform(0)]
    pub look: Vec4,
    #[uniform(0)]
    pub piece: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub light: Option<Handle<Image>>,
    #[texture(3)]
    pub lamps: Option<Handle<Image>>,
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
    pub wave: Vec4,
    #[uniform(0)]
    pub look: Vec4,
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
    /// Where it spreads from.
    from: Vec3,
    /// Metres it has come, and where it is heading.
    now: f32,
    want: f32,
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
    /// How far the colour was seen in each place, so that what was painted elsewhere is seen to come.
    seen: Vec<((Direction, &'static str), f32)>,
    /// The opening at the very first start: the town before the tide.
    before_the_tide: bool,
    /// What shines: how far out it begins, and for how long already.
    shine: Option<(f32, f32)>,
}

/// Far enough to reach everything.
pub const ALL: f32 = 26.0;

/// Seconds for which a new piece shines.
const SHINES: f32 = 1.8;

impl Default for Colour {
    fn default() -> Self {
        Self {
            from: Vec3::new(0.0, 0.0, 1.2),
            now: -1.0,
            want: -1.0,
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

    /// Notes how much of a place somebody has seen in colour, unless that is known.
    pub fn was_seen(&mut self, direction: Direction, place: &'static str, share: f32) {
        if !self.seen.iter().any(|s| s.0 == (direction, place)) {
            self.seen.push(((direction, place), Self::reach(share)));
        }
    }

    /// What was painted beyond a share shines once.
    pub fn shine(&mut self, share: f32) {
        self.shine = Some((Self::reach(share), 0.0));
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
    pub fn shown_for(share: f32) -> f32 {
        Self::part(Self::reach(share))
    }

    /// The tide takes a share of the way. True once it has all that it can take.
    pub fn ebb(&mut self, share: f32) -> bool {
        self.now += (self.want - self.now) * share;
        if self.now - self.want < 0.05 {
            (self.now, self.before_the_tide) = (self.want, false);
        }
        !self.before_the_tide
    }

    /// The place that is seen has this share, from this point on.
    fn hold(&mut self, of: (Direction, &'static str), from: Vec3, share: f32) {
        (self.from, self.want) = (from, Self::reach(share));
        if self.of != Some(of) {
            self.of = Some(of);
            let seen = self.seen.iter().find(|s| s.0 == of).map_or(self.want, |s| s.1);
            self.now = seen.min(self.want);
        }
    }

    /// One picture later.
    fn step(&mut self, dt: f32) {
        if self.before_the_tide {
            self.now = self.now.max(if self.now > self.want { self.now } else { ALL });
        } else {
            let left = (self.want - self.now).max(0.0);
            self.now += left.min(dt * (1.2 + left * 1.1));
        }
        if let Some(of) = self.of.filter(|_| !self.before_the_tide) {
            match self.seen.iter_mut().find(|s| s.0 == of) {
                Some(s) => s.1 = s.1.max(self.now),
                None => self.seen.push((of, self.now)),
            }
        }
        if let Some((_, t)) = &mut self.shine {
            *t += dt;
        }
        self.shine = self.shine.filter(|s| s.1 < SHINES);
    }

    /// From where on something shines, and how much.
    fn piece(&self) -> Vec2 {
        self.shine.map_or(Vec2::ZERO, |(from, t)| Vec2::new(from, (t / SHINES * std::f32::consts::PI).sin().max(0.0)))
    }

    /// 0 while all is grey, 1 when everything is back.
    pub fn share(&self) -> f32 {
        Self::part(self.now)
    }

    /// The share that it is on its way to.
    pub fn heading(&self) -> f32 {
        Self::part(self.want)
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
    let flat = |look| Paint { wave: Vec4::ZERO, look, piece: Vec4::ZERO, light: None, lamps: None };
    let map = |name| light_map(server, place, name);
    Paints {
        place: paints.add(Paint { light: map("light"), lamps: map("lamps"), ..flat(Vec4::new(-1.0, 0.0, 0.0, 0.0)) }),
        things: paints.add(flat(Vec4::new(-1.0, 0.0, 0.0, 0.0))),
        alive: paints.add(flat(Vec4::new(1.0, 0.0, 0.0, 0.0))),
        water: waters.add(Water { wave: Vec4::ZERO, look: Vec4::new(-1.0, 0.0, 0.0, 0.0), rings: [Vec4::ZERO; 4] }),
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
    let share = life(&book.save, here.place).max(least);
    colour.bypass_change_detection().hold(of, here.heart(), share);
}

/// Lets the colour run towards where it is heading and tells the materials, only while it moves.
fn spread(
    time: Res<Time>,
    all: Option<Res<Paints>>,
    mut colour: ResMut<Colour>,
    mut paints: ResMut<Assets<Paint>>,
    mut waters: ResMut<Assets<Water>>,
    mut skies: ResMut<Assets<Sky>>,
    mut told: Local<Option<[f32; 8]>>,
) {
    let Some(all) = all else { return };
    let dt = time.delta_secs();
    let c = colour.bypass_change_detection();
    c.step(dt);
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
    let news = [c.now, c.lamps, c.dusk, piece.x, piece.y, c.from.x, c.from.y, c.from.z];
    let moved = told.is_none_or(|t| t.iter().zip(news).any(|(a, b)| (a - b).abs() > 0.002));
    if (moved || rings)
        && let Some(mut w) = waters.get_mut(&all.water)
    {
        (w.wave, w.rings) = (c.from.extend(c.now), c.rings);
        (w.look.y, w.look.z) = (c.lamps, c.dusk);
    }
    if !moved {
        return;
    }
    *told = Some(news);
    for (h, lamps) in [(&all.place, c.lamps), (&all.things, c.lamps), (&all.alive, c.lamps)] {
        if let Some(mut p) = paints.get_mut(h) {
            p.wave = c.from.extend(c.now);
            (p.look.y, p.look.z) = (lamps, c.dusk);
            p.piece = piece.extend(0.0).extend(0.0);
        }
    }
    if let Some(mut s) = skies.get_mut(&all.sky) {
        s.look = Vec4::new(c.share(), c.dusk, 0.0, 0.0);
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
        c.now = ALL;
        assert_eq!(c.share(), 1.0);
    }
}
