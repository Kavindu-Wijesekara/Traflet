# Traflet

Shows how much data each app used, day by day, and what is using it right now.
For Fedora (and likely other Linux with cgroup v2 and BTF).

## How it works

- `traflet-ebpf`: kernel programs that count packet sizes per app. They never
  block or change traffic.
- `traflet-collector`: a root service that reads the counters and saves daily
  totals in `/var/lib/traflet/usage.db`.
- `traflet-gui`: the window.

The history is readable by every user account on the computer.

## Build

Needs stable Rust 1.96 or newer, nightly Rust with `rust-src`, and `bpf-linker`.

    CARGO_TARGET_DIR=~/.cache/traflet-target cargo build --release

## Install and remove

    sudo bash install.sh
    sudo bash uninstall.sh          # add --purge to delete the history too

## Check on it

    systemctl status traflet
    journalctl -u traflet

## Limits

- Totals read a little below a network card's own counter.
- Virtual machine traffic is not counted. Containers appear as one row.
- Nothing is counted while the service is stopped.
