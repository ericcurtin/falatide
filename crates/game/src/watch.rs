// SPDX-License-Identifier: Apache-2.0
//! Where the time of a picture goes. Only with `--pace`: without it nothing of this is in the program's schedules.
//! The main thread works through its parts, waits until the drawing thread has finished the picture before, and hands
//! over the new one. The drawing thread waits for the screen, which waits for the graphics card.

use crate::{
    args::Args,
    camera::Sharp,
    frame::{Exercise, Scene},
    insets::Insets,
    paint::Paint,
    sound::Playing,
    start::{self, Look, note},
    warm::{Lifted, Ready, Shaders},
};
use bevy::{
    app::MainScheduleOrder,
    ecs::{schedule::ScheduleLabel, system::SystemParam},
    prelude::*,
    render::{
        ExtractSchedule, MainWorld, Render, RenderApp, RenderStartup, RenderSystems,
        mesh::{RenderMesh, allocator::allocate_and_free_meshes},
        render_asset::prepare_assets,
        renderer::{RenderGraph, RenderGraphSystems},
        texture::GpuImage,
    },
    text::TextLayoutInfo,
};
use std::{
    collections::{BTreeMap, HashSet},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Instant,
};

/// The main thread: news of the system and of the window, changes of the scene, the game, layout and what can be seen,
/// the end, the wait for the drawing thread, copying for it, and what lies between two pictures.
const MAIN: [&str; 8] = ["input", "scene", "game", "layout", "end", "WAIT", "copy", "between"];
/// The drawing thread: files for the card, shapes and shaders, the wait for the screen and the card, sorting, writing
/// the commands, tidying up.
const DRAW: [&str; 7] = ["files", "shapes", "SCREEN", "sort", "commands", "SHOW", "tidy"];

/// What "files" is made of: taking over what the main thread copied, pictures, and shapes. The rest is materials.
const FILES: [&str; 3] = ["taking over", "pictures", "shapes"];

/// Milliseconds after which a picture is late.
pub const LATE: f32 = 33.4;
/// Milliseconds after which a part of the drawing thread tells what it used.
const LONG: f32 = 8.0;

const WAIT: usize = 5;
const COPY: usize = 6;
const BETWEEN: usize = 7;

/// One picture, in milliseconds.
#[derive(Clone, Debug, Default)]
pub struct Picture {
    main: [f32; MAIN.len()],
    /// The work of the drawing thread that this picture waited for.
    draw: [f32; DRAW.len()],
    files: [f32; FILES.len()],
    /// What the main thread used in all, and the drawing thread in each of its parts.
    used: Option<[f32; 4]>,
    drew: [Option<[f32; 4]>; DRAW.len()],
    news: Vec<String>,
    /// How many of each of [`STIRS`] were touched.
    stirs: [f32; STIRS.len()],
}

/// What costs time in every picture in which it is touched, also when it stays the same.
const STIRS: [&str; 9] =
    ["materials", "places", "nodes", "laid out", "texts", "letters", "shifts", "grounds", "visibility"];

fn list(names: &[&str], ms: &[f32]) -> String {
    names.iter().zip(ms).map(|(n, t)| format!("{n} {t:.1}")).collect::<Vec<_>>().join(", ")
}

impl Picture {
    fn whole(&self) -> f32 {
        self.main.iter().sum()
    }

    /// Whether a thread worked in a long part, or waited for others or for the storage.
    fn uses(&self) -> String {
        let one = |what: &str, u: [f32; 4]| {
            format!("; {what}: {:.1} of work, {:.1} in the system, {} reads, {} waits", u[0], u[1], u[2], u[3])
        };
        let main = self.used.map(|u| one("main thread", u));
        let long = DRAW.iter().zip(self.draw).zip(self.drew).filter(|((_, ms), _)| *ms > LONG);
        main.into_iter().chain(long.filter_map(|((what, _), u)| u.map(|u| one(what, u)))).collect()
    }

    pub fn tell(&self) -> String {
        let (draw, news) = (self.draw.iter().sum::<f32>(), self.news.join(", "));
        let news = if news.is_empty() { "nothing" } else { &news };
        format!(
            "main thread {:.1}: {}; drawing thread {draw:.1}: {}; of files: {}{}; new: {news}",
            self.whole(),
            list(&MAIN, &self.main),
            list(&DRAW, &self.draw),
            list(&FILES, &self.files),
            self.uses()
        ) + &if self.stirs.iter().any(|s| *s > 0.0) {
            format!("; touched: {}", list(&STIRS, &self.stirs))
        } else {
            String::new()
        }
    }
}

