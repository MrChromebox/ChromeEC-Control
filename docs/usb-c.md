# USB-C

![USB-C page](images/usb-c.png)

The USB-C page appears when the EC reports at least one PD port. Port data refreshes without a manual reload.

Each port shows connected state, power role, data role, Type-C state, voltage, current, and max power. Older firmware that lacks the newer PD status command still reports through `USB_PD_CONTROL`.

**S5 USB charge mode** can be Disabled, SDP, CDP, or DCP. Apply USB charge mode writes the selected port. That setting controls USB charging while the device is in soft-off.
