# Fans

![Fans page](images/fans.png)

The Fans page is hidden when the EC reports no fan.

Each fan shows mode, requested RPM, actual RPM, duty cycle, auto state, and status. A two-minute actual-RPM graph uses a fixed 0–6000 RPM scale.

## Modes

- **Default** returns control to the EC firmware table.
- **Auto** asks the EC to run its automatic fan control.
- **Custom** opens RPM, duty, or curve control. Custom settings are sent only after **Apply**.

Custom type is a dropdown:

- **RPM** sets a fixed target speed when the EC supports fan RPM control.
- **Duty** sets a fixed duty cycle when the EC supports duty control.
- **Curve** edits twelve duty points at 30, 35, …, 85 °C. Drag a point, or use the arrow keys. Temperatures at or below 35 °C use the first point. At or above 85 °C the fan is forced to 100%. The watchdog applies a new duty when the change is at least 5%, or when the target is 100%.

Profiles can be added, saved, and applied. **Settings** can apply the selected custom profile at boot.

Quitting the app leaves the current fan mode in place. A max/100% fan override is not on this page.

If no fan is present, the mode buttons stay hidden.
