// SPDX-License-Identifier: Apache-2.0
//! The Android package, made with the SDK's own tools and without Gradle or Java code: the game
//! is a library that Android's `NativeActivity` starts.

use crate::{
    assets, dist, fresh,
    icon::Shape,
    images,
    package::{self, ID},
    run, small, write, Result,
};
use std::{
    env,
    ffi::OsString,
    fs,
    io::{Read as _, Write as _},
    path::{Path, PathBuf},
    process::Command,
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

/// Android 9. Older phones rarely have a usable Vulkan driver.
const MIN_SDK: u32 = 28;
/// With 36, Android no longer sends the Back button to a `NativeActivity`.
const TARGET_SDK: u32 = 35;
const KEY: &str = "FALATIDE_KEYSTORE";
const PASSWORD: &str = "FALATIDE_KEYSTORE_PASSWORD";

struct Kit {
    tools: PathBuf,
    jar: PathBuf,
    /// Programs of the NDK.
    bin: PathBuf,
}

fn given(name: &str) -> Option<OsString> {
    env::var_os(name).filter(|v| !v.is_empty())
}

/// Android wants tables to unwind for all programs, but the engine is far too large to carry them for nothing.
///
/// The addresses to correct at the start are listed in the packed form RELR, or they would take 6.7 MB. Android 9 and 10
/// only know its older numbers, and with the official ones the game would crash there. From API level 30 on the last
/// setting can go.
const FLAGS: &str =
    "-C force-unwind-tables=no -C link-arg=-Wl,--pack-dyn-relocs=relr -C link-arg=-Wl,--use-android-relr-tags";

/// The entry of a folder with the highest version number.
fn newest(dir: &Path) -> Result<PathBuf> {
    let version = |path: &PathBuf| -> Vec<u32> {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        name.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
    };
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    entries.flatten().map(|e| e.path()).max_by_key(version).ok_or_else(|| format!("{} is empty", dir.display()))
}

impl Kit {
    fn find() -> Result<Kit> {
        let sdk = given("ANDROID_HOME").or_else(|| given("ANDROID_SDK_ROOT"));
        let sdk = PathBuf::from(sdk.ok_or("set ANDROID_HOME to the Android SDK")?);
        let ndk = given("ANDROID_NDK_HOME").map_or_else(|| newest(&sdk.join("ndk")), |p| Ok(p.into()))?;
        let jar = sdk.join(format!("platforms/android-{TARGET_SDK}/android.jar"));
        if !jar.is_file() {
            return Err(format!("install \"platforms;android-{TARGET_SDK}\" with sdkmanager"));
        }
        Ok(Kit {
            tools: newest(&sdk.join("build-tools"))?,
            jar,
            bin: newest(&ndk.join("toolchains/llvm/prebuilt"))?.join("bin"),
        })
    }

    fn tool(&self, name: &str) -> Command {
        Command::new(self.tools.join(name))
    }

    /// Builds the game as a library.
    fn library(&self, triple: &str) -> Result<PathBuf> {
        let clang = self.bin.join(format!("{triple}{MIN_SDK}-clang"));
        let (small, big) = (triple.replace('-', "_"), triple.replace('-', "_").to_uppercase());
        let mut cargo = package::cargo(Some(triple))?;
        cargo
            .env(format!("CARGO_TARGET_{big}_LINKER"), &clang)
            .env(format!("CC_{small}"), &clang)
            .env(format!("CXX_{small}"), self.bin.join(format!("{triple}{MIN_SDK}-clang++")))
            .env(format!("AR_{small}"), self.bin.join("llvm-ar"))
            .env(format!("CARGO_TARGET_{big}_RUSTFLAGS"), FLAGS)
            .args(["--example", "falatide", "--features", "android"]);
        run(&mut cargo)?;
        Ok(package::built(Some(triple)).join("examples/libfalatide.so"))
    }
}

/// Android installs an update only when this number is not lower than before.
fn version_code(version: &str) -> Result<u32> {
    let core = version.split(['-', '+']).next().unwrap_or_default();
    let parts: Vec<u32> = core.split('.').filter_map(|n| n.parse().ok()).collect();
    match parts[..] {
        // The last part counts the builds, so it has the most room.
        [major, minor, patch] if major < 200 && minor < 100 && patch < 100_000 => {
            Ok(major * 10_000_000 + minor * 100_000 + patch)
        }
        _ => Err(format!("version {version} does not fit an Android version code")),
    }
}

/// The permissions are for the voices that phones download, and to see whether the connection costs money. Nobody is asked
/// for them. Saves follow to a new phone.
fn manifest() -> Result<String> {
    let version = package::version();
    let code = version_code(&version)?;
    Ok(format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{ID}"
    android:versionCode="{code}" android:versionName="{version}">
  <uses-sdk android:minSdkVersion="{MIN_SDK}" android:targetSdkVersion="{TARGET_SDK}" />
  <uses-permission android:name="android.permission.INTERNET" />
  <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />
  <uses-feature android:name="android.hardware.vulkan.version" android:version="0x400003" android:required="true" />
  <uses-feature android:name="android.hardware.touchscreen" android:required="false" />
  <application android:label="Falatide" android:icon="@mipmap/icon" android:theme="@style/Game"
      android:hasCode="false" android:extractNativeLibs="true" android:appCategory="game"
      android:usesCleartextTraffic="false"
      android:allowBackup="true" android:fullBackupContent="@xml/backup" android:dataExtractionRules="@xml/transfer">
    <!-- Lets the tools of a developer see where the time goes. -->
    <profileable android:shell="true" />
    <!-- Without configChanges the system would start the game anew when one of these changes. -->
    <activity android:name="android.app.NativeActivity" android:exported="true" android:launchMode="singleTask"
        android:screenOrientation="userPortrait"
        android:configChanges="orientation|screenSize|smallestScreenSize|screenLayout|density|keyboard|keyboardHidden|navigation|uiMode|fontScale|layoutDirection|locale|mcc|mnc|touchscreen|colorMode|fontWeightAdjustment">
      <meta-data android:name="android.app.lib_name" android:value="falatide" />
      <intent-filter>
        <action android:name="android.intent.action.MAIN" />
        <category android:name="android.intent.category.LAUNCHER" />
      </intent-filter>
    </activity>
  </application>
</manifest>
"#
    ))
}

