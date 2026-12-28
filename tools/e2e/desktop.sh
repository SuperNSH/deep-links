#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."

platform=$1
app=$2
LOG=$(mktemp)
OUTPUT=$(mktemp)
. tools/e2e/lib.sh

logs() {
  find "$HOME/.local/share" "$HOME/Library/Application Support" "$HOME/AppData" \
    -type f -name app.log -path '*e2e*' 2> /dev/null | head -n 1 || true
}
read_log() {
  local file
  file=$(logs)
  if [ -n "$file" ]; then cat "$file" > "$LOG"; else cat "$OUTPUT" > "$LOG"; fi
}
dump_log() {
  cat "$LOG"
  echo "--- process output"
  cat "$OUTPUT"
}

pid=
stop_app() {
  if [ "$platform" = macos ]; then
    pkill -f "$app/Contents/MacOS" || true
  elif [ -n "$pid" ]; then
    kill "$pid" 2> /dev/null || true
    wait "$pid" 2> /dev/null || true
  fi
}
trap stop_app EXIT

if [ "$platform" = macos ]; then
  open -n -a "$app" nshlinks://orders/1
else
  "$app" nshlinks://orders/1 > "$OUTPUT" 2>&1 &
  pid=$!
fi
wait_for "initial custom nshlinks://orders/1"
wait_for "listening"
sleep 3

if [ "$platform" = macos ]; then
  open -a "$app" nshlinks://orders/2
else
  "$app" nshlinks://orders/2 >> "$OUTPUT" 2>&1 &
fi
wait_for "next custom nshlinks://orders/2"
once "next custom nshlinks://orders/2"
once "initial custom nshlinks://orders/1"
if grep -qF "$MARK next custom nshlinks://orders/1" "$LOG"; then
  echo "the launch link came again from next()" >&2
  exit 1
fi
echo "$platform: the launch link and a link while running were delivered once each"
