# Battery

![Battery page](images/battery.png)

The Battery page is hidden when the EC reports no battery.

**Status** shows state of charge, display SoC when the EC reports it, health, charge state, voltage, current, remaining capacity, and last full charge. Health is last full charge divided by design capacity.

**Identity** shows design capacity, design voltage, cycle count, manufacturer, model, serial, and chemistry. Older firmware that returns stub static battery data is ignored so a bogus design capacity cannot inflate health.

The pack serial is redacted in this screenshot.
