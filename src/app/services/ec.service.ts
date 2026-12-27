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

function hasTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function tauriInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!hasTauri()) {
    throw new Error("Desktop backend is unavailable.");
  }
  return invoke<T>(command, args);
}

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
};

@Injectable({ providedIn: "root" })
export class EcService {
  readonly caps$ = new BehaviorSubject<Capabilities>(DEFAULT_CAPS);
  readonly status$ = new BehaviorSubject<StatusSnapshot | null>(null);
  error = "";
  private polling = false;
  private readonly zone = inject(NgZone);

  async refreshCaps(): Promise<Capabilities> {
    if (!hasTauri()) {
      this.publishCaps(DEFAULT_CAPS, "");
      return DEFAULT_CAPS;
    }
    try {
      const caps = await tauriInvoke<Capabilities>("get_capabilities");
      this.publishCaps(caps, caps.connected ? "" : "Chrome EC is not reachable.");
      return caps;
    } catch (err) {
      this.publishCaps(DEFAULT_CAPS, String(err));
      return DEFAULT_CAPS;
    }
  }

  async reconnect(): Promise<Capabilities> {
    const caps = await tauriInvoke<Capabilities>("reconnect_ec");
    this.publishCaps(caps, caps.connected ? "" : "Chrome EC is not reachable.");
    return caps;
  }

  async poll(): Promise<StatusSnapshot | null> {
    if (!hasTauri() || this.polling) {
      return this.status$.value;
    }
    this.polling = true;
    try {
      const status = await tauriInvoke<StatusSnapshot>("get_status");
      this.zone.run(() => this.status$.next(status));
      if (!this.caps$.value.connected) {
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

  setFanMode(mode: string, curve?: number[]) {
    return tauriInvoke("set_fan_mode", { mode, curve: curve ?? null });
  }

  setKeyboardBacklight(percent: number) {
    return tauriInvoke("set_kblight", { percent });
  }

  setRgb(mode: string, color?: string, brightness?: number) {
    return tauriInvoke("set_rgb", { mode, color: color ?? null, brightness: brightness ?? null });
  }

  getCharge() {
    return tauriInvoke("get_charge_control");
  }

  setChargeMode(mode: string) {
    return tauriInvoke("set_charge_mode", { mode });
  }

  setChargeLimits(lower: number, upper: number) {
    return tauriInvoke("set_charge_limits", { lower, upper });
  }

  clearChargeLimits() {
    return tauriInvoke("clear_charge_limits");
  }

  setChargeCurrent(milliamps: number) {
    return tauriInvoke("set_charge_current", { milliamps });
  }

  usbPorts() {
    return tauriInvoke<UsbPortStatus[]>("get_usb_ports");
  }

  cbi() {
    return tauriInvoke<CbiEntry[]>("get_cbi");
  }

  tabletMode() {
    return tauriInvoke<boolean | null>("get_tablet_mode");
  }

  diagnostics(selected: string) {
    return tauriInvoke<string>("diagnostics", { selected });
  }

  supportBundle() {
    return tauriInvoke<string>("support_bundle");
  }

  async loadProfiles(): Promise<FanProfile[]> {
    const raw = await tauriInvoke<string>("get_fan_json");
    return JSON.parse(raw) as FanProfile[];
  }

  saveProfiles(profiles: FanProfile[]) {
    return tauriInvoke("local_storage", {
      function: "save",
      option: "profiles",
      value: JSON.stringify(profiles),
    });
  }

  storageGet(option: string) {
    return tauriInvoke<string>("local_storage", { function: "get", option, value: "" });
  }

  storageSet(option: string, value: string) {
    return tauriInvoke("local_storage", { function: "save", option, value });
  }

  setLightbar(on: boolean) {
    return tauriInvoke("set_lightbar", { on });
  }

  setPowerLed(on: boolean) {
    return tauriInvoke("set_power_led", { on });
  }

  setUsbChargeMode(port: number, mode: number) {
    return tauriInvoke("set_usb_charge_mode", { port, mode });
  }

  setActivityLight(selected: string) {
    return tauriInvoke("change_activity_light", { selected });
  }

  autostart(value: boolean) {
    return tauriInvoke("autostart", { value });
  }

  getAutostart() {
    return tauriInvoke<boolean>("get_autostart");
  }

  setZoom(scale: number) {
    return tauriInvoke("setzoom", { scale });
  }

  resetApp() {
    return tauriInvoke("reset");
  }

  os() {
    return tauriInvoke<string>("os");
  }

  remapJson(hardReset: boolean) {
    return tauriInvoke<string>("get_remap_json", { hardReset });
  }

  setRemap(params: string) {
    return tauriInvoke("set_remap", { params });
  }

  resetRemap() {
    return tauriInvoke("reset_remap");
  }

  linuxKeymapHelp() {
    return tauriInvoke<string>("linux_keymap_help");
  }

  copy(text: string) {
    return tauriInvoke("copy", { text });
  }

  saveFile(filename: string, content: string) {
    return tauriInvoke("save", { filename, content });
  }
}
