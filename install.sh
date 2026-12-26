#!/usr/bin/bash
# Installs an already built Traflet. Build first (as yourself, not root):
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
if ! systemctl is-active --quiet traflet && pgrep -x 'traflet-collect|traflet-collect' >/dev/null; then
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
install -Dm644 "$here/packaging/traflet.service" /etc/systemd/system/traflet.service
install -Dm644 "$here/packaging/traflet.desktop" /usr/local/share/applications/traflet.desktop
install -Dm644 "$here/packaging/traflet.svg" /usr/local/share/icons/hicolor/scalable/apps/traflet.svg

# Keep the history recorded while trying it out.
for old in "$home/.cache/traflet-dev/usage.db" "$home/.cache/traflet-dev/usage.db"; do
    if [[ ! -e /var/lib/traflet/usage.db && -f $old ]]; then
        # Read as the user, so a link there cannot expose a root-only file.
        install -Dm644 /dev/null /var/lib/traflet/usage.db
        runuser -u "$SUDO_USER" -- cat -- "$old" >/var/lib/traflet/usage.db
        echo "Copied earlier history from $old"
    fi
done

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
