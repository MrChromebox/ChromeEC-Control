# Install

Packages are on the [release page](https://github.com/MrChromebox/ChromeEC-Control/releases). The Linux binary is `/usr/bin/chrome-ec-control`. Settings live under `~/.config/chrome-ec-control`. On first launch the app copies an older `chrultrabook-tools` settings file if the new file is missing. The new package does not replace an existing `chrultrabook-tools` install.

## Linux

The GUI runs as your user. Access to `/dev/cros_ec` comes from the packaged udev rule (`GROUP="cros_ec"` and `uaccess`). After install, log out and back in, or add your user to `cros_ec`:

```
sudo groupadd -f cros_ec
sudo usermod -aG cros_ec "$USER"
```

Boot timestamps and coreboot logs prompt for admin rights when the unprivileged read fails. The rest of the app does not need root.

### Debian / Ubuntu

```
sudo apt install ./chrome-ec-control_*_amd64.deb
```

### Fedora

```
sudo dnf install ./chrome-ec-control-*.rpm
```

### Arch

Build the package from the release tree after a local `tauri build`:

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
