// SPDX-License-Identifier: Apache-2.0
//! The asset bundle: models, pictures and fonts, published as archives of a release and listed in
//! `assets.toml`. A new archive may replace files of the ones before it, so old commits still build.

use crate::{dist, fetch, fresh, output, read, root, run, target_dir, write, Result};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(default)]
    archive: Vec<Archive>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive {
    url: String,
    sha256: String,
}

/// Names the archives that `assets` was made from.
const STAMP: &str = "archives.txt";

fn fetched() -> PathBuf {
    root().join("assets")
}

/// A folder of new models to package before they are published. The game reads this variable too.
fn own() -> Option<PathBuf> {
    std::env::var_os("FALATIDE_ASSETS").filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Where the files of `shipped` are.
pub fn folder() -> PathBuf {
    own().unwrap_or_else(fetched)
}

fn table() -> Result<Vec<Archive>> {
    let path = root().join("assets.toml");
    let table: Table = toml::from_str(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(table.archive)
}

pub fn fetch() -> Result {
    let archives = table()?;
    if archives.is_empty() {
        println!("assets.toml names no archives, so the program will be built without assets");
        return Ok(());
    }
    let stamp: String = archives.iter().map(|a| format!("{}\n", a.sha256.to_lowercase())).collect();
    if fs::read_to_string(fetched().join(STAMP)).is_ok_and(|s| s == stamp) {
        println!("assets: already here");
        return Ok(());
    }
    // The old folder stays until the new one is complete.
    let new = root().join("assets.new");
    fresh(&new)?;
    for archive in &archives {
        let file = target_dir().join("archives").join(format!("{}.tar.gz", archive.sha256.to_lowercase()));
        fetch::file(&archive.url, &archive.sha256, &file)?;
        unpack(&file, &new)?;
    }
    write(&new.join(STAMP), stamp.as_bytes())?;
    if fetched().exists() {
        fs::remove_dir_all(fetched()).map_err(|e| e.to_string())?;
    }
    fs::rename(&new, fetched()).map_err(|e| format!("assets: {e}"))?;
    println!("assets: {} files", files(&fetched())?.len());
    Ok(())
}

/// Refuses names that would land outside the folder.
fn unpack(archive: &Path, to: &Path) -> Result {
    // On Windows a tar that comes with git may be first in the path, and it takes C: for a host.
    let tar = match std::env::var_os("SystemRoot") {
        Some(dir) if cfg!(windows) => Path::new(&dir).join("System32").join("tar.exe"),
        _ => "tar".into(),
    };
    let names = output(Command::new(&tar).arg("-tzf").arg(archive))?;
    if let Some(bad) = names.lines().find(|n| !safe(n)) {
        return Err(format!("{}: {bad} is not a name for an asset", archive.display()));
    }
    run(Command::new(&tar).arg("-xzf").arg(archive).arg("-C").arg(to))
}

fn safe(name: &str) -> bool {
    let name = name.strip_prefix("./").unwrap_or(name);
    !name.starts_with('/') && !name.contains(['\\', ':']) && name.split('/').all(|part| part != "..")
}

/// Packs a folder for a release. The same files always give the same archive.
pub fn pack(from: &Path, number: &str) -> Result {
    let list = files(from)?;
    if list.is_empty() {
        return Err(format!("{} has no files", from.display()));
    }
    let name = format!("falatide-assets-{number}.tar.gz");
    let out = dist().join(&name);
    let tar = out.with_extension("");
    crate::make_dir(&dist())?;
    let names = target_dir().join("assets.list");
    write(&names, (list.join("\n") + "\n").as_bytes())?;
    run(Command::new("tar")
        .args(["--format=ustar", "--owner=0", "--group=0", "--numeric-owner", "--mtime=@0", "--mode=644", "-cf"])
        .arg(&tar)
        .arg("-C")
        .arg(from)
        .arg("-T")
        .arg(&names))?;
    run(Command::new("gzip").args(["-9", "-n", "-f"]).arg(&tar))?;
    let sha256 = fetch::sum(&out).ok_or("no archive")?;
    println!(
        "{}: {} files\n\nUpload it to the release assets-{number} and add this to assets.toml:\n
[[archive]]
url = \"https://github.com/ericcurtin/falatide/releases/download/assets-{number}/{name}\"
sha256 = \"{sha256}\"",
        out.display(),
        list.len()
    );
    Ok(())
}

/// Every file below a folder except the stamp, as sorted names with `/`.
pub fn files(dir: &Path) -> Result<Vec<String>> {
    fn walk(dir: &Path, base: &str, out: &mut Vec<String>) -> Result {
        for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = format!("{base}{}", entry.file_name().to_string_lossy());
            if entry.path().is_dir() {
                walk(&entry.path(), &format!("{name}/"), out)?;
            } else if name != STAMP {
                out.push(name);
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, "", &mut out)?;
    out.sort();
    Ok(out)
}

/// Sounds that the game does without, so that nobody would notice at once when they are missing.
const SOUNDS: [&str; 7] = ["fountain", "gramophone", "school-bell", "till", "tile", "tower-bell", "tram-bell"];
/// Without them the wall of the badges would be empty.
const BADGES: [&str; 11] = ["a1", "a2", "b1", "b2", "c1", "c2", "frames", "knot-br", "knot-pt", "lines", "small"];

/// What was won, as it is set into the quay.
const QUAY: &str = "signs/quay-tiles.png";

/// Refuses a package without one of these sounds or badges, or in which a place has a light map but no signs of its pieces.
fn whole(names: Vec<String>) -> Result<Vec<String>> {
    let places = names.iter().filter_map(|n| n.strip_prefix("models/")?.strip_suffix("-light.png"));
    let signs = places.map(|p| format!("signs/{p}.png"));
    let sounds = SOUNDS.map(|s| format!("sound/{s}.ogg"));
    let badges = BADGES.map(|b| format!("signs/badge-{b}.png"));
    match signs.chain(sounds).chain(badges).chain([QUAY.into()]).find(|s| !names.contains(s)) {
        Some(missing) => Err(format!("the package would have no {missing}")),
        None => Ok(names),
    }
}

/// The files to put in a package: none when the table is empty, an error when some are missing.
pub fn shipped() -> Result<Vec<String>> {
    if let Some(dir) = own() {
        // Assets are in folders. The voices beside them are inside the program already.
        return whole(files(&dir)?.into_iter().filter(|f| f.contains('/')).collect());
    }
    if table()?.is_empty() {
        eprintln!("warning: assets.toml names no archives, so this package has no assets");
        return Ok(Vec::new());
    }
    if !folder().join(STAMP).is_file() {
        return Err("run `cargo xtask assets fetch` first".into());
    }
    whole(files(&folder())?)
}

/// Copies assets into a package.
pub fn copy(files: &[String], to: &Path) -> Result {
    files.iter().try_for_each(|f| crate::copy(&folder().join(f), &to.join(f)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_stay_inside() {
        for good in ["a.glb", "./town/a.glb", "town/", "a..b"] {
            assert!(safe(good), "{good}");
        }
        for bad in ["/a", "../a", "town/../../a", "C:/a", "a\\b"] {
            assert!(!safe(bad), "{bad}");
        }
    }

    #[test]
    fn a_package_has_the_signs_of_all_places_and_all_sounds() {
        let places = ["harbour", "cafe", "market", "house", "station", "school", "townhall", "island"];
        let maps = places.map(|p| format!("models/{p}-light.png"));
        let needed = [
            &places.map(|p| format!("signs/{p}.png"))[..],
            &SOUNDS.map(|s| format!("sound/{s}.ogg")),
            &BADGES.map(|b| format!("signs/badge-{b}.png")),
            &[QUAY.to_string()],
        ]
        .concat();
        let all = [&maps[..], &needed].concat();
        assert_eq!(whole(all.clone()).unwrap(), all);
        for missing in needed {
            let some = all.iter().filter(|n| **n != missing).cloned().collect();
            assert!(whole(some).unwrap_err().contains(&missing));
        }
    }

    #[test]
    #[cfg(unix)]
    fn an_archive_comes_out_again() {
        let dir = std::env::temp_dir().join(format!("falatide-xtask-{}", std::process::id()));
        fresh(&dir.join("in/town")).unwrap();
        write(&dir.join("in/town/a.glb"), b"model").unwrap();
        run(Command::new("tar").arg("-czf").arg(dir.join("a.tar.gz")).arg("-C").arg(dir.join("in")).arg(".")).unwrap();
        fresh(&dir.join("out")).unwrap();
        unpack(&dir.join("a.tar.gz"), &dir.join("out")).unwrap();
        assert_eq!(files(&dir.join("out")).unwrap(), ["town/a.glb"]);
        fs::remove_dir_all(dir).unwrap();
    }
}
