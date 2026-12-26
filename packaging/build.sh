#!/usr/bin/bash
# Builds Traflet and makes the .deb, .rpm and Arch packages in dist/.
# Needs stable and nightly Rust, bpf-linker, Node, the WebKitGTK headers and nfpm.
set -euo pipefail
cd "$(dirname "$0")/.."
umask 022
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
window_target=${TAURI_TARGET_DIR:-$PWD/target/tauri}

cargo build --release --locked
(cd app && npm ci && CARGO_TARGET_DIR=$window_target npm run tauri build -- --no-bundle)

rm -rf dist
mkdir -p dist/bin
cp "$CARGO_TARGET_DIR"/release/{traflet-collector,traflet-status} "$window_target"/release/traflet dist/bin/
strip dist/bin/*

export VERSION
VERSION=$(sed -n 's/.*"version": "\([^"]*\)".*/\1/p' app/src-tauri/tauri.conf.json)
for packager in deb rpm archlinux; do
    "${NFPM:-nfpm}" package --config packaging/nfpm.yaml --packager "$packager" --target dist/
done
rm -rf dist/bin
(cd dist && sha256sum -- * >SHA256SUMS)
ls -l dist
