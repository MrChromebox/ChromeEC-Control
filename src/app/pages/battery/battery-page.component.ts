import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { EcService } from "../../services/ec.service";
import { Capabilities, StatusSnapshot } from "../../models";

@Component({
  selector: "app-battery-page",
  templateUrl: "./battery-page.component.html",
  styleUrl: "./battery-page.component.scss",
})
export class BatteryPageComponent implements OnInit, OnDestroy {
  caps: Capabilities | null = null;
  status: StatusSnapshot | null = null;
  private readonly ec = inject(EcService);
  private readonly cdr = inject(ChangeDetectorRef);
  private capSub = this.ec.caps$.subscribe((caps) => {
    this.caps = caps;
    this.cdr.markForCheck();
  });
  private sub = this.ec.status$.subscribe((status) => {
    this.status = status;
    this.cdr.markForCheck();
  });

  get batteryPresent(): boolean {
    return !!(this.caps?.battery || this.status?.battery?.present);
  }

  displaySocText(): string {
    const tenths = this.status?.battery?.display_soc;
    if (tenths === null || tenths === undefined) {
      return "—";
    }
    return `${(tenths / 10).toFixed(1)}%`;
  }

  healthText(): string {
    const full = this.status?.battery?.full_charge_mah;
    const design = this.status?.battery?.design_capacity_mah;
    if (
      full === null ||
      full === undefined ||
      design === null ||
      design === undefined ||
      design <= 0
    ) {
      return "—";
    }
    return `${Math.round((full / design) * 100)}%`;
  }

  mahText(value: number | null | undefined): string {
    return value === null || value === undefined ? "—" : `${value} mAh`;
  }

  mvText(value: number | null | undefined): string {
    return value === null || value === undefined ? "—" : `${value} mV`;
  }

  ngOnInit() {
    this.caps = this.ec.caps$.value;
    this.status = this.ec.status$.value;
    this.cdr.detectChanges();
  }

  ngOnDestroy() {
    this.capSub.unsubscribe();
    this.sub.unsubscribe();
  }
}
