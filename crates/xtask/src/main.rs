// SPDX-License-Identifier: Apache-2.0
//! Build helper. Run `cargo xtask help` for the commands.

mod android;
mod assets;
mod cast;
mod check;
mod fetch;
mod icon;
mod images;
mod licences;
#[cfg(target_os = "linux")]
mod linux;
mod package;
mod pitch;
mod resource;
mod small;
mod voice;

use std::{
    env,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

pub type Result<T = ()> = std::result::Result<T, String>;

const HELP: &str = "Usage: cargo xtask <command>

  check-binaries          Fail if git tracks, or would add, a binary file or an image
  icons [DIR]             Draw the app icon as PNG, ICO and ICNS (default dist/icons)
  licences TRIPLE [FILE]  Write the licence texts of every crate in the program for TRIPLE
  package TARGET          Build a release package in dist for one target:
                            linux, windows, macos, android, ios, ios-sim
                            windows-setup makes one setup from the programs
                            for both processors in dist
                            android-emulator is for a computer's processor
  assets fetch            Download what assets.toml names into assets
  assets pack DIR NUMBER  Pack DIR for the release assets-NUMBER into dist
  voices list             Print every spoken text: id, language, text, speaker
  voices pack DIR         Pack DIR/LANG/ID.opus and ID.slow.opus into generated
  voices publish NUMBER   Make the files of the release assets-NUMBER from generated, and name them in
                          content/voices.toml
  voices check DIR        Measure the finished packs in DIR: does each clip fit its speaker?
  voices fetch            Download the voice packs named in content/voices.toml";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["check-binaries"] => check::run(),
        ["icons"] => images::write_all(Path::new("dist/icons")),
        ["icons", dir] => images::write_all(Path::new(dir)),
        ["licences", triple] => licences::text(triple).map(|t| println!("{t}")),
        ["licences", triple, file] => licences::text(triple).and_then(|t| write(Path::new(file), t.as_bytes())),
        ["package", target] => package::run(target),
        ["assets", "fetch"] => assets::fetch(),
        ["assets", "pack", dir, number] => assets::pack(Path::new(dir), number),
        ["voices", "list"] => voice::list(),
        ["voices", "pack", dir] => voice::pack(Path::new(dir)),
        ["voices", "publish", number] => voice::publish(number),
        ["voices", "check", dir] => voice::check(Path::new(dir)),
        ["voices", "fetch"] => voice::fetch(),
        [] | ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(format!("unknown command: {}\n\n{HELP}", args.join(" "))),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap().to_path_buf()
}

pub fn target_dir() -> PathBuf {
    env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from)
}

pub fn dist() -> PathBuf {
    root().join("dist")
}

/// Runs a command and shows it, so secrets must not be among the arguments.
pub fn run(command: &mut Command) -> Result {
    eprintln!("+ {command:?}");
    match command.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("{:?} ended with {s}", command.get_program())),
        Err(e) => Err(format!("{:?} did not start: {e}", command.get_program())),
    }
}

pub fn output(command: &mut Command) -> Result<String> {
    let out = command.output().map_err(|e| format!("{:?} did not start: {e}", command.get_program()))?;
    if !out.status.success() {
        return Err(format!("{:?} failed: {}", command.get_program(), String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn write(path: &Path, bytes: &[u8]) -> Result {
    if let Some(dir) = path.parent() {
        make_dir(dir)?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn copy(from: &Path, to: &Path) -> Result {
    if let Some(dir) = to.parent() {
        make_dir(dir)?;
    }
    std::fs::copy(from, to).map(drop).map_err(|e| format!("{} to {}: {e}", from.display(), to.display()))
}

pub fn make_dir(dir: &Path) -> Result {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))
}

/// An empty folder at `dir`.
pub fn fresh(dir: &Path) -> Result {
    if dir.exists() {
        std::fs::remove_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    make_dir(dir)
}
