#!/bin/sh
# The history stays, unless a Debian package is purged.
if [ "${1:-}" = purge ]; then
    rm -rf /var/lib/traflet
fi
if [ -d /run/systemd/system ]; then
    systemctl daemon-reload || true
fi
