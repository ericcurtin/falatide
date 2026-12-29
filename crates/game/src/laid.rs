// SPDX-License-Identifier: Apache-2.0
//! Lays pages out in tests, without a window and without the fonts, which only the finished game has.

use crate::{
    args::Args,
    book::Book,
    faults::Covers,
    frame::{Exercise, Give, Question, Running, Step},
    insets::Insets,
    names::tests as names,
    ui::{self, Fonts, Tap},
};
use bevy::{
    app::{HierarchyPropagatePlugin, PropagateSet, TaskPoolPlugin},
    camera::{ComputedCameraValues, RenderTargetInfo},
    ecs::schedule::ApplyDeferred,
    input::touch::{TouchInput, TouchPhase, touch_screen_input_system},
    prelude::*,
    text::{FontCx, FontSize, RemSize},
    ui::{
        AvailableSpace, ComputedUiRenderTargetInfo, ComputedUiTargetCamera, ContentSize, Measure, MeasureArgs,
        NodeMeasure, UiGlobalTransform, UiScale, sync_font_size_to_em_size, ui_layout_system, ui_surface::UiSurface,
        update::propagate_ui_target_cameras,
    },
    window::{PrimaryWindow, WindowEvent},
};
use falatide_core::{
    Direction,
    content::a1,
    path::stops,
    play::Answer,
    progress::Journey,
    rng::Rng,
    round::{Maker, Task},
};

const NONE: Insets = Insets::new([0.0; 4]);
/// Those of the names, and low phones: 360 x 640 points with and without bars, and 320 x 480.
pub const SCREENS: [(Vec2, Insets); 16] = {
    let mut all = [(Vec2::new(390.0, 585.0), NONE); 16];
    let mut i = 0;
    while i < names::SCREENS.len() {
        all[i] = names::SCREENS[i];
        i += 1;
    }
    // The bars of an old phone.
    all[14] = (Vec2::new(390.0, 693.0), Insets::new([0.0, 26.0, 0.0, 52.0]));
    all
};

/// Letters are about half as wide as they are high, and a line ends with a word.
struct Words(Vec<Vec<f32>>, f32);

impl Measure for Words {
    fn measure(&mut self, args: MeasureArgs<'_>) -> Vec2 {
        let gap = self.1 * 0.24;
        let most = args.known_width.unwrap_or(match args.available_width {
            AvailableSpace::Definite(x) => x,
            AvailableSpace::MinContent => 0.0,
            AvailableSpace::MaxContent => f32::MAX,
        });
        let (mut rows, mut wide) = (0, 0.0_f32);
        for line in &self.0 {
            let mut x = 0.0;
            rows += 1;
            for word in line {
                if x > 0.0 && x + gap + word > most + 0.5 {
                    (x, rows) = (0.0, rows + 1);
                }
                x += word + if x > 0.0 { gap } else { 0.0 };
                wide = wide.max(x);
            }
        }
        Vec2::new(args.known_width.unwrap_or(wide), args.known_height.unwrap_or(rows as f32 * self.1 * 1.2))
    }
}

fn words(
    mut all: Query<(&Text, &TextFont, Option<&Children>, &mut ContentSize), Or<(Changed<Text>, Changed<TextFont>)>>,
    parts: Query<&TextSpan>,
) {
    for (text, font, more, mut size) in &mut all {
        // Words of another colour are parts of their own.
        let more = more.into_iter().flatten().filter_map(|e| parts.get(*e).ok()).map(|t| t.0.as_str());
        let text: String = std::iter::once(text.0.as_str()).chain(more).collect();
        let FontSize::Px(high) = font.font_size else { continue };
        let word = |w: &str| w.chars().count() as f32 * high * 0.52;
        let lines = text.lines().map(|l| l.split(' ').map(word).collect()).collect();
        size.set(NodeMeasure::Custom(Box::new(Words(lines, high))));
    }
}

/// Everything has come to its place, for what comes is small at first.
fn come(mut all: Query<&mut UiTransform>) {
    all.iter_mut().for_each(|mut t| _ = t.set_if_neq(UiTransform::IDENTITY));
}

/// A game that only lays pages out, on a screen in units of the interface.
pub fn app(screen: Vec2, holes: Insets) -> App {
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        HierarchyPropagatePlugin::<ComputedUiTargetCamera>::new(PostUpdate),
        HierarchyPropagatePlugin::<ComputedUiRenderTargetInfo>::new(PostUpdate),
    ));
    app.init_resource::<UiScale>().init_resource::<UiSurface>().init_resource::<FontCx>().init_resource::<RemSize>();
    app.init_resource::<Time>().insert_resource(holes);
    app.insert_resource(Fonts { bold: default(), text: default() });
    ui::pages(&mut app);
    let all = (ApplyDeferred, come, words, propagate_ui_target_cameras, sync_font_size_to_em_size, ui_layout_system);
    app.add_systems(PostUpdate, all.chain());
    let after = |app: &mut App| {
        app.configure_sets(
            PostUpdate,
            (PropagateSet::<ComputedUiTargetCamera>::default(), PropagateSet::<ComputedUiRenderTargetInfo>::default())
                .after(propagate_ui_target_cameras)
                .before(ui_layout_system),
        );
    };
    after(&mut app);
    let size = screen.as_uvec2();
    let mut window = Window { resolution: size.into(), ..default() };
    window.resolution.set_scale_factor(1.0);
    app.world_mut().spawn((window, PrimaryWindow));
    let target_info = Some(RenderTargetInfo { physical_size: size, scale_factor: 1.0 });
    let computed = ComputedCameraValues { target_info, ..default() };
    app.world_mut().spawn((Camera2d, Camera { computed, ..default() }));
    app
}

