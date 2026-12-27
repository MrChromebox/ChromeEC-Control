import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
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
  lower = 40;
  upper = 80;
  currentMa = 0;
  message = "";
  private readonly ec = inject(EcService);
  private readonly cdr = inject(ChangeDetectorRef);
  private sub = this.ec.status$.subscribe((status) => {
    this.status = status;
    if (status?.charge) {
      this.charge = status.charge;
    }
    this.cdr.markForCheck();
  });

  async ngOnInit() {
    try {
      this.charge = (await this.ec.getCharge()) as ChargeControl;
      if (this.charge.sustain_enabled) {
        this.lower = this.charge.lower;
        this.upper = this.charge.upper;
      }
    } catch (err) {
      this.message = String(err);
    }
  }

  ngOnDestroy() {
    this.sub.unsubscribe();
  }

  async setMode(mode: string) {
    this.message = "";
    try {
      await this.ec.setChargeMode(mode);
      this.charge = (await this.ec.getCharge()) as ChargeControl;
    } catch (err) {
      this.message = String(err);
    }
  }

  async applyLimits() {
    this.message = "";
    if (this.lower < 0 || this.upper > 100 || this.lower > this.upper) {
      this.message = "Start limit must be between 0 and 100 and not above the stop limit.";
      return;
    }
    try {
      await this.ec.setChargeLimits(this.lower, this.upper);
      this.charge = (await this.ec.getCharge()) as ChargeControl;
    } catch (err) {
      this.message = String(err);
    }
  }

  async applyCurrent() {
    this.message = "";
    try {
      await this.ec.setChargeCurrent(this.currentMa);
    } catch (err) {
      this.message = String(err);
    }
  }
}
