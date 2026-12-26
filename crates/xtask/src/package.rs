// SPDX-License-Identifier: Apache-2.0
//! Release packages with names that stay the same between versions. None of them needs a paid
//! signing account.

use crate::{android, copy, dist, fresh, icon::Shape, images, licences, root, target_dir, write, Result};
use std::{
    env::{self, consts::ARCH},
    path::{Path, PathBuf},
    process::Command,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ID: &str = "io.github.ericcurtin.falatide";
pub const SUMMARY: &str = "A seaside game that teaches languages";
pub const HOME: &str = "https://github.com/ericcurtin/falatide";

pub fn run(target: &str) -> Result {
    let packages = match target {
        #[cfg(target_os = "linux")]
        "linux" => crate::linux::package()?,
        "windows" => vec![windows()?],
        "macos" => vec![macos()?],
        "android" => vec![android::package()?],
        "ios" => vec![ios(false)?],
        "ios-sim" => vec![ios(true)?],
        other => return Err(format!("unknown target {other}")),
    };
    packages.iter().for_each(|p| println!("{}", p.display()));
    Ok(())
}

/// Builds the program and returns its path.
pub fn build(triple: Option<&str>) -> Result<PathBuf> {
    let mut cargo = Command::new(env!("CARGO"));
    cargo.current_dir(root()).args(["build", "--release", "--locked", "-p", "falatide"]);
    let mut dir = target_dir();
    if let Some(t) = triple {
        cargo.args(["--target", t]);
        dir.push(t);
    }
    crate::run(&mut cargo)?;
    Ok(dir.join("release").join(if cfg!(windows) { "falatide.exe" } else { "falatide" }))
}

/// Our licence, the notice and the licences of all crates, as `dir/NAME.txt`.
pub fn papers(dir: &Path, triple: &str) -> Result {
    copy(&root().join("LICENSE"), &dir.join("LICENSE.txt"))?;
    copy(&root().join("NOTICE"), &dir.join("NOTICE.txt"))?;
    write(&dir.join("CRATES.txt"), licences::text(triple)?.as_bytes())
}

fn windows() -> Result<PathBuf> {
    let program = build(None)?;
    let stage = dist().join("windows");
    fresh(&stage)?;
    copy(&program, &stage.join("Falatide.exe"))?;
    papers(&stage, "host")?;
    write(&stage.join("falatide.ico"), &images::ico())?;
    // Without this mark the installer tool reads the script in an old code page.
    let script = [b"\xEF\xBB\xBF", include_bytes!("windows.nsi").as_slice()].concat();
    write(&stage.join("setup.nsi"), &script)?;
    let setup = dist().join(format!("falatide-windows-{ARCH}-setup.exe"));
    let tool = ["ProgramFiles(x86)", "ProgramFiles"]
        .iter()
        .filter_map(env::var_os)
        .map(|dir| Path::new(&dir).join("NSIS").join("makensis.exe"))
        .find(|p| p.is_file())
        .unwrap_or_else(|| "makensis".into());
    crate::run(
        Command::new(tool)
            .current_dir(&stage)
            .args(["-V2", "-WX"])
            .arg(format!("-DVERSION={VERSION}"))
            .arg(format!("-DHOME={HOME}"))
            .arg(format!("-DOUT={}", setup.display()))
            .arg("setup.nsi"),
    )?;
    Ok(setup)
}

fn plist(entries: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Falatide</string>
<key>CFBundleDisplayName</key><string>Falatide</string>
<key>CFBundleExecutable</key><string>falatide</string>
<key>CFBundleIdentifier</key><string>{ID}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{VERSION}</string>
<key>CFBundleVersion</key><string>{VERSION}</string>
<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>pt-PT</string><string>pt-BR</string><string>es</string></array>
{entries}</dict></plist>
"#
    )
}

/// The Mac app, signed for this machine only.
fn macos() -> Result<PathBuf> {
    env::set_var("MACOSX_DEPLOYMENT_TARGET", "12.0");
    let triple = "aarch64-apple-darwin";
    let program = build(Some(triple))?;
    let stage = dist().join("dmg");
    fresh(&stage)?;
    let app = stage.join("Falatide.app");
    copy(&program, &app.join("Contents/MacOS/falatide"))?;
    write(&app.join("Contents/Resources/falatide.icns"), &images::icns())?;
    papers(&app.join("Contents/Resources"), triple)?;
    let info = plist(
        "<key>CFBundleIconFile</key><string>falatide</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.education</string>
<key>NSHighResolutionCapable</key><true/>
",
    );
    write(&app.join("Contents/Info.plist"), info.as_bytes())?;
    crate::run(Command::new("codesign").args(["--force", "--deep", "--sign", "-"]).arg(&app))?;
    crate::run(Command::new("ln").args(["-s", "/Applications"]).arg(stage.join("Applications")))?;
    let dmg = dist().join("falatide-macos.dmg");
    crate::run(
        Command::new("hdiutil")
            .args(["create", "-ov", "-format", "UDZO", "-volname", "Falatide", "-srcfolder"])
            .arg(&stage)
            .arg(&dmg),
    )?;
    Ok(dmg)
}

/// The iPhone app for a device or the simulator.
fn ios(simulator: bool) -> Result<PathBuf> {
    env::set_var("IPHONEOS_DEPLOYMENT_TARGET", "15.0");
    let (triple, platform) =
        if simulator { ("aarch64-apple-ios-sim", "iPhoneSimulator") } else { ("aarch64-apple-ios", "iPhoneOS") };
    let program = build(Some(triple))?;
    let stage = dist().join(triple);
    fresh(&stage)?;
    // An ipa is a zip file whose app lies in a folder with this name.
    let app = stage.join(if simulator { "Falatide.app" } else { "Payload/Falatide.app" });
    copy(&program, &app.join("falatide"))?;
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
<key>MinimumOSVersion</key><string>15.0</string>
<key>CFBundleSupportedPlatforms</key><array><string>{platform}</string></array>
<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
<key>UILaunchScreen</key><dict/>
<key>UIRequiredDeviceCapabilities</key><array><string>arm64</string></array>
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
    crate::run(Command::new("zip").current_dir(stage).args(["-qry"]).arg(&out).arg(inside))?;
    Ok(out)
}
