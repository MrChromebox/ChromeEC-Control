import { Injectable, NgZone, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { BehaviorSubject } from "rxjs";
import {
  Capabilities,
  CbiEntry,
  FanProfile,
  StatusSnapshot,
  UsbPortStatus,
} from "../models";

const DEFAULT_CAPS: Capabilities = {
  connected: false,
  transport: "",
  board: "",
  version_ro: "",
  version_rw: "",
  current_image: "",
  chip: "",
  fans: false,
  fan_count: 0,
  keyboard: false,
  keyboard_backlight: false,
  rgb: false,
  rgb_type: "",
  battery: false,
  charger: false,
  usb_pd: false,
  led: false,
  lightbar: false,
  thermal: false,
  charge_control: false,
  charge_control_version: 0,
  charge_current_limit: false,
  charge_current_limit_version: 0,
  activity_light: false,
  fan_rpm_control: false,
  fan_duty_control: false,
  top_row_control: false,
};

@Injectable({ providedIn: "root" })
export class EcService {
  readonly caps$ = new BehaviorSubject<Capabilities>(DEFAULT_CAPS);
  readonly status$ = new BehaviorSubject<StatusSnapshot | null>(null);
  error = "";
  private polling = false;
  private readonly zone = inject(NgZone);

  async refreshCaps(): Promise<Capabilities> {
    try {
      const caps = await invoke<Capabilities>("get_capabilities");
      this.publishCaps(caps, caps.connected ? "" : "Chrome EC is not reachable.");
      return caps;
    } catch (err) {
      this.publishCaps(DEFAULT_CAPS, String(err));
      return DEFAULT_CAPS;
    }
  }

  async reconnect(): Promise<Capabilities> {
    const caps = await invoke<Capabilities>("reconnect_ec");
    this.publishCaps(caps, caps.connected ? "" : "Chrome EC is not reachable.");
    return caps;
  }

  async poll(): Promise<StatusSnapshot | null> {
    if (this.polling) {
      return this.status$.value;
    }
    this.polling = true;
    try {
      const status = await invoke<StatusSnapshot>("get_status");
      this.zone.run(() => this.status$.next(status));
      const caps = this.caps$.value;
      if (
        !caps.connected ||
        (!caps.version_ro && !caps.version_rw) ||
        !caps.chip
      ) {
        await this.refreshCaps();
      }
      return status;
    } catch (err) {
      this.zone.run(() => {
        this.error = String(err);
      });
      return null;
    } finally {
      this.polling = false;
    }
  }

  private publishCaps(caps: Capabilities, error: string) {
    this.zone.run(() => {
      this.caps$.next(caps);
      this.error = error;
    });
  }

  setFanMode(
    mode: string,
    options?: { curve?: number[]; customKind?: string; rpm?: number; duty?: number },
  ) {
    return invoke("set_fan_mode", {
      mode,
      curve: options?.curve ?? null,
      customKind: options?.customKind ?? null,
      rpm: options?.rpm ?? null,
      duty: options?.duty ?? null,
    });
  }

  setKeyboardBacklight(percent: number) {
    return invoke("set_kblight", { percent });
  }

  setTopRowMode(mode: string) {
    return invoke("set_top_row", { mode });
  }

  setRgb(mode: string, color?: string, brightness?: number) {
    return invoke("set_rgb", { mode, color: color ?? null, brightness: brightness ?? null });
  }

  getCharge() {
    return invoke("get_charge_control");
  }

  setChargeMode(mode: string) {
    return invoke("set_charge_mode", { mode });
  }

  setChargeLimits(lower: number, upper: number) {
    return invoke("set_charge_limits", { lower, upper });
  }

  clearChargeLimits() {
    return invoke("clear_charge_limits");
  }

  setChargeCurrent(milliamps: number) {
    return invoke("set_charge_current", { milliamps });
  }

  getSavedChargeCurrent() {
    return invoke<number | null>("get_saved_charge_current");
  }

  usbPorts() {
    return invoke<UsbPortStatus[]>("get_usb_ports");
  }

  cbi() {
    return invoke<CbiEntry[]>("get_cbi");
  }

  tabletMode() {
    return invoke<boolean | null>("get_tablet_mode");
  }

  diagnostics(selected: string) {
    return invoke<string>("diagnostics", { selected });
  }

  supportBundle() {
    return invoke<string>("support_bundle");
  }

  async loadProfiles(): Promise<FanProfile[]> {
    const raw = await invoke<string>("get_fan_json");
    return JSON.parse(raw) as FanProfile[];
  }

  saveProfiles(profiles: FanProfile[]) {
    return invoke("local_storage", {
      function: "save",
      option: "profiles",
      value: JSON.stringify(profiles),
    });
  }

  storageGet(option: string) {
    return invoke<string>("local_storage", { function: "get", option, value: "" });
  }

  storageSet(option: string, value: string) {
    return invoke("local_storage", { function: "save", option, value });
  }

  setLightbar(on: boolean) {
    return invoke("set_lightbar", { on });
  }

  setPowerLed(on: boolean) {
    return invoke("set_power_led", { on });
  }

  setUsbChargeMode(port: number, mode: number) {
    return invoke("set_usb_charge_mode", { port, mode });
  }

  setActivityLight(selected: string) {
    return invoke("change_activity_light", { selected });
  }

  autostart(value: boolean) {
    return invoke("autostart", { value });
  }

  getAutostart() {
    return invoke<boolean>("get_autostart");
  }

  resetApp() {
    return invoke("reset");
  }

  os() {
    return invoke<string>("os");
  }

  remapJson(hardReset: boolean) {
    return invoke<string>("get_remap_json", { hardReset });
  }

  setRemap(params: string) {
    return invoke("set_remap", { params });
  }

  resetRemap() {
    return invoke("reset_remap");
  }

  linuxKeymapHelp() {
    return invoke<string>("linux_keymap_help");
  }

  copy(text: string) {
    return invoke("copy", { text });
  }

  saveFile(filename: string, content: string) {
    return invoke("save", { filename, content });
  }
}
