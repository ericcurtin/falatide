// SPDX-License-Identifier: Apache-2.0
//! The eye of the player. The world is drawn into a picture of its own, as large as the device can
//! afford at this moment, and the interface goes on top at full size.

use crate::{
    args::Args,
    passes,
    sharp::{self, Fair, LEAST, Waits},
    warm::Lifted,
};
use bevy::{
    asset::embedded_asset,
    camera::{ImageRenderTarget, RenderTarget, Viewport},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    image::ImageSampler,
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, RenderPipelineDescriptor, TextureFormat},
    shader::ShaderRef,
    ui_render::prelude::UiMaterialKey,
    window::PrimaryWindow,
};
use std::f32::consts::PI;

pub const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// The camera that sees the world.
#[derive(Component)]
pub struct Eye;

/// The picture of the world on the screen. It covers all of it, so nothing shines through from below and the card has nothing
/// to mix.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct Pane {
    /// The share of the picture that is drawn, across and down.
    #[uniform(0)]
    part: Vec4,
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
}

impl UiMaterial for Pane {
    fn fragment_shader() -> ShaderRef {
        "embedded://falatide_game/shaders/pane.wesl".into()
    }

    fn specialize(descriptor: &mut RenderPipelineDescriptor, _: UiMaterialKey<Self>) {
        let targets = descriptor.fragment.iter_mut().flat_map(|f| f.targets.iter_mut().flatten());
        targets.for_each(|t| t.blend = None);
    }
}

/// Where the camera looks from. It glides to where it is wanted.
#[derive(Resource, Clone, Debug)]
pub struct Gaze {
    pub now: Shot,
    /// Where it is heading, on an upright and on a wide screen.
    pub want: [Shot; 2],
    /// How the piece that is being won moves the eye, on an upright and on a wide screen.
    pub lean: [Lean; 2],
    /// Turned by the finger, in radians, and springing back.
    pub drag: Vec2,
    pub calm: bool,
    /// How far to the side the eye is on its way around something.
    pub aside: f32,
}

/// Something that would hang before the eye on its way: it goes around, this far from its middle.
#[derive(Component, Clone, Copy, Debug)]
pub struct InTheWay(pub f32);

