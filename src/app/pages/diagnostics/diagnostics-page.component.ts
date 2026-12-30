import { ChangeDetectorRef, Component, OnDestroy, inject } from "@angular/core";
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
export class DiagnosticsPageComponent implements OnDestroy {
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

  private revision = 0;
  private destroyed = false;
  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);

  ngOnDestroy() {
    this.destroyed = true;
    this.revision += 1;
  }

  async onSelect() {
    if (this.selected === MAKE_SELECTION) {
      this.beginRequest();
      this.output = "";
      this.cdr.detectChanges();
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
    const revision = this.beginRequest();
    this.output = "";
    this.statusBar.clear();
    this.cdr.detectChanges();
    try {
      const report = await this.ec.diagnostics(this.selected);
      if (this.isCurrent(revision)) {
        this.output = report;
      }
    } catch (err) {
      if (this.isCurrent(revision)) {
        this.statusBar.error(String(err));
        this.output = String(err);
      }
    }
    if (this.isCurrent(revision)) {
      this.cdr.detectChanges();
    }
  }

  async copy() {
    await this.ec.copy(this.output);
  }

  async bundle() {
    const revision = this.beginRequest();
    this.output = "";
    this.statusBar.clear();
    this.cdr.detectChanges();
    try {
      const text = await this.ec.supportBundle();
      if (!this.isCurrent(revision)) {
        return;
      }
      this.output = text;
      await this.ec.saveFile("chrome-ec-control-support.json", text);
    } catch (err) {
      if (this.isCurrent(revision)) {
        this.statusBar.error(String(err));
        this.output = String(err);
      }
    }
    if (this.isCurrent(revision)) {
      this.cdr.detectChanges();
    }
  }

  private beginRequest(): number {
    this.revision += 1;
    return this.revision;
  }

  private isCurrent(revision: number): boolean {
    return !this.destroyed && revision === this.revision;
  }
}
