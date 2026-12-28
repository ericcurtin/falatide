// SPDX-License-Identifier: Apache-2.0
//! Puts the habits and the pieces of each place, from `tools/models/places/PLACE.toml`, into the program.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("../../tools/models/places");
    println!("cargo:rerun-if-changed=build.rs");
    // Icon and version of a package for Windows, which the packaging writes.
    println!("cargo:rerun-if-env-changed=FALATIDE_RESOURCE");
    if let Some(file) = env::var("FALATIDE_RESOURCE").ok().filter(|f| !f.is_empty()) {
        println!("cargo:rerun-if-changed={file}");
        println!("cargo:rustc-link-arg-bins={file}");
    }
    // A folder that is not there would make every build start here again.
    if dir.is_dir() {
        println!("cargo:rerun-if-changed={}", dir.display());
    }
    let (mut out, mut pieces) = (String::from("&[\n"), String::from("&[\n"));
    let mut files: Vec<_> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files.iter().filter(|f| f.extension().is_some_and(|e| e == "toml")) {
        println!("cargo:rerun-if-changed={}", f.display());
        let text = fs::read_to_string(f).unwrap_or_default();
        let table: toml::Table = text.parse().unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        let place = f.file_stem().unwrap_or_default().to_string_lossy();
        if let Some(all) = table.get("piece").and_then(|p| p.as_table()) {
            let _ = writeln!(pieces, "({place:?}, &[");
            (1..=all.len()).for_each(|n| piece(&mut pieces, &all[&n.to_string()]));
            pieces += "]),\n";
        }
        parts(&mut out, &place, "", &toml::Value::Table(table));
    }
    out += "]\n";
    pieces += "]\n";
    let to = env::var("OUT_DIR").unwrap_or_default();
    for (name, text) in [("habits.rs", out), ("pieces.rs", pieces)] {
        fs::write(Path::new(&to).join(name), text).expect("the folder of the build can be written");
    }
}

fn number(v: &toml::Value) -> f64 {
    v.as_float().or(v.as_integer().map(|i| i as f64)).unwrap_or_default()
}

fn point(v: &toml::Value) -> String {
    let all: Vec<String> = v.as_array().into_iter().flatten().map(|n| format!("{:?}", number(n))).collect();
    format!("Vec3::new({})", all.join(", "))
}

/// One piece of a place, as it is written in the program.
fn piece(out: &mut String, p: &toml::Value) {
    let own = |k: &str, or: f64| p.get(k).map_or(or, number);
    let centre = p.get("centre").map_or("Vec3::ZERO".into(), point);
    let begins: Vec<&str> =
        p.get("begins").and_then(|b| b.as_array()).into_iter().flatten().flat_map(|n| n.as_str()).collect();
    let path: Vec<String> = p.get("path").and_then(|a| a.as_array()).into_iter().flatten().map(point).collect();
    let path = path.join(", ");
    let (radius, far) = (own("radius", 1.0), own("far", 1.0));
    let sky = p.get("of").and_then(|o| o.as_array()).is_some_and(|all| all.iter().any(|n| n.as_str() == Some("sky")));
    let of = |t: &toml::Value, k: &str, or: f64| t.get(k).map_or(or, number);
    let at = |t: &toml::Value, k: &str| t.get(k).map_or("Vec3::ZERO".into(), point);
    let lean = |k: &str| {
        p.get(k).map_or("Lean::NONE".into(), |t| {
            let [yaw, pitch, away] = [("yaw", 0.0), ("pitch", 0.0), ("away", 1.0)].map(|(k, or)| of(t, k, or));
            format!("Lean {{ aim: {}, away: {away:?}, yaw: {yaw:?}, pitch: {pitch:?} }}", at(t, "aim"))
        })
    };
    let look = |k: &str| {
        p.get(k).map_or("None".into(), |t| {
            let [away, yaw, pitch] = [("away", 7.0), ("yaw", 0.0), ("pitch", 0.2)].map(|(k, or)| of(t, k, or));
            format!("Some(Shot::new({}, {away:?}, {yaw:?}, {pitch:?}))", at(t, "at"))
        })
    };
    let (leans, looks) = (["tall", "wide"].map(lean).join(", "), ["look_tall", "look_wide"].map(look).join(", "));
    let cards = ["card_tall", "card_wide"].map(look).join(", ");
    let _ = writeln!(
        out,
        "    Piece {{ centre: {centre}, radius: {radius:?}, far: {far:?}, sky: {sky}, begins: &{begins:?}, path: &[{path}], leans: [{leans}], looks: [{looks}], cards: [{cards}] }},"
    );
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
            t.iter().filter(|(k, _)| *k != "piece").for_each(|(k, v)| parts(out, place, k, v));
        }
        _ => {}
    }
}
