import { BehaviorSubject } from "rxjs";
import { Capabilities, FanProfile, StatusSnapshot } from "../models";

export function fakeCaps(overrides: Partial<Capabilities> = {}): Capabilities {
  return {
    connected: true,
    transport: "linux-cros-ec",
    board: "volteer",
    version_ro: "ro",
    version_rw: "rw",
    current_image: "RW",
    chip: "npcx",
    fans: true,
    fan_count: 1,
    keyboard: true,
    keyboard_backlight: true,
    rgb: false,
    rgb_type: "",
    battery: true,
    charger: true,
    usb_pd: true,
    led: false,
    lightbar: false,
    thermal: true,
    charge_control: true,
    charge_control_version: 2,
    charge_current_limit: true,
    charge_current_limit_version: 0,
    activity_light: false,
    fan_rpm_control: true,
    fan_duty_control: true,
    top_row_control: true,
    ...overrides,
  };
}

export function fakeStatus(overrides: Partial<StatusSnapshot> = {}): StatusSnapshot {
  return {
    temps: [{ name: "cpu", celsius: 40, status: "ok" }],
    max_temp: 40,
    fans: [
      {
        index: 0,
        rpm: 3200,
        target_rpm: 3300,
        duty: 40,
        auto: true,
        mode: "RPM",
        status: "spinning",
      },
    ],
    keyboard_backlight: 20,
    top_row_mode: "vivaldi",
    battery: {
      present: true,
      ac: true,
      soc: 55,
      voltage_mv: 7800,
      current_ma: 0,
      charger_current_ma: 1200,
      adapter_watts: 45,
      adapter_voltage_mv: 15000,
      adapter_type: "USB-PD",
      remaining_mah: 3000,
      full_charge_mah: 5400,
      design_capacity_mah: 5600,
      design_voltage_mv: 7700,
      cycle_count: 42,
      manufacturer: "SMP",
      model: "LNV-45",
      serial: "1234",
      chemistry: "Li-ion",
      state: "charging",
      display_soc: 548,
    },
    charge: {
      supported: true,
      version: 2,
      mode: "normal",
      sustain_enabled: false,
      lower: 0,
      upper: 0,
      flags: 0,
    },
    ...overrides,
  };
}

export function fakeEc(options: {
  caps?: Capabilities;
  status?: StatusSnapshot | null;
  tablet?: boolean | null;
} = {}) {
  const caps = options.caps ?? fakeCaps();
  const status = options.status === undefined ? fakeStatus() : options.status;
  return {
    caps$: new BehaviorSubject(caps),
    status$: new BehaviorSubject(status),
    error: "",
    refreshCaps: async () => caps,
    poll: async () => status,
    tabletMode: async () => (options.tablet === undefined ? false : options.tablet),
    getCharge: async () => status?.charge ?? fakeStatus().charge,
    getSavedChargeCurrent: async () => null as number | null,
    setChargeMode: jasmine.createSpy("setChargeMode").and.resolveTo(undefined),
    setChargeLimits: jasmine.createSpy("setChargeLimits").and.resolveTo(undefined),
    clearChargeLimits: jasmine.createSpy("clearChargeLimits").and.resolveTo(undefined),
    setChargeCurrent: jasmine.createSpy("setChargeCurrent").and.resolveTo(undefined),
    setFanMode: jasmine.createSpy("setFanMode").and.resolveTo(undefined),
    loadProfiles: async (): Promise<FanProfile[]> => [],
    saveProfiles: jasmine.createSpy("saveProfiles").and.resolveTo(undefined),
    storageGet: async () => "",
    storageSet: jasmine.createSpy("storageSet").and.resolveTo(undefined),
    diagnostics: jasmine.createSpy("diagnostics").and.resolveTo("diagnostics output"),
    supportBundle: jasmine.createSpy("supportBundle").and.resolveTo("{\"board\":\"volteer\"}"),
    saveFile: jasmine.createSpy("saveFile").and.resolveTo(undefined),
    os: async () => "linux",
    linuxKeymapHelp: async () =>
      "On Linux, remap Search, Fn, and top-row keys with desktop keyboard settings, hwdb, or keyd.",
    remapJson: async () =>
      JSON.stringify({
        remappings: 1,
        configs: [
          {
            index: 0,
            left_ctrl: "NoDetect",
            left_alt: "NoDetect",
            search: "NoDetect",
            assistant: "NoDetect",
            left_shift: "NoDetect",
            right_ctrl: "NoDetect",
            right_alt: "NoDetect",
            right_shift: "NoDetect",
            original_key: { make_code: 0x5b, make_code_hex: "0x5B" },
            remapped_key: { make_code: 0x1d, make_code_hex: "0x1D" },
            remap_vivaldi_to_fn: false,
          },
        ],
      }),
  };
}
