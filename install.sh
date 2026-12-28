#!/usr/bin/bash
# Installs an already built Traflet from this source tree, under /usr/local.
# Most people should install a package from the releases page instead. Build first (as yourself, not root):
#   CARGO_TARGET_DIR=~/.cache/traflet-target cargo build --release
# then:  sudo bash install.sh
set -euo pipefail

[[ $EUID -eq 0 && -n ${SUDO_USER:-} ]] || { echo "Run with: sudo bash install.sh" >&2; exit 1; }
here=$(cd "$(dirname "$0")" && pwd)
home=$(getent passwd "$SUDO_USER" | cut -d: -f6)
build=${TRAFLET_BUILD:-$home/.cache/traflet-target}/release

for bin in traflet-collector traflet-status; do
    [[ -x $build/$bin ]] || { echo "Not built: $build/$bin" >&2; exit 1; }
done

window=$home/.cache/traflet-tauri-target/release/traflet
[[ -x $window ]] || { echo "Not built: $window" >&2; exit 1; }

# A copy started by hand would count the same traffic into another database.
if ! systemctl is-active --quiet traflet && pgrep -x 'traflet-collect' >/dev/null; then
    echo "A collector is running in a terminal. Stop it with Ctrl+C, then run this again." >&2
    exit 1
fi

install -Dm755 "$window" /usr/local/bin/traflet
install -Dm755 "$build/traflet-status" /usr/local/bin/traflet-status
# Panel widget, for all users. Replaced whole, so removed files do not linger.
widget=/usr/share/plasma/plasmoids/org.traflet.widget
rm -rf "$widget"
(cd "$here/widget/package" && find . -type f -exec install -Dm644 {} "$widget/{}" \;)
install -Dm755 "$build/traflet-collector" /usr/local/bin/traflet-collector
sed 's#^ExecStart=/usr/bin/#ExecStart=/usr/local/bin/#' "$here/packaging/traflet.service" |
    install -Dm644 /dev/stdin /etc/systemd/system/traflet.service
install -Dm644 "$here/packaging/traflet.desktop" /usr/local/share/applications/traflet.desktop
for size in 48 64 128 256 512; do
    install -Dm644 "$here/packaging/icons/${size}x$size/traflet.png" \
        "/usr/local/share/icons/hicolor/${size}x$size/apps/traflet.png"
done

# Only members of the "traflet" group may read the history.
install -Dm644 "$here/packaging/traflet.sysusers" /etc/sysusers.d/traflet.conf
systemd-sysusers /etc/sysusers.d/traflet.conf
if ! id -nG "$SUDO_USER" | grep -qw traflet; then
    usermod -aG traflet "$SUDO_USER"
    echo "Added $SUDO_USER to the traflet group. Restart the computer before opening Traflet."
fi

if command -v restorecon >/dev/null; then
    restorecon -R /usr/local/bin/traflet /usr/local/bin/traflet-collector /etc/systemd/system/traflet.service /var/lib/traflet 2>/dev/null || true
fi
systemctl daemon-reload
systemctl enable traflet
systemctl restart traflet
sleep 3
if systemctl is-active --quiet traflet; then
    echo "Traflet is recording. Open \"Traflet\" from the app menu."
    echo "Panel widget: right-click the panel, Add or Manage Widgets, Traflet."
else
    echo "The service did not start:" >&2
    journalctl -u traflet -n 15 --no-pager >&2
    exit 1
fi
