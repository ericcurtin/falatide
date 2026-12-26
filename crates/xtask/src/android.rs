// SPDX-License-Identifier: Apache-2.0
//! The Android package. `dx` writes a Gradle project around the Rust library; the activity, icon,
//! colours and settings are then replaced and Gradle runs again.

use crate::{
    dist,
    icon::Shape,
    images,
    package::{self, VERSION},
    read, root, run, target_dir, write, Result,
};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const TRIPLE: &str = "aarch64-linux-android";
const KEY: &str = "FALATIDE_KEYSTORE";
const PASSWORD: &str = "FALATIDE_KEYSTORE_PASSWORD";

fn sdk() -> Result<PathBuf> {
    ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .iter()
        .find_map(env::var_os)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .ok_or_else(|| "set ANDROID_HOME to the Android SDK".into())
}

/// The newest installed build tools.
fn tool(name: &str) -> Result<PathBuf> {
    let dir = sdk()?.join("build-tools");
    fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| Some(e.ok()?.path().join(name)))
        .filter(|p| p.is_file())
        .max_by_key(|p| {
            let version = p.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy().into_owned();
            version.split(['.', '-']).map(|n| n.parse().unwrap_or(0)).collect::<Vec<u32>>()
        })
        .ok_or_else(|| format!("no {name} in {}", dir.display()))
}

/// Android installs an update only when this number is not lower than before.
fn version_code(version: &str) -> Result<u32> {
    let core = version.split(['-', '+']).next().unwrap_or_default();
    let parts: Vec<u32> = core.split('.').filter_map(|n| n.parse().ok()).collect();
    match parts[..] {
        [major, minor, patch] if major < 2000 && minor < 1000 && patch < 1000 => {
            Ok(major * 1_000_000 + minor * 1000 + patch)
        }
        _ => Err(format!("version {version} does not fit an Android version code")),
    }
}

pub fn package() -> Result<PathBuf> {
    // dx reads the workspace relative to the folder it starts in.
    run(Command::new("dx").current_dir(root()).args([
        "build",
        "--package",
        "falatide",
        "--platform",
        "android",
        "--release",
        "--target",
        TRIPLE,
    ]))?;
    let project = project()?;
    dress(&project.join("app"))?;
    run(Command::new("sh").current_dir(&project).args([
        "gradlew",
        "--no-daemon",
        "--console=plain",
        "assembleRelease",
    ]))?;
    let apk = dist().join("falatide-android.apk");
    sign(&project.join("app/build/outputs/apk/release/app-release-unsigned.apk"), &apk)?;
    Ok(apk)
}

/// The Gradle project. dx adds a folder named after the workspace when the target folder is shared.
fn project() -> Result<PathBuf> {
    let dx = target_dir().join("dx");
    let inside = |base: PathBuf| base.join("falatide/release/android/app");
    let nested = fs::read_dir(&dx).into_iter().flatten().flatten().map(|e| inside(e.path()));
    std::iter::once(inside(dx.clone()))
        .chain(nested)
        .filter(|p| p.join("gradlew").is_file())
        .max_by_key(|p| fs::metadata(p.join("app/src/main/jniLibs")).and_then(|m| m.modified()).ok())
        .ok_or_else(|| format!("dx left no Android project in {}", dx.display()))
}

/// Replaces each text once and fails when dx has changed what it writes.
fn patch(path: &Path, changes: &[(&str, &str)]) -> Result {
    let mut text = read(path)?;
    for (from, to) in changes {
        if text.contains(to) {
            continue;
        }
        if !text.contains(from) {
            return Err(format!("{} has no {from:?}; dx has changed, update android.rs", path.display()));
        }
        text = text.replacen(from, to, 1);
    }
    write(path, text.as_bytes())
}

