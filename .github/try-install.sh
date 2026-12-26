#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# try-install.sh FOLDER: installs from the packages in FOLDER as a player does, updates, and removes the game again.
set -eux
cd "$(dirname "$0")/.."
packages=$(cd "$1" && pwd)
(cd "$packages" && if command -v sha256sum; then sha256sum falatide-*.*; else shasum -a 256 falatide-*.*; fi >SHA256SUMS)
HOME=$(mktemp -d)
export HOME FALATIDE_FROM="$packages"
unset XDG_DATA_HOME

if [ "$(uname -s)" = Darwin ]; then
  package=falatide-macos.dmg
  saves="$HOME/Library/Application Support/Falatide"
  game=${FALATIDE_TO:-/Applications}/Falatide.app
  program=$game/Contents/MacOS/falatide
else
  package=falatide-linux-$(uname -m).AppImage
  saves=$HOME/.local/share/falatide
  game=$HOME/.local/lib/falatide
  program=$HOME/.local/bin/falatide
fi
mkdir -p "$saves"
echo kept >"$saves/kept.txt"

# The second time is an update.
for _ in 1 2; do
  sh install.sh
  test "$("$program" --version)" = "falatide $FALATIDE_VERSION"
done
"$program" --help | grep Falatide

# A damaged package changes nothing.
bad=$(mktemp -d)
cp "$packages/SHA256SUMS" "$bad"
cp "$packages/$package" "$bad"
echo x >>"$bad/$package"
if FALATIDE_FROM=$bad sh install.sh; then exit 1; fi
test "$("$program" --version)" = "falatide $FALATIDE_VERSION"
rm -r "$bad"

# As the guide tells it, and with nothing left but the saves.
sh -s -- --uninstall <install.sh
test ! -e "$game"
test "$(cat "$saves/kept.txt")" = kept
rm -r "$saves"
test -z "$(find "$HOME" -iname '*falatide*')"
rm "$packages/SHA256SUMS"
