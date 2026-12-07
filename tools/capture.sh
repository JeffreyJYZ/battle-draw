#!/usr/bin/env bash
# Capture a settled frame of Battle Draw to PNG without stealing focus.
# Usage: tools/capture.sh [out.png]
set -euo pipefail
cd "$(dirname "$0")/.."

out="${1:-capture.png}"

before=$(osascript -e 'tell application "System Events" to get name of first process whose frontmost is true')
echo "frontmost before: $before"

RUNE_OPEN_INACTIVE=1 cargo run --quiet -- --snap "$out" --settle >/tmp/battle-draw-capture.log 2>&1 || {
  cat /tmp/battle-draw-capture.log
  exit 1
}

after=$(osascript -e 'tell application "System Events" to get name of first process whose frontmost is true')
echo "frontmost after: $after"

if [ "$before" != "$after" ]; then
  echo "FAIL: frontmost app changed ($before -> $after)" >&2
  exit 1
fi

echo "wrote $out"
