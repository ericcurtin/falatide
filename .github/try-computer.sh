#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# try-computer.sh FOLDER [RELEASE]: installs a published release (the newest, or one such as v0.1.71) on this Linux, Mac or
# Windows as a player does, starts it, takes pictures of the screen with the title, the first round and a result, and looks
# for a crash. Pictures and logs go to FOLDER. A computer that cannot draw at all is told, and is no fault.
# FALATIDE_FROM can name a folder with packages that are not published yet, as for install.sh.
set -eu
mkdir -p "$1"
out=$(cd "$1" && pwd)
release=${2:-}
releases=https://github.com/ericcurtin/falatide/releases
if [ -z "$release" ] && [ -z "${FALATIDE_FROM:-}" ]; then
  release=$(curl -fsSL --retry 5 --retry-all-errors -o /dev/null -w '%{url_effective}' "$releases/latest")
  release=${release##*/}
fi
from=$releases/download/$release
work=$(mktemp -d)
saves=$work/saves
note=${GITHUB_STEP_SUMMARY:-/dev/null}

case $(uname -s) in
  Linux) system=linux ;;
  Darwin) system=mac ;;
  *) system=windows ;;
esac
if [ -n "${FALATIDE_FROM:-}" ]; then
  folder=$(cd "$FALATIDE_FROM" && pwd)
  [ "$system" != windows ] || folder=/$(cygpath -m "$folder")
  from=file://$folder
fi

# In the first minutes after a release some of its files may still be missing for GitHub.
case $system in
  linux) package=falatide-linux-$(uname -m).AppImage ;;
  mac) package=falatide-macos.dmg ;;
  windows) package=falatide-windows-setup.exe ;;
esac
for file in install.sh "$package"; do
  [ -z "$release" ] || curl -fsSIL --retry 45 --retry-delay 20 --retry-all-errors --retry-max-time 900 -o /dev/null "$from/$file"
done

case $system in
  linux)
    curl -fsSL --retry 3 "$from/install.sh" | FALATIDE_FROM=${FALATIDE_FROM:-$from} sh
    program=$HOME/.local/bin/falatide
    # The screen of a small laptop.
    export DISPLAY=:97
    Xvfb "$DISPLAY" -screen 0 1366x768x24 >/dev/null 2>&1 &
    screen=$!
    trap 'kill "$screen" 2>/dev/null || true' EXIT
    sleep 2
    ;;
  mac)
    curl -fsSL --retry 3 "$from/install.sh" | FALATIDE_FROM=${FALATIDE_FROM:-$from} sh
    program=/Applications/Falatide.app/Contents/MacOS/falatide
    ;;
  windows)
    curl -fsSL --retry 3 -o "$work/setup.exe" "$from/falatide-windows-setup.exe"
    # Without this the shell takes /S for a folder.
    MSYS_NO_PATHCONV=1 "$work/setup.exe" /S
    program=$(cygpath "$LOCALAPPDATA")/Programs/Falatide/Falatide.exe
    saves=$(cygpath -m "$saves")
    # On a new computer Windows asks about privacy, over the whole screen, and then opens the start menu.
    # shellcheck disable=SC2016 # The dollars are for PowerShell.
    powershell -NoProfile -Command '
      Get-Process CloudExperienceHost*, WWAHost, UserOOBEBroker, FirstLogonAnim -ErrorAction SilentlyContinue |
        ForEach-Object { "closed: $($_.Name)"; Stop-Process $_ -Force }
      Start-Sleep 15
      (New-Object -ComObject WScript.Shell).SendKeys("{ESC}")
      Get-Process | Where-Object MainWindowTitle | ForEach-Object { "open: $($_.Name), $($_.MainWindowTitle)" }' || true
    ;;
esac
machine="$system ${RUNNER_ARCH:-$(uname -m)}"
version=$("$program" --version | tr -d '\r')
echo "installed: $version"
if [ -n "$release" ] && [ "$version" != "falatide ${release#v}" ]; then
  echo "::error::$machine: '$version' was installed and not $release"
  exit 1
fi

