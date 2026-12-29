import { ComponentFixture, TestBed } from "@angular/core/testing";
import { OverviewComponent } from "./overview.component";
import { EcService } from "../../services/ec.service";
import { fakeCaps, fakeEc, fakeStatus } from "../../testing/ec-fakes";

describe("OverviewComponent", () => {
  let fixture: ComponentFixture<OverviewComponent>;

  async function render(tablet: boolean | null) {
    await TestBed.resetTestingModule();
    await TestBed.configureTestingModule({
      imports: [OverviewComponent],
      providers: [
        {
          provide: EcService,
          useValue: fakeEc({
            caps: fakeCaps({ usb_pd: false }),
            status: fakeStatus(),
            tablet,
          }),
        },
      ],
    }).compileComponents();

    fixture = TestBed.createComponent(OverviewComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
  }

  it("renders board identity from bound state", async () => {
    await render(false);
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

  it("shows tablet mode when the backend reports a live pose", async () => {
    await render(true);
    expect(fixture.nativeElement.textContent).toContain("Tablet mode");
    expect(fixture.nativeElement.textContent).toContain("yes");
  });

  it("hides tablet mode when the board has no tablet sensors", async () => {
    await render(null);
    expect(fixture.nativeElement.textContent).not.toContain("Tablet mode");
  });

  it("reports backlight absent when the probe says the SKU has none", async () => {
    await TestBed.resetTestingModule();
    await TestBed.configureTestingModule({
      imports: [OverviewComponent],
      providers: [
        {
          provide: EcService,
          useValue: fakeEc({
            caps: fakeCaps({ keyboard_backlight: false, usb_pd: false }),
            status: fakeStatus(),
            tablet: false,
          }),
        },
      ],
    }).compileComponents();

    fixture = TestBed.createComponent(OverviewComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
    expect(fixture.nativeElement.textContent).toContain("Backlight");
    expect(fixture.nativeElement.textContent).toContain("Not Present");
  });
});
