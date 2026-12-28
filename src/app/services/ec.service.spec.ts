import { TestBed } from "@angular/core/testing";
import { EcService } from "./ec.service";

describe("EcService", () => {
  let service: EcService;
  const calls: Array<{ cmd: string; args: unknown }> = [];

  beforeEach(() => {
    calls.length = 0;
    (window as unknown as { __TAURI_INTERNALS__: unknown }).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args: unknown) => {
        calls.push({ cmd, args });
        if (cmd === "get_capabilities") {
          return {
            connected: true,
            transport: "linux-cros-ec",
            board: "testboard",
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
            charge_control_version: 3,
            activity_light: false,
            fan_rpm_control: true,
            fan_duty_control: true,
            top_row_control: true,
          };
        }
        if (cmd === "get_status") {
          return {
            temps: [{ name: "cpu", celsius: 42, status: "ok" }],
            max_temp: 42,
            fans: [{ index: 0, rpm: 3200, duty: 40, auto: true, status: "ok" }],
            keyboard_backlight: 50,
            top_row_mode: "vivaldi",
            battery: {
              present: true,
              ac: true,
              soc: 77,
              voltage_mv: 8000,
              current_ma: 500,
              adapter_watts: 45,
            },
            charge: {
              supported: true,
              version: 3,
              mode: "normal",
              sustain_enabled: true,
              lower: 40,
              upper: 80,
              flags: 0,
            },
          };
        }
        return null;
      },
      transformCallback: () => 0,
    };

    TestBed.configureTestingModule({});
    service = TestBed.inject(EcService);
  });

  it("loads typed capabilities from the backend", async () => {
    const caps = await service.refreshCaps();
    expect(caps.connected).toBeTrue();
    expect(caps.board).toBe("testboard");
    expect(calls[0].cmd).toBe("get_capabilities");
  });

  it("polls a typed status snapshot", async () => {
    const status = await service.poll();
    expect(status?.max_temp).toBe(42);
    expect(status?.battery.soc).toBe(77);
    expect(calls.some((call) => call.cmd === "get_status")).toBeTrue();
  });
});
