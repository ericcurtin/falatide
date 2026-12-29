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

use serde::{de::DeserializeOwned, Deserialize};
use std::{
    collections::{BTreeMap, HashSet},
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
    let units: Vec<course::Unit> = files.iter().map(|p| read(p)).collect();
    let mut tips = Vec::new();
    for to in Lang::ALL {
        let path = level.join("tips").join(format!("{}.toml", to.key()));
        if path.is_file() {
            tips.extend(read::<course::TipFile>(&path).tips.into_iter().map(|tip| (to, tip)));
        }
    }
    let can_do = read::<course::CanDoFile>(&level.join("can-do.toml")).can_do;
    let exam = read::<course::ExamFile>(&level.join("exam.toml"));
    let exam = exam.with(&units).unwrap_or_else(|e| panic!("exam.toml: {e}"));
    let course = course::Course { units, tips, can_do, exam };
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("a1.bin"), postcard::to_stdvec(&course).unwrap()).unwrap();
    let places: BTreeMap<String, BTreeMap<String, course::Piece>> = read(&level.join("pieces.toml"));
    let pieces: BTreeMap<String, Vec<course::Piece>> =
        places.into_iter().map(|(place, all)| (place.clone(), in_order(&place, all))).collect();
    fs::write(out.join("pieces.bin"), postcard::to_stdvec(&pieces).unwrap()).unwrap();
    let interface: course::Interface = read(&content.join("interface.toml"));
    fs::write(out.join("interface.bin"), postcard::to_stdvec(&interface).unwrap()).unwrap();
    fs::write(out.join("voices.rs"), voices(&content, &course, &out)).unwrap();
}

/// The pieces of a place, which are numbered from 1.
fn in_order(place: &str, mut pieces: BTreeMap<String, course::Piece>) -> Vec<course::Piece> {
    let count = pieces.len();
    let number = |n: usize| pieces.remove(&n.to_string()).unwrap_or_else(|| panic!("pieces.toml: no [{place}.{n}]"));
    (1..=count).map(number).collect()
}

/// How many units phones have the voices of. Their packages have to stay small, and European Portuguese comes first:
/// 12 units, which is half of the course and four whole places, take 8.4 MB. The rest is a download, which the game
/// offers near the end of what is inside. With 0 it does so before the first round.
fn early(lang: Lang) -> usize {
    match lang {
        Lang::Pt => 12,
        Lang::En | Lang::Br | Lang::Es => 3,
    }
}

/// Where the whole pack of a language is published.
#[derive(Deserialize)]
struct Source {
    url: String,
    sha256: String,
    bytes: u64,
}

/// Functions that give each language's voice pack, for those that are there, and where the whole of a cut one is.
fn voices(content: &Path, course: &course::Course, out: &Path) -> String {
    let dir = content.join("../generated");
    // Cargo runs this script every time while a watched path is missing.
    let _ = fs::create_dir_all(&dir);
    println!("cargo:rerun-if-changed={}", dir.display());
    let sources: BTreeMap<Lang, Source> = read(&content.join("voices.toml"));
    // Windows has one setup for two processors, and the voices are in it once, beside the programs.
    println!("cargo:rerun-if-env-changed=FALATIDE_VOICES");
    let apart = std::env::var("FALATIDE_VOICES").is_ok_and(|v| v == "apart");
    let mut packs = String::from("fn embedded(lang: Lang) -> Option<&'static [u8]> {\n    match lang {\n");
    let mut inside = String::from("/// How many units have their voices in the program, when it has less than all.\n");
    inside += "fn units_inside(lang: Lang) -> Option<usize> {\n    match lang {\n";
    let mut rest = String::from("/// Where the whole pack is, when the program has less.\n");
    rest += "fn published(lang: Lang) -> Option<Remote> {\n    match lang {\n";
    for lang in Lang::ALL {
        let path = dir.join(format!("voices-a1-{}.bin", lang.key()));
        // How many units are in the program, or none when all are.
        let mut units = Some(0);
        let pack = match path.canonicalize() {
            Ok(_) if apart => "None".into(),
            Ok(mut path) => {
                println!("cargo:rerun-if-changed={}", path.display());
                let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
                let whole = !matches!(os.as_str(), "android" | "ios") || early(lang) >= course.units.len();
                units = (!whole).then(|| early(lang));
                if !whole {
                    let pack = fs::read(&path).unwrap();
                    let words = course.units.iter().take(early(lang)).flat_map(|u| &u.words).map(|w| w.id.as_str());
                    let words: HashSet<&str> = words.collect();
                    path = out.join(format!("voices-{}.bin", lang.key()));
                    fs::write(
                        &path,
                        cut::cut(&pack, |id| cut::is_early(id, early(lang), &words)).expect("a damaged voice pack"),
                    )
                    .unwrap();
                }
                format!("Some(include_bytes!({path:?}))")
            }
            Err(_) => "None".into(),
        };
        packs += &format!("        Lang::{lang:?} => {pack},\n");
        let source = match sources.get(&lang) {
            Some(Source { url, sha256, bytes }) if units.is_some() => {
                assert!(url.starts_with("https://"), "{url} is not safe");
                format!("Some(Remote {{ url: {url:?}, sha256: {sha256:?}, bytes: {bytes} }})")
            }
            _ => "None".into(),
        };
        rest += &format!("        Lang::{lang:?} => {source},\n");
        inside += &format!("        Lang::{lang:?} => {units:?},\n");
    }
    packs + "    }\n}\n\n" + &rest + "    }\n}\n\n" + &inside + "    }\n}\n"
}
