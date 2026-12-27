// SPDX-License-Identifier: Apache-2.0
//! Downloads with a known checksum.

use crate::{run, write, Result};
use sha2::{Digest, Sha256};
use std::{path::Path, process::Command};

/// Makes `path` the file at `url` and says whether it had to download it.
pub fn file(url: &str, sha256: &str, path: &Path) -> Result<bool> {
    if sum(path).is_some_and(|s| s.eq_ignore_ascii_case(sha256)) {
        return Ok(false);
    }
    let part = path.with_extension("part");
    write(&part, b"")?;
    // Every supported system has curl.
    let options = ["--fail", "--location", "--silent", "--show-error", "--retry", "3", "--output"];
    run(Command::new("curl").args(options).arg(&part).arg("--").arg(url))?;
    let got = sum(&part).unwrap_or_default();
    if !got.eq_ignore_ascii_case(sha256) {
        let _ = std::fs::remove_file(&part);
        return Err(format!("{url}: sha256 is {got}, not {sha256}"));
    }
    std::fs::rename(&part, path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(true)
}

pub fn sum(path: &Path) -> Option<String> {
    Some(sum_of(&std::fs::read(path).ok()?))
}

pub fn sum_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}
