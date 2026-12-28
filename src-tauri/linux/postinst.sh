#!/bin/sh
# Create the cros_ec group used by the udev rule, then reload device permissions.
set -e

if ! getent group cros_ec >/dev/null; then
  if command -v groupadd >/dev/null; then
    groupadd --system cros_ec
  elif command -v addgroup >/dev/null; then
    addgroup --system cros_ec
  fi
fi

if command -v udevadm >/dev/null; then
  udevadm control --reload-rules || true
  udevadm trigger --subsystem-match=misc --sysname-match=cros_ec || true
fi

exit 0
