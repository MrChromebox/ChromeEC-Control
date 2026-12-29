import { ChangeDetectorRef, Component, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";

const MAKE_SELECTION = "Make a Selection";

@Component({
  selector: "app-diagnostics-page",
  imports: [FormsModule],
  templateUrl: "./diagnostics-page.component.html",
  styleUrl: "./diagnostics-page.component.scss",
})
export class DiagnosticsPageComponent {
  readonly makeSelection = MAKE_SELECTION;
  selected = MAKE_SELECTION;
  output = "";
  options = [
    MAKE_SELECTION,
    "Battery Information",
    "Boot Timestamps",
    "CBI",
    "coreboot extended log",
    "coreboot log",
    "EC Chip Information",
    "EC Console Log",
    "EC Protocol Information",
    "Panic Information",
    "Power Delivery Information",
    "Temperature Sensor Information",
  ];

  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);

  async onSelect() {
    if (this.selected === MAKE_SELECTION) {
      return;
    }
    await this.refresh();
  }

  async refresh() {
    if (this.selected === MAKE_SELECTION) {
      this.statusBar.error("Make a selection.");
      this.cdr.detectChanges();
      return;
    }
    this.statusBar.clear();
    try {
      this.output = await this.ec.diagnostics(this.selected);
    } catch (err) {
      this.statusBar.error(String(err));
      this.output = String(err);
    }
    this.cdr.detectChanges();
  }

  async copy() {
    await this.ec.copy(this.output);
  }

  async bundle() {
    const text = await this.ec.supportBundle();
    this.output = text;
    await this.ec.saveFile("chrome-ec-control-support.json", text);
    this.cdr.detectChanges();
  }
}
