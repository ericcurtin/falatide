// SPDX-License-Identifier: Apache-2.0
//! Packs the course text files into one compact block, so the app starts without parsing them.

#[allow(dead_code)]
#[path = "src/course.rs"]
mod course;
#[path = "src/cut.rs"]
mod cut;
#[allow(dead_code)]
#[path = "src/lang.rs"]
mod lang;
use lang::Lang;

use serde::de::DeserializeOwned;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

fn read<T: DeserializeOwned>(path: &Path) -> T {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn main() {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    println!("cargo:rerun-if-changed={}", content.display());
    println!("cargo:rerun-if-changed=src/course.rs");
    println!("cargo:rerun-if-changed=src/lang.rs");
    println!("cargo:rerun-if-changed=src/cut.rs");
    let level = content.join("a1");
    let mut files: Vec<PathBuf> = fs::read_dir(level.join("units")).unwrap().map(|e| e.unwrap().path()).collect();
    files.retain(|p| p.extension().is_some_and(|e| e == "toml"));
    files.sort();
    let units = files.iter().map(|p| read(p)).collect();
    let mut tips = Vec::new();
    for to in Lang::ALL {
        let path = level.join("tips").join(format!("{}.toml", to.key()));
        if path.is_file() {
            tips.extend(read::<course::TipFile>(&path).tips.into_iter().map(|tip| (to, tip)));
        }
    }
    let can_do = read::<course::CanDoFile>(&level.join("can-do.toml")).can_do;
    let course = course::Course { units, tips, can_do };
    let early = early(&course);
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("a1.bin"), postcard::to_stdvec(&course).unwrap()).unwrap();
    let interface: course::Interface = read(&content.join("interface.toml"));
    fs::write(out.join("interface.bin"), postcard::to_stdvec(&interface).unwrap()).unwrap();
    fs::write(out.join("voices.rs"), voices(&content.join("../generated"), &early, &out)).unwrap();
}

/// How many units of the other languages phones get.
const EARLY: usize = 3;

/// The ids of the words of the first units. Sentences carry the number of their unit in the id.
fn early(course: &course::Course) -> HashSet<String> {
    course.units.iter().take(EARLY).flat_map(|u| &u.words).map(|w| w.id.clone()).collect()
}

fn is_early(id: &str, early: &HashSet<String>) -> bool {
    let unit = id.strip_prefix('u').and_then(|r| r.split_once('-')).and_then(|(n, _)| n.parse::<usize>().ok());
    unit.map_or_else(|| early.contains(id), |n| n <= EARLY)
}

/// A function that gives each language's voice pack, for those that are there.
fn voices(dir: &Path, early: &HashSet<String>, out: &Path) -> String {
    // Cargo runs this script every time while a watched path is missing.
    let _ = fs::create_dir_all(dir);
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut code = String::from("fn embedded(lang: Lang) -> Option<&'static [u8]> {\n    match lang {\n");
    for lang in Lang::ALL {
        let path = dir.join(format!("voices-a1-{}.bin", lang.key()));
        let pack = match path.canonicalize() {
            Ok(mut path) => {
                println!("cargo:rerun-if-changed={}", path.display());
                // Packages for phones have to stay small, and European Portuguese comes first.
                let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
                if matches!(os.as_str(), "android" | "ios") && lang != Lang::Pt {
                    let pack = fs::read(&path).unwrap();
                    path = out.join(format!("voices-{}.bin", lang.key()));
                    fs::write(&path, cut::cut(&pack, |id| is_early(id, early)).expect("a damaged voice pack")).unwrap();
                }
                format!("Some(include_bytes!({path:?}))")
            }
            Err(_) => "None".into(),
        };
        code += &format!("        Lang::{lang:?} => {pack},\n");
    }
    code + "    }\n}\n"
}
