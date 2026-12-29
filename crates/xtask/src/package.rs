// SPDX-License-Identifier: Apache-2.0
//! Release packages with names that stay the same between versions. None of them needs a paid
//! signing account.

use crate::{
    android, assets, copy, dist, fresh, icon::Shape, images, licences, output, resource, root, small, target_dir,
    write, Result,
};
use serde_json::Value;
use std::{
    env::{self, consts::ARCH},
    path::{Path, PathBuf},
    process::Command,
};

pub const ID: &str = "io.github.ericcurtin.falatide";
pub const SUMMARY: &str = "A seaside game that teaches languages";
const MAC_MIN: &str = "13.0";
const IOS_MIN: &str = "16.0";
pub const HOME: &str = "https://github.com/ericcurtin/falatide";

/// Published builds get their number from outside, and so does the program.
pub fn version() -> String {
    env::var("FALATIDE_VERSION").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| env!("CARGO_PKG_VERSION").into())
}

pub fn run(target: &str) -> Result {
    let packages = match target {
        #[cfg(target_os = "linux")]
        "linux" => crate::linux::package()?,
        "windows" => vec![windows()?],
        "windows-setup" => vec![windows_setup()?],
        "macos" => vec![macos()?],
        "android" => vec![android::package(false)?],
        "android-emulator" => vec![android::package(true)?],
        "ios" => vec![ios(false)?],
        "ios-sim" => vec![ios(true)?],
        other => return Err(format!("unknown target {other}")),
    };
    packages.iter().for_each(|p| println!("{}", p.display()));
    Ok(())
}

/// How cargo calls the game and its program.
pub struct Game {
    pub package: String,
    program: String,
}

pub fn game() -> Result<Game> {
    let mut cargo = Command::new(env!("CARGO"));
    let text = output(cargo.current_dir(root()).args(["metadata", "--format-version", "1", "--locked", "--no-deps"]))?;
    let meta: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let manifest = root().join("crates/game/Cargo.toml");
    let package = list(&meta["packages"])
        .into_iter()
        .find(|p| p["manifest_path"].as_str().is_some_and(|m| Path::new(m) == manifest))
        .ok_or_else(|| format!("{} is not in the workspace", manifest.display()))?;
    let program = list(&package["targets"]).into_iter().find(|t| list(&t["kind"]).iter().any(|k| k == "bin"));
    let name =
        |v: Option<&Value>| v.and_then(|v| v["name"].as_str()).map(str::to_string).ok_or("the game has no program");
    Ok(Game { package: name(Some(&package))?, program: name(program.as_ref())? })
}

/// `cargo build` for the game. What to build comes after it.
pub fn cargo(triple: Option<&str>) -> Result<Command> {
    let mut cargo = Command::new(env!("CARGO"));
    cargo.current_dir(root()).args(["build", "--profile", &profile(), "--locked", "-p", &game()?.package]);
    cargo.args(triple.iter().flat_map(|t| ["--target", t]));
    Ok(cargo)
}

/// The folder that cargo puts the game in.
pub fn built(triple: Option<&str>) -> PathBuf {
    let dir = target_dir();
    triple.map_or(dir.clone(), |t| dir.join(t)).join(profile())
}

/// `FALATIDE_PROFILE=release` saves time while trying things.
fn profile() -> String {
    env::var("FALATIDE_PROFILE").ok().filter(|p| !p.is_empty()).unwrap_or_else(|| "dist".into())
}

/// Builds the program and returns its path.
pub fn build(triple: Option<&str>) -> Result<PathBuf> {
    let mut cargo = cargo(triple)?;
    if cfg!(windows) {
        // Nobody has to install the Visual C++ runtime then.
        cargo.env("RUSTFLAGS", "-C target-feature=+crt-static").env("FALATIDE_VOICES", "apart");
        let icon = target_dir().join("falatide.res");
        write(&icon, &resource::file())?;
        cargo.env("FALATIDE_RESOURCE", icon);
    }
    let program = game()?.program;
    crate::run(cargo.args(["--bin", &program]))?;
    Ok(built(triple).join(program + env::consts::EXE_SUFFIX))
}

/// Our licence, the notice and the licences of all crates, as `dir/NAME.txt`.
pub fn papers(dir: &Path, triple: &str) -> Result {
    copy(&root().join("LICENSE"), &dir.join("LICENSE.txt"))?;
    copy(&root().join("NOTICE"), &dir.join("NOTICE.txt"))?;
    write(&dir.join("CRATES.txt"), licences::text(triple)?.as_bytes())
}

/// The program for the processor of this machine.
fn windows() -> Result<PathBuf> {
    let program = dist().join(windows_program(ARCH));
    copy(&build(None)?, &program)?;
    Ok(program)
}

fn windows_program(arch: &str) -> String {
    format!("falatide-windows-{arch}.exe")
}

/// One setup for both processors, from the two programs in dist. This works on Linux too.
fn windows_setup() -> Result<PathBuf> {
    let stage = dist().join("windows");
    fresh(&stage)?;
    for arch in ["x86_64", "aarch64"] {
        copy(&dist().join(windows_program(arch)), &stage.join(format!("{arch}.exe")))?;
    }
    assets::copy(&assets::shipped()?, &stage.join("assets"))?;
    let voices = root().join("generated");
    for lang in falatide_core::Lang::ALL {
        let name = format!("voices-a1-{}.bin", lang.key());
        if voices.join(&name).is_file() {
            copy(&voices.join(&name), &stage.join("assets/voices").join(&name))?;
        } else {
            eprintln!("warning: this setup has no {name}");
        }
    }
    papers(&stage, "x86_64-pc-windows-msvc aarch64-pc-windows-msvc")?;
    write(&stage.join("falatide.ico"), &images::ico())?;
    // Without this mark the installer tool reads the script in an old code page.
    let script = [b"\xEF\xBB\xBF", include_bytes!("windows.nsi").as_slice()].concat();
    write(&stage.join("setup.nsi"), &script)?;
    let setup = dist().join("falatide-windows-setup.exe");
    crate::run(
        Command::new("makensis")
            .current_dir(&stage)
            .args(["-V2", "-WX"])
            .arg(format!("-DVERSION={}", version()))
            .arg(format!("-DHOME={HOME}"))
            .arg(format!("-DOUT={}", setup.display()))
            .arg("setup.nsi"),
    )?;
    Ok(setup)
}

