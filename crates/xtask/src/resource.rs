// SPDX-License-Identifier: Apache-2.0
//! What Windows shows of a program: its icon, name and version. A resource file is so simple that no other tool has to
//! write it, and the linker takes it as it is.

use crate::{images, package};

const LANGUAGE: u16 = 0x0409;
/// The kinds of resources, by the numbers of Windows.
const ICON: u16 = 3;
const ICONS: u16 = 14;
const VERSION: u16 = 16;

fn words(out: &mut Vec<u8>, all: &[u16]) {
    out.extend(all.iter().flat_map(|w| w.to_le_bytes()));
}

fn even(out: &mut Vec<u8>) {
    out.resize(out.len().next_multiple_of(4), 0);
}

fn resource(out: &mut Vec<u8>, kind: u16, number: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    // Numbers in place of names, and the usual flags.
    words(out, &[0xffff, kind, 0xffff, number, 0, 0, 0x1030, if kind == 0 { 0 } else { LANGUAGE }]);
    out.extend([0; 8]);
    out.extend(data);
    even(out);
}

/// A part of the version: its name, what it says, and parts inside it.
fn block(name: &str, text: bool, count: usize, value: &[u8], inside: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    words(&mut out, &[0, count as u16, text.into()]);
    words(&mut out, &name.encode_utf16().chain([0]).collect::<Vec<_>>());
    even(&mut out);
    out.extend(value);
    for part in inside {
        even(&mut out);
        out.extend(part);
    }
    let long = (out.len() as u16).to_le_bytes();
    out[..2].copy_from_slice(&long);
    out
}

fn version(number: &str) -> Vec<u8> {
    let mut parts = number.split(['.', '-']).map(|n| n.parse::<u16>().unwrap_or(0)).chain([0; 4]);
    let [a, b, c, d] = std::array::from_fn(|_| parts.next().unwrap_or(0));
    let mut fixed = Vec::new();
    // The mark and the layout, the version of the file and of the product, no flags, for Windows, a program.
    words(&mut fixed, &[0x04bd, 0xfeef, 0, 1, b, a, d, c, b, a, d, c, 0x3f, 0, 0, 0, 4, 4, 1, 0, 0, 0, 0, 0, 0, 0]);
    let say = |name: &str, text: &str| {
        let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
        block(name, true, text.len(), &text.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<_>>(), &[])
    };
    let all = [
        say("CompanyName", "The Falatide authors"),
        // The task manager and the menu of the taskbar call the program this.
        say("FileDescription", "Falatide"),
        say("FileVersion", number),
        say("InternalName", "Falatide"),
        say("LegalCopyright", "Apache-2.0"),
        say("OriginalFilename", "Falatide.exe"),
        say("ProductName", "Falatide"),
        say("ProductVersion", number),
    ];
    // English, in the letters of Unicode.
    let table = block("040904b0", true, 0, &[], &all);
    let mut means = Vec::new();
    words(&mut means, &[LANGUAGE, 1200]);
    let vars = block("VarFileInfo", true, 0, &[], &[block("Translation", false, 4, &means, &[])]);
    block("VS_VERSION_INFO", false, fixed.len(), &fixed, &[block("StringFileInfo", true, 0, &[], &[table]), vars])
}

/// The resource file for the program of this version.
pub fn file() -> Vec<u8> {
    let ico = images::ico();
    let word = |at: usize| u16::from_le_bytes([ico[at], ico[at + 1]]);
    let long = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
    let mut out = Vec::new();
    // Every such file begins with an empty one.
    out.extend([0, 0, 0, 0, 32, 0, 0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff, 0, 0]);
    out.extend([0; 16]);
    // The list is that of the icon file, with the number of each picture instead of its place.
    let mut list = ico[..6].to_vec();
    for n in 0..word(4) {
        let at = 6 + 16 * usize::from(n);
        let (size, from) = (long(at + 8), long(at + 12));
        resource(&mut out, ICON, n + 1, &ico[from..from + size]);
        list.extend(&ico[at..at + 12]);
        words(&mut list, &[n + 1]);
    }
    resource(&mut out, ICONS, 1, &list);
    resource(&mut out, VERSION, 1, &version(&package::version()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_finds_icon_and_version() {
        let all = file();
        let (mut at, mut found) = (0, Vec::new());
        while at < all.len() {
            let long = |at: usize| u32::from_le_bytes(all[at..at + 4].try_into().unwrap()) as usize;
            let word = |at: usize| u16::from_le_bytes([all[at], all[at + 1]]);
            let (size, head) = (long(at), long(at + 4));
            found.push((word(at + 10), word(at + 14), all[at + head..at + head + size].to_vec()));
            at = (at + head + size).next_multiple_of(4);
        }
        assert_eq!(at, all.len());
        let kinds: Vec<_> = found.iter().map(|f| (f.0, f.1)).collect();
        assert_eq!(kinds, [(0, 0), (3, 1), (3, 2), (3, 3), (3, 4), (3, 5), (3, 6), (14, 1), (16, 1)]);
        assert!(found[1..7].iter().all(|f| f.2.starts_with(b"\x89PNG")));
        assert_eq!(found[7].2.len(), 6 + 6 * 14);
    }

    #[test]
    fn a_version_is_whole() {
        let v = version("0.1.73");
        assert_eq!(usize::from(u16::from_le_bytes([v[0], v[1]])), v.len());
        let at = v.windows(4).position(|w| w == [0xbd, 0x04, 0xef, 0xfe]).unwrap();
        assert_eq!(at % 4, 0);
        assert_eq!(v[at + 8..at + 16], [1, 0, 0, 0, 0, 0, 73, 0]);
        let has = |text: &str| {
            let text: Vec<u8> = text.encode_utf16().flat_map(|w| w.to_le_bytes()).collect();
            v.windows(text.len()).any(|w| w == text)
        };
        assert!(has("0.1.73\0") && has("Falatide\0") && has("040904b0\0") && !has("0.1.74"));
    }
}
