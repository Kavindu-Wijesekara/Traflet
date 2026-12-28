<img src="packaging/icons/128x128/traflet.png" width="96" alt="">

# Traflet

See how much data each app used, day by day, on Linux, and what is using the
network right now. It counts with eBPF, keeps everything on your computer, and
never blocks or changes traffic.

![Today's usage by hour and by app](screenshots/history.png)

![Live view](screenshots/now.png)

(The screenshots show sample data.)

## What it does

- Daily and hourly totals per app, with plain names.
- Separate totals and monthly limits for each network, such as home and office.
- Internet and local traffic told apart.
- A live view, and details of what a program is and where it ran from.
- A panel and desktop widget for KDE Plasma 6.

## Requirements

- A 64-bit Intel or AMD computer.
- systemd, cgroup v2 and Linux 5.8 or later.
- WebKitGTK 4.1 for the window (the package brings it in).
- NetworkManager, to show network names. Without it you see device names.

## Install

> This is a beta. The packages are built and tested on GitHub, but installing them
> has not been tried on Fedora, Debian, Ubuntu, openSUSE or Arch yet. Please
> [report problems](https://github.com/Kavindu-Wijesekara/Traflet/issues).

Download the package for your system from the
[releases page](https://github.com/Kavindu-Wijesekara/Traflet/releases), then:

    sudo apt install ./traflet_*.deb            # Debian, Ubuntu, Mint
    sudo dnf install ./traflet-*.rpm            # Fedora
    sudo zypper install ./traflet-*.rpm         # openSUSE (asks about the unsigned package)
    sudo pacman -U ./traflet-*.pkg.tar.zst      # Arch

**Then restart the computer.** (Logging out is not always enough.) Only members of the `traflet` group may read the
history. The installer adds you to it; to add someone else:

    sudo usermod -aG traflet NAME

Remove it with your package manager. The history stays in `/var/lib/traflet`
(`apt purge` deletes it).

## What is recorded

For each app: bytes received and sent, by day and hour, the network used, and the
program's path and working folder. Never its command line, the addresses it
talked to, or anything inside the traffic. Nothing leaves your computer.

Everyone in the `traflet` group sees the whole record, other accounts' programs
included.

## Limits

- Totals read a little below a network card's own counter.
- A program that ends within about 2 seconds may have no path or folder.
- "Local" means a private, link-local, multicast or broadcast address at the
  other end. The monthly limit counts internet traffic only.
- A single network's limit counts only what was recorded on it.
- Wired networks are told apart only by their connection name.
- Virtual machine traffic is not counted. Containers appear as one row.
- Nothing is counted while the service is stopped.

## Check on it

    systemctl status traflet
    journalctl -u traflet

## How it works

- `traflet-ebpf`: kernel programs that count packet sizes per app.
- `traflet-collector`: a root service that saves the counts in
  `/var/lib/traflet/usage.db`.
- `app`: the window (Tauri and Svelte).
- `widget`: the KDE Plasma widget, fed by `traflet-status`.
- `traflet-core`: reading and totals shared by the window and the widget.

## Build from source

Needs stable Rust 1.96 or newer, nightly Rust with `rust-src`, `bpf-linker`,
Node 24, and the WebKitGTK 4.1, GTK 3 and librsvg development packages.

    export CARGO_TARGET_DIR=~/.cache/traflet-target
    cargo build --release
    cd app && npm ci && CARGO_TARGET_DIR=~/.cache/traflet-tauri-target npm run tauri build -- --no-bundle

Then `sudo bash install.sh` (and `sudo bash uninstall.sh` to remove it). To make
the packages instead, install [nFPM](https://nfpm.goreleaser.com) and run
`bash packaging/build.sh`.

## Releasing

    sh packaging/version.sh 0.2.0-beta.2

Update `CHANGELOG.md`, commit, then push a tag of the same name with a `v` in
front. GitHub builds the packages and publishes the release.

## Licence

Some tool icons come from [Simple Icons](https://simpleicons.org) (CC0). The
brands are trademarks of their owners.

[MIT](LICENSE). The kernel programs in `traflet-ebpf` are also available under
the [GPL-2.0](traflet-ebpf/LICENSE-GPL2), as the kernel expects.
