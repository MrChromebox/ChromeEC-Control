import { Component, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { Capabilities, CbiEntry } from "../../models";

@Component({
  selector: "app-diagnostics-page",
  imports: [FormsModule],
  templateUrl: "./diagnostics-page.component.html",
  styleUrl: "./diagnostics-page.component.scss",
})
export class DiagnosticsPageComponent implements OnInit {
  caps: Capabilities | null = null;
  cbi: CbiEntry[] = [];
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

  async ngOnInit() {
    this.caps = this.ec.caps$.value;
    try {
      this.cbi = await this.ec.cbi();
    } catch {
      this.cbi = [];
    }
  }

  async run() {
    try {
      this.output = await this.ec.diagnostics(this.selected);
    } catch (err) {
      this.output = String(err);
    }
  }

  async copy() {
    await this.ec.copy(this.output);
  }

  async bundle() {
    const text = await this.ec.supportBundle();
    this.output = text;
    await this.ec.saveFile("chrultrabook-support.json", text);
  }
}
