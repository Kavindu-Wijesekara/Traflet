#!/usr/bin/bash
# Puts the build tools on a fresh Ubuntu 22.04 container (run as root). The
# oldest system supported, so that the binaries also start on newer ones.
# Afterwards: source /opt/traflet-build/env
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
tools=/opt/traflet-build
nightly=nightly-2026-12-26
mkdir -p "$tools/bin"

apt-get update -q
apt-get install -qy --no-install-recommends build-essential ca-certificates curl file git pkg-config xz-utils zstd \
    libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libssl-dev

# Downloads a file and refuses it unless it is the one expected.
fetch() {
    curl -fsSL --retry 3 -o "$1" "$2"
    echo "$3  $1" | sha256sum -c -
}
cd "$tools"
fetch bpf-linker.tar.zst https://github.com/aya-rs/bpf-linker/releases/download/v0.13.0/bpf-linker-x86_64-unknown-linux-musl.tar.zst \
    0e9b2b30f68898177f1cb6f0ecbfa909a82479473a49a0ef66529fd088e3e410
tar --zstd -xf bpf-linker.tar.zst -C bin
fetch node.tar.xz https://nodejs.org/dist/v24.13.0/node-v24.13.0-linux-x64.tar.xz \
    e798599612f4bb71333a3397ab0d095fd62214e115aea45aa858a145fc72d67e
mkdir -p node && tar -xf node.tar.xz -C node --strip-components=1
fetch nfpm.tar.gz https://github.com/goreleaser/nfpm/releases/download/v2.49.2/nfpm_2.49.2_Linux_x86_64.tar.gz \
    494554fc9105c0bcea5c5e8e6cb9b4ac155ff5b22f27501c9e9e8d8803ca1c15
tar -xzf nfpm.tar.gz -C bin nfpm

export RUSTUP_HOME=$tools/rustup CARGO_HOME=$tools/cargo
fetch rustup-init https://static.rust-lang.org/rustup/archive/1.29.4/x86_64-unknown-linux-gnu/rustup-init \
    dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
chmod +x rustup-init
./rustup-init -y --no-modify-path --profile minimal --default-toolchain 1.96.1 -c clippy
"$CARGO_HOME/bin/rustup" toolchain install "$nightly" --profile minimal -c rust-src

cat >env <<END
export RUSTUP_HOME=$RUSTUP_HOME CARGO_HOME=$CARGO_HOME TRAFLET_NIGHTLY=$nightly
export PATH=$tools/bin:$tools/node/bin:$CARGO_HOME/bin:\$PATH
END