/// A change of a shot: added to where it looks and to its turns, and times its distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean {
    pub aim: Vec3,
    pub away: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Lean {
    pub const NONE: Lean = Lean { aim: Vec3::ZERO, away: 1.0, yaw: 0.0, pitch: 0.0 };

    pub fn of(&self, s: Shot) -> Shot {
        Shot::new(s.at + self.aim, s.away * self.away, s.yaw + self.yaw, s.pitch + self.pitch)
    }

    /// The shot that becomes this one with the lean, for what needs its exact spot on the screen.
    pub fn before(&self, s: Shot) -> Shot {
        Shot::new(s.at - self.aim, s.away / self.away, s.yaw - self.yaw, s.pitch - self.pitch)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub at: Vec3,
    pub away: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Shot {
    pub const fn new(at: Vec3, away: f32, yaw: f32, pitch: f32) -> Self {
        Self { at, away, yaw, pitch }
    }
}

impl Gaze {
    /// Looks at a place, usually a head, that has to be at this spot of the screen and this far away, whatever turns the
    /// eye for the piece that is won.
    pub fn hold(&mut self, shot: Shot, at: Vec3, spot: Vec2, deep: f32, shape: f32) {
        let lean = self.lean[usize::from(shape > 1.2)];
        let shot = Shot { yaw: shot.yaw + lean.yaw, pitch: shot.pitch + lean.pitch, ..shot };
        self.want = [lean.before(shot.put(at, spot, deep, shape)); 2];
    }

    /// Where it will look from in the end on an upright screen, with what turns it for the piece that is won.
    pub fn goal(&self) -> Shot {
        self.lean[0].of(self.want[0])
    }
}

impl Gaze {
    /// On its way the eye keeps off what would fill the picture. Where it is heading nothing moves it.
    fn goes_around(&mut self, want: Shot, ways: impl Iterator<Item = (Vec3, f32)>, dt: f32) {
        let eye = self.now.eye();
        let far = ((eye.distance(want.eye()) - 0.25) / 0.75).clamp(0.0, 1.0);
        let push = ways.map(|(at, wide)| {
            let d = eye - at;
            // It begins far before it, or the cloth would fill the picture, and passes where it is looking.
            let long = if d.z > 0.0 { 4.0 } else { 1.5 } * wide;
            let room = wide * (1.0 - (d.z / long).powi(2)).max(0.0).sqrt();
            let side = (want.at.x - at.x).signum();
            (room - d.x * side).max(0.0) * side
        });
        let push = push.max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0) * far;
        self.aside += (push - self.aside) * (1.0 - (-dt * 11.0).exp());
    }
}

impl Default for Gaze {
    fn default() -> Self {
        let s = Shot::new(Vec3::new(0.0, 1.5, 0.0), 12.5, 0.10, 0.16);
        Self { now: s, want: [s; 2], lean: [Lean::NONE; 2], drag: Vec2::ZERO, calm: false, aside: 0.0 }
    }
}

/// The share of the longest picture that is drawn at this moment, and what the device can do.
#[derive(Resource, Debug)]
pub struct Sharp {
    picture: Handle<Image>,
    size: UVec2,
    /// Pictures in which the pane has to look for its picture again, because that is a new one.
    stale: u8,
    pub share: f32,
    late: u32,
    /// Seconds since the last late picture, and since there were more pixels.
    good: f32,
    tried: f32,
    /// The time of a usual picture in milliseconds.
    usual: f32,
    /// The most that is tried on this device, and what proved too much: from which share on, for how many seconds, and how
    /// often.
    top: f32,
    much: (f32, f32, u32),
    /// Computers have a rule of their own.
    fair: Option<Fair>,
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/pane.wesl");
        app.add_plugins(UiMaterialPlugin::<Pane>::default())
            .init_resource::<Gaze>()
            .add_systems(PreStartup, spawn)
            .add_systems(Update, (resize, adapt.run_if(resource_exists::<Lifted>), look_through, drag).chain())
            .add_systems(PostUpdate, glide.before(TransformSystems::Propagate));
        if app.world().get_resource::<Args>().is_none_or(|a| top(a) >= 1.0) {
            sharp::begin(app);
        }
    }
}

/// Millions of pixels for the world.
fn most(args: &Args) -> f32 {
    args.pixels.unwrap_or(if PHONE { 0.70 } else { 8.5 })
}

/// The most that is tried on this device. More would only make a phone warm.
fn top(args: &Args) -> f32 {
    if PHONE || args.phone { 0.70 } else { 1.0 }
}

/// The picture has room for the most that is ever drawn, because with its depth and its smooth edges it lies there nine
/// times over.
fn room(screen: UVec2, args: &Args) -> UVec2 {
    fit(screen, most(args) * top(args) * top(args))
}

fn fit(screen: UVec2, most: f32) -> UVec2 {
    let k = (most * 1e6 / screen.element_product().max(1) as f32).sqrt().min(1.0);
    (screen.as_vec2() * k).round().as_uvec2().max(UVec2::splat(64))
}

fn spawn(
    mut commands: Commands,
    args: Res<Args>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut panes: ResMut<Assets<Pane>>,
) {
    let screen = windows.single().map_or(UVec2::new(1080, 2460), |w| w.physical_size());
    let size = room(screen, &args);
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = ImageSampler::linear();
    // It is drawn anew each time, so the engine needs neither the black one that it begins with nor what was there before
    // the window got another size.
    (image.data, image.copy_on_resize) = (None, false);
    let picture = images.add(image);
    commands.spawn((
        Eye,
        Camera3d::default(),
        Camera { clear_color: ClearColorConfig::Custom(Color::srgb(0.70, 0.71, 0.72)), ..default() },
        RenderTarget::Image(ImageRenderTarget::from(picture.clone())),
        Projection::Perspective(PerspectiveProjection { fov: 0.70, near: 0.1, far: 90.0, ..default() }),
        Transform::from_xyz(0.0, 3.0, 9.0),
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Sample4,
        passes::Straight,
    ));
    let front = commands
        .spawn((
            IsDefaultUiCamera,
            Camera2d,
            passes::flat(),
            Camera { order: 1, ..default() },
            Msaa::Off,
            Tonemapping::None,
        ))
        .id();
    commands.spawn((
        UiTargetCamera(front),
        GlobalZIndex(i32::MIN),
        MaterialNode(panes.add(Pane { part: Vec4::ONE, picture: picture.clone() })),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        Pickable::IGNORE,
    ));
    commands.insert_resource(Sharp::new(picture, size, top(&args)));
}

