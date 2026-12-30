#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."

target=$1
out=$2
mkdir -p "$out"
if [ "$target" = ios-simulator ]; then
  # why: NSH's iOS package builds NSH's own crates from source.
  git clone --quiet --depth 1 --branch "${NSH_VERSION:-v0.12.0}" https://github.com/longbridge/nsh "$out/nsh-src"
  mkdir -p tools/e2e-app/.cargo
  {
    echo "[patch.crates-io]"
    for crate in "$out"/nsh-src/crates/nsh-*; do
      echo "$(basename "$crate") = { path = \"$crate\" }"
    done
  } > tools/e2e-app/.cargo/config.toml
fi
abi=()
[ "$target" != android ] || abi=(--abi "${ANDROID_ABI:-x86_64}")
cd tools/e2e-app
nsh package App.tsx --target "$target" ${abi[@]+"${abi[@]}"} --app-version 0.1.0 --build 1 --out "$out/package"
ls "$out/package"
