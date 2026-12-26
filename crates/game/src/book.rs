// SPDX-License-Identifier: Apache-2.0
//! The player's progress. It is written beside the game, so no frame waits for the disk.

use crate::args::Args;
use bevy::{prelude::*, tasks::IoTaskPool};
use falatide_core::{
    Direction, Lang,
    progress::{Now, Save, Settings},
    store::Store,
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[derive(Resource)]
pub struct Book {
    pub save: Save,
    store: Arc<Mutex<Store>>,
}

pub fn now() -> Now {
    let local = chrono::Local::now();
    Now::at(local.timestamp(), i64::from(local.offset().local_minus_utc()))
}

/// Changes the language spoken. The one learned always differs from it.
pub fn speaks(settings: &mut Settings, lang: Lang) {
    settings.from = lang;
    if settings.to == lang {
        settings.to = if lang == Lang::En { Lang::Pt } else { Lang::En };
    }
}

/// Where saves live.
pub fn folder() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        // An Android process is named after its package, which owns this folder.
        let name = std::fs::read("/proc/self/cmdline").unwrap_or_default();
        let name = String::from_utf8_lossy(&name);
        let package = name.split(['\0', ':']).next().unwrap_or_default();
        PathBuf::from("/data/data").join(package).join("files")
    }
    #[cfg(not(target_os = "android"))]
    {
        let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        let home = || var("HOME").unwrap_or_else(std::env::temp_dir);
        if cfg!(windows) {
            var("APPDATA").unwrap_or_else(std::env::temp_dir).join("Falatide")
        } else if cfg!(any(target_os = "macos", target_os = "ios")) {
            home().join("Library/Application Support/Falatide")
        } else {
            var("XDG_DATA_HOME").unwrap_or_else(|| home().join(".local/share")).join("falatide")
        }
    }
}

impl Book {
    /// Pictures and shows leave the player's progress alone.
    pub fn open(args: &Args) -> Book {
        let kept = !(args.auto || args.film.is_some() || !args.shots.is_empty() || args.life.is_some());
        let store = if kept { Store::at(folder()) } else { Store::memory() };
        let mut save = store.load();
        if let Some(from) = args.from {
            speaks(&mut save.settings, from);
        }
        if let Some(d) = args.to.and_then(|to| Direction::new(save.settings.from, to)) {
            save.settings.to = d.to();
        }
        Book { save, store: Arc::new(Mutex::new(store)) }
    }

    pub fn direction(&self) -> Direction {
        self.save.direction()
    }

    pub fn from(&self) -> Lang {
        self.direction().from()
    }

    pub fn to(&self) -> Lang {
        self.direction().to()
    }

    /// Writes a copy to the disk.
    pub fn keep(&mut self) {
        self.save.writes += 1;
        let (mut copy, store) = (self.save.clone(), self.store.clone());
        IoTaskPool::get()
            .spawn(async move {
                // The store counts this write itself.
                copy.writes -= 1;
                if let Ok(s) = store.lock()
                    && let Err(e) = s.save(&mut copy)
                {
                    error!("progress was not saved: {e}");
                }
            })
            .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_from_the_command_line_counts() {
        let open = |from, to| {
            let book = Book::open(&Args { auto: true, from, to, ..default() });
            (book.from(), book.to())
        };
        assert_eq!(open(None, None), (Lang::En, Lang::Pt));
        assert_eq!(open(Some(Lang::Pt), None), (Lang::Pt, Lang::En));
        assert_eq!(open(Some(Lang::Pt), Some(Lang::Br)), (Lang::Pt, Lang::Br));
        assert_eq!(open(Some(Lang::Es), None), (Lang::Es, Lang::Pt));
        assert_eq!(open(None, Some(Lang::En)), (Lang::En, Lang::Pt));
    }
}
