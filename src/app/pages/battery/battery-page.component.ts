import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";
import { ChargeControl, StatusSnapshot } from "../../models";

@Component({
  selector: "app-battery-page",
  imports: [FormsModule],
  templateUrl: "./battery-page.component.html",
  styleUrl: "./battery-page.component.scss",
})
export class BatteryPageComponent implements OnInit, OnDestroy {
  status: StatusSnapshot | null = null;
  charge: ChargeControl | null = null;
  limitsEnabled = false;
  lower = 0;
  upper = 100;
  currentMa = 0;
  private limitsLoaded = false;
  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);
  private sub = this.ec.status$.subscribe((status) => {
    this.status = status;
    if (status?.charge) {
      this.charge = status.charge;
      this.populateLimits(status.charge);
    }
    this.cdr.markForCheck();
  });

  get acConnected(): boolean {
    return !!this.status?.battery?.ac;
  }

  chargeLimitText(): string {
    if (!this.charge?.supported) {
      return "—";
    }
    if (this.charge.sustain_enabled && this.charge.lower >= 0 && this.charge.upper >= 0) {
      return `${this.charge.lower}–${this.charge.upper}%`;
    }
    return "off";
  }

  async ngOnInit() {
    try {
      this.charge = (await this.ec.getCharge()) as ChargeControl;
      this.populateLimits(this.charge);
    } catch {
      this.charge = this.status?.charge ?? null;
      if (this.charge) {
        this.populateLimits(this.charge);
      }
    }
    this.cdr.detectChanges();
  }

  ngOnDestroy() {
    this.sub.unsubscribe();
  }

  async setMode(mode: string) {
    this.statusBar.clear();
    if (!this.acConnected) {
      return;
    }
    try {
      await this.ec.setChargeMode(mode);
      this.charge = (await this.ec.getCharge()) as ChargeControl;
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async applyLimits() {
    this.statusBar.clear();
    try {
      if (this.limitsEnabled) {
        if (this.lower < 0 || this.upper > 100 || this.lower > this.upper) {
          this.statusBar.error("Start limit must be between 0 and 100 and not above the stop limit.");
          return;
        }
        await this.ec.setChargeLimits(this.lower, this.upper);
      } else {
        await this.ec.clearChargeLimits();
      }
      this.charge = (await this.ec.getCharge()) as ChargeControl;
      this.limitsLoaded = false;
      this.populateLimits(this.charge);
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async applyCurrent() {
    this.statusBar.clear();
    try {
      await this.ec.setChargeCurrent(this.currentMa);
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  private populateLimits(charge: ChargeControl) {
    if (this.limitsLoaded || !charge.supported) {
      return;
    }
    this.limitsEnabled = !!charge.sustain_enabled;
    if (charge.lower >= 0 && charge.upper >= 0) {
      this.lower = charge.lower;
      this.upper = charge.upper;
    } else {
      this.lower = 0;
      this.upper = 100;
    }
    this.limitsLoaded = true;
  }
}
