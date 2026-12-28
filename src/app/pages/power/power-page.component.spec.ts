import { ComponentFixture, TestBed } from "@angular/core/testing";
import { PowerPageComponent } from "./power-page.component";
import { EcService } from "../../services/ec.service";
import { fakeCaps, fakeEc, fakeStatus } from "../../testing/ec-fakes";
import { Capabilities, StatusSnapshot } from "../../models";

describe("PowerPageComponent", () => {
  let fixture: ComponentFixture<PowerPageComponent>;
  let ec: ReturnType<typeof fakeEc>;

  async function render(caps: Capabilities, status: StatusSnapshot = fakeStatus()) {
    await TestBed.resetTestingModule();
    ec = fakeEc({ caps, status });
    await TestBed.configureTestingModule({
      imports: [PowerPageComponent],
      providers: [{ provide: EcService, useValue: ec }],
    }).compileComponents();

    fixture = TestBed.createComponent(PowerPageComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
  }

  function text(): string {
    return fixture.nativeElement.textContent as string;
  }

  it("shows charge limits only for charge control v2+", async () => {
    await render(fakeCaps({ charge_control_version: 1 }));
    expect(text()).not.toContain("Charge limits");

    await render(fakeCaps({ charge_control_version: 2 }));
    expect(text()).toContain("Charge limits");
  });

  it("shows charge current only when the command exists", async () => {
    await render(fakeCaps({ charge_current_limit: false }));
    expect(text()).not.toContain("Charge current limit");

    await render(fakeCaps({ charge_current_limit: true }));
    expect(text()).toContain("Charge current limit");
    expect(text()).toContain("This limit lasts until reboot");
  });

  it("hides USB-PD charge controls on a barrel jack", async () => {
    const status = fakeStatus();
    status.battery.adapter_type = "barrel jack";
    await render(fakeCaps(), status);
    expect(text()).not.toContain("Charge limits");
    expect(text()).not.toContain("Charge current limit");
    expect(text()).not.toContain("Mode Override");
  });

  it("applies limits and current without inventing an EC current readback", async () => {
    await render(fakeCaps());
    const page = fixture.componentInstance;
    page.limitsEnabled = true;
    page.lower = 40;
    page.upper = 80;
    await page.applyLimits();
    expect(ec.setChargeLimits).toHaveBeenCalledWith(40, 80);

    page.currentMa = 1500;
    await page.applyCurrent();
    expect(ec.setChargeCurrent).toHaveBeenCalledWith(1500);
    expect(page.currentMa).toBe(1500);
  });

  it("leaves the current field empty when this boot has no saved value", async () => {
    await render(fakeCaps());
    expect(fixture.componentInstance.currentMa).toBeNull();
  });
});
