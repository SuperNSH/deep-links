#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."

udid=$1
app=$2
package=dev.supernsh.deeplinks.e2e
approval=com.apple.launchservices.schemeapproval
key="com.apple.CoreSimulator.CoreSimulatorBridge-->nshlinks"
LOG=$(mktemp)
. tools/e2e/lib.sh

# why: simctl openurl of a custom scheme stops at an "Open in?" alert until the scheme is approved.
xcrun simctl spawn "$udid" defaults write $approval "$key" -string $package
xcrun simctl install "$udid" "$app"
cleanup() {
  xcrun simctl uninstall "$udid" $package || true
  xcrun simctl spawn "$udid" defaults delete $approval "$key" || true
}
trap cleanup EXIT

started=$(date '+%Y-%m-%d %H:%M:%S')
# why: "log stream" can attach after the app's first lines on a slow simulator; "log show" reads them back.
read_log() {
  xcrun simctl spawn "$udid" log show --start "$started" --info --style compact --predicate 'eventMessage CONTAINS "NSH_LINKS_E2E"' > "$LOG"
}
dump_log() {
  cat "$LOG"
  xcrun simctl spawn "$udid" log show --start "$started" --info --style compact --predicate 'processImagePath CONTAINS[c] "links"' | tail -n 200
}

xcrun simctl openurl "$udid" nshlinks://orders/1
wait_for "initial custom nshlinks://orders/1"
wait_for "listening"
sleep 3
xcrun simctl openurl "$udid" nshlinks://orders/2
wait_for "next custom nshlinks://orders/2"
once "next custom nshlinks://orders/2"
once "initial custom nshlinks://orders/1"
echo "ios: the launch link and a link while running were delivered once each"
