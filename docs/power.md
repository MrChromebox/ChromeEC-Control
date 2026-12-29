# Power

![Power page](images/power.png)

Power shows adapter and charge state. On USB-PD boards it also exposes charge overrides.

**Adapter** reports AC connected or disconnected, adapter type, rating, voltage, charger current, charge mode, and whether charge limits are on. Barrel-jack boards hide PD wattage and charge-control fields.

**Mode Override** sets Normal, Idle, or Discharge. Those buttons stay disabled while AC is disconnected.

**Charge limits** appear when the EC supports charge control v2 or later. Enable start and stop percentages, then Apply. Start must be less than or equal to stop, and both must be 0–100.

**Charge current limit** appears when the EC supports it. The EC cannot report the live value, so the field shows the last current applied this boot. The limit lasts until reboot. After reboot the app clears any leftover limit.

Charge controls that the EC does not support stay hidden.
