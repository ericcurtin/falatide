// SPDX-License-Identifier: Apache-2.0
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod art;
mod auto;
mod files;
mod games;
mod options;
mod screens;
mod sound;
mod state;
mod text;

fn main() {
    let options = options::Options::from_env();
    if options.help {
        println!("{}", options::HELP);
        return;
    }
    if options.version {
        println!("falatide {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    app::launch(options);
}
