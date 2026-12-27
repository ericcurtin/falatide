// SPDX-License-Identifier: Apache-2.0
//! Smaller models and light maps for the packages of phones. The game opens them in `small.rs`.

use crate::{assets, copy, dist, fetch, fresh, target_dir, write, Result};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufReader, Read as _},
    path::{Path, PathBuf},
    process::Command,
};

/// Points of a light map in one block of 16 bytes, across and down.
const BLOCK: usize = 6;
/// Counts up when the same input gives other files.
const RECIPE: &str = "1";

/// Name, checksum and program of the ASTC encoder for this computer.
fn encoder() -> Result<PathBuf> {
    let (name, sha256, inside) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => (
            "astcenc-5.7.1-linux-x64.zip",
            "f1d576f0801e7701548da78d782f4bf70dfde3673a238d1a2ac0ebd3511b2f37",
            "bin/astcenc-sse4.1",
        ),
        ("linux", "aarch64") => (
            "astcenc-5.7.1-linux-arm64.zip",
            "d87287e02e3fd335334dace5a6a1ffcb705ed5aa9d5a5c5624fa50860f665fde",
            "bin/astcenc-neon",
        ),
        ("macos", _) => (
            "astcenc-5.7.1-macos-universal.zip",
            "cb2dd75e33fcc12ebaae9e2230649e30da10c152b029a6d2f3440f6d45ed5c45",
            "bin/astcenc",
        ),
        (os, arch) => return Err(format!("packages for phones cannot be made on {os} {arch}")),
    };
    let zip = target_dir().join("archives").join(name);
    let url = format!("https://github.com/ARM-software/astc-encoder/releases/download/5.7.1/{name}");
    fetch::file(&url, sha256, &zip)?;
    let fail = |e: String| format!("{name}: {e}");
    let mut from = zip::ZipArchive::new(fs::File::open(&zip).map_err(|e| fail(e.to_string()))?)
        .map_err(|e| fail(e.to_string()))?;
    let mut bytes = Vec::new();
    let mut file = from.by_name(inside).map_err(|e| fail(e.to_string()))?;
    file.read_to_end(&mut bytes).map_err(|e| fail(e.to_string()))?;
    let program = target_dir().join("astcenc");
    write(&program, &bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    Ok(program)
}

/// The name of a light map in the package. All other pictures keep their file, and with it what is clear in them.
fn light_map(name: &str) -> Option<String> {
    let map = name.strip_prefix("models/")?.strip_suffix(".png")?;
    Some(format!("models/{map}.astc"))
}

/// All assets of a phone: a folder, and the names in it. The finer models for computers stay out.
pub fn assets() -> Result<(PathBuf, Vec<String>)> {
    let out = dist().join("phone-assets");
    fresh(&out)?;
    let kept = target_dir().join("phone-assets");
    let mut tool = None;
    let mut names = Vec::new();
    for name in assets::shipped()?.into_iter().filter(|n| !n.ends_with("-fine.glb")) {
        let from = assets::folder().join(&name);
        let map = light_map(&name);
        let small = match &map {
            Some(small) => small.clone(),
            None if name.ends_with(".glb") => name.clone(),
            None => {
                copy(&from, &out.join(&name))?;
                names.push(name);
                continue;
            }
        };
        let bytes = fs::read(&from).map_err(|e| format!("{name}: {e}"))?;
        let mut sum = Sha256::new();
        sum.update(format!("{RECIPE} {BLOCK} {small}\n"));
        sum.update(&bytes);
        let sum: String = sum.finalize().iter().map(|b| format!("{b:02x}")).collect();
        let done = kept.join(sum);
        if !done.is_file() {
            let part = done.with_extension("part.astc");
            if map.is_some() {
                if tool.is_none() {
                    tool = Some(encoder()?);
                }
                light(tool.as_ref().unwrap(), &from, &part).map_err(|e| format!("{name}: {e}"))?;
            } else {
                write(&part, &falatide_press::press(&bytes).map_err(|e| format!("{name}: {e}"))?)?;
            }
            fs::rename(&part, &done).map_err(|e| format!("{}: {e}", done.display()))?;
        }
        copy(&done, &out.join(&small))?;
        names.push(small);
    }
    Ok((out, names))
}

