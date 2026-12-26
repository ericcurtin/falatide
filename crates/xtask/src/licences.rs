// SPDX-License-Identifier: Apache-2.0
//! The licence texts of the crates inside the program, which most of them ask to be passed on.

use crate::{assets, output, package, read, root, Result};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
    process::Command,
};

/// `triple` is the target, several with spaces between them, or `host`.
pub fn text(triple: &str) -> Result<String> {
    let mut cargo = Command::new(env!("CARGO"));
    cargo.current_dir(root()).args(["metadata", "--format-version", "1", "--locked"]);
    let host;
    let triple = if triple == "host" {
        let version = output(Command::new("rustc").arg("-vV"))?;
        host = version.lines().find_map(|l| l.strip_prefix("host: ")).unwrap_or_default().to_string();
        &host
    } else {
        triple
    };
    triple.split(' ').for_each(|t| _ = cargo.args(["--filter-platform", t]));
    let meta: Value = serde_json::from_str(&output(&mut cargo)?).map_err(|e| e.to_string())?;

    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let word = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let packages: BTreeMap<String, Value> = list(&meta["packages"]).into_iter().map(|p| (word(&p["id"]), p)).collect();
    let nodes: BTreeMap<String, Value> =
        list(&meta["resolve"]["nodes"]).into_iter().map(|n| (word(&n["id"]), n)).collect();
    let name = package::game()?.package;
    let app = packages.iter().find(|(_, p)| p["name"] == *name && p["source"].is_null()).map(|(id, _)| id.clone());
    let mut open = vec![app.ok_or("no game to list")?];
    let mut seen = BTreeSet::new();
    while let Some(id) = open.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        for dep in list(&nodes[&id]["deps"]) {
            // Crates that only run during the build are not in the program.
            if list(&dep["dep_kinds"]).iter().any(|k| k["kind"].is_null()) {
                open.push(word(&dep["pkg"]));
            }
        }
    }

    let mut names = String::new();
    // Many crates carry the same text, so each text is printed once.
    let mut texts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // Our own crates have the licence of the whole.
    let own: BTreeSet<String> = list(&meta["workspace_members"]).iter().map(word).collect();
    for package in seen.iter().filter(|id| !own.contains(*id)).filter_map(|id| packages.get(id)) {
        let name = format!("{} {}", word(&package["name"]), word(&package["version"]));
        let _ = writeln!(names, "  {name}: {} ({})", word(&package["license"]), word(&package["repository"]));
        let manifest = word(&package["manifest_path"]);
        let dir = Path::new(&manifest).parent().unwrap_or(Path::new(""));
        for text in licence_files(dir).into_iter().chain(shader_notices(dir)?) {
            let users = texts.entry(text).or_default();
            if users.last() != Some(&name) {
                users.push(name.clone());
            }
        }
    }
    let mut out = format!("Falatide contains these Rust crates. Their licence texts follow.\n\n{names}");
    let mut texts: Vec<_> = texts.into_iter().collect();
    texts.sort_by(|a, b| a.1.cmp(&b.1));
    for (text, users) in texts {
        let _ = write!(out, "\n{}\n{}\n\n{}\n", "=".repeat(80), users.join(", "), text.trim_end());
    }
    Ok(out)
}

fn licence_files(dir: &Path) -> Vec<String> {
    let mut found: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_uppercase();
            ["LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE"].iter().any(|n| name.starts_with(n))
        })
        .map(|e| e.path())
        .collect();
    found.sort();
    found.iter().filter_map(|p| fs::read_to_string(p).ok()).map(|t| t.replace("\r\n", "\n")).collect()
}

/// Comments in shaders that carry a copyright line, because some came from other projects.
fn shader_notices(dir: &Path) -> Result<Vec<String>> {
    let comment = |line: &&str| ["//", "/*", "*"].iter().any(|s| line.trim_start().starts_with(s));
    let mut out = Vec::new();
    for file in assets::files(dir)?.iter().filter(|f| f.ends_with(".wgsl") || f.ends_with(".wesl")) {
        let text = read(&dir.join(file))?;
        let lines: Vec<&str> = text.lines().collect();
        for block in lines.chunk_by(|a, b| comment(a) == comment(b)).filter(|b| comment(&b[0])) {
            let block = block.join("\n");
            if block.contains("Copyright") {
                out.push(block);
            }
        }
    }
    Ok(out)
}
