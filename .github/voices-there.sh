#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# voices-there.sh TABLE: whether every pack that phones fetch voices from is published, and as long as its blocks together.
set -euo pipefail
awk '/^pack = /{gsub(/"/, "", $3); url = $3; sum = 0} /^  \["/{gsub(/[],]/, " "); sum += $2} /^\]$/{print url, sum}' "$1" |
  while read -r url bytes; do
    there=$(curl -fsSL --retry 5 --range 0-0 --dump-header - --output /dev/null "$url" | tr -d '\r' |
      sed -nE 's#^content-range: bytes 0-0/##Ip' | tail -n 1) || true
    if [ "$there" != "$bytes" ]; then
      echo "::error::$url should have $bytes bytes, and there are ${there:-none}"
      exit 1
    fi
    echo "$url: $bytes bytes"
  done
