// SPDX-License-Identifier: Apache-2.0
//! What is drawn for the first time costs a phone up to four pictures: a shader to prepare, letters to draw. So
//! all of it is shown once behind the title page, too small to see, and a little in each picture.

use crate::{
    camera::Eye,
    paint::{Paint, Paints},
    person::{Cast, Person},
    pictures::Wet,
    stage::{Built, Kind, Models, Trip, tree},
    start::{First, Try},
    threads::aside,
    ui::{Fonts, INK, PAPER, SEA, label},
};
use bevy::{
    gltf::{Gltf, GltfMesh, GltfNode},
    prelude::*,
    render::{
        Render, RenderApp,
        render_resource::{CachedPipelineState, PipelineCache},
    },
    shader::ShaderCacheError,
    text::FontAtlasSet,
};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};

/// The name of the game on its first page. It is drawn while the mist is still there.
pub const NAME: f32 = 58.0;
/// Every size of letters in the game, bold and plain. A new size is a new texture, so there are few.
pub const BOLD: [f32; 7] = [34.0, 25.0, 21.0, 19.0, 18.0, 17.0, 15.0];
pub const PLAIN: [f32; 3] = [19.0, 17.0, 15.0];
const LETTERS: &str = "abcdefghijklm nopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789\
    \u{e1}\u{e0}\u{e2}\u{e3}\u{e7}\u{e9}\u{ea}\u{ed}\u{f3}\u{f4}\u{f5}\u{fa}\u{fc}\u{f1}\u{c1}\u{c0}\u{c9}\u{ca}\u{cd}\u{d3}\u{da}\u{d1}\
    .,:;!?\u{bf}\u{a1}'\u{2019}\"\u{ab}\u{bb}()-+/%\u{b7}\u{203a}\u{20ac}\u{2026}\
    \u{201c}\u{201d}=\u{2013}\u{ba}\u{aa}@\u{2005}";
/// Letters for one picture. Each picture with new letters sends their whole texture to the card again, but to draw all of
/// a size at once makes such long pictures that the shaders wait for them, and the mist lifts later (28 Dec: 2.4 s
/// instead of 2.1 after the start, on six slow cores).
const FEW: usize = 40;
const USUAL: f32 = 18.0;
/// Seconds of a picture after which the next one gets no letters.
const LONG: f32 = 0.025;
/// Pictures in which the small things stay before the eye. Shaders are prepared beside the game and need a while.
const STAY: u32 = 90;

/// Pieces of coloured paper, made once.
#[derive(Resource)]
pub struct Paper(pub [Handle<Mesh>; 4]);

#[derive(Component)]
struct Small;

#[derive(Component)]
pub struct Letters;

#[derive(Resource, Default)]
struct Done {
    pictures: u32,
    letters: usize,
    /// The picture before had none, because one was long.
    paused: bool,
}

/// How many shaders the engine has asked for, and how many of them are not ready yet. What needs one of those is
/// not drawn. Some lack a part that never comes, and nobody waits for them.
#[derive(Resource, Clone, Default)]
pub struct Shaders(Arc<[AtomicUsize; 2]>);

impl Shaders {
    /// All of them, and those that are not ready.
    pub fn now(&self) -> (usize, usize) {
        (self.0[0].load(Relaxed), self.0[1].load(Relaxed))
    }

    #[cfg(test)]
    pub fn of(all: usize, waiting: usize) -> Self {
        Self(Arc::new([AtomicUsize::new(all), AtomicUsize::new(waiting)]))
    }

    pub fn ready(&self) -> bool {
        self.now().1 == 0
    }
}

/// So often a shader may ask for a part that is not there before nobody waits for it.
const ASKS: u32 = 8;

fn count(all: Res<Shaders>, cache: Res<PipelineCache>, mut lacks: Local<HashMap<usize, u32>>) {
    let (mut n, mut waiting) = (0, 0);
    for (i, p) in cache.pipelines().enumerate() {
        n += 1;
        waiting += usize::from(match &p.state {
            CachedPipelineState::Ok(_) => false,
            CachedPipelineState::Err(
                ShaderCacheError::ShaderNotLoaded(_) | ShaderCacheError::ShaderImportNotYetAvailable,
            ) => {
                let times = lacks.entry(i).or_default();
                *times += 1;
                *times < ASKS
            }
            CachedPipelineState::Err(_) => false,
            _ => lacks.get(&i).is_none_or(|times| *times < ASKS),
        });
    }
    all.0[0].store(n, Relaxed);
    all.0[1].store(waiting, Relaxed);
}