fn resize(
    args: Res<Args>,
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    mut sharp: ResMut<Sharp>,
    mut images: ResMut<Assets<Image>>,
) {
    let Ok(w) = windows.single() else { return };
    let want = room(w.physical_size(), &args);
    if want != sharp.size && w.physical_width() > 0 {
        if let Some(mut i) = images.get_mut(&sharp.picture) {
            i.resize(Extent3d { width: want.x, height: want.y, depth_or_array_layers: 1 });
        }
        (sharp.size, sharp.stale) = (want, 2);
    }
}

/// Milliseconds after which a picture is late, and after which the usual one is too slow. Without a number of its own a
/// screen with 90 pictures a second shows every other one for 22.
const LATE: f32 = 30.0;
const SLOW: f32 = 23.5;
const STEP: f32 = 0.04;
/// Seconds without a late picture before there are more pixels.
const AGAIN: f32 = 20.0;
/// Seconds for which a share is not tried again that was too much. The second time it is for good.
const REST: f32 = 300.0;

impl Sharp {
    fn new(picture: Handle<Image>, size: UVec2, top: f32) -> Self {
        // Phones begin with what they can hold, and above the least, so that there is room for relief when something else
        // needs the card.
        let share = if top < 1.0 { 0.62 } else { 1.0 };
        let fair = (top >= 1.0).then(Fair::default);
        let (late, good, tried, usual) = (0, 0.0, f32::MAX, 16.0);
        Self { picture, size, stale: 0, share, late, good, tried, usual, top, much: (1.0, 0.0, 0), fair }
    }

    /// The rule for phones. Takes the time of a picture and settles how many pixels the next one has. Two late ones soon
    /// after each other are enough for fewer pixels at once, and very late ones for many fewer. More come one step at a time
    /// after a while without any late one. If that is what makes the next ones late, it was too much.
    fn judge(&mut self, ms: f32) {
        let dt = ms / 1000.0;
        (self.good, self.tried, self.much.1) = (self.good + dt, self.tried + dt, self.much.1 - dt);
        self.usual += (ms.min(LATE) - self.usual) * 0.02;
        if ms > LATE {
            self.late += 1;
            self.good = 0.0;
        } else if self.good > 0.6 {
            self.late = 0;
        }
        let slow = self.usual > SLOW;
        if (self.late >= 2 || slow) && self.share > LEAST {
            if self.tried < 10.0 {
                let times = self.much.2 + 1;
                self.much = (self.share, if times > 1 { f32::INFINITY } else { REST }, times);
            }
            let step = if ms > LATE * 1.5 { 4.0 * STEP } else { 2.0 * STEP };
            (self.share, self.late, self.good, self.usual) = ((self.share - step).max(LEAST), 0, 0.0, 16.0);
        } else if self.good > AGAIN {
            let next = (self.share + STEP).min(self.top);
            if next > self.share && (self.much.1 <= 0.0 || next < self.much.0 - 0.001) {
                (self.share, self.good, self.tried) = (next, 0.0, 0.0);
            }
        }
    }
}

fn adapt(
    time: Res<Time<Real>>,
    waits: Option<Res<Waits>>,
    mut sharp: ResMut<Sharp>,
    mut eyes: Query<&mut Camera, With<Eye>>,
) {
    let s = &mut *sharp;
    let (ms, before) = (time.delta_secs() * 1000.0, s.share);
    match &mut s.fair {
        Some(fair) => s.share = fair.judge(s.share, ms, waits.map_or(0.0, |w| w.last())),
        None => s.judge(ms),
    }
    if s.share != before {
        debug!("share of pixels {before:.2} to {:.2}", s.share);
    }
    let size = (s.size.as_vec2() * (s.share / s.top).min(1.0)).as_uvec2().max(UVec2::splat(32));
    for mut c in &mut eyes {
        if c.viewport.as_ref().is_none_or(|v| v.physical_size != size) {
            c.viewport = Some(Viewport { physical_size: size, ..default() });
        }
    }
}