fn dress(app: &Path) -> Result {
    let main = app.join("src/main");
    let res = main.join("res");
    for (density, size) in [("mdpi", 108), ("hdpi", 162), ("xhdpi", 216), ("xxhdpi", 324), ("xxxhdpi", 432)] {
        write(&res.join(format!("mipmap-{density}/app_art.png")), &images::png(size, Shape::Masked))?;
    }
    write(
        &res.join("mipmap-anydpi-v26/app_icon.xml"),
        br#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/app_art" />
    <foreground android:drawable="@android:color/transparent" />
</adaptive-icon>
"#,
    )?;
    // The first frame and the space behind the system bars take the page colour in both themes.
    for (folder, page) in [("values", "#FBF4E6"), ("values-night", "#0D1430")] {
        let style = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<resources xmlns:tools="http://schemas.android.com/tools">
    <color name="page">{page}</color>
    <style name="AppTheme" parent="Theme.AppCompat.DayNight.NoActionBar">
        <item name="android:windowBackground">@color/page</item>
        <item name="android:colorBackground">@color/page</item>
        <item name="android:windowSplashScreenBackground" tools:targetApi="31">@color/page</item>
        <item name="android:enforceNavigationBarContrast" tools:targetApi="29">false</item>
    </style>
</resources>
"#
        );
        write(&res.join(folder).join("styles.xml"), style.as_bytes())?;
    }
    // Saves follow the player to a new phone; what the web view keeps does not.
    let rules = |root: &str, open: &str, close: &str| {
        format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<{root}>\n{open}<include domain=\"file\" path=\".\" />{close}\n</{root}>\n")
    };
    write(&res.join("xml/backup.xml"), rules("full-backup-content", "", "").as_bytes())?;
    let (open, close) =
        ("<cloud-backup>", "</cloud-backup><device-transfer><include domain=\"file\" path=\".\" /></device-transfer>");
    write(&res.join("xml/transfer.xml"), rules("data-extraction-rules", open, close).as_bytes())?;

    write(&main.join("kotlin/dev/dioxus/main/MainActivity.kt"), include_bytes!("MainActivity.kt"))?;
    package::papers(&main.join("assets/licences"), TRIPLE)?;
    patch(
        &main.join("AndroidManifest.xml"),
        &[
            // Without these the system restarts the activity when a setting changes, which ends the app.
            (
                "\"orientation|screenLayout|screenSize|keyboardHidden\"",
                "\"orientation|screenLayout|screenSize|smallestScreenSize|keyboard|keyboardHidden|navigation|uiMode|fontScale|density|locale|layoutDirection\"",
            ),
            ("@mipmap/ic_launcher", "@mipmap/app_icon"),
            (
                "<application ",
                "<application android:appCategory=\"game\" android:fullBackupContent=\"@xml/backup\" android:dataExtractionRules=\"@xml/transfer\" ",
            ),
            (
                " android:name=\"dev.dioxus.main.MainActivity\"",
                " android:launchMode=\"singleTask\" android:windowSoftInputMode=\"adjustResize\" android:name=\"dev.dioxus.main.MainActivity\"",
            ),
        ],
    )?;
    let gradle = app.join("build.gradle.kts");
    // dx always writes 1 here, but it may keep the file of an earlier version.
    let text = read(&gradle)?;
    let old = text.lines().find(|l| l.trim_start().starts_with("versionCode = ")).ok_or("no versionCode to set")?;
    write(&gradle, text.replacen(old, &format!("        versionCode = {}", version_code(VERSION)?), 1).as_bytes())?;
    patch(&gradle, &[("dependencies {\n", "dependencies {\n    implementation(\"androidx.core:core:1.16.0\")\n")])
}

/// Signs with the release key when one is given. Android accepts an update only from the same key.
fn sign(from: &Path, to: &Path) -> Result {
    let given = |name: &str| env::var_os(name).filter(|v| !v.is_empty());
    let aligned = target_dir().join("aligned.apk");
    run(Command::new(tool("zipalign")?).args(["-f", "-P", "16", "4"]).arg(from).arg(&aligned))?;
    crate::make_dir(&dist())?;
    let mut signer = Command::new(tool("apksigner")?);
    signer.args(["sign", "--ks"]);
    if let (Some(key), Some(_)) = (given(KEY), given(PASSWORD)) {
        signer.arg(key).args(["--ks-pass", &format!("env:{PASSWORD}")]);
    } else {
        eprintln!("warning: {KEY} and {PASSWORD} are not set, so this package gets a throwaway key.");
        eprintln!("warning: it cannot update an installed release, nor be updated by one.");
        signer.arg(debug_key()?).args(["--ks-pass", "pass:android"]);
    }
    run(signer.arg("--out").arg(to).arg(&aligned))?;
    let _ = fs::remove_file(to.with_extension("apk.idsig"));
    run(Command::new(tool("apksigner")?).args(["verify", "--print-certs"]).arg(to))
}

fn debug_key() -> Result<PathBuf> {
    let key = target_dir().join("debug.keystore");
    if !key.is_file() {
        run(Command::new("keytool").args(["-genkeypair", "-keystore"]).arg(&key).args([
            "-storepass",
            "android",
            "-alias",
            "debug",
            "-keyalg",
            "RSA",
            "-keysize",
            "2048",
            "-validity",
            "10000",
            "-dname",
            "CN=Android Debug,O=Android,C=US",
        ]))?;
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::version_code;

    #[test]
    fn version_codes_grow() {
        let codes = ["0.1.0", "0.1.1", "0.2.0", "0.10.0", "1.0.0", "1.0.1"].map(|v| version_code(v).unwrap());
        assert!(codes.windows(2).all(|w| w[0] < w[1]), "{codes:?}");
        assert!(version_code("1.2").is_err());
    }
}
