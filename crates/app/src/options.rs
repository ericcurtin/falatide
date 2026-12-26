// SPDX-License-Identifier: Apache-2.0
use falatide_core::Lang;
use std::path::PathBuf;

pub const HELP: &str = "Falatide: a seaside game that teaches languages

Usage: falatide [options]

  --sample N         Start with the first N places restored. Nothing is saved.
  --screen NAME      Open on town, practise, album, me, tide or exam.
  --play N.S         Open stage S (1 to 8) of place N.
  --auto             Play by itself, for demos.
  --from KEY         The language spoken: en, pt, br or es.
  --to KEY           The language learned.
  --theme NAME       Use light or dark for this run.
  --size WxH         Window size, such as 1440x900, or full.
  --data-dir PATH    Keep saves in this folder.
  --version          Print the version.
  --help             Print this help.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Options {
    /// Places restored in made-up progress.
    pub sample: Option<usize>,
    pub screen: Option<String>,
    /// Place and stage, counted from 0.
    pub play: Option<(usize, usize)>,
    pub auto: bool,
    pub from: Option<Lang>,
    pub to: Option<Lang>,
    pub theme: Option<Theme>,
    pub size: Option<(f64, f64)>,
    pub full: bool,
    pub data_dir: Option<PathBuf>,
    pub help: bool,
    pub version: bool,
}

impl Options {
    #[cfg(not(target_os = "android"))]
    pub fn from_env() -> Options {
        Options::parse(std::env::args().skip(1))
    }

    /// Reading arguments is not safe on Android: the loader calls `main` without setting them.
    /// A debug property carries them instead.
    #[cfg(target_os = "android")]
    pub fn from_env() -> Options {
        use std::ffi::{c_char, c_int, CStr};
        extern "C" {
            fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
        }
        let mut value: [c_char; 92] = [0; 92];
        // SAFETY: a value has at most 92 bytes (PROP_VALUE_MAX), its closing zero included.
        let text = unsafe {
            __system_property_get(c"debug.falatide.args".as_ptr(), value.as_mut_ptr());
            CStr::from_ptr(value.as_ptr())
        };
        Options::parse(text.to_string_lossy().split_whitespace().map(str::to_string))
    }

    pub fn parse(mut args: impl Iterator<Item = String>) -> Options {
        let mut options = Options::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--sample" => options.sample = args.next().and_then(|n| n.parse().ok()),
                "--auto" => options.auto = true,
                "--screen" => options.screen = args.next(),
                "--play" => {
                    options.play = args.next().and_then(|s| {
                        let (stop, stage) = s.split_once('.')?;
                        let count = |n: &str| n.parse::<usize>().ok()?.checked_sub(1);
                        Some((count(stop)?, count(stage)?))
                    })
                }
                "--from" => options.from = args.next().and_then(|k| Lang::from_key(&k)),
                "--to" => options.to = args.next().and_then(|k| Lang::from_key(&k)),
                "--theme" => {
                    options.theme = match args.next().as_deref() {
                        Some("light") => Some(Theme::Light),
                        Some("dark") => Some(Theme::Dark),
                        _ => None,
                    }
                }
                "--size" => match args.next().as_deref() {
                    Some("full") => options.full = true,
                    size => {
                        options.size = size.and_then(|s| {
                            let (w, h) = s.split_once('x')?;
                            Some((w.parse().ok()?, h.parse().ok()?))
                        })
                    }
                },
                "--data-dir" => options.data_dir = args.next().map(PathBuf::from),
                "--help" | "-h" => options.help = true,
                "--version" | "-V" => options.version = true,
                _ => {}
            }
        }
        options
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_arguments() {
        let text = "--size 393x895 --theme dark --unknown --data-dir saves --play 3.8 --to es";
        let o = Options::parse(text.split(' ').map(str::to_string));
        assert_eq!((o.size, o.theme), (Some((393.0, 895.0)), Some(Theme::Dark)));
        assert_eq!((o.play, o.to, o.sample), (Some((2, 7)), Some(Lang::Es), None));
        assert_eq!(o.data_dir, Some(PathBuf::from("saves")));
    }
}