/// Tells when everything can be seen: nothing is missing, and nothing has changed for a while.
#[derive(Clone, Debug, Default)]
pub struct Calm {
    long: f32,
    pictures: u32,
    same: f32,
    shaders: (usize, usize),
}

impl Calm {
    /// One picture later: whether all things are there, and the shaders.
    fn step(&mut self, seconds: f32, there: bool, shaders: (usize, usize)) -> bool {
        // One long picture says nothing about the next one.
        let seconds = seconds.min(0.1);
        let same = std::mem::replace(&mut self.shaders, shaders) == shaders;
        self.same = if there && same { self.same + seconds } else { 0.0 };
        (self.long, self.pictures) =
            if there && same && shaders.1 == 0 { (self.long + seconds, self.pictures + 1) } else { (0.0, 0) };
        self.long >= CALM && self.pictures >= PICTURES || self.same >= STUCK
    }

    pub fn after(&mut self, seconds: f32, there: bool, shaders: &Shaders) -> bool {
        self.step(seconds, there, shaders.now())
    }
}

/// The place can be seen, and the title page opens while the mist lifts.
#[derive(Resource)]
pub struct Ready;

/// The mist has lifted. Before that no picture counts as late.
#[derive(Resource)]
pub struct Lifted;

/// Mist over the world until all of it is there, so that nobody sees a town without houses.
#[derive(Component)]
struct Mist {
    calm: Calm,
    /// What was missing last.
    missing: &'static str,
    /// Seconds since the start.
    age: f32,
    left: f32,
}

/// The colour of the grey sky.
const GREY: Color = Color::srgb(0.70, 0.71, 0.72);
/// Seconds and pictures in which nothing may be missing. What is seen for the first time asks for its shaders then.
const CALM: f32 = 0.35;
const PICTURES: u32 = 4;
/// Seconds after which nobody waits for a shader any more on which nothing happens. All else has to be there.
pub const STUCK: f32 = 20.0;
/// Seconds of waiting after which something moves on the screen.
const PATIENCE: f32 = 1.2;

/// Drops that go up and down like a swell while the player waits.
#[derive(Component)]
struct Drop(f32);

#[derive(Component)]
struct Swell;

pub struct WarmPlugin;

impl Plugin for WarmPlugin {
    fn build(&self, app: &mut App) {
        let shaders = Shaders::default();
        app.insert_resource(shaders.clone())
            .init_resource::<Done>()
            .add_systems(Startup, (paper, cover, know))
            .add_systems(Update, (lift, swell))
            .add_systems(Update, (show.run_if(resource_added::<Built>), write, let_go));
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(shaders).add_systems(Render, count);
        }
    }
}

/// What the rules look up is made beside the game, and not when the player begins the first round.
fn know() {
    aside(falatide_core::round::prepare);
}

fn paper(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    use crate::ui::{CORAL, SUN};
    commands.insert_resource(Paper([CORAL, SUN, SEA, PAPER].map(|c| {
        let c = c.to_linear();
        let mesh = Cuboid::new(0.055, 0.008, 0.035).mesh().build();
        let count = mesh.count_vertices();
        meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[c.red, c.green, c.blue, 1.0]; count]))
    })));
}

fn cover(mut commands: Commands) {
    let hidden = Node { position_type: PositionType::Absolute, ..default() };
    commands.spawn((Letters, hidden, Visibility::Hidden, Text::default(), TextFont::default(), Pickable::IGNORE));
    commands.spawn((
        Mist { calm: Calm::default(), missing: "", age: 0.0, left: 1.0 },
        BackgroundColor(GREY),
        // Over the world and under every word.
        GlobalZIndex(i32::MIN + 1),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        Pickable::IGNORE,
    ));
}