fn plist(entries: &str) -> String {
    let version = version();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Falatide</string>
<key>CFBundleDisplayName</key><string>Falatide</string>
<key>CFBundleExecutable</key><string>falatide</string>
<key>CFBundleIdentifier</key><string>{ID}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{version}</string>
<key>CFBundleVersion</key><string>{version}</string>
<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>pt-PT</string><string>pt-BR</string><string>es</string></array>
{entries}</dict></plist>
"#
    )
}

/// The Mac app, signed for this machine only.
fn macos() -> Result<PathBuf> {
    env::set_var("MACOSX_DEPLOYMENT_TARGET", MAC_MIN);
    let triple = "aarch64-apple-darwin";
    let program = build(Some(triple))?;
    let stage = dist().join("dmg");
    fresh(&stage)?;
    let app = stage.join("Falatide.app");
    copy(&program, &app.join("Contents/MacOS/falatide"))?;
    write(&app.join("Contents/Resources/falatide.icns"), &images::icns())?;
    assets::copy(&assets::shipped()?, &app.join("Contents/Resources/assets"))?;
    papers(&app.join("Contents/Resources"), triple)?;
    let info = plist(&format!(
        "<key>CFBundleIconFile</key><string>falatide</string>
<key>LSMinimumSystemVersion</key><string>{MAC_MIN}</string>
<key>LSApplicationCategoryType</key><string>public.app-category.educational-games</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
"
    ));
    write(&app.join("Contents/Info.plist"), info.as_bytes())?;
    crate::run(Command::new("codesign").args(["--force", "--deep", "--sign", "-"]).arg(&app))?;
    crate::run(Command::new("ln").args(["-s", "/Applications"]).arg(stage.join("Applications")))?;
    let dmg = dist().join("falatide-macos.dmg");
    // The strongest format, which every system since macOS 10.15 opens.
    crate::run(
        Command::new("hdiutil")
            .args(["create", "-ov", "-format", "ULMO", "-volname", "Falatide", "-srcfolder"])
            .arg(&stage)
            .arg(&dmg),
    )?;
    Ok(dmg)
}

/// The iPhone app for a device or the simulator.
fn ios(simulator: bool) -> Result<PathBuf> {
    env::set_var("IPHONEOS_DEPLOYMENT_TARGET", IOS_MIN);
    let (triple, platform) =
        if simulator { ("aarch64-apple-ios-sim", "iPhoneSimulator") } else { ("aarch64-apple-ios", "iPhoneOS") };
    let program = build(Some(triple))?;
    let stage = dist().join(triple);
    fresh(&stage)?;
    // An ipa is a zip file whose app lies in a folder with this name.
    let app = stage.join(if simulator { "Falatide.app" } else { "Payload/Falatide.app" });
    copy(&program, &app.join("falatide"))?;
    let (small, names) = small::assets()?;
    names.iter().try_for_each(|f| copy(&small.join(f), &app.join("assets").join(f)))?;
    papers(&app, triple)?;
    for (name, size) in [("Icon60@2x", 120), ("Icon60@3x", 180), ("Icon76@2x~ipad", 152), ("Icon83.5@2x~ipad", 167)] {
        write(&app.join(format!("{name}.png")), &images::png(size, Shape::Full))?;
    }
    let icons = |names: &str| {
        format!("<dict><key>CFBundlePrimaryIcon</key><dict><key>CFBundleIconFiles</key><array>{names}</array></dict></dict>")
    };
    let phone = icons("<string>Icon60</string>");
    let tablet = icons("<string>Icon60</string><string>Icon76</string><string>Icon83.5</string>");
    let info = plist(&format!(
        "<key>LSRequiresIPhoneOS</key><true/>
<key>MinimumOSVersion</key><string>{IOS_MIN}</string>
<key>CFBundleSupportedPlatforms</key><array><string>{platform}</string></array>
<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
<key>UILaunchScreen</key><dict/>
<key>UIRequiredDeviceCapabilities</key><array><string>arm64</string><string>metal</string></array>
<key>UISupportedInterfaceOrientations</key><array><string>UIInterfaceOrientationPortrait</string><string>UIInterfaceOrientationLandscapeLeft</string><string>UIInterfaceOrientationLandscapeRight</string></array>
<key>CFBundleIcons</key>{phone}
<key>CFBundleIcons~ipad</key>{tablet}
"
    ));
    write(&app.join("Info.plist"), info.as_bytes())?;
    if simulator {
        crate::run(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app))?;
    }
    let (name, inside) = if simulator {
        ("falatide-ios-simulator.zip", "Falatide.app")
    } else {
        ("falatide-ios-unsigned.ipa", "Payload")
    };
    let out = dist().join(name);
    let _ = std::fs::remove_file(&out);
    crate::run(Command::new("zip").current_dir(stage).args(["-qry9"]).arg(&out).arg(inside))?;
    Ok(out)
}
