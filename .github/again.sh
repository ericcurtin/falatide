#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# again.sh ci|iphone RUN: tries the Mac job of a run again if there was no machine for it, and for no other reason.
# again.sh first: a release needs a Mac now, so the iPhone test no longer waits for one.
set -eu

if [ "$1" = first ]; then
  gh run list --workflow iphone --status queued --json databaseId --jq '.[].databaseId' | while read -r run; do
    echo "The iPhone test $run makes room. The next release is tried anyway."
    gh run cancel "$run" || true
  done
  exit 0
fi

workflow=$1 run=$2
case $workflow in ci) job=apple ;; iphone) job=iphone ;; *) exit 1 ;; esac
stop() {
  echo "$1"
  exit 0
}

# Name, end and number of steps of every job that was not green or skipped.
bad=$(gh api --paginate "repos/$GH_REPO/actions/runs/$run/jobs" \
  --jq '.jobs[] | select(.conclusion | IN("success", "skipped") | not) | "\(.name) \(.conclusion) \(.steps | length)"')
echo "Not green: $bad"
[ "$bad" = "$job cancelled 0" ] || stop "This is no lack of Mac machines."

if [ "$workflow" = ci ]; then
  # A run that starts again takes the place of one that waits, so it must not when there is a newer one.
  newest=$(gh run list --workflow ci --branch main --event push --limit 1 --json databaseId --jq '.[0].databaseId')
else
  newest=$(gh run list --workflow iphone --limit 30 --json databaseId,conclusion \
    --jq 'map(select(.conclusion != "skipped"))[0].databaseId')
  release=$(gh run list --workflow ci --branch main --event push --limit 1 --json status,conclusion \
    --jq '.[0] | "\(.status) \(.conclusion)"')
  [ "$release" = "completed success" ] || stop "A release is on its way ($release), and it comes first."
fi
[ "$newest" = "$run" ] || stop "Run $newest is newer."
gh run rerun "$run" --failed