struct Board {
    /// When the main thread and the drawing thread looked at the watch last.
    looked: [Look; 2],
    now: Picture,
    /// What the drawing thread is at, for the next picture of the main thread.
    drawing: Picture,
    /// When a part of "files" began.
    file: Instant,
    /// Pictures that took too long and have not been told yet, and when they began.
    late: Vec<(f32, Picture)>,
    born: Instant,
    /// All pictures since somebody asked.
    sum: Picture,
    count: f32,
}

#[derive(Resource, Clone)]
pub struct Watch(Arc<Mutex<Board>>);

impl Watch {
    fn new() -> Self {
        Watch(Arc::new(Mutex::new(Board {
            looked: [Look::now(); 2],
            now: default(),
            drawing: default(),
            file: Instant::now(),
            late: default(),
            born: Instant::now(),
            sum: default(),
            // What was before the first picture is none.
            count: -1.0,
        })))
    }

    fn board(&self) -> MutexGuard<'_, Board> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The pictures since the last time that took too long for the main thread, each with the second it began in.
    pub fn late(&self) -> Vec<(f32, Picture)> {
        std::mem::take(&mut self.board().late)
    }

    /// An average picture since the last time.
    pub fn average(&self) -> Picture {
        let mut b = self.board();
        let (sum, count) = (std::mem::take(&mut b.sum), std::mem::take(&mut b.count).max(1.0));
        Picture {
            main: sum.main.map(|t| t / count),
            draw: sum.draw.map(|t| t / count),
            files: sum.files.map(|t| t / count),
            stirs: sum.stirs.map(|t| t / count),
            ..default()
        }
    }
}

impl Board {
    /// Milliseconds since the last look of the main thread.
    fn lap(&mut self) -> f32 {
        let (ms, used) = self.looked[0].lap();
        if let Some(new) = used {
            self.now.used.get_or_insert_default().iter_mut().zip(new).for_each(|(sum, n)| *sum += n);
        }
        ms
    }

    /// A new picture begins on the main thread.
    fn turn(&mut self) {
        self.now.main[BETWEEN] = self.lap();
        let done = std::mem::take(&mut self.now);
        self.count += 1.0;
        if self.count < 1.0 {
            return;
        }
        self.sum.main.iter_mut().zip(done.main).for_each(|(s, t)| *s += t);
        self.sum.draw.iter_mut().zip(done.draw).for_each(|(s, t)| *s += t);
        self.sum.files.iter_mut().zip(done.files).for_each(|(s, t)| *s += t);
        self.sum.stirs.iter_mut().zip(done.stirs).for_each(|(s, t)| *s += t);
        if done.whole() > LATE {
            self.late.push((self.born.elapsed().as_secs_f32() - done.whole() / 1000.0, done));
        }
    }
}

/// A look at the watch between two parts of the main thread.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Mark(usize);

