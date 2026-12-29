# ChromeEC Control

ChromeEC Control is a Chrome EC diagnostics and tuning utility for ChromeOS devices running Windows or Linux. It talks to the Embedded Controller through a typed backend, keeps the GUI unprivileged, and exposes fan, charge, keyboard, USB-C, and diagnostics controls in one window.

Inspired by/forked from: https://github.com/death7654/Chrultrabook-Tools

macOS is unsupported in this release.

![ChromeEC Control Overview on Banshee](docs/images/overview.png)

The window hides pages and controls the board does not report. A successful `GET_FEATURES` bitmap is authoritative, so a leftover host command does not show missing hardware.

## Features

- [Overview](docs/overview.md): board, EC RO/RW, chip, live tablet mode on convertibles, keyboard, thermals, fans, battery, and adapter
- [Fans](docs/fans.md): Default, Auto, and Custom (fixed RPM, fixed duty, or a temperature curve)
- [Battery](docs/battery.md): live charge, health, and pack identity
- [Power](docs/power.md): adapter status, idle/discharge/normal, charge limits, and a charge-current limit that lasts only for this boot
- [Keyboard](docs/keyboard.md): backlight, RGB, and Vivaldi/Fn top-row when the board reports them
- [USB-C](docs/usb-c.md): per-port PD status and S5 USB charge mode
- [Diagnostics](docs/diagnostics.md): battery, CBI, EC chip/protocol/console, panic, PD, temperatures, boot timestamps, and coreboot logs
- [Settings](docs/settings.md): autostart, tray, custom fan profile at boot, and LEDs when present
- [About](docs/about.md): package version and `git describe --tags --dirty`

Full page notes and screenshots are in [docs/](docs/README.md).

Windows remaps keys through CoolStar CrosKB. Linux remapping stays with desktop settings, hwdb, or keyd.

Firmware flashing, CBI writes, GPIO, I2C, battery cutoff, and a max/100% fan override are not exposed.

## Install

Download packages from the [4.0.0 release](https://github.com/MrChromebox/ChromeEC-Control/releases/tag/4.0.0). See [docs/install.md](docs/install.md) for Linux permissions, Windows driver setup, and source builds.

### Debian / Ubuntu

```
sudo apt install ./chrome-ec-control_*_amd64.deb
```

### Fedora

```
sudo dnf install ./chrome-ec-control-*.rpm
```

### Windows

1. Install CoolStar’s Chrome EC driver from [coolstar/driverinstallers](https://github.com/coolstar/driverinstallers/tree/master/crosec).
2. Install the MSI or NSIS package.

## License

GPL-3.0: https://github.com/MrChromebox/ChromeEC-Control/blob/4.x.x/LICENSE
