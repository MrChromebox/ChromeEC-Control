import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { EcService } from "../../services/ec.service";
import { Capabilities, StatusSnapshot } from "../../models";

@Component({
  selector: "app-overview",
  templateUrl: "./overview.component.html",
  styleUrl: "./overview.component.scss",
})
export class OverviewComponent implements OnInit, OnDestroy {
  caps: Capabilities | null = null;
  status: StatusSnapshot | null = null;
  tablet: boolean | null = null;
  private readonly ec = inject(EcService);
  private readonly cdr = inject(ChangeDetectorRef);
  private sub = this.ec.status$.subscribe((status) => {
    this.status = status;
    void this.refreshTablet();
    this.cdr.markForCheck();
  });
  private capSub = this.ec.caps$.subscribe((caps) => {
    this.caps = caps;
    this.cdr.markForCheck();
  });

  async ngOnInit() {
    this.caps = this.ec.caps$.value;
    this.status = this.ec.status$.value;
    await this.refreshTablet();
    this.cdr.detectChanges();
  }

  private async refreshTablet() {
    try {
      this.tablet = await this.ec.tabletMode();
    } catch {
      this.tablet = null;
    }
    this.cdr.markForCheck();
  }

  ngOnDestroy() {
    this.sub.unsubscribe();
    this.capSub.unsubscribe();
  }

  linkName(): string {
    switch (this.caps?.transport) {
      case "windows-cros-ec":
        return "Windows CrosEC driver";
      case "linux-cros-ec":
        return "Linux /dev/cros_ec";
      case "ectool":
        return "ectool fallback";
      default:
        return this.caps?.transport || "—";
    }
  }

  tempText(value: number | null | undefined): string {
    return value === null || value === undefined ? "— °C" : `${value} °C`;
  }

  displaySocText(): string {
    const tenths = this.status?.battery?.display_soc;
    if (tenths === null || tenths === undefined) {
      return "—";
    }
    return `${(tenths / 10).toFixed(1)}%`;
  }

  topRowText(): string {
    switch (this.status?.top_row_mode) {
      case "fn":
        return "Fn-keys";
      case "vivaldi":
        return "Vivaldi";
      default:
        return "—";
    }
  }

  adapterTypeText(): string {
    return this.status?.battery?.adapter_type || "—";
  }

  barrelJack(): boolean {
    return this.status?.battery?.adapter_type === "barrel jack";
  }
}
