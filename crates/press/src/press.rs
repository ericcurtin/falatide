// SPDX-License-Identifier: Apache-2.0
//! The other direction, for the packaging.

use crate::{unpack, Form, Strip, HEADER, MAGIC};
use serde_json::Value;
use std::collections::BTreeMap;

/// What a number means decides how finely it is kept.
fn form(means: &str, kind: u64) -> Option<(Form, f32)> {
    let float = |steps: f32| Some((Form::Float, steps));
    match (kind, means) {
        (5121, _) => Some((Form::Byte, 0.0)),
        // Steps that no eye sees in a colour between two corners.
        (5123, "COLOR_0") => Some((Form::Share, 2047.0)),
        (5123, _) => Some((Form::Short, 0.0)),
        (5126, "COLOR_0") => float(2048.0),
        // A quarter of a millimetre.
        (5126, "POSITION") => float(4096.0),
        (5126, "NORMAL") => float(127.0),
        // A sixteenth of a point of the largest light map.
        (5126, "TEXCOORD_1") => float(32768.0),
        (5126, "TEXCOORD_0" | "WEIGHTS_0") => float(4096.0),
        // Turns, a hundredth of a degree.
        (5126, "moves") => float(8192.0),
        (5125 | 5126, _) => Some((Form::Word, 0.0)),
        _ => None,
    }
}

fn index(v: &Value) -> Option<usize> {
    v.as_u64().map(|n| n as usize)
}

/// What the numbers of each accessor mean.
fn meanings(json: &Value) -> BTreeMap<usize, String> {
    let mut all = BTreeMap::new();
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut names = |v: &Value| {
        for (name, at) in v.as_object().into_iter().flatten() {
            all.extend(index(at).map(|at| (at, name.clone())));
        }
    };
    for part in list(&json["meshes"]).iter().flat_map(|m| list(&m["primitives"])) {
        names(&part["attributes"]);
        list(&part["targets"]).iter().for_each(&mut names);
    }
    for sampler in list(&json["animations"]).iter().flat_map(|a| list(&a["samplers"])) {
        all.extend(index(&sampler["output"]).map(|at| (at, "moves".into())));
    }
    all
}

/// Makes a binary glTF file small. Compressed, it takes about a third of what the file took.
pub fn press(glb: &[u8]) -> Result<Vec<u8>, String> {
    let word = |at: usize| glb.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let json = word(12).filter(|_| glb.starts_with(b"glTF")).ok_or("not a binary glTF file")?;
    let head = 20 + json + 8;
    let text = glb.get(20..20 + json).filter(|_| glb.len() >= head).ok_or("a cut glTF file")?;
    let json: Value = serde_json::from_slice(text).map_err(|e| e.to_string())?;
    let means = meanings(&json);

    let mut strips = BTreeMap::new();
    for (i, accessor) in json["accessors"].as_array().into_iter().flatten().enumerate() {
        let view = index(&accessor["bufferView"]).ok_or("an accessor without numbers")?;
        let view = &json["bufferViews"][view];
        let part = |v: &Value| index(v).unwrap_or(0);
        let kind = accessor["componentType"].as_u64().unwrap_or(0);
        let (form, steps) = form(means.get(&i).map_or("", |m| m), kind).ok_or(format!("numbers of kind {kind}"))?;
        let columns = match accessor["type"].as_str() {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            Some("MAT4") => 16,
            other => return Err(format!("numbers in the shape {other:?}")),
        };
        let at = head + part(&view["byteOffset"]) + part(&accessor["byteOffset"]);
        let stride = index(&view["byteStride"]).unwrap_or(columns * form.size());
        strips.insert(at, Strip { at, rows: part(&accessor["count"]), stride, columns, form, planes: 0, steps });
    }

    let (mut table, mut data) = (Vec::new(), Vec::new());
    for mut strip in strips.into_values().filter(|s| s.rows > 0) {
        let steps = differences(&strip, glb).ok_or("numbers outside the file")?;
        let most = steps.iter().flatten().copied().max().unwrap_or(0);
        strip.planes = (4 - most.leading_zeros() as usize / 8).max(1);
        for column in &steps {
            for plane in 0..strip.planes {
                data.extend(column.iter().map(|s| s.to_le_bytes()[plane]));
            }
        }
        let form = Form::ALL.iter().position(|f| *f == strip.form).unwrap() as u8;
        let kind = u32::from_le_bytes([strip.columns as u8, form, strip.planes as u8, 0]);
        for n in [strip.at as u32, strip.rows as u32, strip.stride as u32, kind, strip.steps.to_bits()] {
            table.extend(n.to_le_bytes());
        }
    }
    let mut out = Vec::with_capacity(HEADER + table.len() + head + data.len());
    out.extend(MAGIC);
    for n in [glb.len(), head, table.len() / crate::STRIP] {
        out.extend((n as u32).to_le_bytes());
    }
    out.extend(table);
    out.extend(&glb[..head]);
    out.extend(data);
    let again = unpack(&out).ok_or("does not open again")?;
    compare(&json, &means, head, glb, &again)?;
    Ok(out)
}