/// While something is still missing behind the mist or the curtain, the player sees that the game is alive.
fn swell(
    mut commands: Commands,
    time: Res<Time>,
    trip: Res<Trip>,
    mist: Query<&Mist>,
    old: Query<Entity, With<Swell>>,
    mut drops: Query<(&Drop, &mut UiTransform)>,
    mut waited: Local<f32>,
) {
    let behind = if trip.curtain() == 1.0 { Some(PAPER) } else { mist.iter().find(|m| m.left == 1.0).map(|_| SEA) };
    *waited = if behind.is_some() { *waited + time.delta_secs().min(0.1) } else { 0.0 };
    let Some(colour) = behind.filter(|_| *waited > PATIENCE) else {
        old.iter().for_each(|e| commands.entity(e).despawn());
        return;
    };
    let height = |n: f32| (time.elapsed_secs() * 3.4 - n * 0.8).sin() * 9.0;
    if old.is_empty() {
        let all = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(12),
            ..default()
        };
        commands.spawn((Swell, all, GlobalZIndex(51), Pickable::IGNORE)).with_children(|p| {
            for n in 0..5 {
                let round = Node { width: px(14), height: px(14), border_radius: BorderRadius::MAX, ..default() };
                let up = UiTransform::from_translation(Val2::px(0.0, height(n as f32)));
                p.spawn((Drop(n as f32), round, up, BackgroundColor(colour), Pickable::IGNORE));
            }
        });
    }
    drops.iter_mut().for_each(|(d, mut at)| at.translation = Val2::px(0.0, height(d.0)));
}

fn lift(
    mut commands: Commands,
    time: Res<Time>,
    shaders: Res<Shaders>,
    built: Option<Res<Built>>,
    paints: Option<Res<Paints>>,
    all: Res<Assets<Paint>>,
    server: Res<AssetServer>,
    (letters, wet): (Query<(), With<Letters>>, Option<Res<Wet>>),
    (cast, people): (Res<Cast>, Query<&Person>),
    first: Res<First>,
    mut mist: Query<(Entity, &mut Mist, &mut BackgroundColor)>,
) {
    let Ok((e, mut m, mut colour)) = mist.single_mut() else { return };
    m.age += time.delta_secs();
    let light = paints.and_then(|p| {
        let place = all.get(&p.place)?;
        Some([&place.light, &place.lamps].into_iter().flatten().all(|h| server.is_loaded(h)))
    });
    if m.left == 1.0 {
        let missing = [
            ("the place", built.is_none()),
            ("letters", !letters.is_empty()),
            ("pictures", wet.is_some()),
            ("light", light != Some(true)),
            ("people", !cast.has_come(people.iter(), &server)),
        ];
        // Letters come one after the other, and none of them makes a picture slow.
        first.there(missing.iter().all(|m| !m.1 || m.0 == "letters"));
        let missing = missing.iter().find(|m| m.1).map(|m| m.0);
        if missing.is_some() || !shaders.ready() {
            m.missing = missing.unwrap_or("shaders");
        }
        if !m.calm.after(time.delta_secs(), missing.is_none(), &shaders) {
            return;
        }
        let all = shaders.now().0;
        info!("the mist lifts after {:.1} s, {all} shaders, and the last to come were {}", m.age, m.missing);
        commands.insert_resource(Ready);
    }
    // Long pictures while it lifts must not make it jump.
    m.left -= time.delta_secs().min(0.05) * 1.6;
    if m.left <= 0.0 {
        commands.insert_resource(Lifted);
        commands.entity(e).despawn();
    } else {
        colour.0 = GREY.with_alpha(m.left * m.left * (3.0 - 2.0 * m.left));
    }
}