/// The pane shows as much of the picture as was drawn.
fn look_through(
    mut sharp: ResMut<Sharp>,
    eyes: Query<&Camera, With<Eye>>,
    pane: Query<&MaterialNode<Pane>>,
    mut panes: ResMut<Assets<Pane>>,
) {
    let (Ok(eye), Ok(pane)) = (eyes.single(), pane.single()) else { return };
    let drawn = eye.viewport.as_ref().map_or(Vec2::ONE, |v| v.physical_size.as_vec2() / sharp.size.as_vec2());
    let part = drawn.extend(0.0).extend(0.0);
    let stale = sharp.stale > 0;
    if stale {
        sharp.stale -= 1;
    }
    if (stale || panes.get(&pane.0).is_some_and(|p| p.part != part))
        && let Some(mut p) = panes.get_mut(&pane.0)
    {
        p.part = part;
    }
}

fn drag(
    mut gaze: ResMut<Gaze>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut moved: MessageReader<CursorMoved>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let wide = windows.single().map_or(400.0, |w| w.width().min(w.height())).max(1.0);
    let by_mouse: Vec2 = moved.read().filter_map(|m| m.delta).sum();
    let by = if mouse.pressed(MouseButton::Left) { by_mouse } else { touches.iter().map(|t| t.delta()).sum() };
    let held = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    let g = &mut *gaze;
    g.drag += Vec2::new(-by.x, by.y) / wide * 0.7;
    g.drag = g.drag.clamp(Vec2::new(-0.38, -0.10), Vec2::new(0.38, 0.22));
    if !held {
        g.drag *= (-time.delta_secs() * 1.6).exp();
    }
}

/// How far the eye turns to and fro while it rests: around the axis upwards and the one across, in radians.
pub const SWAY: Vec2 = Vec2::new(0.022, 0.010);

fn glide(
    time: Res<Time>,
    mut gaze: ResMut<Gaze>,
    mut eyes: Query<(&mut Transform, &mut Projection), With<Eye>>,
    sharp: Res<Sharp>,
    ways: Query<(&InTheWay, &crate::stage::Rest)>,
) {
    let k = 1.0 - (-time.delta_secs() * if gaze.calm { 12.0 } else { 2.1 }).exp();
    let g = &mut *gaze;
    let shape = sharp.size.x as f32 / sharp.size.y as f32;
    let wide = shape > 1.2;
    let want = g.lean[usize::from(wide)].of(g.want[usize::from(wide)]);
    g.now.at = g.now.at.lerp(want.at, k);
    g.now.away += (want.away - g.now.away) * k;
    g.now.yaw += (want.yaw - g.now.yaw) * k;
    g.now.pitch += (want.pitch - g.now.pitch) * k;
    g.goes_around(want, ways.iter().map(|(w, at)| (at.0.translation, w.0)), time.delta_secs());
    let t = time.elapsed_secs();
    let sway = if g.calm { Vec2::ZERO } else { Vec2::new((t * 0.31).sin(), (t * 0.23).cos()) * SWAY };
    let (yaw, pitch) = (g.now.yaw + g.drag.x + sway.x, (g.now.pitch + g.drag.y + sway.y).clamp(0.02, PI / 3.0));
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
    for (mut place, mut lens) in &mut eyes {
        place.translation = g.now.at + turn * Vec3::Z * g.now.away;
        place.rotation = turn;
        if g.aside.abs() > 1e-3 {
            place.translation.x += g.aside;
            place.look_at(g.now.at, Vec3::Y);
        }
        if let Projection::Perspective(p) = &mut *lens {
            let fov = angle(shape);
            if (p.fov - fov).abs() > 0.001 {
                p.fov = fov;
            }
        }
    }
}

