#!/bin/sh
# Prints the version. With an argument, sets it everywhere first:
#   sh packaging/version.sh 0.2.0-beta.2
set -eu
cd "$(dirname "$0")/.."
if [ -n "${1:-}" ]; then
    echo "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+(-(alpha|beta|rc)\.[0-9]+)?$' || {
        echo "Not a version such as 1.2.3 or 1.2.3-rc.1: $1" >&2
        exit 1
    }
    for file in traflet-*/Cargo.toml app/src-tauri/Cargo.toml; do
        sed -i "0,/^version = \".*\"/s//version = \"$1\"/" "$file"
    done
    sed -i "0,/\"version\": \".*\"/s//\"version\": \"$1\"/" app/src-tauri/tauri.conf.json
    sed -i "0,/\"Version\": \".*\"/s//\"Version\": \"$1\"/" widget/package/metadata.json
    (cd app && npm version "$1" --no-git-tag-version --allow-same-version >/dev/null)
    cargo update --workspace --offline --quiet
    cargo update --workspace --offline --quiet --manifest-path app/src-tauri/Cargo.toml
    cargo update --workspace --offline --quiet --manifest-path traflet-ebpf/Cargo.toml
fi
sed -n 's/.*"version": "\([^"]*\)".*/\1/p' app/src-tauri/tauri.conf.json
