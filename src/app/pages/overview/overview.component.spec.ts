import { ComponentFixture, TestBed } from "@angular/core/testing";
import { OverviewComponent } from "./overview.component";
import { EcService } from "../../services/ec.service";
import { BehaviorSubject } from "rxjs";

describe("OverviewComponent", () => {
  let fixture: ComponentFixture<OverviewComponent>;

  beforeEach(async () => {
    const caps$ = new BehaviorSubject({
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
      usb_pd: false,
      led: false,
      lightbar: false,
      thermal: true,
      charge_control: true,
      charge_control_version: 2,
      activity_light: false,
      fan_rpm_control: true,
      fan_duty_control: true,
      top_row_control: true,
    });
    const status$ = new BehaviorSubject({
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
    });

    await TestBed.configureTestingModule({
      imports: [OverviewComponent],
      providers: [
        {
          provide: EcService,
          useValue: {
            caps$,
            status$,
            tabletMode: async () => false,
          },
        },
      ],
    }).compileComponents();

    fixture = TestBed.createComponent(OverviewComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
  });

  it("renders board identity from bound state", () => {
    fixture.detectChanges();
    const text = fixture.nativeElement.textContent as string;
    expect(text).toContain("volteer");
    expect(text).not.toContain("SKU");
    expect(text).toContain("40 °C");
    expect(text).toContain("Fan(s)");
    expect(text).toContain("Requested RPM");
    expect(text).toContain("Keyboard");
    expect(text).toContain("Backlight");
    expect(text).toContain("Top row");
    expect(text).toContain("Vivaldi");
    expect(text).toContain("Type");
    expect(text).toContain("USB-PD");
    expect(text).toContain("Charge control");
    expect(text).toContain("Linux /dev/cros_ec");
    expect(text).toContain("Battery");
    expect(text).toContain("54.8%");
    expect(text).not.toContain("Features");
    expect(fixture.nativeElement.querySelectorAll(".block").length).toBe(6);
  });
});
