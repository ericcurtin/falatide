// SPDX-License-Identifier: Apache-2.0
//! Falatide in 3D. The program itself is `main.rs`.

#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod args;
mod arrival;
mod band;
mod boards;
mod book;
mod camera;
mod cards;
mod catch;
mod causeway;
mod circle;
mod clock;
mod counter;
mod curtain;
mod download;
mod echo;
mod faults;
mod festival;
mod finale;
mod focus;
mod frame;
mod given;
mod glazed;
mod hands;
mod heat;
mod how;
mod insets;
mod keyboard;
mod labels;
#[cfg(test)]
mod laid;
mod leave;
mod letter;
mod letters;
mod line;
mod lookout;
mod manner;
mod moves;
mod music;
mod names;
mod odd;
mod onward;
mod paint;
mod parts;
mod passes;
mod person;
mod photo;
mod pictures;
mod pieces;
mod quay;
mod rings;
mod room;
mod sharp;
mod shows;
mod small;
mod sound;
mod stage;
mod start;
#[cfg(test)]
mod stays;
mod table;
mod take;
mod talk;
mod tally;
mod things;
mod threads;
mod touch;
mod ui;
mod unsaved;
mod verdict;
mod voice;
mod wall;
mod warm;
mod watch;
mod way;

use bevy::{
    anti_alias::AntiAliasPlugin,
    asset::io::AssetSourceId,
    gilrs::GilrsPlugin,
    gizmos_render::GizmoRenderPlugin,
    light::cluster::GlobalClusterSettings,
    log::{DEFAULT_FILTER, LogPlugin},
    pbr::PbrPlugin,
    post_process::PostProcessPlugin,
    prelude::*,
    render::{
        RenderApp, RenderPlugin, RenderStartup,
        batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport},
        init_gpu_resource,
        settings::{InstanceFlags, MemoryHints, RenderCreation, WgpuLimits, WgpuSettings},
    },
    time::TimeUpdateStrategy,
    window::{MonitorSelection, WindowMode, WindowResolution},
};

/// Android starts here, see `main.rs`.
#[cfg(target_os = "android")]
pub fn on_android(android: bevy::android::android_activity::AndroidApp) {
    if bevy::android::ANDROID_APP.set(android).is_ok() {
        leave::android::end_with_screen();
        run();
    }
    leave::android::end();
}

/// `FALATIDE_ASSETS`, then `assets` beside the program or here, then the folder where the models are made.
pub fn assets() -> String {
    if cfg!(target_os = "android") {
        return "assets".into();
    }
    let beside = |more: &str| std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(more)));
    let named = std::env::var_os("FALATIDE_ASSETS").map(std::path::PathBuf::from);
    let all = [named, beside("assets"), beside("../Resources/assets"), Some("assets".into()), Some("generated".into())];
    let found = all.into_iter().flatten().find(|p| p.join("models").is_dir()).and_then(|p| p.canonicalize().ok());
    found.map_or_else(|| "assets".into(), |p| p.to_string_lossy().into_owned())
}

