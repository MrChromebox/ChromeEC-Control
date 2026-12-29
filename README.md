# ChromeEC Control

ChromeEC Control is a Chrome EC diagnostics and tuning utility for ChromeOS devices running Windows or Linux. It talks to the Embedded Controller through a typed backend, keeps the GUI unprivileged, and exposes fan, charge, keyboard, USB-C, and diagnostics controls in one window.

Inspired by/forked from: https://github.com/death7654/Chrultrabook-Tools

macOS is unsupported in this release.

## Features

The window hides pages and controls the board does not report. A successful `GET_FEATURES` bitmap is authoritative, so a leftover host command does not show missing hardware.

- Overview: board, EC RO/RW, chip, live tablet mode on convertibles, keyboard, thermals, fans, battery, and adapter
- Fans: Default, Auto, and Custom (fixed RPM, fixed duty, or a temperature curve). Mode options stay hidden when no fan is present. Quitting the app leaves the current fan mode in place
- Battery: live charge, health, and pack identity
- Power: adapter status, idle/discharge/normal, charge start and stop limits when the EC supports them, and a charge-current limit that lasts only for this boot
- Keyboard: backlight, RGB, and Vivaldi/Fn top-row when the board reports them. Older 8042 firmware without keyboard host commands still shows the built-in keyboard on laptop chassis
- USB-C: per-port PD status and S5 USB charge mode
- Diagnostics: battery, CBI, EC chip/protocol/console, panic, PD, temperatures, boot timestamps, and coreboot logs, plus a support bundle
- Settings: autostart, tray, custom fan profile at boot, and LEDs when present
- About: package version and `git describe --tags --dirty`

Windows remaps keys through CoolStar CrosKB. Linux remapping stays with desktop settings, hwdb, or keyd.

Firmware flashing, CBI writes, GPIO, I2C, battery cutoff, and a max/100% fan override are not exposed.

## Linux

The GUI runs as your user. Access to `/dev/cros_ec` comes from the packaged udev rule (`GROUP="cros_ec"` and `uaccess`). After install, log out and back in, or add your user to `cros_ec`:

```
sudo groupadd -f cros_ec
sudo usermod -aG cros_ec "$USER"
```

Boot timestamps and coreboot logs prompt for admin rights when the unprivileged read fails. The rest of the app does not need root.

### Debian / Ubuntu

Install the `.deb` from the release page:

```
sudo apt install ./chrome-ec-control_*_amd64.deb
```

### Fedora

```
sudo dnf install ./chrome-ec-control-*.rpm
```

### Arch

Build the package from the release tree:

```
cd src-tauri/linux/arch
makepkg -si
```

The Arch package installs the already-built `chrome-ec-control` binary, udev rules, and desktop file.

### Nix

```
nix build
```

The Nix package installs the desktop file and udev rules.

## Windows

1. Install CoolStar’s Chrome EC driver and tools from [coolstar/driverinstallers](https://github.com/coolstar/driverinstallers/tree/master/crosec).
2. Install the MSI or NSIS package from the release page.
3. Start ChromeEC Control. The app talks to the CoolStar CrosEC driver directly. `ectool.exe` is only a fallback if that device is unavailable. Boot timestamps and coreboot logs are read from CBMEM.

If the CoolStar driver requires elevation, approve the UAC prompt for the helper tools. Keyboard remap writes `C:\Windows\System32\drivers\croskbsettings.bin` and needs administrator rights.

## Build from source

1. Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).
2. Use Node 22 and the stable Rust toolchain pinned in this repo.
3. Build:

```
git clone https://github.com/MrChromebox/ChromeEC-Control.git
cd ChromeEC-Control
npm install
npm run tauri build
```

## Feature matrix

| Feature | Linux | Windows |
| --- | --- | --- |
| Native `/dev/cros_ec` | yes | no |
| Native CrosEC driver | no | yes |
| CoolStar `ectool` | fallback | fallback |
| Unprivileged GUI | yes | yes, unless remap/driver needs elevation |
| Fan / charge / kblight | yes | yes |
| RGB | if EC reports RGBKBD | if EC reports RGBKBD |
| Keyboard remap | desktop / hwdb / keyd | CrosKB |
| cbmem logs | native CBMEM, then admin prompt | native CBMEM |

## License

GPL-3.0: https://github.com/MrChromebox/ChromeEC-Control/blob/4.x.x/LICENSE
