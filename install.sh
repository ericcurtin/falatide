#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Installs Falatide for you alone, on macOS and Linux, without administrator rights.
#
#   curl -fsSL https://github.com/ericcurtin/falatide/releases/latest/download/install.sh | sh
#
# Run it again to update. To remove the game, end the line with:  | sh -s -- --uninstall
# FALATIDE_FROM can name another place with the packages and SHA256SUMS: an address or a folder.
# FALATIDE_TO can name another folder than Applications on a Mac.

# Everything is in functions, so a download that was cut off does nothing.
set -eu

project=https://github.com/ericcurtin/falatide
id=io.github.ericcurtin.falatide

say() { printf '%s\n' "$*"; }
stop() {
  printf 'Falatide: %s\n' "$*" >&2
  exit 1
}
has() { command -v "$1" >/dev/null 2>&1; }

get() { curl -fsSL --retry 3 --proto '=https,file' --proto-redir '=https' -o "$2" "$1"; }

# Finds the newest release once, so that all files come from the same one.
find_release() {
  from=${FALATIDE_FROM:-}
  case $from in
    '')
      page=$(curl -fsSLI --retry 3 --proto '=https' -o /dev/null -w '%{url_effective}' "$project/releases/latest") ||
        stop "github.com cannot be reached. Is there an internet connection?"
      case $page in
        */releases/tag/*) from=$project/releases/download/${page##*/} ;;
        *) stop "there is no release yet: $project/releases" ;;
      esac
      ;;
    https://*) ;;
    *) from=file://$(cd "$from" && pwd) || stop "$FALATIDE_FROM is not a folder" ;;
  esac
}

# Downloads a file into the work folder and compares it with SHA256SUMS.
fetch() {
  get "$from/SHA256SUMS" "$work/SHA256SUMS" || stop "the list of checksums could not be downloaded from $from"
  want=$(awk -v name="$1" '$2 == name { print $1 }' "$work/SHA256SUMS")
  [ "${#want}" = 64 ] || stop "$1 is not in the list of checksums, so nothing was installed"
  say "Downloading $1 ..."
  get "$from/$1" "$work/$1" || stop "$1 could not be downloaded from $from"
  if has sha256sum; then sum=$(sha256sum "$work/$1"); else sum=$(shasum -a 256 "$work/$1"); fi
  [ "${sum%% *}" = "$want" ] || stop "$1 does not match its checksum, so nothing was installed. Try again."
}

# The work folder goes away whatever happens.
begin() {
  work=$(mktemp -d "$1/.falatide.XXXXXX") || stop "nothing can be written to $1"
  trap 'tidy' EXIT
  trap 'exit 1' HUP INT TERM
}
tidy() {
  [ -z "${disk:-}" ] || hdiutil detach -quiet "$disk" >/dev/null 2>&1 || :
  rm -rf "$work"
}

done_installing() {
  say "Installed $version in $1. To remove it, run the same line again with: | sh -s -- --uninstall"
  say "Start it like any other program or with: $2"
}

mac_places() {
  apps=${FALATIDE_TO:-}
  [ -z "$apps" ] || return 0
  # An app that is there already stays where it is.
  for apps in /Applications "$HOME/Applications"; do
    [ ! -d "$apps/Falatide.app" ] || return 0
  done
  apps=/Applications
  [ -w "$apps" ] || apps=$HOME/Applications
}

mac_install() {
  # A shell for Intel programs says x86_64 on every Mac.
  [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] || stop "Falatide needs a Mac with Apple silicon (M1 or later)."
  [ "$(sw_vers -productVersion | cut -d. -f1)" -ge 13 ] || stop "Falatide needs macOS 13 or later."
  mac_places
  mkdir -p "$apps"
  [ -w "$apps" ] || stop "$apps/Falatide.app belongs to another user. Remove it first."
  begin "$apps"
  fetch falatide-macos.dmg
  mkdir "$work/disk"
  disk=$work/disk
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$disk" "$work/falatide-macos.dmg" >/dev/null 2>&1 ||
    stop "the disk image cannot be opened"
  cp -R "$disk/Falatide.app" "$work/Falatide.app"
  codesign --verify --deep "$work/Falatide.app" 2>/dev/null || stop "the app is damaged, so nothing was installed"
  version=$("$work/Falatide.app/Contents/MacOS/falatide" --version) || stop "the app does not start on this Mac"
  # The old app goes only when the new one is ready.
  [ ! -e "$apps/Falatide.app" ] || mv "$apps/Falatide.app" "$work/old.app"
  mv "$work/Falatide.app" "$apps/Falatide.app"
  done_installing "$apps" "open -a Falatide"
}