picture() {
  case $system in
    linux) import -window root "$out/$1.png" ;;
    mac) screencapture -x "$out/$1.png" ;;
    windows)
      # shellcheck disable=SC2016 # The dollars are for PowerShell.
      FILE=$(cygpath -w "$out/$1.png") powershell -NoProfile -Command '
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        # Before all other windows, and otherwise where the game put it.
        Add-Type -Namespace Win -Name Dow -MemberDefinition (
          "[DllImport(`"user32.dll`")] public static extern bool SetWindowPos(" +
          "IntPtr w, IntPtr after, int x, int y, int wide, int high, uint how);")
        Get-Process Falatide -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } |
          ForEach-Object { [void][Win.Dow]::SetWindowPos($_.MainWindowHandle, [IntPtr](-1), 0, 0, 0, 0, 3) }
        Start-Sleep 2
        $all = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $map = New-Object System.Drawing.Bitmap $all.Width, $all.Height
        [System.Drawing.Graphics]::FromImage($map).CopyFromScreen($all.Location, [System.Drawing.Point]::Empty, $all.Size)
        $map.Save($env:FILE)'
      ;;
  esac
}

fail() {
  echo "::error::$machine: $1"
  echo "**$machine: $1**" >>"$note"
  picture failed || true
  tail -n 60 "$out"/*.log || true
  exit 1
}

log() { sed 's/\x1b\[[0-9;]*m//g' "$out/$name.log"; }

stop() {
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
}

lives() {
  kill -0 "$pid" 2>/dev/null && return
  if log | grep -q 'Unable to find a GPU'; then
    echo "::warning::$machine: this computer cannot draw at all, so nothing was seen"
    echo "$machine: this computer cannot draw at all, so nothing was seen" >>"$note"
    exit 0
  fi
  fail "the game ended by itself, $1"
}

# start NAME OPTIONS...: until the place can be seen, however slowly this computer draws.
start() {
  name=$1
  shift
  "$program" --save "$saves" "$@" >"$out/$name.log" 2>&1 &
  pid=$!
  for _ in $(seq 400); do
    lives "before the $name"
    if log | grep -q 'the mist lifts'; then
      echo "$name: $(log | grep -o 'the mist lifts.*' | head -n 1)"
      return
    fi
    sleep 1
  done
  fail "nothing but mist, $name"
}

shows() {
  sleep "$2"
  lives "in the $1"
  # Taking a picture of the screen holds up the game, so its pace is told without these seconds.
  taken=$(date -u +%H:%M:%S)
  picture "$1"
  taken="$taken $(date -u +%H:%M:%S)"
  # A screen of one colour, or with a black window, makes a small file.
  [ "$(wc -c <"$out/$1.png")" -gt 150000 ] || fail "there is hardly anything in the picture, $1"
}

# The pictures of the whole round from when the mist is gone: how many, how many were late, and how sharp the last ones were.
pace() {
  log | awk -v taken="$taken" '
    function seconds(clock, part) { split(clock, part, ":"); return part[1] * 3600 + part[2] * 60 + part[3] }
    function after(word, i) { for (i = 1; i < NF; i++) if ($i == word) return $(i + 1) }
    BEGIN { split(taken, clock, " "); from = seconds(clock[1]); to = seconds(clock[2]) + 1 }
    { now = seconds(substr($1, 12, 12)) }
    / pictures start: / { gone = 1; behind += gsub(/@/, "@") }
    / late Round: / && gone {
      if (now >= from && now <= to) { held++; next }
      late++
      if (after("Round:") + 0 > longest) longest = after("Round:") + 0
    }
    / pace Round: / { all += after("Round:"); half = after("in"); share = $NF }
    END {
      if (!all) { print "the round has not told its pace"; exit }
      printf "%d pictures of the round after the mist, half of the last ones in %s ms, %d over 33.4 ms, longest %.1f ms, ", all - behind, half, late, longest
      printf "%d more while the screen was photographed, share of pixels at the end %s\n", held, share
    }'
}

start title
card=$(log | grep -o 'AdapterInfo {.*' | head -n 1 | cut -c1-200)
echo "$card"
shows title 20
stop

start round --from en --to pt --unit u01 --stage 1 --auto --pace
shows round 30
# The game plays by itself, and the stage is in the save as soon as it is won.
for _ in $(seq 900); do
  lives "in the round"
  if grep -q '"stages":{"u01":1' "$saves/save.json" 2>/dev/null; then break; fi
  sleep 1
done
grep -q '"stages":{"u01":1' "$saves/save.json" || fail "the round has no end"
pace=$(pace)
stop

start result --from en --to pt --page result
shows result 20
stop

# The game takes this picture itself, whatever else is on the screen, and then it ends by itself.
own=$out
[ "$system" != windows ] || own=$(cygpath -m "$out")
start own --from en --to pt --page result --shots 45 --out "$own"
for _ in $(seq 200); do
  kill -0 "$pid" 2>/dev/null || break
  sleep 1
done
wait "$pid" || fail "the game ended with $?"
mv "$out/01.png" "$out/own.png" || fail "the game took no picture"

if [ "$system" = windows ]; then
  # New programs stand there with their icons.
  powershell -NoProfile -Command '(New-Object -ComObject WScript.Shell).SendKeys("^{ESC}"); Start-Sleep 8' || true
  picture menu || true
fi

# Three pages that look alike are none of the game.
seen="and it was seen on the screen"
if cmp -s "$out/title.png" "$out/round.png" || cmp -s "$out/round.png" "$out/result.png"; then
  seen="but something else covers the screen, so only its own picture shows it"
  echo "::warning::$machine: the game plays, $seen"
fi

if grep -hE 'panicked at|fatal runtime error' "$out"/*.log; then fail "it says that it broke"; fi
echo "What the game warns of, and how often:"
for name in title round result own; do log; done | grep -E ' (WARN|ERROR) ' | sed 's/^[^ ]* *//' | cut -c1-200 | sort | uniq -c | sort -rn | head -20 || true
{
  echo "**$machine**, $("$program" --version): the game installs, draws, plays and ends, $seen"
  echo
  echo "- $card"
  echo "- $pace"
} | tee -a "$note"
