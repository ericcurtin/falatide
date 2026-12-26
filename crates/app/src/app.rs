// SPDX-License-Identifier: Apache-2.0
use crate::options::{Options, Theme};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dioxus::desktop as shell;
#[cfg(any(target_os = "android", target_os = "ios"))]
use dioxus::mobile as shell;
use dioxus::prelude::*;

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
    let theme = match options.theme {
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
    }
    LaunchBuilder::new().with_cfg(config).with_context(options).launch(Root);
}

#[component]
fn Root() -> Element {
    rsx! {
        main { h1 { "Falatide" } }
    }
}