/// The game draws below the bars and the camera hole and keeps its own text clear of them.
const STYLE: &str = r##"<?xml version="1.0" encoding="utf-8"?>
<resources>
  <color name="back">#1B2350</color>
  <style name="Game" parent="@android:style/Theme.DeviceDefault.NoActionBar">
    <item name="android:windowBackground">@color/back</item>
    <item name="android:windowLayoutInDisplayCutoutMode">shortEdges</item>
    <item name="android:statusBarColor">@android:color/transparent</item>
    <item name="android:navigationBarColor">@android:color/transparent</item>
  </style>
</resources>
"##;

/// A backup has room for 25 MB, and downloaded voices would leave none for the saves. For Android 11 and older.
const BACKUP: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<full-backup-content>
  <exclude domain="file" path="voices/" />
</full-backup-content>
"#;

const TRANSFER: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<data-extraction-rules>
  <cloud-backup><exclude domain="file" path="voices/" /></cloud-backup>
  <device-transfer><exclude domain="file" path="voices/" /></device-transfer>
</data-extraction-rules>
"#;

const ICON: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
  <background android:drawable="@mipmap/art" />
  <foreground android:drawable="@android:color/transparent" />
</adaptive-icon>
"#;

/// The strongest there is for what is not kept as it is.
fn options(how: CompressionMethod) -> SimpleFileOptions {
    let level = (how == CompressionMethod::Deflated).then_some(9);
    SimpleFileOptions::default().compression_method(how).compression_level(level)
}

