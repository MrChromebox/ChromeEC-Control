import { ComponentFixture, TestBed } from "@angular/core/testing";
import { KeyboardPageComponent } from "./keyboard-page.component";
import { EcService } from "../../services/ec.service";
import { fakeCaps, fakeEc, fakeStatus } from "../../testing/ec-fakes";

describe("KeyboardPageComponent", () => {
  let fixture: ComponentFixture<KeyboardPageComponent>;

  async function render(os: string) {
    await TestBed.resetTestingModule();
    const ec = fakeEc({
      caps: fakeCaps({ keyboard_backlight: true, top_row_control: true }),
      status: fakeStatus(),
    });
    ec.os = async () => os;
    await TestBed.configureTestingModule({
      imports: [KeyboardPageComponent],
      providers: [{ provide: EcService, useValue: ec }],
    }).compileComponents();

    fixture = TestBed.createComponent(KeyboardPageComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
  }

  it("points Linux remap at desktop settings, hwdb, or keyd", async () => {
    await render("linux");
    const text = fixture.nativeElement.textContent as string;
    expect(text).toContain("hwdb, or keyd");
    expect(fixture.nativeElement.querySelector("table")).toBeNull();
    expect(text).not.toContain("Save remap");
  });

  it("shows the CrosKB remap table on Windows", async () => {
    await render("windows");
    const text = fixture.nativeElement.textContent as string;
    expect(text).toContain("CoolStar CrosKB");
    expect(fixture.nativeElement.querySelector("table")).not.toBeNull();
    expect(text).toContain("Save remap");
  });

  it("hides the backlight slider when the SKU has no keyboard backlight", async () => {
    await TestBed.resetTestingModule();
    const ec = fakeEc({
      caps: fakeCaps({ keyboard_backlight: false, top_row_control: true }),
      status: fakeStatus(),
    });
    await TestBed.configureTestingModule({
      imports: [KeyboardPageComponent],
      providers: [{ provide: EcService, useValue: ec }],
    }).compileComponents();

    fixture = TestBed.createComponent(KeyboardPageComponent);
    fixture.detectChanges();
    await fixture.componentInstance.ngOnInit();
    fixture.detectChanges();
    expect(fixture.nativeElement.textContent).not.toContain("Backlight");
    expect(fixture.nativeElement.querySelector("input[type=range]")).toBeNull();
  });
});