/// One of everything that comes later, before the eye.
fn show(
    mut commands: Commands,
    eye: Query<Entity, With<Eye>>,
    paper: Res<Paper>,
    paints: Res<Paints>,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    meshes: Res<Assets<GltfMesh>>,
) {
    let Ok(eye) = eye.single() else { return };
    let at = Transform::from_xyz(0.0, 0.0, -3.0).with_scale(Vec3::splat(0.001));
    commands.entity(eye).with_children(|p| {
        p.spawn((Small, Mesh3d(paper.0[0].clone()), MeshMaterial3d(paints.alive.clone()), at));
        let bottle = gltfs.get(&models.props).and_then(|g| g.named_nodes.get("bottle")).and_then(|h| nodes.get(h));
        if let Some(b) = bottle {
            p.spawn((Small, at, Visibility::default()))
                .with_children(|c| tree(c, b, Kind::Alive, &paints, &nodes, &meshes));
        }
    });
    // The water in the large button of a round is drawn in a way of its own.
    let water = LinearGradient::to_top(vec![ColorStop::percent(GREY, 50.0), ColorStop::percent(GREY, 50.0)]);
    let dot = Node { position_type: PositionType::Absolute, width: px(1), height: px(1), ..default() };
    commands.spawn((Small, BackgroundGradient(vec![water.into()]), dot, GlobalZIndex(i32::MIN + 1), Pickable::IGNORE));
}

/// Which letters come at a step, in which size, and whether they are bold. `light` counts not the letters but the room
/// they take: as much for each picture as [`FEW`] of the usual size.
fn portion(mut step: usize, light: bool) -> Option<(String, f32, bool)> {
    for (n, size) in BOLD.iter().chain(&PLAIN).enumerate() {
        let few = if light { ((USUAL / size).powi(2).min(1.0) * FEW as f32) as usize } else { FEW };
        let each = LETTERS.chars().count().div_ceil(few);
        if step < each {
            return Some((LETTERS.chars().skip(step * few).take(few).collect(), *size, n < BOLD.len()));
        }
        step -= each;
    }
    None
}

fn write(
    mut commands: Commands,
    time: Res<Time<Real>>,
    first: Res<First>,
    mut done: ResMut<Done>,
    fonts: Res<Fonts>,
    server: Res<AssetServer>,
    small: Query<Entity, With<Small>>,
    letters: Query<Entity, With<Letters>>,
) {
    if !small.is_empty() {
        done.pictures += 1;
        if done.pictures == STAY {
            small.iter().for_each(|e| commands.entity(e).despawn());
        }
    }
    let Ok(e) = letters.single() else { return };
    if !server.is_loaded(&fonts.bold) || !server.is_loaded(&fonts.text) {
        return;
    }
    // Two long pictures behind each other would be seen. Where all are long, the letters come in every second one.
    done.paused = first.careful() && !done.paused && time.delta_secs() > LONG;
    if done.paused {
        return;
    }
    match portion(done.letters, Try::Letters.on()) {
        Some((text, size, bold)) => {
            commands.entity(e).insert(label(text, if bold { &fonts.bold } else { &fonts.text }, size, INK));
            done.letters += 1;
        }
        None => commands.entity(e).despawn(),
    }
}

