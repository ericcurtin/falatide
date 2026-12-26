// SPDX-License-Identifier: Apache-2.0
use std::path::PathBuf;

/// Where saves live.
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        // An Android process is named after its package, which owns this folder.
        let name = std::fs::read("/proc/self/cmdline").unwrap_or_default();
        let name = String::from_utf8_lossy(&name);
        let package = name.split(['\0', ':']).next().unwrap_or_default();
        PathBuf::from("/data/data").join(package).join("files")
    }
    #[cfg(not(target_os = "android"))]
    {
        let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        let home = || var("HOME").unwrap_or_else(std::env::temp_dir);
        if cfg!(windows) {
            var("APPDATA").unwrap_or_else(std::env::temp_dir).join("Falatide")
        } else if cfg!(any(target_os = "macos", target_os = "ios")) {
            home().join("Library/Application Support/Falatide")
        } else {
            var("XDG_DATA_HOME").unwrap_or_else(|| home().join(".local/share")).join("falatide")
        }
    }
}
