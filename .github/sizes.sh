#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# sizes.sh FOLDER: every package in FOLDER with its size, and an error if one is over the limit. The limit is not a size to
# fill: what is not needed at the start is fetched when it is needed.
set -euo pipefail
cd "$1"
limit=512000000 bad=0
echo "| Package | MB of $((limit / 1000000)) |" && echo '| --- | --- |'
for file in falatide-*; do
  size=$(stat -c %s "$file")
  awk -v f="$file" -v s="$size" 'BEGIN { printf "| %s | %.1f |\n", f, s / 1e6 }'
  if [ "$size" -gt "$limit" ]; then
    echo "::error::$file has $size bytes, and $limit are allowed" >&2
    bad=1
  fi
done
exit $bad