impl Shot {
    pub fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch)
    }

    pub fn eye(&self) -> Vec3 {
        self.at + self.turn() * Vec3::Z * self.away
    }

    /// How many metres fit across the shorter side of the screen at the depth of a place.
    pub fn across(&self, at: Vec3, shape: f32) -> f32 {
        let deep = -(self.turn().inverse() * (at - self.eye())).z;
        2.0 * deep.max(0.2) * (angle(shape) / 2.0).tan() * shape.min(1.0)
    }

    /// Where a place will be on a screen of a shape, width by height: from -1 to 1 to the right and up.
    pub fn sees(&self, at: Vec3, shape: f32) -> Option<Vec2> {
        let own = self.turn().inverse() * (at - self.eye());
        let up = (angle(shape) / 2.0).tan();
        (own.z < -0.2).then(|| Vec2::new(own.x / (up * shape), own.y / up) / -own.z)
    }
}

/// The part of the screen that is free of buttons and leaves room for a speech bubble, from -1 to 1.
pub const FREE: Rect = Rect { min: Vec2::new(-0.90, -0.64), max: Vec2::new(0.90, 0.72) };

/// The same for a shape of the screen. On a low, wide one a bubble takes more of the height, and the buttons are in
/// the corner. A camera hole and bars take `top` units of the interface.
pub fn free(shape: f32, top: f32) -> Rect {
    let mut free = if shape > 1.2 { Rect::new(-0.90, -0.90, 0.90, 0.56) } else { FREE };
    // The bubble stands below a camera hole, with room for three lines. The shorter side has 390 units.
    const BUBBLE: f32 = 108.0;
    if top > 10.0 && shape <= 1.2 {
        free.max.y = free.max.y.min(1.0 - (top + BUBBLE) * 2.0 / (390.0 / shape));
    }
    free
}

impl Shot {
    /// Looks the same way, with a place at a spot of the screen, from -1 to 1, and this far away.
    pub fn put(&self, at: Vec3, spot: Vec2, deep: f32, shape: f32) -> Shot {
        let up = (angle(shape) / 2.0).tan() * deep;
        let middle = at - self.turn() * Vec3::new(spot.x * up * shape, spot.y * up, 0.0);
        Shot { at: middle, away: deep, ..*self }
    }

    /// The place that is seen at a spot of the screen, from -1 to 1, this far away.
    pub fn place(&self, spot: Vec2, deep: f32, shape: f32) -> Vec3 {
        let up = (angle(shape) / 2.0).tan() * deep;
        self.eye() + self.turn() * Vec3::new(spot.x * up * shape, spot.y * up, -deep)
    }

    /// Comes as near as it can with all of these in the free part of the screen, looking the same way. `top` is what a
    /// camera hole takes.
    pub fn fit(&self, all: &[Vec3], shape: f32, top: f32) -> Shot {
        self.fit_in(all, shape, free(shape, top))
    }

    /// The same for another part of the screen.
    pub fn fit_in(&self, all: &[Vec3], shape: f32, free: Rect) -> Shot {
        let back = self.turn().inverse();
        let own: Vec<Vec3> = all.iter().map(|p| back * *p).collect();
        let up = (angle(shape) / 2.0).tan();
        let wide = Vec2::new(up * shape, up);
        // Where the eye may be at a distance: above the most of the lower limits and below the least of the upper.
        let room = |z: f32| {
            let low = own.iter().map(|q| q.xy() - free.max * wide * (z - q.z)).fold(Vec2::MIN, Vec2::max);
            let high = own.iter().map(|q| q.xy() - free.min * wide * (z - q.z)).fold(Vec2::MAX, Vec2::min);
            (low, high)
        };
        let near = own.iter().map(|q| q.z).fold(f32::MIN, f32::max);
        let (mut a, mut b) = (near + 0.5, near + 40.0);
        for _ in 0..18 {
            let z = (a + b) / 2.0;
            let (low, high) = room(z);
            if low.cmple(high).all() { b = z } else { a = z }
        }
        let (low, high) = room(b);
        let away = b - own.iter().map(|q| q.z).sum::<f32>() / own.len().max(1) as f32;
        // What is left of the height goes to the top, for bubbles, and hands are nearer to the thumb.
        let middle = low.lerp(high, 0.5).with_y(low.y + (high.y - low.y) * 0.8);
        Shot { at: self.turn() * middle.extend(b - away), away, ..*self }
    }
}

