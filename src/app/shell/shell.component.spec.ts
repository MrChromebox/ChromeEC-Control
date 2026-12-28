import { ComponentFixture, TestBed } from "@angular/core/testing";
import { provideRouter } from "@angular/router";
import { ShellComponent } from "./shell.component";
import { EcService } from "../services/ec.service";
import { fakeCaps, fakeEc } from "../testing/ec-fakes";
import { Capabilities } from "../models";

describe("ShellComponent", () => {
  let fixture: ComponentFixture<ShellComponent>;

  async function render(caps: Capabilities) {
    await TestBed.resetTestingModule();
    const ec = fakeEc({ caps });
    ec.refreshCaps = async () => {
      ec.caps$.next(caps);
      return caps;
    };
    await TestBed.configureTestingModule({
      imports: [ShellComponent],
      providers: [provideRouter([]), { provide: EcService, useValue: ec }],
    }).compileComponents();

    fixture = TestBed.createComponent(ShellComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
  }

  function navText(): string {
    return fixture.nativeElement.querySelector("nav")?.textContent ?? "";
  }

  afterEach(() => {
    fixture.componentInstance.ngOnDestroy();
  });

  it("shows feature pages when the probe reports them", async () => {
    await render(fakeCaps());
    const text = navText();
    expect(text).toContain("Fans");
    expect(text).toContain("Battery");
    expect(text).toContain("Power");
    expect(text).toContain("Keyboard");
    expect(text).toContain("USB-C");
  });

  it("hides feature pages the probe says are absent", async () => {
    await render(
      fakeCaps({
        fans: false,
        battery: false,
        charger: false,
        charge_control: false,
        keyboard: false,
        keyboard_backlight: false,
        rgb: false,
        top_row_control: false,
        usb_pd: false,
      }),
    );
    const text = navText();
    expect(text).not.toContain("Fans");
    expect(text).not.toContain("Battery");
    expect(text).not.toContain("Power");
    expect(text).not.toContain("Keyboard");
    expect(text).not.toContain("USB-C");
    expect(text).toContain("Overview");
    expect(text).toContain("Diagnostics");
  });
});