/// What a node covers.
pub fn rect(app: &App, e: Entity) -> Rect {
    let world = app.world();
    let (at, size) = (world.get::<UiGlobalTransform>(e).unwrap(), world.get::<ComputedNode>(e).unwrap());
    Rect::from_center_size(at.translation, size.size())
}

/// Which buttons do not lie wholly on the screen, off holes and bars, and which lie on each other.
pub fn cut_off(app: &mut App, screen: Vec2, holes: Insets) -> Vec<String> {
    let buttons: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<Tap>>().iter(app.world()).collect();
    let free = holes.inside(screen, 0.0).inflate(0.5);
    let papers: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<Covers>>().iter(app.world()).collect();
    let papers = papers.into_iter().map(|e| rect(app, e)).filter(|r| r.size().min_element() > 1.0);
    let papers: Vec<Rect> = papers.filter(|r| !free.contains(r.min) || !free.contains(r.max)).collect();
    let all: Vec<Rect> = buttons.iter().map(|e| rect(app, *e)).filter(|r| r.size().min_element() > 1.0).collect();
    let mut out: Vec<String> = papers.into_iter().map(|r| format!("the paper {r:?} is cut off")).collect();
    if all.is_empty() {
        out.push("no button".into());
    }
    for (i, r) in all.iter().enumerate() {
        if !free.contains(r.min) || !free.contains(r.max) {
            out.push(format!("{r:?} is cut off"));
        }
        out.extend(
            all[..i].iter().filter(|o| r.intersect(**o).size().min_element() > 0.5).map(|o| format!("{r:?} on {o:?}")),
        );
    }
    out
}

/// Which words do not lie wholly on the screen, off holes and bars.
pub fn words_cut_off(app: &mut App, screen: Vec2, holes: Insets) -> Vec<String> {
    let all: Vec<(Entity, String)> =
        app.world_mut().query::<(Entity, &Text)>().iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
    let free = holes.inside(screen, 0.0).inflate(0.5);
    let cut = |r: &Rect| r.size().min_element() > 1.0 && !(free.contains(r.min) && free.contains(r.max));
    all.into_iter()
        .map(|(e, t)| (rect(app, e), t))
        .filter(|(r, _)| cut(r))
        .map(|(r, t)| format!("{t:?} at {r:?}"))
        .collect()
}

/// Takes away all pages.
pub fn clear(app: &mut App) {
    let roots: Vec<Entity> =
        app.world_mut().query_filtered::<Entity, (With<Node>, Without<ChildOf>)>().iter(app.world()).collect();
    roots.into_iter().for_each(|e| app.world_mut().entity_mut(e).despawn());
}

/// What was answered.
#[derive(Resource, Default)]
pub struct Given(pub Vec<Answer>);

/// Fingers reach the pages as they do in the game, and answers are written down.
pub fn with_fingers(app: &mut App) {
    app.init_resource::<Given>().init_resource::<Touches>().add_message::<TouchInput>().add_message::<WindowEvent>();
    app.init_resource::<ButtonInput<MouseButton>>().init_resource::<ButtonInput<KeyCode>>();
    app.add_systems(PreUpdate, (touch_screen_input_system, ui::touch).chain());
    app.add_observer(|on: On<Give>, mut given: ResMut<Given>| given.0.push(on.0.clone()));
}

/// A finger touches the screen there and leaves it. Returns what was answered by that.
pub fn finger(app: &mut App, position: Vec2) -> Vec<Answer> {
    let world = app.world_mut();
    let window = world.query_filtered::<Entity, With<PrimaryWindow>>().single(world).unwrap();
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        app.world_mut().write_message(TouchInput { phase, position, window, force: None, id: 1 });
        app.update();
    }
    std::mem::take(&mut app.world_mut().resource_mut::<Given>().0)
}

/// The tasks of the exam in this direction.
pub fn exam(direction: Direction) -> (Book, Vec<Task>) {
    let (from, to) = (Some(direction.from()), Some(direction.to()));
    let book = Book::open(&Args { auto: true, from, to, ..default() });
    let (blank, all) = (Journey::default(), stops(a1(), direction));
    let (now, rng) = (crate::book::now(), Rng::new(3));
    (book, Maker { course: a1(), stops: &all, direction, journey: &blank, now, rng }.exam().tasks)
}

/// A round in which this is asked and waits for its answer.
pub fn asks(task: &Task, exercise: Exercise) -> Running {
    let mut running = Running::default();
    (running.question, running.exercise) = (Some(Question::of(task.clone())), exercise);
    running.step = Step::Open;
    running
}
