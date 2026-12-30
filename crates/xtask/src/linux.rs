// SPDX-License-Identifier: Apache-2.0
//! The AppImage and the deb package. Build on the oldest system they should run on.

use crate::{
    assets, copy, dist, fetch, fresh,
    icon::Shape,
    images,
    package::{self, HOME, ID},
    root, target_dir, write, Result,
};
use std::{
    env::consts::ARCH,
    fs,
    os::unix::fs::{symlink, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};

const SUMMARY: &str = "A seaside game that teaches languages";
/// The small program at the head of an AppImage that mounts the rest.
const RUNTIME: &str = "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-";
const RUNTIME_SHA256: [(&str, &str); 2] = [
    ("x86_64", "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"),
    ("aarch64", "00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444"),
];

pub fn package() -> Result<Vec<PathBuf>> {
    let program = package::build(None)?;
    Ok(vec![app_image(&program)?, deb(&program)?])
}

/// The program and all it needs, below `usr`.
fn install(program: &Path, usr: &Path) -> Result {
    // The game looks for its assets beside the real place of the program.
    copy(program, &usr.join("lib/falatide/falatide"))?;
    assets::copy(&assets::shipped()?, &usr.join("lib/falatide/assets"))?;
    crate::make_dir(&usr.join("bin"))?;
    symlink("../lib/falatide/falatide", usr.join("bin/falatide")).map_err(|e| format!("bin/falatide: {e}"))?;
    let desktop = format!(
        "[Desktop Entry]
Type=Application
Name=Falatide
Comment={SUMMARY}
Comment[pt]=Um jogo à beira-mar que ensina línguas
Comment[pt_BR]=Um jogo à beira-mar que ensina idiomas
Comment[es]=Un juego junto al mar que enseña idiomas
Exec=falatide
Icon={ID}
Categories=Game;Education;Languages;
StartupWMClass={ID}
"
    );
    write(&usr.join(format!("share/applications/{ID}.desktop")), desktop.as_bytes())?;
    for size in [48, 128, 256, 512] {
        let icon = usr.join(format!("share/icons/hicolor/{size}x{size}/apps/{ID}.png"));
        write(&icon, &images::png(size, Shape::Rounded))?;
    }
    package::papers(&usr.join("share/doc/falatide"), "host")
}

fn deb(program: &Path) -> Result<PathBuf> {
    let tree = dist().join("deb");
    fresh(&tree)?;
    install(program, &tree.join("usr"))?;
    copy(&root().join("NOTICE"), &tree.join("usr/share/doc/falatide/copyright"))?;
    let arch = if ARCH == "aarch64" { "arm64" } else { "amd64" };
    // The window toolkit opens all but the first three by itself, so they are not in the program's own list.
    let version = package::version();
    let control = format!(
        "Package: falatide
Version: {version}
Architecture: {arch}
Maintainer: The Falatide authors <noreply@github.com>
Depends: libc6 (>= 2.35), libasound2t64 | libasound2, libudev1, libvulkan1, libwayland-client0, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2
Recommends: mesa-vulkan-drivers, libasound2-plugins | pipewire-alsa
Section: education
Priority: optional
Homepage: {HOME}
Description: {SUMMARY}
 Wash up in a seaside town whose words were taken by a big tide, and bring
 it back to life word by word.
"
    );
    write(&tree.join("DEBIAN/control"), control.as_bytes())?;
    let deb = dist().join(format!("falatide-linux-{ARCH}.deb"));
    let strongest = ["--root-owner-group", "-Zxz", "-z9", "-Sextreme", "--build"];
    crate::run(Command::new("dpkg-deb").args(strongest).arg(&tree).arg(&deb))?;
    Ok(deb)
}

fn app_image(program: &Path) -> Result<PathBuf> {
    let tree = dist().join("AppDir");
    fresh(&tree)?;
    install(program, &tree.join("usr"))?;
    write(&tree.join(format!("{ID}.png")), &images::png(256, Shape::Rounded))?;
    let link = |to: &str, name: &str| symlink(to, tree.join(name)).map_err(|e| format!("{name}: {e}"));
    link("usr/bin/falatide", "AppRun")?;
    link(&format!("{ID}.png"), ".DirIcon")?;
    link(&format!("usr/share/applications/{ID}.desktop"), &format!("{ID}.desktop"))?;

    let runtime = target_dir().join(format!("appimage-runtime-{ARCH}"));
    let (_, sum) =
        RUNTIME_SHA256.into_iter().find(|(a, _)| *a == ARCH).ok_or("no AppImage runtime for this machine")?;
    fetch::file(&format!("{RUNTIME}{ARCH}"), sum, &runtime)?;
    let squash = target_dir().join("falatide.squashfs");
    crate::run(Command::new("mksquashfs").arg(&tree).arg(&squash).args([
        "-noappend",
        "-root-owned",
        "-no-progress",
        "-quiet",
        // The largest blocks there are: the game reads its files whole.
        "-b",
        "1M",
        "-comp",
        "zstd",
        "-Xcompression-level",
        "22",
    ]))?;
    let mut bytes = fs::read(&runtime).map_err(|e| e.to_string())?;
    bytes.extend(fs::read(&squash).map_err(|e| e.to_string())?);
    let out = dist().join(format!("falatide-linux-{ARCH}.AppImage"));
    write(&out, &bytes)?;
    fs::set_permissions(&out, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    Ok(out)
}
