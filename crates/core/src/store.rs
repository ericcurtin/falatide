// SPDX-License-Identifier: Apache-2.0
//! The save file. Each write goes to a temporary file, is flushed, and then replaces the old one,
//! which is kept as a backup. A checksum in the first line shows whether a file is whole.

use crate::progress::{self, Save};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

const NAME: &str = "save.json";
const MAGIC: &str = "falatide 1";

/// Where the save lives. `None` keeps it in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store {
    dir: Option<PathBuf>,
}

impl Store {
    pub fn at(dir: impl Into<PathBuf>) -> Store {
        Store { dir: Some(dir.into()) }
    }

    pub fn memory() -> Store {
        Store { dir: None }
    }

    /// The newest whole save, or a fresh one.
    pub fn load(&self) -> Save {
        let Some(dir) = &self.dir else { return Save::default() };
        // Of two with the same number the last one here counts, and the backup is always the older one.
        [".bak", "", ".tmp"]
            .iter()
            .filter_map(|end| read(&dir.join(format!("{NAME}{end}"))))
            .max_by_key(|save| save.writes)
            .unwrap_or_default()
    }

    /// Writes are begun beside the game, and on a busy machine an older one may come after a newer one. It is left out, or two
    /// of them would push the newest off the disk.
    pub fn save(&self, save: &mut Save) -> io::Result<()> {
        save.writes += 1;
        let Some(dir) = &self.dir else { return Ok(()) };
        fs::create_dir_all(dir)?;
        let (path, tmp) = (dir.join(NAME), dir.join(format!("{NAME}.tmp")));
        let old = read(&path);
        if old.as_ref().is_some_and(|old| old.writes > save.writes) {
            return Ok(());
        }
        save.mark_exams();
        let body = serde_json::to_vec(save)?;
        let mut file = File::create(&tmp)?;
        writeln!(file, "{MAGIC} {:016x}", checksum(&body))?;
        file.write_all(&body)?;
        file.sync_all()?;
        drop(file);
        // Only a whole file may become the backup.
        if old.is_some() {
            fs::rename(&path, dir.join(format!("{NAME}.bak")))?;
        }
        fs::rename(&tmp, &path)?;
        #[cfg(unix)]
        File::open(dir)?.sync_all()?;
        Ok(())
    }

    pub fn erase(&self) -> io::Result<()> {
        let Some(dir) = &self.dir else { return Ok(()) };
        for end in ["", ".tmp", ".bak"] {
            match fs::remove_file(dir.join(format!("{NAME}{end}"))) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(())
    }
}

fn read(path: &Path) -> Option<Save> {
    let bytes = fs::read(path).ok()?;
    let end = bytes.iter().position(|b| *b == b'\n')?;
    let header = std::str::from_utf8(&bytes[..end]).ok()?;
    let sum = u64::from_str_radix(header.strip_prefix(MAGIC)?.trim(), 16).ok()?;
    let body = &bytes[end + 1..];
    (checksum(body) == sum).then(|| progress::read(body)).flatten()
}

/// FNV-1a. It guards against torn writes, not tampering.
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_xp(xp: u64) -> Save {
        Save { xp, ..Save::default() }
    }

    #[test]
    fn a_save_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("deep/er"));
        assert_eq!(store.load(), Save::default());
        let mut save = with_xp(40);
        store.save(&mut save).unwrap();
        assert_eq!(store.load(), save);
        store.erase().unwrap();
        assert_eq!(store.load(), Save::default());
    }

    #[test]
    fn a_crash_at_any_point_of_a_write_loses_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path());
        let mut save = with_xp(1);
        store.save(&mut save).unwrap();
        save.xp = 2;
        store.save(&mut save).unwrap();
        let main = dir.path().join("save.json");
        let whole = fs::read(&main).unwrap();
        let tmp = dir.path().join("save.json.tmp");
        // Torn while the temporary file is written.
        for cut in [0, 5, 20, whole.len() / 2, whole.len() - 1] {
            fs::write(&tmp, &whole[..cut]).unwrap();
            assert_eq!(store.load().xp, 2, "cut at {cut}");
        }
        // Stopped between the two renames.
        fs::remove_file(&main).unwrap();
        fs::write(&tmp, &whole).unwrap();
        assert_eq!(store.load().xp, 2);
        // The main file itself is damaged.
        fs::remove_file(&tmp).unwrap();
        fs::write(&main, &whole[..whole.len() / 2]).unwrap();
        assert_eq!(store.load().xp, 1);
        // Saving over a damaged file keeps the good backup until the new one is in place.
        let mut next = store.load();
        next.xp = 3;
        store.save(&mut next).unwrap();
        assert_eq!(store.load().xp, 3);
    }

    #[test]
    fn a_late_write_never_replaces_a_newer_one() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path());
        let (mut first, mut second) = (with_xp(1), with_xp(2));
        second.writes = 1;
        let mut last = with_xp(3);
        last.writes = 2;
        store.save(&mut last).unwrap();
        store.save(&mut second).unwrap();
        store.save(&mut first).unwrap();
        assert_eq!(store.load().xp, 3);
        // The same number again is a newer state: the end of a session does not count its write.
        let mut again = with_xp(4);
        again.writes = 2;
        store.save(&mut again).unwrap();
        assert_eq!(store.load().xp, 4);
    }
}
