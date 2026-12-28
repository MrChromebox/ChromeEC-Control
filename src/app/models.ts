export interface Capabilities {
  connected: boolean;
  transport: string;
  board: string;
  version_ro: string;
  version_rw: string;
  current_image: string;
  chip: string;
  fans: boolean;
  fan_count: number;
  keyboard: boolean;
  keyboard_backlight: boolean;
  rgb: boolean;
  rgb_type: string;
  battery: boolean;
  charger: boolean;
  usb_pd: boolean;
  led: boolean;
  lightbar: boolean;
  thermal: boolean;
  charge_control: boolean;
  charge_control_version: number;
  charge_current_limit: boolean;
  charge_current_limit_version: number;
  activity_light: boolean;
  fan_rpm_control: boolean;
  fan_duty_control: boolean;
  top_row_control: boolean;
}

export interface TempReading {
  name: string;
  celsius: number | null;
  status: string;
}

export interface FanReading {
  index: number;
  rpm: number | null;
  target_rpm: number | null;
  duty: number | null;
  auto: boolean | null;
  mode: string;
  status: string;
}

export interface ChargeControl {
  supported: boolean;
  version: number;
  mode: string;
  sustain_enabled: boolean;
  lower: number;
  upper: number;
  flags: number;
}

export interface BatteryStatus {
  present: boolean;
  ac: boolean;
  soc: number;
  voltage_mv: number;
  current_ma: number | null;
  charger_current_ma: number | null;
  adapter_watts: number | null;
  adapter_voltage_mv: number | null;
  adapter_type: string;
  remaining_mah: number | null;
  full_charge_mah: number | null;
  design_capacity_mah: number | null;
  design_voltage_mv: number | null;
  cycle_count: number | null;
  manufacturer: string;
  model: string;
  serial: string;
  chemistry: string;
  state: string;
  display_soc: number | null;
}

export interface StatusSnapshot {
  temps: TempReading[];
  max_temp: number | null;
  fans: FanReading[];
  keyboard_backlight: number | null;
  top_row_mode: string | null;
  battery: BatteryStatus;
  charge: ChargeControl;
}

export interface UsbPortStatus {
  port: number;
  connected: boolean;
  power_role: string;
  data_role: string;
  tc_state: string;
  voltage_mv: number;
  current_ma: number;
  max_power_mw: number;
}

export interface CbiEntry {
  tag: number;
  name: string;
  value: string;
}

export interface FanProfile {
  id: number;
  name: string;
  array: number[];
  selected: boolean;
}
