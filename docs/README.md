# ChromeEC Control documentation

These pages describe the 4.0.0 app. Screenshots are from a Banshee Chromebook running the released Linux package. Other boards hide pages and fields the EC does not report.

- [Install](install.md)
- [Overview](overview.md)
- [Fans](fans.md)
- [Battery](battery.md)
- [Power](power.md)
- [Keyboard](keyboard.md)
- [USB-C](usb-c.md)
- [Diagnostics](diagnostics.md)
- [Settings](settings.md)
- [About](about.md)

The GUI stays unprivileged. Linux talks to `/dev/cros_ec`. Windows talks to the CoolStar CrosEC driver, with `ectool` as fallback only.

Firmware flashing, CBI writes, GPIO, I2C, battery cutoff, and a max/100% fan override are not exposed. macOS is unsupported.
