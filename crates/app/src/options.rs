// SPDX-License-Identifier: Apache-2.0
use std::path::PathBuf;

pub const HELP: &str = "Falatide: a seaside game that teaches languages

Usage: falatide [options]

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
        let text = "--size 393x895 --theme dark --unknown --data-dir saves";
        let o = Options::parse(text.split(' ').map(str::to_string));
        assert_eq!((o.size, o.theme), (Some((393.0, 895.0)), Some(Theme::Dark)));
        assert_eq!(o.data_dir, Some(PathBuf::from("saves")));
    }
}
