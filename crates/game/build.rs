// SPDX-License-Identifier: Apache-2.0
//! Puts the habits of each place, from `tools/models/places/PLACE.toml`, into the program.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("../../tools/models/places");
    println!("cargo:rerun-if-changed=build.rs");
    // A folder that is not there would make every build start here again.
    if dir.is_dir() {
        println!("cargo:rerun-if-changed={}", dir.display());
    }
    let mut out = String::from("&[\n");
    let mut files: Vec<_> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files.iter().filter(|f| f.extension().is_some_and(|e| e == "toml")) {
        println!("cargo:rerun-if-changed={}", f.display());
        let text = fs::read_to_string(f).unwrap_or_default();
        let table: toml::Table = text.parse().unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        let place = f.file_stem().unwrap_or_default().to_string_lossy();
        parts(&mut out, &place, "", &toml::Value::Table(table));
    }
    out += "]\n";
    let to = Path::new(&env::var("OUT_DIR").unwrap_or_default()).join("habits.rs");
    fs::write(to, out).expect("the folder of the build can be written");
}

/// A part is a table with a number, the share at which it returns, or a word, the way it moves, or both.
fn parts(out: &mut String, place: &str, key: &str, value: &toml::Value) {
    match value {
        toml::Value::Array(all) => all.iter().for_each(|v| parts(out, place, key, v)),
        toml::Value::Table(t) => {
            let name = t.get("name").and_then(|v| v.as_str()).unwrap_or(key);
            let own = |(k, v): (&String, &toml::Value)| (k != "name").then(|| v.clone());
            let at = t.iter().filter_map(own).find_map(|v| v.as_float().or(v.as_integer().map(|i| i as f64)));
            let how = t.iter().filter_map(own).find_map(|v| v.as_str().map(String::from));
            if at.is_some() || how.is_some() {
                let at = at.map_or("None".into(), |a| format!("Some({a:?})"));
                let _ = writeln!(out, "    ({place:?}, {name:?}, {at}, {:?}),", how.unwrap_or_default());
            }
            t.iter().for_each(|(k, v)| parts(out, place, k, v));
        }
        _ => {}
    }
}