/// The engine keeps a copy of every sheet of letters, to write more of them into it. Now all are there, on the graphics card,
/// so the copies can go. Should another letter be asked for all the same, the engine finds no room in such a sheet and
/// begins a new one. What has changed while the mist lifted may still be on its way to the card and is left alone.
fn let_go(
    (ready, lifted): (Option<Res<Ready>>, Option<Res<Lifted>>),
    sheets: Res<FontAtlasSet>,
    mut images: ResMut<Assets<Image>>,
    mut full: Local<HashMap<AssetId<Image>, usize>>,
) {
    let all = || sheets.values().flatten().map(|s| (s.texture.id(), s.glyph_to_atlas_index.len()));
    if ready.is_some_and(|r| r.is_added()) {
        *full = all().collect();
    }
    if lifted.is_some_and(|l| l.is_added()) {
        for (sheet, _) in all().filter(|(sheet, n)| full.get(sheet) == Some(n)) {
            if let Some(image) = images.get_mut_untracked(sheet) {
                image.data = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        asset::RenderAssetUsages,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
        text::{FontAtlas, FontAtlasKey, FontHinting, FontSmoothing, GlyphCacheKey},
    };

    #[test]
    fn sheets_without_a_copy_take_no_letter_and_break_nothing() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>();
        app.init_resource::<FontAtlasSet>().add_systems(Update, let_go);
        let size = Extent3d { width: 20, height: 30, depth_or_array_layers: 1 };
        let (form, kept) = (TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::MAIN_WORLD);
        let letter = Image::new_fill(size, TextureDimension::D2, &[255; 4], form, kept);
        let add = |app: &mut App, sheet: usize, glyph_id: u16| {
            app.world_mut().resource_scope(|world, mut images: Mut<Assets<Image>>| {
                let mut sheets = world.resource_mut::<FontAtlasSet>();
                let sheet = sheets.values_mut().flatten().nth(sheet).unwrap();
                sheet.add_glyph(&mut images, GlyphCacheKey { glyph_id }, &letter, Vec2::ZERO, true).is_ok()
            })
        };
        let copies = |app: &App| {
            let images = app.world().resource::<Assets<Image>>();
            let sheets = app.world().resource::<FontAtlasSet>();
            sheets.values().flatten().map(|s| images.get(&s.texture).unwrap().data.is_some()).collect::<Vec<_>>()
        };
        let sheets: Vec<_> = {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            (0..2).map(|_| FontAtlas::new(&mut images, UVec2::splat(512), FontSmoothing::AntiAliased)).collect()
        };
        let key = FontAtlasKey {
            id: 0,
            index: 0,
            font_size_bits: 0,
            variations_hash: 0,
            hinting: FontHinting::default(),
            font_smoothing: FontSmoothing::AntiAliased,
        };
        app.world_mut().resource_mut::<FontAtlasSet>().insert(key, sheets);
        assert!(add(&mut app, 0, 1) && add(&mut app, 1, 2));
        app.insert_resource(Ready);
        app.update();
        assert_eq!(copies(&app), [true, true]);
        assert!(add(&mut app, 1, 3), "a late one");
        app.insert_resource(Lifted);
        app.update();
        assert_eq!(copies(&app), [false, true], "only what is surely on the card");
        assert!(!add(&mut app, 0, 4), "the engine goes on to the next sheet");
        assert!(add(&mut app, 1, 4));
    }

    #[test]
    fn nothing_opens_while_something_is_missing() {
        let mut c = Calm::default();
        // A slow computer: no shader gets ready for a minute, but others are asked for now and then.
        for i in 0..600 {
            assert!(!c.step(0.1, true, (40 + i / 100, 3)), "{i}");
        }
        assert!((0..600).all(|_| !c.step(0.1, false, (46, 0))), "the place is missing");
        assert!((0..3).all(|_| !c.step(2.0, true, (46, 0))), "long pictures are not many pictures");
        assert!(c.step(2.0, true, (46, 0)));
        assert!(!c.step(0.1, true, (47, 1)), "a new one");
        let waits = (0..).take_while(|_| !c.step(0.1, true, (47, 1))).count();
        assert!((190..210).contains(&waits), "the card never finishes it: {waits}");
    }

    #[test]
    fn every_letter_is_drawn_in_every_size() {
        for (light, most) in [(false, 30), (true, 50)] {
            let all: Vec<_> = (0..).map_while(|step| portion(step, light)).collect();
            for (sizes, bold) in [(&BOLD[..], true), (&PLAIN[..], false)] {
                for size in sizes {
                    let mine = all.iter().filter(|(_, s, b)| s == size && *b == bold);
                    assert_eq!(mine.map(|(t, ..)| t.as_str()).collect::<String>(), LETTERS, "{size}");
                }
            }
            assert!(all.len() <= most, "{} pictures", all.len());
        }
    }

    #[test]
    fn the_course_needs_no_other_letters() {
        // All that can be read, and what only the files need.
        let all = serde_json::to_string(falatide_core::content::a1()).unwrap();
        let odd: std::collections::BTreeSet<char> = all.chars().filter(|c| !LETTERS.contains(*c)).collect();
        let odd: String = odd.into_iter().filter(|c| !" {}[]|_\\~#*".contains(*c)).collect();
        assert!(odd.is_empty(), "{odd}");
        // What keeps words on one line is a letter too.
        let kept = crate::ui::whole("The boat is eleven years old.");
        assert!(kept.contains('\u{2005}') && kept.chars().all(|c| c == '\u{2060}' || LETTERS.contains(c)), "{kept:?}");
    }
}
