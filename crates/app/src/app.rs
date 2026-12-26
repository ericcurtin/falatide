// SPDX-License-Identifier: Apache-2.0
use crate::{
    art::icons::{Glyph, Icon},
    options::{Options, Theme},
    screens::{album::Album, done::Finished, first::First, me::Me, play::Playing, practise::Practise, town::Town},
    sound,
    state::{App, Screen},
    text::tr,
};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dioxus::desktop as shell;
#[cfg(any(target_os = "android", target_os = "ios"))]
use dioxus::mobile as shell;
use dioxus::prelude::*;
use falatide_core::{progress::Look, store::Store};

const CSS: &str = include_str!("../assets/app.css");
const INDEX: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<title>Falatide</title>
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover, interactive-widget=resizes-content">
<meta name="color-scheme" content="light dark">
</head>
<body><div id="main"></div></body>
</html>"#;

pub fn launch(options: Options) {
    let mut index = INDEX.replace("</head>", &format!("<style>{CSS}</style></head>"));
    #[allow(unused_mut)]
    let mut config = shell::Config::new();
    // Same colours as --bg in the stylesheet, so the first frame does not flash.
    let saved = || {
        let dir = options.data_dir.clone().unwrap_or_else(crate::files::data_dir);
        match Store::at(dir).load().settings.look {
            Look::System => None,
            Look::Light => Some(Theme::Light),
            Look::Dark => Some(Theme::Dark),
        }
    };
    let theme = match options.theme.or_else(saved) {
        Some(Theme::Light) => Some(("light", (0xFB, 0xF4, 0xE6, 0xFF))),
        Some(Theme::Dark) => Some(("dark", (0x0D, 0x14, 0x30, 0xFF))),
        None => None,
    };
    if let Some((name, colour)) = theme {
        index = index.replace("<html", &format!("<html data-theme=\"{name}\""));
        config = config.with_background_color(colour);
    }
    config = config.with_custom_index(index);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let (w, h) = options.size.unwrap_or((1180.0, 820.0));
        config = config.with_menu(None).with_window(
            shell::WindowBuilder::new()
                .with_title("Falatide")
                .with_maximized(options.full)
                .with_inner_size(shell::LogicalSize::new(w, h))
                .with_min_inner_size(shell::LogicalSize::new(320.0, 480.0)),
        );
        #[cfg(any(windows, target_os = "linux"))]
        {
            let dir = options.data_dir.clone().unwrap_or_else(crate::files::data_dir).join("webview");
            config = config.with_data_directory(dir);
        }
        if let Some((w, h, rgba)) = icon() {
            if let Ok(icon) = shell::tao::window::Icon::from_rgba(rgba, w, h) {
                config = config.with_icon(icon);
            }
        }
    }
    LaunchBuilder::new().with_cfg(config).with_context(options).launch(Root);
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn icon() -> Option<(u32, u32, Vec<u8>)> {
    let data = include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba"));
    let side = ((data.len() / 4) as f64).sqrt() as u32;
    (side > 0).then(|| (side, side, data.to_vec()))
}

/// Number keys press the numbered choice, and Enter the main button, wherever the focus is.
const KEYS: &str = r#"
document.addEventListener('keydown', (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey || e.repeat) return;
  const typing = e.target.tagName === 'INPUT' && !e.target.readOnly;
  const press = (what) => { const all = document.querySelectorAll(what); const last = all[all.length - 1]; if (last) { e.preventDefault(); last.click(); } };
  if (e.key === 'Escape') dioxus.send('back');
  else if (!typing && /^[1-9]$/.test(e.key)) press(`[data-key="${e.key}"]:not(:disabled)`);
  else if (!typing && e.key === 'Enter' && e.target.tagName !== 'BUTTON') press('[data-enter]:not(:disabled)');
});
window.away = false;
window.addEventListener('popstate', () => { if (window.away) { window.away = false; dioxus.send('back'); } });
await new Promise(() => {});
"#;

#[component]
fn Root() -> Element {
    let options = use_context::<Options>();
    let mut app = use_context_provider(|| App::create(&options));
    sound::use_sound();
    let auto = options.auto;
    use_future(move || async move {
        if auto {
            crate::auto::play(app).await;
        }
    });
    use_future(move || async move {
        let mut events = document::eval(KEYS);
        while events.recv::<String>().await.is_ok() {
            app.back();
            mark(app);
        }
    });
    use_effect(move || {
        let look = match app.look() {
            Look::System => "",
            Look::Light => "light",
            Look::Dark => "dark",
        };
        document::eval(&format!("document.documentElement.dataset.theme = '{look}';"));
    });
    use_effect(move || {
        let _ = (app.screen.read(), app.leaving.read());
        mark(app);
    });
    let screen = *app.screen.read();
    let tabs = Screen::TABS.iter().any(|(s, _)| *s == screen);
    rsx! {
        div { class: if tabs { "shell with-tabs" } else { "shell" }, lang: app.save.read().settings.from.tag(),
            if *app.save_failed.read() { p { class: "alert", role: "alert", {tr("save.failed")} } }
            main { class: "page",
                match screen {
                    Screen::First => rsx! { First {} },
                    Screen::Town => rsx! { Town {} },
                    Screen::Practise => rsx! { Practise {} },
                    Screen::Album => rsx! { Album {} },
                    Screen::Me => rsx! { Me {} },
                    Screen::Play => rsx! { Playing {} },
                    Screen::Done => rsx! { Finished {} },
                }
            }
            if tabs {
                nav { class: "tabs", "aria-label": "Falatide",
                    p { class: "brand", "aria-hidden": "true", "Falatide" }
                    for (tab, key) in Screen::TABS {
                        button {
                            key: "{key}", class: "tab", "aria-current": (tab == screen).then_some("page"),
                            onclick: move |_| app.go(tab),
                            Glyph { icon: match tab { Screen::Practise => Icon::Practise, Screen::Album => Icon::Album, Screen::Me => Icon::Me, _ => Icon::Town } }
                            span { {tr(key)} }
                        }
                    }
                }
            }
        }
    }
}

/// The system Back button walks the page history, so one entry stands for "away from the town".
fn mark(app: App) {
    let away = !matches!(*app.screen.peek(), Screen::Town | Screen::First);
    document::eval(&format!(
        "if ({away} && !window.away) {{ window.away = true; history.pushState(null, ''); }}
         else if (!{away} && window.away) {{ window.away = false; history.back(); }}"
    ));
}