/// Encodes a light map for the graphics card.
fn light(encoder: &Path, from: &Path, to: &Path) -> Result {
    let file = BufReader::new(fs::File::open(from).map_err(|e| e.to_string())?);
    let mut reader = png::Decoder::new(file);
    reader.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = reader.read_info().map_err(|e| e.to_string())?;
    let mut data = vec![0; reader.output_buffer_size().ok_or("too large")?];
    let info = reader.next_frame(&mut data).map_err(|e| e.to_string())?;
    let (w, h) = (info.width as usize, info.height as usize);
    let channels = info.color_type.samples();
    if channels < 3 {
        return Err("a light map without colours".into());
    }
    let points: Vec<[f32; 3]> = data.chunks_exact(channels).map(|p| [p[0], p[1], p[2]].map(f32::from)).collect();
    // Graphics cards want whole blocks.
    let (wide, high) = (w.next_multiple_of(BLOCK), h.next_multiple_of(BLOCK));
    let points = stretch(&points, w, wide);
    let points = turn(&stretch(&turn(&points, wide), h, high), high);
    let even: Vec<u8> = points.iter().flatten().map(|v| v.round().clamp(0.0, 255.0) as u8).collect();
    let picture = to.with_extension("png");
    write(&picture, b"")?;
    let mut writer =
        png::Encoder::new(fs::File::create(&picture).map_err(|e| e.to_string())?, wide as u32, high as u32);
    writer.set_color(png::ColorType::Rgb);
    let mut writer = writer.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&even).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    let block = format!("{BLOCK}x{BLOCK}");
    crate::run(Command::new(encoder).arg("-cl").arg(&picture).arg(to).args([
        &block,
        "-thorough",
        "-esw",
        "rgb1",
        "-silent",
    ]))?;
    fs::remove_file(&picture).map_err(|e| e.to_string())
}

/// Makes the rows of a picture a few points longer, with a curve that keeps edges sharp.
fn stretch(points: &[[f32; 3]], from: usize, to: usize) -> Vec<[f32; 3]> {
    if from == to {
        return points.to_vec();
    }
    let row = |row: &[[f32; 3]]| -> Vec<[f32; 3]> {
        (0..to)
            .map(|x| {
                let at = (x as f32 + 0.5) * from as f32 / to as f32 - 0.5;
                let t = at - at.floor();
                let near = |d: isize| row[(at.floor() as isize + d).clamp(0, from as isize - 1) as usize];
                let share = [
                    ((-0.5 * t + 1.0) * t - 0.5) * t,
                    (1.5 * t - 2.5) * t * t + 1.0,
                    ((-1.5 * t + 2.0) * t + 0.5) * t,
                    (0.5 * t - 0.5) * t * t,
                ];
                let four = [near(-1), near(0), near(1), near(2)];
                [0, 1, 2].map(|c| four.iter().zip(share).map(|(p, s)| p[c] * s).sum())
            })
            .collect()
    };
    points.chunks_exact(from).flat_map(row).collect()
}

/// Rows become columns.
fn turn(points: &[[f32; 3]], width: usize) -> Vec<[f32; 3]> {
    (0..width).flat_map(|x| points[x..].iter().step_by(width).copied()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_light_maps_become_light_maps() {
        assert_eq!(light_map("models/harbour-light.png").as_deref(), Some("models/harbour-light.astc"));
        for other in ["signs/harbour.png", "models/harbour.glb", "sound/word-1.ogg"] {
            assert_eq!(light_map(other), None);
        }
    }

    #[test]
    fn a_stretched_picture_looks_the_same() {
        let slope: Vec<[f32; 3]> = (0..2 * 512).map(|i| [(i % 512) as f32 / 4.0, 7.0, (i / 512) as f32]).collect();
        let wide = stretch(&slope, 512, 515);
        assert_eq!(wide.len(), 2 * 515);
        for (x, p) in wide[2..513].iter().enumerate() {
            let want = ((x as f32 + 2.5) * 512.0 / 515.0 - 0.5) / 4.0;
            assert!((p[0] - want).abs() < 0.01 && (p[1] - 7.0).abs() < 0.001 && p[2] == 0.0, "{x}: {p:?}");
        }
        let turned = turn(&slope, 512);
        assert_eq!((turned[1], turned[2]), (slope[512], slope[1]));
        assert_eq!(turn(&turned, 2), slope);
    }
}
