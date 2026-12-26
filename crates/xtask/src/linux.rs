// SPDX-License-Identifier: Apache-2.0
//! The AppImage and the deb package. The AppImage carries WebKitGTK and what it needs, because
//! plain desktops do not have it. Build on the oldest system it should run on.

use crate::{
    copy, dist, fresh,
    icon::Shape,
    images, output,
    package::{self, HOME, ID, SUMMARY, VERSION},
    root, target_dir, write, Result,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    env::consts::ARCH,
    fs,
    os::unix::fs::{symlink, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};

/// The small program at the head of an AppImage that mounts the rest.
const RUNTIME: &str = "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-";
const RUNTIME_SHA256: [(&str, &str); 2] = [
    ("x86_64", "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"),
    ("aarch64", "00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444"),
];

/// Libraries every desktop has, and which must match its C library, graphics driver, sound server
/// or fonts.
const FROM_SYSTEM: [&str; 41] = [
    "ld-linux",
    "libc.so",
    "libm.so",
    "libdl.so",
    "librt.so",
    "libpthread.so",
    "libresolv.so",
    "libutil.so",
    "libanl.so",
    "libnss_",
    "libBrokenLocale.so",
    "libstdc++.so",
    "libgcc_s.so",
    "libGL.so",
    "libEGL.so",
    "libGLdispatch.so",
    "libGLX.so",
    "libOpenGL.so",
    "libGLESv2.so",
    "libdrm.so",
    "libgbm.so",
    "libglapi.so",
    "libwayland-",
    "libX11.so",
    "libX11-xcb.so",
    "libxcb.so",
    "libxcb-",
    "libXau.so",
    "libXdmcp.so",
    "libasound.so",
    "libpulse.so",
    "libpulsecommon",
    "libfontconfig.so",
    "libfreetype.so",
    "libharfbuzz.so",
    "libfribidi.so",
    "libexpat.so",
    "libz.so",
    "libdbus-1.so",
    "libsystemd.so",
    "libudev.so",
];

/// What Web Audio needs to reach the speakers.
const SOUND: [&str; 12] = [
    "alsa",
    "app",
    "audioconvert",
    "audiorate",
    "audioresample",
    "autodetect",
    "coreelements",
    "interleave",
    "playback",
    "pulseaudio",
    "typefindfunctions",
    "volume",
];

const APP_RUN: &str = r#"#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
here=$(dirname "$(readlink -f "$0")")
# WebKit finds its helper programs relative to this folder.
cd "$here/usr" || exit 1
cache="${XDG_CACHE_HOME:-$HOME/.cache}/falatide"
mkdir -p "$cache"
export GST_PLUGIN_SYSTEM_PATH_1_0=lib/gstreamer-1.0 GST_PLUGIN_PATH_1_0= GST_REGISTRY_1_0="$cache/gstreamer.bin" GST_REGISTRY_FORK=no
export GDK_PIXBUF_MODULE_FILE=lib/pixbuf-loaders.cache GTK_IM_MODULE_FILE=lib/immodules.cache GTK_PATH=lib/gtk-3.0
export GIO_MODULE_DIR=lib/gio GIO_USE_VFS=local GSETTINGS_BACKEND=memory GSETTINGS_SCHEMA_DIR=share/glib-2.0/schemas
export XDG_DATA_DIRS="${XDG_DATA_DIRS:-/usr/local/share:/usr/share}:$here/usr/share"
exec bin/falatide "$@"
"#;

pub fn package() -> Result<Vec<PathBuf>> {
    let program = package::build(None)?;
    Ok(vec![app_image(&program)?, deb(&program)?])
}

fn share(base: &Path) -> Result {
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
Categories=Education;Languages;
StartupWMClass=falatide
"
    );
    write(&base.join(format!("share/applications/{ID}.desktop")), desktop.as_bytes())?;
    for size in [48, 128, 256, 512] {
        let icon = base.join(format!("share/icons/hicolor/{size}x{size}/apps/{ID}.png"));
        write(&icon, &images::png(size, Shape::Rounded))?;
    }
    package::papers(&base.join("share/doc/falatide"), "host")
}

