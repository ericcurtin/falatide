#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# try-iphone.sh ZIP FOLDER [RELEASE]: starts the game in the iPhone simulator of this Mac, takes a picture of the title, of the
# first round, of its result and of a round sideways, and looks for a crash. Pictures and logs go to FOLDER.
set -eu
zip=$1
mkdir -p "$2"
out=$(cd "$2" && pwd)
id=io.github.ericcurtin.falatide
work=$(mktemp -d)
ditto -x -k "$zip" "$work"
version=$(plutil -extract CFBundleShortVersionString raw "$work/Falatide.app/Info.plist")
echo "version: $version"
if [ -n "${3:-}" ] && [ "$version" != "${3#v}" ]; then
  echo "::error::iPhone: this is $version and not $3"
  exit 1
fi

# The newest system, and of its phones the first one.
phone=$(xcrun simctl list devices available --json | jq -r '
  [.devices | to_entries[] | select(.key | test("iOS")) | {system: (.key | [scan("[0-9]+") | tonumber]), all: .value}]
  | sort_by(.system) | reverse | [.[].all[] | select(.name | startswith("iPhone"))][0] | "\(.udid) \(.name)"')
echo "phone: $phone"
phone=${phone%% *}
test "$phone" != null
xcrun simctl boot "$phone"
xcrun simctl bootstatus "$phone" -b
# What the game writes goes to the log of the system.
xcrun simctl spawn "$phone" log stream --level default --style compact --predicate 'process == "falatide"' \
  >"$out/log.txt" 2>&1 &
stream=$!
trap 'kill "$stream" 2>/dev/null; xcrun simctl shutdown "$phone"' EXIT
xcrun simctl install "$phone" "$work/Falatide.app"

fail() {
  echo "::error::iPhone: $1"
  xcrun simctl io "$phone" screenshot "$out/failed.png" || true
  find ~/Library/Logs/DiagnosticReports -name 'falatide*' -newer "$work" -exec cp {} "$out" \; || true
  tail -n 60 "$out"/*.txt "$out"/*.err || true
  exit 1
}

# start NAME OPTIONS...: the program is a process of this Mac.
start() {
  name=$1
  shift
  began=$(date +%s)
  answer=$(xcrun simctl launch --terminate-running-process --stdout="$out/$name.out" --stderr="$out/$name.err" \
    "$phone" "$id" "$@") || fail "$name does not start"
  pid=${answer##* }
}

lives() {
  kill -0 "$pid" 2>/dev/null || fail "the game ended by itself, $1"
}

# shows NAME: a picture as soon as there is more than mist, which is one colour and makes a small file.
shows() {
  for _ in $(seq 90); do
    lives "before the $1"
    xcrun simctl io "$phone" screenshot "$out/$1.png" 2>/dev/null
    if [ "$(wc -c <"$out/$1.png")" -gt 400000 ]; then
      echo "$1: something to see after $(($(date +%s) - began)) s"
      return
    fi
    sleep 2
  done
  fail "nothing but mist, $1"
}

again() {
  sleep "$2"
  lives "in the $1"
  xcrun simctl io "$phone" screenshot "$out/$1.png" 2>/dev/null
}

start title
shows title
again title 10

saves=$(xcrun simctl get_app_container "$phone" "$id" data)/Documents/try
start round --from en --to pt --unit u01 --stage 1 --save "$saves" --auto --pace
shows round
again round 15
# The game plays by itself, and the stage is in the save as soon as the result comes.
for _ in $(seq 400); do
  lives "in the round"
  if grep -q '"stages":{"u01":1' "$saves/save.json" 2>/dev/null; then break; fi
  sleep 1
done
grep -q '"stages":{"u01":1' "$saves/save.json" || fail "the round has no end"
echo "round: in the save after $(($(date +%s) - began)) s"
again next 1
# Its result is gone before a busy Mac has a picture of it, but this one stays.
start result --from en --to pt --page result
shows result
again result 10

# Nothing can turn this phone from outside, but a copy that knows no upright picture starts sideways.
app=$work/Falatide.app
plutil -replace UISupportedInterfaceOrientations -json '["UIInterfaceOrientationLandscapeRight"]' "$app/Info.plist"
codesign --force --sign - "$app"
xcrun simctl install "$phone" "$app"
start side --from en --to pt --unit u01 --stage 1 --auto
shows side
again side 15
# The picture may be that of the upright phone.
high=$(sips -g pixelHeight "$out/side.png" | awk 'END { print $2 }')
wide=$(sips -g pixelWidth "$out/side.png" | awk 'END { print $2 }')
if [ "$high" -gt "$wide" ]; then sips --rotate 270 "$out/side.png" >/dev/null; fi

if grep -hE 'panicked at|fatal runtime error' "$out/log.txt" "$out"/*.err; then fail "it says that it broke"; fi
if [ -n "$(find ~/Library/Logs/DiagnosticReports -name 'falatide*' -newer "$work")" ]; then fail "there is a crash report"; fi
echo "What the system calls an error or a fault, and how often:"
sed -nE 's/^.* (E|F)  falatide\[[^]]*\] /\1 /p' "$out/log.txt" | cut -c1-200 | sort | uniq -c | sort -rn | head -20
echo "the game runs on this phone"
