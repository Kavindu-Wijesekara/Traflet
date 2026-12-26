#!/bin/sh
# Stops the service when the package is removed, not when it is upgraded
# (rpm passes 1 and deb passes "upgrade" for that).
case "${1:-}" in
    1 | upgrade | failed-upgrade) exit 0 ;;
esac
if [ -d /run/systemd/system ]; then
    systemctl disable --now traflet.service || true
fi