/// Column by column, the difference of each number to the one before, small ones of either sign as small numbers.
fn differences(strip: &Strip, glb: &[u8]) -> Option<Vec<Vec<u32>>> {
    let size = strip.form.size();
    let column = |c: usize| {
        let mut last = 0u32;
        let row = |r: usize| {
            let at = strip.at + r * strip.stride + c * size;
            let b = glb.get(at..at + size)?;
            let n = match strip.form {
                Form::Byte => b[0] as u32,
                Form::Short => u16::from_le_bytes([b[0], b[1]]) as u32,
                Form::Word => u32::from_le_bytes(b.try_into().ok()?),
                Form::Share => (u16::from_le_bytes([b[0], b[1]]) as f32 / 65535.0 * strip.steps).round() as u32,
                Form::Float => (f32::from_le_bytes(b.try_into().ok()?) * strip.steps).round() as i32 as u32,
            };
            let step = n.wrapping_sub(last) as i32;
            last = n;
            Some(((step << 1) ^ (step >> 31)) as u32)
        };
        (0..strip.rows).map(row).collect()
    };
    (0..strip.columns).map(column).collect()
}

/// A model that came out otherwise than it went in must not get into a package.
fn compare(json: &Value, means: &BTreeMap<usize, String>, head: usize, a: &[u8], b: &[u8]) -> Result<(), String> {
    if a.len() != b.len() || a[..head] != b[..head] {
        return Err("the start of the file changed".into());
    }
    let mut seen = vec![false; a.len()];
    seen[..head].fill(true);
    for (i, accessor) in json["accessors"].as_array().into_iter().flatten().enumerate() {
        let part = |v: &Value| index(v).unwrap_or(0);
        let view = &json["bufferViews"][part(&accessor["bufferView"])];
        let kind = accessor["componentType"].as_u64().unwrap_or(0);
        let (form, steps) = form(means.get(&i).map_or("", |m| m), kind).ok_or("numbers of an unknown kind")?;
        let columns = match accessor["type"].as_str() {
            Some("SCALAR") => 1,
            Some("MAT4") => 16,
            Some(vector) => vector[3..].parse().unwrap_or(0),
            None => 0,
        };
        let stride = index(&view["byteStride"]).unwrap_or(columns * form.size());
        for n in 0..part(&accessor["count"]) * columns {
            let at = head
                + part(&view["byteOffset"])
                + part(&accessor["byteOffset"])
                + n / columns * stride
                + n % columns * form.size();
            let place = at..at + form.size();
            seen[place.clone()].fill(true);
            let (x, y) = (&a[place.clone()], &b[place]);
            let same = match form {
                Form::Float => {
                    let [x, y] = [x, y].map(|n| f32::from_le_bytes(n.try_into().unwrap()));
                    (x - y).abs() <= 0.51 / steps + x.abs() * 1e-6
                }
                Form::Share => {
                    let [x, y] = [x, y].map(|n| u16::from_le_bytes([n[0], n[1]]) as f32);
                    (x - y).abs() <= 0.51 * 65535.0 / steps + 1.0
                }
                _ => x == y,
            };
            if !same {
                return Err(format!("number {n} of accessor {i} changed"));
            }
        }
    }
    // Pictures and the like would be lost.
    match (head..a.len()).find(|i| !seen[*i] && a[*i] != 0) {
        Some(i) => Err(format!("nothing explains byte {i}")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open;

    fn sample() -> Vec<u8> {
        let floats = [0.5f32, -1.25, 3.0001, 0.5, 2.0, -0.3071];
        let mut data: Vec<u8> = floats.iter().flat_map(|f| f.to_le_bytes()).collect();
        data.extend([0u16, 65535, 300, 40000, 1, 65535, 7, 9].iter().flat_map(|n| n.to_le_bytes()));
        data.extend([0u16, 1, 65535, 0].iter().flat_map(|n| n.to_le_bytes()));
        let mut json = serde_json::json!({
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "COLOR_0": 1}, "indices": 2}]}],
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": 2, "type": "VEC3"},
                {"bufferView": 1, "componentType": 5123, "count": 2, "type": "VEC4"},
                {"bufferView": 2, "componentType": 5123, "count": 3, "type": "SCALAR"},
            ],
            "bufferViews": [
                {"byteLength": 24}, {"byteOffset": 24, "byteLength": 16}, {"byteOffset": 40, "byteLength": 6},
            ],
        })
        .to_string();
        while !json.len().is_multiple_of(4) {
            json.push(' ');
        }
        let mut glb = b"glTF".to_vec();
        for n in [2, 28 + json.len() + data.len(), json.len()] {
            glb.extend((n as u32).to_le_bytes());
        }
        glb.extend(b"JSON");
        glb.extend(json.as_bytes());
        glb.extend((data.len() as u32).to_le_bytes());
        glb.extend(b"BIN\0");
        glb.extend(data);
        glb
    }

    #[test]
    fn a_model_comes_back() {
        let glb = sample();
        let small = press(&glb).unwrap();
        let again = open(small.clone()).unwrap();
        assert_eq!(again.len(), glb.len());
        assert_eq!(again[glb.len() - 8..], glb[glb.len() - 8..], "the order of the corners");
        assert_eq!(open(glb.clone()).unwrap(), glb, "ordinary files stay as they are");
        for end in 0..small.len() {
            assert!(end < 4 || open(small[..end].to_vec()).is_err(), "cut after {end}");
        }
        for at in 4..HEADER + 3 * crate::STRIP {
            for bit in 0..8 {
                let mut bad = small.clone();
                bad[at] ^= 1 << bit;
                let _ = open(bad);
            }
        }
    }

    #[test]
    fn a_corner_keeps_the_number_of_its_piece() {
        // `paint.wesl` reads it like this from the kind of surface, twice the number below it.
        let number = |x: f32| (0.75 - x * 0.5).floor();
        let (_, steps) = form("TEXCOORD_0", 5126).unwrap();
        for piece in 0..=24 {
            for kind in 0..=100 {
                let x = kind as f32 / 100.0 - 2.0 * piece as f32;
                assert_eq!(number((x * steps).round() / steps), piece as f32, "{kind} %");
            }
        }
    }

    #[test]
    fn nothing_is_lost_silently() {
        let mut glb = sample();
        glb.extend([1, 2, 3, 4]);
        assert!(press(&glb).unwrap_err().contains("nothing explains"));
        assert!(press(b"glTF").is_err() && press(b"\x89PNG and more to read here").is_err());
    }
}
