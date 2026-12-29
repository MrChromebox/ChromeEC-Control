# Diagnostics

![Diagnostics page](images/diagnostics.png)

Diagnostics is a read-only dump page. Choose a report, then Refresh. Copy puts the current text on the clipboard. Export support bundle writes `chrome-ec-control-support.json`.

Available reports:

- Battery Information
- Boot Timestamps
- CBI
- coreboot extended log
- coreboot log
- EC Chip Information
- EC Console Log
- EC Protocol Information
- Panic Information
- Power Delivery Information
- Temperature Sensor Information

Boot timestamps and coreboot logs read CBMEM. If the unprivileged read fails, the app prompts for admin rights. Total boot time is the last timestamp minus ID 0, so pre-x86 CSE/CSME stamps are excluded.

CBI is read-only. The app does not write CBI tags.
