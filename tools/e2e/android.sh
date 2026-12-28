#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."

apk=$1
package=dev.supernsh.deeplinks.e2e
LOG=$(mktemp)
. tools/e2e/lib.sh

adb install -r "$apk"
trap 'adb uninstall $package > /dev/null || true' EXIT

since=
read_log() { adb logcat -d -T "$since" -s nsh > "$LOG"; }
dump_log() {
  cat "$LOG"
  echo "--- crashes"
  adb logcat -d -T "$since" -s AndroidRuntime DEBUG | tail -n 80
}
open_link() {
  adb shell "am start -a android.intent.action.VIEW -c android.intent.category.BROWSABLE -d '$1' $package" > /dev/null
}
mark() {
  since=$(adb shell "date '+%m-%d %H:%M:%S.000'" | tr -d '\r')
}
cold_start() {
  adb shell am force-stop $package
  sleep 2
  mark
  open_link "$1"
}

cold_start nshlinks://orders/1
wait_for "initial custom nshlinks://orders/1"
wait_for "listening"
open_link nshlinks://orders/2
wait_for "next custom nshlinks://orders/2"
open_link https://example.com/orders/3
wait_for "next app https://example.com/orders/3"
once "next app https://example.com/orders/3"
once "next custom nshlinks://orders/2"

cold_start https://example.com/orders/4
wait_for "initial app https://example.com/orders/4"
wait_for "listening"
once "initial app https://example.com/orders/4"
if grep -qF "$MARK next " "$LOG"; then
  echo "the launch link came again from next()" >&2
  dump_log >&2
  exit 1
fi
echo "android: custom scheme and App Links arrive cold and while running, once each"