mac_remove() {
  mac_places
  [ -d "$apps/Falatide.app" ] || stop "it is not installed"
  rm -rf "$apps/Falatide.app"
  say "Removed $apps/Falatide.app. Your progress is still in $HOME/Library/Application Support/Falatide"
}

linux_places() {
  home=$HOME/.local/lib/falatide
  share=${XDG_DATA_HOME:-$HOME/.local/share}
  link=$HOME/.local/bin/falatide
  menu=$share/applications/$id.desktop
}

linux_refresh() {
  if has update-desktop-database; then update-desktop-database -q "$share/applications" 2>/dev/null || :; fi
}

linux_install() {
  case $(uname -m) in
    x86_64 | amd64) cpu=x86_64 ;;
    aarch64 | arm64) cpu=aarch64 ;;
    *) stop "there is no package for the processor $(uname -m)." ;;
  esac
  linux_places
  mkdir -p "${home%/*}" "${link%/*}" "${menu%/*}"
  begin "${home%/*}"
  package=falatide-linux-$cpu.AppImage
  fetch "$package"
  chmod +x "$work/$package"
  # Unpacked it needs no FUSE.
  (cd "$work" && "./$package" --appimage-extract >/dev/null) || stop "the package cannot be unpacked"
  program=usr/lib/falatide/falatide
  if ! version=$("$work/squashfs-root/$program" --version 2>"$work/error"); then
    if ldd --version 2>&1 | grep -qi musl; then
      stop "this Linux is built on musl (such as Alpine), and Falatide needs one with glibc."
    fi
    missing=$(ldd "$work/squashfs-root/$program" 2>&1 | awk '/not found/ { print $1 }' | sort -u | xargs)
    case $(cat "$work/error") in
      *GLIBC*) stop "this Linux is too old. It needs glibc 2.35, as in Ubuntu 22.04, Debian 12 or Fedora 36." ;;
    esac
    [ -z "$missing" ] || stop "this system lacks $missing. Install that with your package manager and run this again."
    stop "the program does not start here: $(cat "$work/error")"
  fi
  [ ! -e "$home" ] || mv "$home" "$work/old"
  mv "$work/squashfs-root" "$home"
  ln -sf "$home/$program" "$link"
  for size in 48 128 256 512; do
    icon=icons/hicolor/${size}x$size/apps
    mkdir -p "$share/$icon"
    cp "$home/usr/share/$icon/$id.png" "$share/$icon/"
  done
  sed "s|^Exec=.*|Exec=\"$home/$program\"|" "$home/usr/share/applications/$id.desktop" >"$menu"
  linux_refresh
  done_installing "$home" "$(on_path)"
  vulkan || say "No Vulkan graphics driver was found, and Falatide needs one. Install it with your package manager, for example mesa-vulkan-drivers."
}

on_path() {
  case :$PATH: in
    *:"${link%/*}":*) printf falatide ;;
    *) printf %s "$link" ;;
  esac
}

# The loader, and a driver for it.
vulkan() {
  found=
  for file in /usr/lib/libvulkan.so.1 /usr/lib64/libvulkan.so.1 /usr/lib/*/libvulkan.so.1 /lib64/libvulkan.so.1; do
    [ ! -e "$file" ] || found=yes
  done
  [ -n "$found" ] || return 1
  for file in /usr/share/vulkan/icd.d/*.json /etc/vulkan/icd.d/*.json /usr/local/share/vulkan/icd.d/*.json; do
    [ ! -e "$file" ] || return 0
  done
  return 1
}

linux_remove() {
  linux_places
  [ -d "$home" ] || stop "it is not installed by this script"
  rm -rf "$home"
  rm -f "$link" "$menu" "$share"/icons/hicolor/*/apps/"$id.png"
  linux_refresh
  say "Removed $home. Your progress is still in $share/falatide"
}

main() {
  [ -n "${HOME:-}" ] || stop "HOME is not set"
  case $(uname -s) in
    Darwin) system=mac ;;
    Linux) system=linux ;;
    *) stop "this script is for macOS and Linux. For other systems see $project" ;;
  esac
  case ${1:-} in
    '')
      has curl || stop "curl is missing. Install it with your package manager."
      find_release
      "${system}_install"
      ;;
    --uninstall) "${system}_remove" ;;
    *) stop "unknown option $1. There is only --uninstall." ;;
  esac
}

main "$@"
