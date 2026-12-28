#!/bin/sh
# Runs after a package installs or upgrades Traflet.
set -e
systemd-sysusers traflet.conf

if [ -d /run/systemd/system ]; then
    systemctl daemon-reload
    systemctl enable traflet.service
    systemctl restart traflet.service || echo "Traflet's service did not start. See: journalctl -u traflet" >&2
fi

# Let whoever is installing read the history.
user=${SUDO_USER:-}
if [ -z "$user" ] && [ -n "${PKEXEC_UID:-}" ]; then
    user=$(id -nu "$PKEXEC_UID")
fi
if [ -n "$user" ] && [ "$user" != root ]; then
    usermod -aG traflet "$user"
    echo "Traflet: $user may now read the history. Restart the computer before opening it."
else
    echo "Traflet: run 'sudo usermod -aG traflet YOUR_NAME', then restart the computer, to see the history."
fi
