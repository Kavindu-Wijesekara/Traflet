#!/usr/bin/bash
# Removes Traflet. History is kept unless you pass --purge.
#   sudo bash uninstall.sh [--purge]
set -euo pipefail

[[ $EUID -eq 0 ]] || { echo "Run with: sudo bash uninstall.sh" >&2; exit 1; }
systemctl disable --now traflet 2>/dev/null || true
rm -rf /usr/share/plasma/plasmoids/org.traflet.widget
rm -f /usr/local/bin/traflet /usr/local/bin/traflet-collector /usr/local/bin/traflet-status \
    /etc/systemd/system/traflet.service /usr/local/share/applications/traflet.desktop \
    /usr/local/share/icons/hicolor/*/apps/traflet.png /etc/sysusers.d/traflet.conf
systemctl daemon-reload
if [[ ${1:-} == --purge ]]; then
    rm -rf /var/lib/traflet
    echo "Removed, history included."
else
    echo "Removed. History is still in /var/lib/traflet."
fi
