# Keyboard

![Keyboard page](images/keyboard.png)

The Keyboard page appears when the board reports a keyboard, backlight, RGB, or top-row control.

**Backlight** is a 0–100% slider when the EC reports a keyboard backlight.

**Top row** switches Vivaldi action keys and Fn-keys when the EC supports top-row control.

**RGB** appears when the EC reports an RGB keyboard type. Modes are Off, Static, Flow, Dot, and Custom cycle, plus color and brightness. Apply RGB writes the change.

**Remap** on Linux points at desktop keyboard settings, a user hwdb file under `/etc/udev/hwdb.d`, or keyd. ChromeEC Control does not install a Windows CrosKB filter on Linux.

On Windows, remap uses the CoolStar CrosKB filter driver. Each row is one rule. Saving writes `C:\Windows\System32\drivers\croskbsettings.bin` and needs administrator rights. Reset restores the backup taken on the first save.