/// Puts the marks into the schedules of both threads.
pub fn begin(app: &mut App) {
    let parts = app.world().get_resource::<Args>().is_some_and(|a| a.parts);
    let watch = Watch::new();
    app.insert_resource(watch.clone()).add_systems(Last, news);
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_before(First, Mark(0));
    order.insert_before(StateTransition, Mark(1));
    order.insert_after(StateTransition, Mark(2));
    order.insert_before(PostUpdate, Mark(3));
    order.insert_before(Last, Mark(4));
    order.insert_after(Last, Mark(5));
    for n in 0..=5 {
        app.add_systems(Mark(n), move |watch: Res<Watch>| {
            let mut b = watch.board();
            match n.checked_sub(1) {
                Some(part) => b.now.main[part] = b.lap(),
                None => b.turn(),
            }
        });
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    // The main thread calls this as soon as the drawing thread is ready for the next picture.
    if let Some(mut hand_over) = render.take_extract() {
        let watch = watch.clone();
        let mut before = true;
        render.set_extract(move |main, render| {
            {
                let mut b = watch.board();
                b.now.main[WAIT] = b.lap();
                (b.now.draw, b.now.drew, b.now.files) = (b.drawing.draw, b.drawing.drew, b.drawing.files);
            }
            if !std::mem::take(&mut before) {
                hand_over(main, render);
            } else {
                // The engine makes ready here all that it needs for drawing.
                let marks = parts.then(|| {
                    // What copies wants to see both worlds already when it is put in order.
                    render.init_resource::<MainWorld>();
                    std::mem::swap(main, &mut **render.resource_mut::<MainWorld>());
                    let all = [start::Parts::of(render, RenderStartup), start::Parts::of(render, ExtractSchedule)];
                    std::mem::swap(main, &mut **render.resource_mut::<MainWorld>());
                    render.remove_resource::<MainWorld>();
                    all
                });
                let from = Look::now();
                hand_over(main, render);
                note("the first copy for the drawing thread", &from);
                marks.iter().flatten().for_each(start::Parts::tell);
            }
            let mut b = watch.board();
            b.now.main[COPY] = b.lap();
        });
    }
    let look = |part: Option<usize>| {
        let watch = watch.clone();
        move || {
            let mut b = watch.board();
            let (ms, used) = b.looked[1].lap();
            if let Some(part) = part {
                (b.drawing.draw[part], b.drawing.drew[part]) = (ms, used);
            }
        }
    };
    let file = |part: Option<usize>| {
        let watch = watch.clone();
        move || {
            let mut b = watch.board();
            let from = std::mem::replace(&mut b.file, Instant::now());
            if let Some(part) = part {
                b.drawing.files[part] = from.elapsed().as_secs_f32() * 1000.0;
            }
        }
    };
    // All commands have been written and sent, and what follows waits for the screen to take the picture.
    render.add_systems(RenderGraph, look(Some(4)).after(RenderGraphSystems::Submit).before(RenderGraphSystems::Finish));
    use RenderSystems as Set;
    render.add_systems(
        Render,
        (
            (look(None), file(None)).chain().before(Set::ExtractCommands),
            file(Some(0)).after(Set::ExtractCommands).before(Set::PrepareAssets),
            file(None).before_ignore_deferred(prepare_assets::<GpuImage>).in_set(Set::PrepareAssets),
            file(Some(1))
                .after_ignore_deferred(prepare_assets::<GpuImage>)
                .before_ignore_deferred(allocate_and_free_meshes),
            file(None).before_ignore_deferred(allocate_and_free_meshes).in_set(Set::PrepareAssets),
            file(Some(2)).after_ignore_deferred(prepare_assets::<RenderMesh>).in_set(Set::PrepareAssets),
            look(Some(0)).after(Set::PrepareAssets).before(Set::PrepareMeshes),
            look(Some(1)).after(Set::Specialize).before(Set::PrepareViews),
            look(Some(2)).after(Set::PrepareViews).before(Set::Queue),
            look(Some(3)).after(Set::Prepare).before(Set::Render),
            look(Some(5)).after(Set::Render).before(Set::Cleanup),
            look(Some(6)).after(Set::PostCleanup),
        ),
    );
}

/// What may make a picture long.
#[derive(SystemParam)]
struct News<'w, 's> {
    scene: Res<'w, State<Scene>>,
    exercise: Res<'w, State<Exercise>>,
    sharp: Res<'w, Sharp>,
    shaders: Res<'w, Shaders>,
    insets: Res<'w, Insets>,
    ready: Option<Res<'w, Ready>>,
    lifted: Option<Res<'w, Lifted>>,
    images: MessageReader<'w, 's, AssetEvent<Image>>,
    sheets: Res<'w, Assets<Image>>,
    meshes: MessageReader<'w, 's, AssetEvent<Mesh>>,
    paints: MessageReader<'w, 's, AssetEvent<Paint>>,
    sounds: Query<'w, 's, (), Added<Playing>>,
    places: Query<'w, 's, (), Added<Transform>>,
    nodes: Query<'w, 's, (), Added<Node>>,
    texts: Query<'w, 's, (), Changed<Text>>,
    stirs: Stirs<'w, 's>,
}

#[derive(SystemParam)]
struct Stirs<'w, 's> {
    places: Query<'w, 's, (), Changed<GlobalTransform>>,
    nodes: Query<'w, 's, (), Changed<Node>>,
    laid: Query<'w, 's, (), Changed<ComputedNode>>,
    letters: Query<'w, 's, (), Changed<TextLayoutInfo>>,
    shifts: Query<'w, 's, (), Changed<UiTransform>>,
    grounds: Query<'w, 's, (), Changed<BackgroundColor>>,
    seen: Query<'w, 's, (), Changed<Visibility>>,
}

/// Which came and which changed.
fn events<A: Asset>(all: &mut MessageReader<AssetEvent<A>>) -> [HashSet<AssetId<A>>; 2] {
    let mut ids = [HashSet::new(), HashSet::new()];
    for e in all.read() {
        // A texture of letters changes with every letter, but goes to the card once.
        _ = match e {
            AssetEvent::Added { id } => ids[0].insert(*id),
            AssetEvent::Modified { id } => ids[1].insert(*id),
            _ => false,
        };
    }
    ids
}

fn news(watch: Res<Watch>, mut new: News, mut before: Local<Option<(Scene, Exercise, f32, (usize, usize))>>) {
    let mut out = Vec::new();
    let now = (*new.scene.get(), *new.exercise.get(), new.sharp.share, new.shaders.now());
    if let Some(old) = before.replace(now) {
        if (old.0, old.1) != (now.0, now.1) {
            out.push(format!("{:?} {:?}", now.0, now.1));
        }
        if old.2 != now.2 {
            out.push(format!("share of pixels {:.2} to {:.2}", old.2, now.2));
        }
        if old.3 != now.3 {
            out.push(format!("shaders {} of {}", now.3.0 - now.3.1, now.3.0));
        }
    }
    if new.ready.as_ref().is_some_and(|r| r.is_added()) {
        out.push("the mist lifts".into());
    }
    if new.lifted.as_ref().is_some_and(|r| r.is_added()) {
        out.push("the mist is gone".into());
    }
    if new.insets.is_changed() {
        out.push("free of holes and bars".into());
    }
    let images = events(&mut new.images);
    let mut sizes: BTreeMap<String, usize> = default();
    for image in images[0].iter().chain(images[1].difference(&images[0])).filter_map(|id| new.sheets.get(*id)) {
        *sizes
            .entry(format!("{}x{} {:?}", image.width(), image.height(), image.texture_descriptor.format))
            .or_default() += 1;
    }
    let changes = [
        ("pictures", images.map(|i| i.len())),
        ("shapes", events(&mut new.meshes).map(|i| i.len())),
        ("materials", events(&mut new.paints).map(|i| i.len())),
    ];
    let materials = changes[2].1[1];
    for (what, [came, changed]) in changes {
        if came > 0 {
            out.push(format!("{came} {what}"));
        }
        if changed > 0 {
            out.push(format!("{changed} {what} changed"));
        }
    }
    if !sizes.is_empty() {
        out.push(format!(
            "sizes {}",
            sizes.iter().map(|(size, n)| format!("{n} of {size}")).collect::<Vec<_>>().join(" and ")
        ));
    }
    let counts = [
        ("sounds begin", new.sounds.iter().count()),
        ("things", new.places.iter().count()),
        ("nodes", new.nodes.iter().count()),
        ("texts", new.texts.iter().count()),
    ];
    out.extend(counts.iter().filter(|c| c.1 > 0).map(|(what, n)| format!("{n} {what}")));
    let s = &new.stirs;
    let stirs = [
        materials,
        s.places.iter().count(),
        s.nodes.iter().count(),
        s.laid.iter().count(),
        new.texts.iter().count(),
        s.letters.iter().count(),
        s.shifts.iter().count(),
        s.grounds.iter().count(),
        s.seen.iter().count(),
    ];
    let mut b = watch.board();
    (b.now.news, b.now.stirs) = (out, stirs.map(|n| n as f32));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_picture_tells_its_parts() {
        let watch = Watch::new();
        watch.board().turn();
        for (n, game) in [3.0, 41.0, 4.0].into_iter().enumerate() {
            let mut b = watch.board();
            b.now.main[2] = game;
            (b.now.draw[2], b.now.files[1]) = (9.0, 6.0);
            b.now.drew[2] = Some([1.5, 0.5, 2.0, 7.0]);
            b.now.news = vec![format!("picture {n}")];
            b.turn();
        }
        let late = watch.late();
        assert_eq!(late.len(), 1);
        let text = late[0].1.tell();
        assert!(watch.late().is_empty(), "each is told once");
        assert!(text.contains("game 41.0") && text.contains("SCREEN 9.0") && text.contains("new: picture 1"), "{text}");
        assert!(text.contains("SCREEN: 1.5 of work, 0.5 in the system, 2 reads, 7 waits"), "{text}");
        let mean = watch.average();
        assert_eq!(
            (mean.main[2], mean.draw[2], mean.files[1]),
            (16.0, 9.0, 6.0),
            "the time before the first picture does not count"
        );
        assert_eq!(watch.average().main[2], 0.0, "it begins anew");
    }

    #[test]
    fn the_main_thread_is_measured_from_picture_to_picture() {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin);
        let watch = Watch::new();
        app.insert_resource(watch.clone());
        // Without the rest of the game only the order of the marks can be tried.
        let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
        order.insert_before(First, Mark(0));
        app.add_systems(Mark(0), |watch: Res<Watch>| watch.board().turn());
        app.add_systems(Update, || std::thread::sleep(std::time::Duration::from_millis(40)));
        (0..3).for_each(|_| app.update());
        let late = watch.late();
        assert!(late.len() == 2 && late[1].0 > late[0].0 && late[0].1.whole() >= 40.0);
    }
}