/// `emulator` builds for a computer's processor, to try the game without a phone.
pub fn package(emulator: bool) -> Result<PathBuf> {
    let (triple, abi, name) = if emulator {
        ("x86_64-linux-android", "x86_64", "falatide-android-emulator.apk")
    } else {
        ("aarch64-linux-android", "arm64-v8a", "falatide-android.apk")
    };
    let kit = Kit::find()?;
    let library = kit.library(triple)?;
    let work = dist().join("android");
    fresh(&work)?;
    let res = work.join("res");
    write(&work.join("AndroidManifest.xml"), manifest()?.as_bytes())?;
    write(&res.join("values/style.xml"), STYLE.as_bytes())?;
    write(&res.join("mipmap-anydpi-v26/icon.xml"), ICON.as_bytes())?;
    write(&res.join("xml/backup.xml"), BACKUP.as_bytes())?;
    write(&res.join("xml/transfer.xml"), TRANSFER.as_bytes())?;
    for (density, size) in [("mdpi", 108), ("hdpi", 162), ("xhdpi", 216), ("xxhdpi", 324), ("xxxhdpi", 432)] {
        write(&res.join(format!("mipmap-{density}/art.png")), &images::png(size, Shape::Masked))?;
    }
    let (flat, base) = (work.join("res.zip"), work.join("base.apk"));
    run(kit.tool("aapt2").args(["compile", "--dir"]).arg(&res).arg("-o").arg(&flat))?;
    let manifest = work.join("AndroidManifest.xml");
    run(kit
        .tool("aapt2")
        .args(["link", "-o"])
        .arg(&base)
        .arg("-I")
        .arg(&kit.jar)
        .arg("--manifest")
        .arg(manifest)
        .arg(&flat))?;

    // The library shrinks to a third, and Android unpacks it when it installs the package. Files that
    // are not compressed, the resource table above all, start on 4 bytes.
    let plain = work.join("plain.apk");
    let fail = |e: zip::result::ZipError| format!("{}: {e}", plain.display());
    let mut zip = ZipWriter::new(fs::File::create(&plain).map_err(|e| e.to_string())?);
    let mut put = |name: &str, bytes: &[u8], how: CompressionMethod| -> Result {
        let align = if name.ends_with(".so") { 16 * 1024 } else { 4 };
        zip.start_file(name, options(how).with_alignment(align)).map_err(fail)?;
        zip.write_all(bytes).map_err(|e| e.to_string())
    };
    let load = |file: &Path| fs::read(file).map_err(|e| format!("{}: {e}", file.display()));
    let mut from = ZipArchive::new(fs::File::open(&base).map_err(|e| e.to_string())?).map_err(fail)?;
    for i in 0..from.len() {
        let mut entry = from.by_index(i).map_err(fail)?;
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(fail)?.into_owned();
        put(&name, &bytes, entry.compression())?;
    }
    put(&format!("lib/{abi}/libfalatide.so"), &load(&library)?, CompressionMethod::Deflated)?;
    let (small, names) = small::assets()?;
    for file in names {
        let shrinks = [".glb", ".astc", ".gltf", ".json", ".ron", ".toml", ".txt", ".ttf", ".otf"]
            .iter()
            .any(|e| file.ends_with(e));
        let how = if shrinks { CompressionMethod::Deflated } else { CompressionMethod::Stored };
        put(&format!("assets/{file}"), &load(&small.join(&file))?, how)?;
    }
    let papers = work.join("papers");
    package::papers(&papers, triple)?;
    for file in assets::files(&papers)? {
        put(&format!("assets/licences/{file}"), &load(&papers.join(&file))?, CompressionMethod::Deflated)?;
    }
    zip.finish().map_err(fail)?;

    let apk = dist().join(name);
    sign(&kit, &plain, &apk)?;
    Ok(apk)
}

/// Signs with the release key when one is given. Android accepts an update only from the same key.
fn sign(kit: &Kit, from: &Path, to: &Path) -> Result {
    let mut signer = kit.tool("apksigner");
    signer.args(["sign", "--v4-signing-enabled", "false", "--ks"]);
    if let (Some(key), Some(_)) = (given(KEY), given(PASSWORD)) {
        signer.arg(key).args(["--ks-pass", &format!("env:{PASSWORD}")]);
    } else {
        eprintln!("warning: {KEY} and {PASSWORD} are not set, so this package gets a throwaway key.");
        eprintln!("warning: it cannot update an installed release, nor be updated by one.");
        signer.arg(debug_key()?).args(["--ks-pass", "pass:android"]);
    }
    run(signer.arg("--out").arg(to).arg(from))?;
    run(kit.tool("apksigner").args(["verify", "--print-certs"]).arg(to))
}

fn debug_key() -> Result<PathBuf> {
    let key = crate::target_dir().join("debug.keystore");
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
        let codes = ["0.1.0", "0.1.27", "0.1.1027", "0.1.99999", "0.2.0", "0.10.0", "1.0.0", "1.0.1"]
            .map(|v| version_code(v).unwrap());
        assert!(codes.windows(2).all(|w| w[0] < w[1]), "{codes:?}");
        // The previews had 1000.
        assert!(codes[0] > 1000 && version_code("1.2").is_err() && version_code("0.1.100000").is_err());
    }
}
