import { ComponentFixture, TestBed } from "@angular/core/testing";
import { DiagnosticsPageComponent } from "./diagnostics-page.component";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";
import { fakeEc } from "../../testing/ec-fakes";

describe("DiagnosticsPageComponent", () => {
  let fixture: ComponentFixture<DiagnosticsPageComponent>;
  let ec: ReturnType<typeof fakeEc>;

  beforeEach(async () => {
    ec = fakeEc();
    await TestBed.configureTestingModule({
      imports: [DiagnosticsPageComponent],
      providers: [{ provide: EcService, useValue: ec }],
    }).compileComponents();

    fixture = TestBed.createComponent(DiagnosticsPageComponent);
    fixture.detectChanges();
  });

  it("lists Power Delivery Information in the dropdown", () => {
    const options = Array.from(
      fixture.nativeElement.querySelectorAll("option") as NodeListOf<HTMLOptionElement>,
    ).map((option) => option.value);
    expect(options).toContain("Power Delivery Information");
  });

  it("loads Power Delivery Information when that entry is selected", async () => {
    const page = fixture.componentInstance;
    page.selected = "Power Delivery Information";
    await page.onSelect();
    fixture.detectChanges();
    expect(ec.diagnostics).toHaveBeenCalledWith("Power Delivery Information");
    expect(fixture.nativeElement.textContent).toContain("diagnostics output");
  });

  it("keeps the latest report when an earlier request finishes last", async () => {
    const page = fixture.componentInstance;
    let finishCoreboot: (value: string) => void = () => undefined;
    ec.diagnostics.and.callFake((selected: string) => {
      if (selected === "coreboot log") {
        return new Promise<string>((resolve) => {
          finishCoreboot = resolve;
        });
      }
      return Promise.resolve("battery output");
    });

    page.selected = "coreboot log";
    const first = page.onSelect();
    page.selected = "Battery Information";
    await page.onSelect();
    finishCoreboot("coreboot output");
    await first;
    fixture.detectChanges();

    expect(page.output).toBe("battery output");
    expect(fixture.nativeElement.textContent).toContain("battery output");
    expect(fixture.nativeElement.textContent).not.toContain("coreboot output");
  });

  it("reports a failed support-bundle export", async () => {
    const page = fixture.componentInstance;
    const statusBar = TestBed.inject(StatusBarService);
    ec.saveFile.and.rejectWith("Unable to write /tmp/chrome-ec-control-support.json");

    await page.bundle();
    fixture.detectChanges();

    expect(statusBar.message$.value.kind).toBe("error");
    expect(statusBar.message$.value.text).toContain("Unable to write");
  });
});