/// Published builds get their number from outside, so that no commit has to change it.
pub const VERSION: &str = match option_env!("FALATIDE_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

pub fn run() -> AppExit {
    let args = args::Args::read();
    if (cfg!(target_os = "android") || args.phone) && !args.large_tables {
        // Before the engine makes the first. On a Redmi 13 that is 57 MB less, and no picture is later for it.
        offset_allocator::keep_small();
    }
    if args.help || args.version {
        return AppExit::Success;
    }
    start::begin(&args);
    let from = start::Look::now();
    falatide_core::voice::look_in(&std::path::Path::new(&assets()).join("voices"));
    let mut card = WgpuSettings::default();
    if !cfg!(windows) {
        // Only DirectX needs this, and it costs a pass.
        card.instance_flags.remove(InstanceFlags::VALIDATION_INDIRECT_CALL);
    }
    // The engine prepares about forty shaders for reflections, air and shade that this game never shows, and a slow
    // computer needs ten seconds for them. Without such textures it leaves them out.
    card.constrained_limits = Some(WgpuLimits { max_storage_textures_per_shader_stage: 0, ..WgpuLimits::unlimited() });
    if camera::PHONE {
        card.memory_hints = MemoryHints::Manual { suballocated_device_memory_block_size: 4 << 20..8 << 20 };
    }
    let (w, h) = args.size.unwrap_or(room::WANTED);
    let window = Window {
        title: "Falatide".into(),
        name: Some("io.github.ericcurtin.falatide".into()),
        resolution: match args.scale {
            Some(k) => WindowResolution::new(w, h).with_scale_factor_override(k),
            None => (w, h).into(),
        },
        mode: if camera::PHONE {
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        } else {
            WindowMode::Windowed
        },
        prefers_home_indicator_hidden: true,
        ..default()
    };
    let film = args.film.is_some();
    let phone = camera::PHONE || args.phone;
    stage::PLAIN.fetch_or(args.phone, std::sync::atomic::Ordering::Relaxed);
    let mut app = App::new();
    app.register_asset_source(AssetSourceId::Default, small::source(assets()));
    if film || args.long {
        // Time goes by pictures, however long they take. The check of the labels needs few of them.
        let step = if film { 1.0 / 30.0 } else { 1.0 / 6.0 };
        app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(step)));
    }
    app.set_error_handler(bevy::ecs::error::error)
        .insert_resource(book::Book::open(&args))
        .insert_resource(args)
        .insert_resource(ClearColor(Color::srgb(0.70, 0.71, 0.72)))
        .add_plugins(
            DefaultPlugins
                .build()
                .disable::<bevy::audio::AudioPlugin>()
                // Nobody here draws lines, plays with a pad or works a picture over, and all of that would look in every
                // picture whether there is something to do.
                .disable::<GizmoRenderPlugin>()
                .disable::<PostProcessPlugin>()
                .disable::<AntiAliasPlugin>()
                .disable::<GilrsPlugin>()
                .set(if phone { threads::few() } else { TaskPoolPlugin::default() })
                // On an iPhone the window library warns of every single picture, and nothing is wrong.
                .set(LogPlugin { filter: format!("{DEFAULT_FILTER}winit::platform_impl::ios=error"), ..default() })
                .set(WindowPlugin { primary_window: Some(window), ..default() })
                .set(PbrPlugin { use_gpu_instance_buffer_builder: false, ..default() })
                .set(RenderPlugin { render_creation: RenderCreation::Automatic(Box::new(card)), ..default() }),
        )
        .add_plugins((
            insets::InsetsPlugin,
            camera::CameraPlugin,
            paint::PaintPlugin,
            small::SmallPlugin,
            (stage::StagePlugin, start::StartPlugin),
            person::PersonPlugin,
            sound::SoundPlugin,
            voice::VoicePlugin,
            (music::MusicPlugin, rings::RingsPlugin),
            ui::UiPlugin,
            download::DownloadPlugin,
            clock::ClockPlugin,
            (tally::TallyPlugin, letters::LettersPlugin),
            warm::WarmPlugin,
            threads::ThreadsPlugin,
        ))
        .add_plugins((
            frame::FramePlugin,
            room::RoomPlugin,
            things::ThingsPlugin,
            curtain::CurtainPlugin,
            arrival::ArrivalPlugin,
            way::WayPlugin,
            festival::FestivalPlugin,
            (glazed::GlazedPlugin, quay::QuayPlugin),
            finale::FinalePlugin,
            how::HowPlugin,
            focus::FocusPlugin,
            verdict::VerdictPlugin,
            unsaved::UnsavedPlugin,
            catch::CatchPlugin,
        ))
        .add_plugins((
            touch::TouchPlugin,
            table::TablePlugin,
            take::TakePlugin,
            lookout::LookoutPlugin,
            counter::CounterPlugin,
            odd::OddPlugin,
            faults::FaultsPlugin,
            talk::TalkPlugin,
            photo::PhotoPlugin,
            causeway::CausewayPlugin,
            letter::LetterPlugin,
            echo::EchoPlugin,
            keyboard::KeyboardPlugin,
            hands::HandsPlugin,
            (wall::WallPlugin, parts::PartsPlugin),
        ));
    passes::few(&mut app);
    if std::env::var_os("FALATIDE_ASSETS").is_some_and(|f| !std::path::Path::new(&f).join("models").is_dir()) {
        warn!("no models in FALATIDE_ASSETS, so the assets are those in {}", assets());
    }
    // The processor sorts what to draw: there are so few things that the shaders for it cost more than they save.
    // `PbrPlugin` was told above, the rest of the engine is here.
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(
            RenderStartup,
            (|mut support: ResMut<GpuPreprocessingSupport>| support.max_supported_mode = GpuPreprocessingMode::None)
                .after(init_gpu_resource::<GpuPreprocessingSupport>),
        );
    }
    // No lamp in the game is a light of the engine.
    app.add_systems(PreStartup, |all: Option<ResMut<GlobalClusterSettings>>| {
        all.into_iter().for_each(|mut s| s.gpu_clustering = None);
    });
    app.add_systems(Last, (leave::write_before_rest, leave::sleep));
    #[cfg(not(target_os = "android"))]
    leave::at_once(&mut app);
    if phone {
        threads::one_after_the_other(&mut app);
    }
    start::note("making the game", &from);
    app.run()
}