fn deb(program: &Path) -> Result<PathBuf> {
    let tree = dist().join("deb");
    fresh(&tree)?;
    copy(program, &tree.join("usr/bin/falatide"))?;
    share(&tree.join("usr"))?;
    copy(&root().join("NOTICE"), &tree.join("usr/share/doc/falatide/copyright"))?;
    let arch = if ARCH == "aarch64" { "arm64" } else { "amd64" };
    let control = format!(
        "Package: falatide
Version: {VERSION}
Architecture: {arch}
Maintainer: The Falatide authors <noreply@github.com>
Depends: libwebkit2gtk-4.1-0, libgtk-3-0t64 | libgtk-3-0, libxdo3, libc6 (>= 2.35), gstreamer1.0-plugins-base, gstreamer1.0-plugins-good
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
    crate::run(Command::new("dpkg-deb").args(["--root-owner-group", "-Zxz", "--build"]).arg(&tree).arg(&deb))?;
    Ok(deb)
}

fn app_image(program: &Path) -> Result<PathBuf> {
    let tree = dist().join("AppDir");
    fresh(&tree)?;
    let usr = tree.join("usr");
    let lib = usr.join("lib");
    let system = PathBuf::from(format!("/usr/lib/{ARCH}-linux-gnu"));
    copy(program, &usr.join("bin/falatide"))?;
    share(&usr)?;

    // Each entry is a file on this system and its place in the AppImage.
    let mut parts: Vec<(PathBuf, PathBuf)> = Vec::new();
    let webkit = system.join("webkit2gtk-4.1");
    let helpers = lib.join(format!("{ARCH}-linux-gnu/webkit2gtk-4.1"));
    for name in ["WebKitWebProcess", "WebKitNetworkProcess", "injected-bundle/libwebkit2gtkinjectedbundle.so"] {
        parts.push((webkit.join(name), helpers.join(name)));
    }
    for name in SOUND {
        let file = format!("gstreamer-1.0/libgst{name}.so");
        parts.push((system.join(&file), lib.join(&file)));
    }
    let loaders = "gdk-pixbuf-2.0/2.10.0/loaders/libpixbufloader-svg.so";
    parts.push((system.join(loaders), lib.join("pixbuf-loader-svg.so")));
    for name in ["im-ibus.so", "im-fcitx5.so", "im-wayland.so", "im-cedilla.so", "im-xim.so"] {
        let from = system.join("gtk-3.0/3.0.0/immodules").join(name);
        if from.is_file() {
            parts.push((from, lib.join("gtk-3.0/3.0.0/immodules").join(name)));
        }
    }
    let mut sources: Vec<PathBuf> = parts.iter().map(|(from, _)| from.clone()).collect();
    sources.push(program.to_path_buf());
    for (name, from) in libraries(&sources)? {
        parts.push((from, lib.join(name)));
    }
    for (from, to) in &parts {
        copy(from, to)?;
        fs::set_permissions(to, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }

    // An rpath, unlike LD_LIBRARY_PATH, does not reach a browser that the game opens.
    for file in parts.iter().map(|(_, to)| to.as_path()).chain([usr.join("bin/falatide").as_path()]) {
        let depth = file.parent().and_then(|p| p.strip_prefix(&usr).ok()).map_or(0, |p| p.components().count());
        let rpath = format!("$ORIGIN/{}lib", "../".repeat(depth));
        output(Command::new("patchelf").args(["--set-rpath", &rpath]).arg(file))?;
    }
    move_webkit(&lib, &webkit)?;

    let query = system.join("gdk-pixbuf-2.0/gdk-pixbuf-query-loaders");
    let cache = output(Command::new(query).arg(system.join(loaders)))?;
    write(&lib.join("pixbuf-loaders.cache"), &relocate(&cache, &system.join(loaders), "lib/pixbuf-loader-svg.so"))?;
    let modules = system.join("gtk-3.0/3.0.0/immodules");
    let query = system.join("libgtk-3-0/gtk-query-immodules-3.0");
    let mut query = Command::new(query);
    query.args(parts.iter().map(|(from, _)| from).filter(|p| p.starts_with(&modules)));
    write(&lib.join("immodules.cache"), &relocate(&output(&mut query)?, &modules, "lib/gtk-3.0/3.0.0/immodules"))?;
    crate::make_dir(&lib.join("gio"))?;
    let schemas = usr.join("share/glib-2.0/schemas");
    for file in fs::read_dir("/usr/share/glib-2.0/schemas").map_err(|e| e.to_string())?.flatten() {
        if file.file_name().to_string_lossy().starts_with("org.gtk.Settings") {
            copy(&file.path(), &schemas.join(file.file_name()))?;
        }
    }
    crate::run(Command::new("glib-compile-schemas").arg(&schemas))?;
    credits(&parts, &usr.join("share/doc"))?;

    let run = tree.join("AppRun");
    write(&run, APP_RUN.as_bytes())?;
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    write(&tree.join(format!("{ID}.png")), &images::png(256, Shape::Rounded))?;
    let link = |to: &str, name: &str| symlink(to, tree.join(name)).map_err(|e| format!("{name}: {e}"));
    link(&format!("{ID}.png"), ".DirIcon")?;
    link(&format!("usr/share/applications/{ID}.desktop"), &format!("{ID}.desktop"))?;
    pack(&tree)
}

/// Everything the files load, by name, apart from what the system provides.
fn libraries(files: &[PathBuf]) -> Result<BTreeMap<String, PathBuf>> {
    let mut found = BTreeMap::new();
    for file in files {
        for line in output(Command::new("ldd").arg(file))?.lines() {
            let Some((name, rest)) = line.trim().split_once(" => ") else { continue };
            if FROM_SYSTEM.iter().any(|s| name.starts_with(s)) {
                continue;
            }
            let path = rest.split(" (").next().unwrap_or_default();
            if !path.starts_with('/') {
                return Err(format!("{} needs {name}, which is not installed", file.display()));
            }
            found.insert(name.to_string(), PathBuf::from(path));
        }
    }
    Ok(found)
}

/// WebKit has the folder of its helper programs built in. The new path has the same length and is
/// relative to the folder that AppRun starts the game in.
fn move_webkit(lib: &Path, folder: &Path) -> Result {
    let from = folder.to_string_lossy().into_owned();
    let to = from.replacen("/usr", "././", 1);
    let library = lib.join("libwebkit2gtk-4.1.so.0");
    let mut bytes = fs::read(&library).map_err(|e| format!("{}: {e}", library.display()))?;
    let places: Vec<usize> =
        bytes.windows(from.len()).enumerate().filter(|(_, w)| *w == from.as_bytes()).map(|(i, _)| i).collect();
    if places.is_empty() {
        return Err(format!("{} does not mention {from}", library.display()));
    }
    for at in places {
        bytes[at..at + to.len()].copy_from_slice(to.as_bytes());
    }
    write(&library, &bytes)
}

fn relocate(cache: &str, from: &Path, to: &str) -> Vec<u8> {
    let lines = cache.lines().filter(|l| !l.starts_with('#'));
    lines.map(|l| l.replace(&*from.to_string_lossy(), to) + "\n").collect::<String>().into_bytes()
}

/// Copies the licences of the packages the libraries come from and lists their sources.
fn credits(parts: &[(PathBuf, PathBuf)], doc: &Path) -> Result {
    let mut packages = BTreeSet::new();
    for (from, _) in parts {
        let real = fs::canonicalize(from).map_err(|e| format!("{}: {e}", from.display()))?;
        // dpkg may know a file only by the name it had before /lib became a link to /usr/lib.
        let old = real.to_string_lossy().replacen("/usr/lib/", "/lib/", 1);
        let owner = output(Command::new("dpkg").arg("-S").arg(&real))
            .or_else(|_| output(Command::new("dpkg").args(["-S", &old])))?;
        packages.insert(owner.split(": ").next().unwrap_or_default().to_string());
    }
    let mut list = String::from(
        "This AppImage contains unchanged libraries from these Ubuntu packages, apart from the paths they
look in for other files. Each has its licence next to this list. Their source is at the address
given, and the Falatide authors will help anyone who cannot get it there.

To use a changed library, unpack the AppImage with --appimage-extract, replace the file in
squashfs-root/usr/lib and start squashfs-root/AppRun.

",
    );
    for package in packages {
        let info = "${binary:Package}\t${source:Package}\t${source:Version}";
        let info = output(Command::new("dpkg-query").args(["-W", "-f", info, &package]))?;
        let mut info = info.split('\t');
        let mut next = || info.next().unwrap_or_default().trim().to_string();
        let (binary, source, version) = (next(), next(), next());
        let name = binary.split(':').next().unwrap_or_default();
        list += &format!("{name}: https://launchpad.net/ubuntu/+source/{source}/{version}\n");
        copy(&Path::new("/usr/share/doc").join(name).join("copyright"), &doc.join(name).join("copyright"))?;
    }
    write(&doc.join("falatide/LIBRARIES.txt"), list.as_bytes())
}

fn pack(tree: &Path) -> Result<PathBuf> {
    let runtime = target_dir().join(format!("appimage-runtime-{ARCH}"));
    let (_, sum) =
        RUNTIME_SHA256.into_iter().find(|(a, _)| *a == ARCH).ok_or("no AppImage runtime for this machine")?;
    let good = || output(Command::new("sha256sum").arg(&runtime)).is_ok_and(|o| o.starts_with(sum));
    if !good() {
        let url = format!("{RUNTIME}{ARCH}");
        crate::run(Command::new("curl").args(["-fsSL", "--retry", "3", "-o"]).arg(&runtime).arg(url))?;
        if !good() {
            return Err("the AppImage runtime has the wrong checksum".into());
        }
    }
    let squash = target_dir().join("falatide.squashfs");
    crate::run(Command::new("mksquashfs").arg(tree).arg(&squash).args([
        "-noappend",
        "-root-owned",
        "-no-progress",
        "-quiet",
        "-comp",
        "zstd",
        "-Xcompression-level",
        "19",
    ]))?;
    let mut bytes = fs::read(&runtime).map_err(|e| e.to_string())?;
    bytes.extend(fs::read(&squash).map_err(|e| e.to_string())?);
    let out = dist().join(format!("falatide-linux-{ARCH}.AppImage"));
    write(&out, &bytes)?;
    fs::set_permissions(&out, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    Ok(out)
}
