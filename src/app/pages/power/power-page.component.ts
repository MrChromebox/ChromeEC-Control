import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { Capabilities, ChargeControl, StatusSnapshot } from "../../models";

@Component({
  selector: "app-power-page",
  imports: [FormsModule],
  templateUrl: "./power-page.component.html",
  styleUrl: "./power-page.component.scss",
})
export class PowerPageComponent implements OnInit, OnDestroy {
  caps: Capabilities | null = null;
  status: StatusSnapshot | null = null;
  charge: ChargeControl | null = null;
  limitsEnabled = false;
  lower = 0;
  upper = 100;
  currentMa: number | null = null;
  message = "";
  private limitsLoaded = false;
  private readonly ec = inject(EcService);
  private readonly cdr = inject(ChangeDetectorRef);
  private capSub = this.ec.caps$.subscribe((caps) => {
    this.caps = caps;
    this.cdr.markForCheck();
  });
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

  get batteryPresent(): boolean {
    return !!(this.caps?.battery || this.status?.battery?.present);
  }

  adapterTypeText(): string {
    return this.status?.battery?.adapter_type || "—";
  }

  barrelJack(): boolean {
    return this.status?.battery?.adapter_type === "barrel jack";
  }

  chargeLimitsSupported(): boolean {
    const version = this.caps?.charge_control_version || this.charge?.version || 0;
    return version >= 2;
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
    this.caps = this.ec.caps$.value;
    try {
      this.charge = (await this.ec.getCharge()) as ChargeControl;
      this.populateLimits(this.charge);
    } catch {
      this.charge = this.status?.charge ?? null;
      if (this.charge) {
        this.populateLimits(this.charge);
      }
    }
    try {
      this.currentMa = await this.ec.getSavedChargeCurrent();
    } catch {
      this.currentMa = null;
    }
    this.cdr.detectChanges();
  }

  ngOnDestroy() {
    this.capSub.unsubscribe();
    this.sub.unsubscribe();
  }

  async setMode(mode: string) {
    this.message = "";
    if (!this.acConnected) {
      return;
    }
    try {
      await this.ec.setChargeMode(mode);
      this.charge = (await this.ec.getCharge()) as ChargeControl;
    } catch (err) {
      this.message = String(err);
    }
  }

  async applyLimits() {
    this.message = "";
    try {
      if (this.limitsEnabled) {
        if (this.lower < 0 || this.upper > 100 || this.lower > this.upper) {
          this.message = "Start limit must be between 0 and 100 and not above the stop limit.";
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
      this.message = String(err);
    }
  }

  async applyCurrent() {
    this.message = "";
    if (this.currentMa === null || this.currentMa < 0) {
      this.message = "Enter a current limit in mA.";
      return;
    }
    try {
      await this.ec.setChargeCurrent(this.currentMa);
    } catch (err) {
      this.message = String(err);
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
