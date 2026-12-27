// SPDX-License-Identifier: Apache-2.0
//! With `--pace` on Android: how fast the processor runs and how warm the phone is, every few seconds. A processor
//! that slows itself down makes every picture longer, whatever the game does.

use std::path::Path;

#[cfg(target_os = "android")]
pub fn begin() {
    let watch = || {
        loop {
            match report(Path::new("/sys")) {
                Ok(text) => bevy::log::info!("phone: {text}"),
                Err(why) => return bevy::log::info!("phone: neither speed nor warmth can be read: {why}"),
            }
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
    };
    // Such files can take a while, so no picture waits for them.
    if let Err(e) = std::thread::Builder::new().name("heat".into()).spawn(watch) {
        bevy::log::warn!("nobody watches the warmth: {e}");
    }
}

/// The folders in `dir` whose names are `name` and a number, in their order.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn numbered(dir: &Path, name: &str) -> std::io::Result<Vec<std::path::PathBuf>> {
    let number = |p: &std::path::PathBuf| p.file_name()?.to_str()?.strip_prefix(name)?.parse::<u32>().ok();
    let mut all: Vec<_> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).filter(|p| number(p).is_some()).collect();
    all.sort_by_key(number);
    Ok(all)
}

/// Clock speeds against what each core can do, and the warmest place of each kind. An error only if there is neither.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn report(root: &Path) -> Result<String, String> {
    let read = |p: &Path| std::fs::read_to_string(p).map(|t| t.trim().to_string()).map_err(|e| e.to_string());
    let number = |p: &Path| read(p)?.parse::<f32>().map_err(|e| e.to_string());
    let speeds = || {
        let cores = numbered(&root.join("devices/system/cpu"), "cpu").map_err(|e| e.to_string())?;
        let ghz = |name: &str| -> Result<Vec<String>, String> {
            cores.iter().map(|c| Ok(format!("{:.2}", number(&c.join("cpufreq").join(name))? / 1e6))).collect()
        };
        let now = ghz("scaling_cur_freq")?;
        let most = ghz("cpuinfo_max_freq").map_or(String::new(), |m| format!(" of {}", m.join(" ")));
        if now.is_empty() { Err("no cores".to_string()) } else { Ok(format!("{}{most} GHz", now.join(" "))) }
    };
    let warmth = || {
        let zones = numbered(&root.join("class/thermal"), "thermal_zone").map_err(|e| e.to_string())?;
        let mut all: Vec<(String, f32)> = Vec::new();
        let mut why = "no zones".to_string();
        for z in zones {
            let (Ok(kind), warm) = (read(&z.join("type")), number(&z.join("temp"))) else { continue };
            match warm {
                Err(e) => why = e,
                Ok(t) => {
                    // Most drivers count thousandths of a degree, some tenths or whole ones.
                    let t = if t > 1000.0 { t / 1000.0 } else { t / if t > 150.0 { 10.0 } else { 1.0 } };
                    let kind = kind.to_lowercase();
                    let kinds = ["battery", "cpu", "gpu", "skin", "soc"];
                    let kind = kinds.iter().find(|k| kind.contains(**k)).map_or("other", |k| k).to_string();
                    match all.iter_mut().find(|a| a.0 == kind) {
                        Some(a) => a.1 = a.1.max(t),
                        None => all.push((kind, t)),
                    }
                }
            }
        }
        all.sort_by(|a, b| a.0.cmp(&b.0));
        let all: Vec<_> = all.iter().map(|(k, t)| format!("{k} {t:.1}")).collect();
        if all.is_empty() { Err(why) } else { Ok(format!("{} degrees", all.join(", "))) }
    };
    match (speeds(), warmth()) {
        (Err(a), Err(b)) => Err(format!("{a}; {b}")),
        (a, b) => {
            let or = |r: Result<String, String>, what: &str| r.unwrap_or_else(|e| format!("{what} unknown ({e})"));
            Ok(format!("{}; {}", or(a, "speed"), or(b, "warmth")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn speed_and_warmth_are_read_where_they_may_be() {
        let root = std::env::temp_dir().join(format!("falatide-heat-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        assert!(report(&root).is_err());
        let put = |path: &str, text: &str| {
            let p = root.join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        // Ten cores: cpu10 comes after cpu2, and cpufreq is no core.
        for (n, now) in [(0, "1800000\n"), (2, "1050000\n"), (10, "2000000\n")] {
            put(&format!("devices/system/cpu/cpu{n}/cpufreq/scaling_cur_freq"), now);
            put(&format!("devices/system/cpu/cpu{n}/cpufreq/cpuinfo_max_freq"), "2000000\n");
        }
        put("devices/system/cpu/cpufreq/other", "1");
        assert_eq!(
            report(&root).unwrap(),
            "1.80 1.05 2.00 of 2.00 2.00 2.00 GHz; warmth unknown (No such file or directory (os error 2))"
        );
        for (n, kind, warm) in
            [(0, "mtktscpu", "61500"), (1, "cpu-big", "70250"), (2, "battery", "334"), (3, "xo", "41")]
        {
            put(&format!("class/thermal/thermal_zone{n}/type"), kind);
            put(&format!("class/thermal/thermal_zone{n}/temp"), warm);
        }
        assert!(
            report(&root).unwrap().ends_with("GHz; battery 33.4, cpu 70.2, other 41.0 degrees"),
            "{:?}",
            report(&root)
        );
        let _ = fs::remove_dir_all(&root);
    }
}