/// The angle of the lens. An upright screen is narrow, so it sees more height.
pub fn angle(shape: f32) -> f32 {
    if shape > 1.2 { 0.60 } else { 0.86 }
}

/// Where a place in the world is on the screen, in logical pixels.
pub fn on_screen(at: Vec3, eye: (&Camera, &GlobalTransform), screen: Vec2) -> Option<Vec2> {
    let ndc = eye.0.world_to_ndc(eye.1, at)?;
    (ndc.z > 0.0).then(|| Vec2::new(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * screen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_pictures_bring_relief_at_once() {
        let new = || Sharp { share: 1.0, ..Sharp::new(Handle::default(), UVec2::ONE, 1.0) };
        let mut s = new();
        s.judge(45.0);
        (0..60).for_each(|_| s.judge(16.0));
        assert_eq!(s.share, 1.0, "a single one is not the fault of the pixels");
        [70.0, 70.0].iter().for_each(|ms| s.judge(*ms));
        assert!(s.share < 0.85);
        (0..12).for_each(|_| s.judge(40.0));
        assert_eq!(s.share, LEAST, "half a second of trouble takes it to the least");
        (0..60 * 20).for_each(|_| s.judge(16.0));
        assert!(s.share < 0.75, "it comes back slowly");
        (0..60 * 900).for_each(|_| s.judge(16.0));
        assert_eq!(s.share, 1.0);
        // A card that is late as soon as it draws more than 0.8 of the picture.
        let mut s = Sharp { share: 0.66, ..new() };
        let mut late = 0;
        for _ in 0..60 * 3600 {
            let ms = if s.share > 0.8 { 33.3 } else { 16.6 };
            late += usize::from(ms > 30.0);
            s.judge(ms);
        }
        assert!((0.7..=0.8).contains(&s.share) && late <= 4, "{} {late}", s.share);
    }

    /// A phone with a screen of 90 pictures a second, where one is seen for 11 milliseconds and the next for 22.
    #[test]
    fn a_phone_gets_sharper_when_it_has_time() {
        let phone = || Sharp { share: LEAST, top: 0.7, ..Sharp::new(Handle::default(), UVec2::ONE, 1.0) };
        let mut s = phone();
        for i in 0..60 * 19 {
            s.judge([11.1, 22.2][i % 2]);
        }
        assert_eq!(s.share, LEAST, "not before a while without a late one");
        for i in 0..60 * 300 {
            // Now and then a single one is late, as when something else on the phone begins.
            s.judge(if i % (60 * 40) == 0 { 33.0 } else { [11.1, 22.2, 24.5][i % 3] });
        }
        assert_eq!(s.share, 0.7, "and never more than it is good for");
        // Another app takes the processor for some seconds. That is not the fault of these pixels.
        (0..40).for_each(|_| s.judge(38.0));
        assert_eq!(s.share, LEAST);
        (0..60 * 130).for_each(|_| s.judge(16.6));
        assert_eq!(s.share, 0.7);
        // No single one is late, but all are slow.
        let mut s = Sharp { share: 0.62, ..phone() };
        (0..60 * 5).for_each(|_| s.judge(28.0));
        assert_eq!(s.share, LEAST);
    }

    #[test]
    fn the_eye_goes_around_what_hangs_in_its_way() {
        // The parasol of the cafe, from the whole place to who stands at the counter, however a piece turns the eye.
        let (parasol, cloth) = (Vec3::new(-2.02, 2.1, 1.75), 0.88);
        for turn in [-0.5, -0.35, -0.25, -0.15, 0.0, 0.2] {
            for fps in [30.0, 60.0] {
                let from = Shot::new(Vec3::new(0.0, 2.5, -1.0), 10.7, 0.05, 0.12);
                let want = Shot::new(Vec3::new(0.0, 1.3, -2.4), 3.0, turn, 0.1);
                let mut gaze = Gaze { now: from, want: [want; 2], ..default() };
                let k = 1.0 - (-2.1f32 / fps).exp();
                let mut least = f32::MAX;
                for _ in 0..(fps * 6.0) as usize {
                    let (now, to) = (&mut gaze.now, want);
                    now.at = now.at.lerp(to.at, k);
                    now.away += (to.away - now.away) * k;
                    now.yaw += (to.yaw - now.yaw) * k;
                    now.pitch += (to.pitch - now.pitch) * k;
                    gaze.goes_around(want, [(parasol, 1.5)].into_iter(), 1.0 / fps);
                    let eye = gaze.now.eye() + Vec3::X * gaze.aside;
                    least = least.min((eye - parasol).xz().length());
                }
                assert!(least > cloth + 0.25, "{turn} {fps}: {least}");
                assert!(gaze.aside.abs() < 1e-3, "{turn}: it ends where it should");
            }
        }
    }

    #[test]
    fn a_shot_fits_what_it_should_show() {
        let all = [Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.2, 0.3, 0.5), Vec3::new(0.0, 1.9, -0.8)];
        for shape in [0.44, 1.6] {
            let shot = Shot::new(Vec3::ZERO, 9.0, 0.2, 0.45).fit(&all, shape, 0.0);
            let seen: Vec<Vec2> = all.iter().map(|p| shot.sees(*p, shape).unwrap()).collect();
            assert!(seen.iter().all(|s| free(shape, 0.0).inflate(0.01).contains(*s)), "{shape}: {seen:?}");
            let most = seen.iter().map(|s| s.x.abs()).fold(0.0, f32::max);
            let high = seen.iter().map(|s| s.y).fold(-1.0, f32::max) - seen.iter().map(|s| s.y).fold(1.0, f32::min);
            assert!(most > 0.85 || high > 1.15, "as near as it can: {seen:?}");
        }
    }

    #[test]
    fn a_shot_puts_a_face_where_it_should_be() {
        let face = Vec3::new(0.4, 1.3, -2.0);
        for shape in [0.44, 1.6] {
            let shot = Shot::new(Vec3::ZERO, 9.0, 0.2, 0.15).put(face, Vec2::new(-0.3, 0.45), 2.9, shape);
            assert!((shot.sees(face, shape).unwrap() - Vec2::new(-0.3, 0.45)).length() < 1e-4);
            assert!((shot.place(Vec2::new(-0.3, 0.45), 2.9, shape) - face).length() < 1e-4);
        }
    }

    #[test]
    fn a_shot_knows_what_it_will_see() {
        let shot = Shot::new(Vec3::new(1.0, 2.0, 0.0), 8.0, 0.3, 0.2);
        assert!(shot.sees(shot.at, 0.44).unwrap().length() < 1e-4);
        assert!(shot.sees(shot.at + Vec3::X, 0.44).unwrap().x > 0.4);
        assert!(shot.sees(shot.at + Vec3::Y, 0.44).unwrap().y > 0.2);
        assert_eq!(shot.sees(shot.eye() + shot.turn() * Vec3::Z, 0.44), None);
    }

    #[test]
    fn a_phone_has_no_more_room_than_it_draws() {
        let (screen, phone) = (UVec2::new(1080, 2460), Args { phone: true, pixels: Some(0.7), ..default() });
        let whole = fit(screen, 0.7).as_vec2();
        assert!((room(screen, &phone).as_vec2() / whole - 0.7).abs().max_element() < 0.01);
        assert_eq!(room(screen, &Args { phone: false, ..phone }).as_vec2(), whole);
    }

    #[test]
    fn the_world_keeps_the_shape_of_the_screen() {
        let small = fit(UVec2::new(1080, 2460), 0.7);
        assert!((small.element_product() as f32 / 0.7e6 - 1.0).abs() < 0.01);
        assert!((small.y as f32 / small.x as f32 - 2460.0 / 1080.0).abs() < 0.01);
        assert_eq!(fit(UVec2::new(1440, 900), 8.5), UVec2::new(1440, 900));
    }
}
