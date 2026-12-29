import { ComponentFixture, TestBed } from "@angular/core/testing";
import { FansComponent } from "./fans.component";
import { EcService } from "../../services/ec.service";
import { fakeCaps, fakeEc, fakeStatus } from "../../testing/ec-fakes";
import { Capabilities, StatusSnapshot } from "../../models";

describe("FansComponent", () => {
  let fixture: ComponentFixture<FansComponent>;
  let ec: ReturnType<typeof fakeEc>;

  async function render(
    caps: Capabilities = fakeCaps(),
    status: StatusSnapshot = fakeStatus(),
  ) {
    await TestBed.resetTestingModule();
    ec = fakeEc({ caps, status });
    await TestBed.configureTestingModule({
      imports: [FansComponent],
      providers: [{ provide: EcService, useValue: ec }],
    }).compileComponents();

    fixture = TestBed.createComponent(FansComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
  }

  function text(): string {
    return fixture.nativeElement.textContent as string;
  }

  it("offers Default, Auto, and Custom without a Max override", async () => {
    await render();
    expect(text()).toContain("Default");
    expect(text()).toContain("Auto");
    expect(text()).toContain("Custom");
    expect(text()).not.toContain("Max");
  });

  it("waits for Apply before sending a custom fan setting", async () => {
    await render();
    const page = fixture.componentInstance;
    await page.apply("custom");
    fixture.detectChanges();
    expect(ec.setFanMode).not.toHaveBeenCalled();

    page.selectCustom("rpm");
    page.targetRpm = 2800;
    fixture.detectChanges();
    await page.applyCustom();
    expect(ec.setFanMode).toHaveBeenCalledWith("custom", {
      curve: undefined,
      customKind: "rpm",
      rpm: 2800,
      duty: undefined,
    });
  });

  it("hides duty and curve when the EC only supports RPM", async () => {
    await render(fakeCaps({ fan_duty_control: false, fan_rpm_control: true }));
    const page = fixture.componentInstance;
    await page.apply("custom");
    fixture.detectChanges();
    const labels = Array.from(
      fixture.nativeElement.querySelectorAll("button") as NodeListOf<HTMLButtonElement>,
    ).map((button) => button.textContent?.trim());
    expect(labels).toContain("RPM");
    expect(labels).not.toContain("Duty");
    expect(labels).not.toContain("Curve");
  });

  it("hides mode options when no fan is present", async () => {
    const status = fakeStatus();
    status.fans = [];
    await render(fakeCaps({ fans: false, fan_count: 0 }), status);
    expect(text()).toContain("Not Present");
    const labels = Array.from(
      fixture.nativeElement.querySelectorAll("button") as NodeListOf<HTMLButtonElement>,
    ).map((button) => button.textContent?.trim());
    expect(labels).not.toContain("Default");
    expect(labels).not.toContain("Auto");
    expect(labels).not.toContain("Custom");
    expect(text()).not.toContain("Mode");
  });
});
