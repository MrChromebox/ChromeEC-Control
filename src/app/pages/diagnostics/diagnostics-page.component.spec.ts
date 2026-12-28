import { ComponentFixture, TestBed } from "@angular/core/testing";
import { DiagnosticsPageComponent } from "./diagnostics-page.component";
import { EcService } from "../../services/ec.service";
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
});
