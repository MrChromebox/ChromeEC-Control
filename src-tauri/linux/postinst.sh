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

# Drop older rule names so upgrades pick up the 70- uaccess ordering.
rm -f /usr/lib/udev/rules.d/99-chrultrabook-cros-ec.rules \
  /lib/udev/rules.d/99-chrultrabook-cros-ec.rules \
  /usr/lib/udev/rules.d/70-chrultrabook-cros-ec.rules \
  /lib/udev/rules.d/70-chrultrabook-cros-ec.rules

if command -v udevadm >/dev/null; then
  udevadm control --reload-rules || true
  udevadm trigger --subsystem-match=misc --sysname-match=cros_ec || true
  udevadm trigger --subsystem-match=hwmon || true
  udevadm trigger --subsystem-match=leds || true
fi

exit 0
