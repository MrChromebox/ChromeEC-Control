# Chrultrabook Tools

Chrultrabook Tools is a Chrome EC manager for Chromebooks running Windows or Linux. It talks to the Embedded Controller through a typed backend, keeps the GUI unprivileged, and exposes fan, charge, keyboard, USB-C, and diagnostics controls in one window.

macOS is unsupported in this release.

## Features

- Board, SKU, EC RO/RW, and feature probe
- Live temperatures, fan RPM, battery, and adapter status
- Automatic, custom, and max fan modes with a backend watchdog
- Charge idle/discharge/normal plus independent start and stop limits
- Keyboard backlight and RGB when the board reports them
- USB-C / PD status and S5 USB charge mode
- Named CBI tags, EC console, coreboot logs, and a support bundle
- Windows CrosKB remap; Linux keyboard remapping stays with desktop settings, hwdb, or keyd

Firmware flashing, CBI writes, GPIO, I2C, and battery cutoff are not exposed.

## Linux

The GUI runs as your user. Access to `/dev/cros_ec` comes from the packaged udev rule (`GROUP="cros_ec"` and `uaccess`). After install, log out and back in, or add your user to `cros_ec`:

```
sudo groupadd -f cros_ec
sudo usermod -aG cros_ec "$USER"
```

`cbmem` diagnostics use a polkit helper. The rest of the app does not need root.

### Debian / Ubuntu

Install the `.deb` from the release page:

```
sudo apt install ./chrultrabook-tools_*_amd64.deb
```

Install `cbmem` if you want coreboot log export (`cbmem` or `coreboot-utils`).

### Fedora

```
sudo dnf install ./chrultrabook-tools-*.rpm
```

### Arch

Build the package from the release tree:

```
cd src-tauri/linux/arch
makepkg -si
```

The Arch package installs the already-built `chrultrabook-tools` binary, udev rules, desktop file, and cbmem helper.

### Nix

```
nix build
```

The Nix package installs the desktop file, udev rules, polkit policy, and cbmem helper.

## Windows

1. Install CoolStar’s Chrome EC driver and tools from [coolstar/driverinstallers](https://github.com/coolstar/driverinstallers/tree/master/crosec).
2. Install the MSI or NSIS package from the release page.
3. Start Chrultrabook Tools. The app talks to the CoolStar CrosEC driver directly. `ectool.exe` is only a fallback if that device is unavailable. Boot timestamps and coreboot logs are read from the CoolStar cbtable driver (`\\.\BOOT0000`).

If the CoolStar driver requires elevation, approve the UAC prompt for the helper tools. Keyboard remap writes `C:\Windows\System32\drivers\croskbsettings.bin` and needs administrator rights.

## Build from source

1. Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).
2. Use Node 22 and the stable Rust toolchain pinned in this repo.
3. Build:

```
git clone https://github.com/death7654/Chrultrabook-Tools.git
cd Chrultrabook-Tools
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
| cbmem logs | native CBMEM, then polkit helper | native cbtable driver |

## License

GPL-3.0: https://github.com/death7654/Chrultrabook-Tools/blob/3.X.X/LICENSE
