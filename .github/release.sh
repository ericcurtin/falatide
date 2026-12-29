#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# release.sh FOLDER: publishes the packages in FOLDER as one release of the commit they were built from, or nothing.
set -euo pipefail
tag=v$FALATIDE_VERSION
notes=$PWD/.github/release-notes.md
sizes=$PWD/.github/sizes.sh
voices=$PWD/.github/voices-there.sh
table=$PWD/content/voices.toml
cp install.sh "$1"
cd "$1"

want='falatide-android.apk
falatide-ios-simulator.zip
falatide-ios-unsigned.ipa
falatide-linux-aarch64.AppImage
falatide-linux-aarch64.deb
falatide-linux-x86_64.AppImage
falatide-linux-x86_64.deb
falatide-macos.dmg
falatide-windows-setup.exe
install.sh'
diff <(echo "$want") <(LC_ALL=C ls) || { echo "::error::The set of packages is not complete"; exit 1; }
while read -r file; do test -s "$file"; done <<<"$want"
"$sizes" . | tee -a "$GITHUB_STEP_SUMMARY"
"$voices" "$table"

# A job that runs again never makes a second release.
releases() { gh api --paginate "repos/$GH_REPO/releases" --jq "$1"; }
public=$(releases ".[] | select(.tag_name == \"$tag\" and .draft == false) | .id")
if [ -n "$public" ]; then
  echo "::notice::$tag is published already"
  exit 0
fi
drop_drafts() {
  releases ".[] | select(.tag_name == \"$tag\" and .draft) | .id" |
    while read -r id; do gh api -X DELETE "repos/$GH_REPO/releases/$id"; done
}
drop_drafts
trap drop_drafts ERR

# The token of a run may not release a commit when main has other workflows by now. The run of that newer commit may.
if gh api "repos/$GH_REPO/compare/$GITHUB_SHA...main" --jq '.files[].filename' | grep '^\.github/workflows/'; then
  echo "::error::The workflows changed on main while this ran, so only a newer run can publish"
  exit 1
fi

sha256sum -- * >SHA256SUMS
gh release create "$tag" --draft --target "$GITHUB_SHA" --title "Falatide $FALATIDE_VERSION" --notes-file "$notes" -- *

# What GitHub has must be what was built.
diff <(for file in *; do echo "$(sha256sum <"$file" | cut -d' ' -f1) $(stat -c %s "$file") $file"; done | sort -k 3) \
  <(releases ".[] | select(.tag_name == \"$tag\" and .draft) | .assets[] | select(.state == \"uploaded\") |
      \"\(.digest | ltrimstr(\"sha256:\")) \(.size) \(.name)\"" | sort -k 3)

# An older run that ends late does not take the place of a newer one.
newest=$( (releases '.[] | select(.draft == false and .prerelease == false) | .tag_name' && echo "$tag") | sort -V | tail -n 1)
latest=$([ "$newest" = "$tag" ] && echo true || echo false)
gh release edit "$tag" --draft=false --latest="$latest"
trap - ERR
test "$(gh api "repos/$GH_REPO/git/ref/tags/$tag" --jq .object.sha)" = "$GITHUB_SHA"
echo "Published $tag, latest: $latest" | tee -a "$GITHUB_STEP_SUMMARY"
