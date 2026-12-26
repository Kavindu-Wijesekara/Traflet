# Traflet

Shows how much data each app used, day by day, and what is using it right now.
For Fedora (and likely other Linux with cgroup v2 and BTF).

## How it works

- `traflet-ebpf`: kernel programs that count packet sizes per app. They never
  block or change traffic.
- `traflet-collector`: a root service that reads the counters and saves daily
  totals in `/var/lib/traflet/usage.db`, along with the network used and each
  program's path and working folder (never its command line).
- `app`: the window (Tauri).
- `widget`: the KDE Plasma panel widget, fed by `traflet-status`.
- `traflet-core`: reading and totals shared by the window and the widget.

The history, folder names included, is readable by every user account on the
computer.

## Build

Needs stable Rust 1.96 or newer, nightly Rust with `rust-src`, and `bpf-linker`.

    CARGO_TARGET_DIR=~/.cache/traflet-target cargo build --release

The window also needs `webkit2gtk4.1-devel librsvg2-devel libappindicator-gtk3-devel`
and Node:

    cd app && npm ci
    CARGO_TARGET_DIR=~/.cache/traflet-tauri-target npm run tauri build -- --no-bundle

## Install and remove

    sudo bash install.sh
    sudo bash uninstall.sh          # add --purge to delete the history too

## Check on it

    systemctl status traflet
    journalctl -u traflet

## Limits

- Totals read a little below a network card's own counter.
- A program that ends within about 2 seconds may have no path or folder.
- "Local" means a private, link-local, multicast or broadcast address at the
  other end. Traffic from before this was recorded counts as internet. The
  monthly limit counts internet traffic only.
- A limit can be set for one network (by its label) or for all of them. A single
  network's limit counts only what was recorded on it.
- Wired networks are told apart only by their connection name.
- Virtual machine traffic is not counted. Containers appear as one row.
- Nothing is counted while the service is stopped.
