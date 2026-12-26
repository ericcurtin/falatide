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
    fs::write(out.join("voices.rs"), voices(&content, &early, &out)).unwrap();
}

/// How many units of the other languages phones get. With 0 they get none, and the game offers the download before the
/// first round. That is for when the published packs are complete.
const EARLY: usize = 3;

/// The ids of the words of the first units. Sentences carry the number of their unit in the id.
fn early(course: &course::Course) -> HashSet<String> {
    course.units.iter().take(EARLY).flat_map(|u| &u.words).map(|w| w.id.clone()).collect()
}

fn is_early(id: &str, early: &HashSet<String>) -> bool {
    let unit = id.strip_prefix('u').and_then(|r| r.split_once('-')).and_then(|(n, _)| n.parse::<usize>().ok());
    unit.map_or_else(|| early.contains(id), |n| n <= EARLY)
}

/// Where the whole pack of a language is published.
#[derive(Deserialize)]
struct Source {
    url: String,
    sha256: String,
    bytes: u64,
}

/// Functions that give each language's voice pack, for those that are there, and where the whole of a cut one is.
fn voices(content: &Path, early: &HashSet<String>, out: &Path) -> String {
    let dir = content.join("../generated");
    // Cargo runs this script every time while a watched path is missing.
    let _ = fs::create_dir_all(&dir);
    println!("cargo:rerun-if-changed={}", dir.display());
    let sources: BTreeMap<Lang, Source> = read(&content.join("voices.toml"));
    // Windows has one setup for two processors, and the voices are in it once, beside the programs.
    println!("cargo:rerun-if-env-changed=FALATIDE_VOICES");
    let apart = std::env::var("FALATIDE_VOICES").is_ok_and(|v| v == "apart");
    let mut packs = String::from("fn embedded(lang: Lang) -> Option<&'static [u8]> {\n    match lang {\n");
    let mut rest =
        format!("/// How many units of a cut pack are in the program.\npub const EARLY: usize = {EARLY};\n\n");
    rest += "/// Where the whole pack is, when the program has less.\n";
    rest += "fn published(lang: Lang) -> Option<Remote> {\n    match lang {\n";
    for lang in Lang::ALL {
        let path = dir.join(format!("voices-a1-{}.bin", lang.key()));
        let mut whole = false;
        let pack = match path.canonicalize() {
            Ok(_) if apart => "None".into(),
            Ok(mut path) => {
                println!("cargo:rerun-if-changed={}", path.display());
                // Packages for phones have to stay small, and European Portuguese comes first.
                let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
                whole = !matches!(os.as_str(), "android" | "ios") || lang == Lang::Pt;
                if !whole {
                    let pack = fs::read(&path).unwrap();
                    path = out.join(format!("voices-{}.bin", lang.key()));
                    fs::write(&path, cut::cut(&pack, |id| is_early(id, early)).expect("a damaged voice pack")).unwrap();
                }
                format!("Some(include_bytes!({path:?}))")
            }
            Err(_) => "None".into(),
        };
        packs += &format!("        Lang::{lang:?} => {pack},\n");
        let source = match sources.get(&lang) {
            Some(Source { url, sha256, bytes }) if !whole => {
                assert!(url.starts_with("https://"), "{url} is not safe");
                format!("Some(Remote {{ url: {url:?}, sha256: {sha256:?}, bytes: {bytes} }})")
            }
            _ => "None".into(),
        };
        rest += &format!("        Lang::{lang:?} => {source},\n");
    }
    packs + "    }\n}\n\n" + &rest + "    }\n}\n"
}
