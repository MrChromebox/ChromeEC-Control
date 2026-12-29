# Overview

![Overview page](images/overview.png)

Overview is the live status page. It refreshes from the EC about once a second.

**Identity** shows board name, EC RO and RW versions, current image, chip, and the host link (`Linux /dev/cros_ec` or the Windows CrosEC driver).

**Tablet mode** appears only when the firmware exposes a tablet switch or the app can read a live pose from stuffed motion sensors and lid angle. Clamshells such as Banshee hide that row.

**Keyboard** reports whether a built-in keyboard is present, plus backlight, RGB, and top-row mode when those features exist. Older 8042 firmware without keyboard host commands still shows the built-in keyboard on laptop chassis types.

**Thermals** lists named sensors when the EC provides names, otherwise `sensorN`. Uncalibrated and missing sensors are hidden. Error and not-powered sensors still appear.

**Fan(s)** shows mode, requested RPM, actual RPM, duty, auto state, and status for each fan. The Fan(s) block is omitted from the sidebar when no fan is present.

**Battery** and **Power** continue below the fold. Battery shows charge and state. Power shows AC, adapter type, and charge mode. Barrel-jack boards hide USB-PD adapter wattage and charge-control fields.

The lower-left status text is the board name while the EC is connected, or **EC offline** when it is not.
