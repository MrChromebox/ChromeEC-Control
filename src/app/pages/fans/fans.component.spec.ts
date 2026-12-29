import { ComponentFixture, TestBed } from "@angular/core/testing";
import { FansComponent } from "./fans.component";
import { EcService } from "../../services/ec.service";
import { fakeCaps, fakeEc, fakeStatus } from "../../testing/ec-fakes";
import { Capabilities, FanProfile, StatusSnapshot } from "../../models";

const DEFAULT_PROFILES: FanProfile[] = [
  {
    id: 0,
    name: "Default",
    array: [0, 10, 25, 40, 60, 80, 95, 100, 100, 100, 100, 100],
    selected: true,
  },
  {
    id: 1,
    name: "Aggressive",
    array: [0, 10, 40, 50, 60, 90, 100, 100, 100, 100, 100, 100],
    selected: false,
  },
];

describe("FansComponent", () => {
  let fixture: ComponentFixture<FansComponent>;
  let ec: ReturnType<typeof fakeEc>;

  async function render(
    caps: Capabilities = fakeCaps(),
    status: StatusSnapshot = fakeStatus({ max_temp: 52 }),
  ) {
    await TestBed.resetTestingModule();
    ec = fakeEc({ caps, status });
    ec.loadProfiles = async () =>
      DEFAULT_PROFILES.map((profile) => ({
        ...profile,
        array: [...profile.array],
      }));
    await TestBed.configureTestingModule({
      imports: [FansComponent],
      providers: [{ provide: EcService, useValue: ec }],
    }).compileComponents();

    fixture = TestBed.createComponent(FansComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
  }

  afterEach(() => {
    fixture?.destroy();
  });

  function text(): string {
    return fixture.nativeElement.textContent as string;
  }

  async function openCurveEditor() {
    await fixture.componentInstance.apply("custom");
    fixture.detectChanges();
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
    const options = Array.from(
      fixture.nativeElement.querySelectorAll(".custom-kind option") as NodeListOf<HTMLOptionElement>,
    ).map((option) => option.textContent?.trim());
    expect(options).toEqual(["RPM"]);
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

  it("shows a drag curve editor instead of duty number boxes", async () => {
    await render();
    await openCurveEditor();
    expect(text()).toContain("Custom type");
    expect(text()).toContain("Duty versus temperature");
    expect(text()).toContain("52 °C");
    expect(text()).toContain("Selected 30 °C");
    expect(fixture.nativeElement.querySelectorAll("circle.point").length).toBe(12);
    expect(fixture.nativeElement.querySelectorAll(".curve input").length).toBe(0);
    expect(fixture.nativeElement.querySelector(".bars")).toBeNull();
  });

  it("changes a curve point with the keyboard", async () => {
    await render();
    await openCurveEditor();
    const point = fixture.nativeElement.querySelector("circle.point") as SVGCircleElement;
    point.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true }));
    fixture.detectChanges();
    expect(fixture.componentInstance.curve()[0]).toBe(1);
    expect(text()).toContain("Selected 30 °C · 1%");
  });

  it("moves and adjusts the selected curve point after a click", async () => {
    await render();
    await openCurveEditor();
    const svg = fixture.nativeElement.querySelector(".curve-plot svg") as SVGSVGElement;
    spyOn(svg, "getBoundingClientRect").and.returnValue({
      top: 0,
      height: 280,
      bottom: 280,
      left: 0,
      right: 640,
      width: 640,
      x: 0,
      y: 0,
      toJSON: () => ({}),
    });
    const point = fixture.nativeElement.querySelector("circle.point") as SVGCircleElement;
    point.dispatchEvent(
      new PointerEvent("pointerdown", { clientY: 244, pointerId: 1, bubbles: true }),
    );
    fixture.detectChanges();
    expect(document.activeElement).toBe(svg);
    const start = fixture.componentInstance.curve()[0];
    svg.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true }));
    fixture.detectChanges();
    expect(fixture.componentInstance.curve()[0]).toBe(start + 1);

    svg.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true }));
    fixture.detectChanges();
    expect(fixture.componentInstance.selectedPoint).toBe(1);
    expect(text()).toContain("Selected 35 °C");
  });

  it("drags a curve point to a new duty", async () => {
    await render();
    await openCurveEditor();
    const svg = fixture.nativeElement.querySelector(".curve-plot svg") as SVGSVGElement;
    spyOn(svg, "getBoundingClientRect").and.returnValue({
      top: 0,
      height: 280,
      bottom: 280,
      left: 0,
      right: 640,
      width: 640,
      x: 0,
      y: 0,
      toJSON: () => ({}),
    });
    const point = fixture.nativeElement.querySelectorAll("circle.point")[4] as SVGCircleElement;
    point.dispatchEvent(
      new PointerEvent("pointerdown", { clientY: 130, pointerId: 1, bubbles: true }),
    );
    fixture.detectChanges();
    expect(fixture.componentInstance.selectedPoint).toBe(4);
    expect(fixture.componentInstance.curve()[4]).toBe(50);
  });

  it("applies the edited curve", async () => {
    await render();
    await openCurveEditor();
    const point = fixture.nativeElement.querySelector("circle.point") as SVGCircleElement;
    point.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true }));
    fixture.detectChanges();
    await fixture.componentInstance.applyCustom();
    expect(ec.setFanMode).toHaveBeenCalledWith("custom", {
      curve: [1, 10, 25, 40, 60, 80, 95, 100, 100, 100, 100, 100],
      customKind: "curve",
      rpm: undefined,
      duty: undefined,
    });
  });
});
