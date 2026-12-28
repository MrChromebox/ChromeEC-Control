import { ChangeDetectorRef, Component, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";

@Component({
  selector: "app-diagnostics-page",
  imports: [FormsModule],
  templateUrl: "./diagnostics-page.component.html",
  styleUrl: "./diagnostics-page.component.scss",
})
export class DiagnosticsPageComponent {
  selected = "EC Console Log";
  output = "";
  options = [
    "Boot Timestamps",
    "Coreboot Log",
    "Coreboot Extended Log",
    "EC Console Log",
    "Battery Information",
    "EC Chip Information",
    "EC Protocol Information",
    "Panic Information",
    "Temperature Sensor Information",
    "Power Delivery Information",
    "CBI",
  ];

  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);

  async run() {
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
    await this.ec.saveFile("chrultrabook-support.json", text);
    this.cdr.detectChanges();
  }
}
