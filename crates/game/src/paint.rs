// SPDX-License-Identifier: Apache-2.0
//! The materials of the world, and the colour that comes back to it.

use crate::small;
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::ImageLoaderSettings,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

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

/// How much of the place has its colour back.
#[derive(Resource, Clone, Debug)]
pub struct Colour {
    /// Where it spreads from.
    pub from: Vec3,
    /// Metres it has come, and where it is heading.
    pub now: f32,
    pub want: f32,
    /// Lamps, 0 to 1.
    pub lamps: f32,
    pub lamps_want: f32,
    /// From day, 0, to evening, 1.
    pub dusk: f32,
    pub dusk_want: f32,
    pub rings: [Vec4; 4],
    next: usize,
    /// The piece that was won last: how far out it begins, and how much it shines.
    pub piece: Vec2,
}

/// Far enough to reach everything.
pub const ALL: f32 = 26.0;

impl Default for Colour {
    fn default() -> Self {
        let from = Vec3::new(0.0, 0.0, 1.2);
        Self {
            from,
            now: -1.0,
            want: -1.0,
            lamps: 0.0,
            lamps_want: 0.0,
            dusk: 0.0,
            dusk_want: 0.0,
            rings: [Vec4::ZERO; 4],
            next: 0,
            piece: Vec2::ZERO,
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
    pub fn reach(share: f32) -> f32 {
        if share >= 1.0 { ALL } else { share * (ALL * 0.62 + 1.0) - 1.0 }
    }

    /// Heads for a share.
    pub fn aim(&mut self, share: f32) {
        self.want = Self::reach(share);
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
            .add_systems(PostUpdate, spread);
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
    let left = c.want - c.now;
    c.now += left.signum() * left.abs().min(dt * (1.2 + left.abs() * 1.1));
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
    let news = [c.now, c.lamps, c.dusk, c.piece.x, c.piece.y, c.from.x, c.from.y, c.from.z];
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
            p.piece = c.piece.extend(0.0).extend(0.0);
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
