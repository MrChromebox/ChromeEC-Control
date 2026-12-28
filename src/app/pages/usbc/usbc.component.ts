import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";
import { UsbPortStatus } from "../../models";

@Component({
  selector: "app-usbc",
  imports: [FormsModule],
  templateUrl: "./usbc.component.html",
  styleUrl: "./usbc.component.scss",
})
export class UsbcComponent implements OnInit, OnDestroy {
  ports: UsbPortStatus[] = [];
  chargeMode = 0;

  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);
  private timer: ReturnType<typeof setInterval> | null = null;
  private refreshing = false;

  async ngOnInit() {
    await this.refresh();
    this.timer = setInterval(() => {
      void this.refresh();
    }, 1000);
  }

  ngOnDestroy() {
    if (this.timer) {
      clearInterval(this.timer);
    }
  }

  private async refresh() {
    if (this.refreshing) {
      return;
    }
    this.refreshing = true;
    try {
      this.ports = await this.ec.usbPorts();
    } catch (err) {
      this.statusBar.error(String(err));
    } finally {
      this.refreshing = false;
      this.cdr.detectChanges();
    }
  }

  async applyChargeMode(port: number) {
    this.statusBar.clear();
    try {
      await this.ec.setUsbChargeMode(port, this.chargeMode);
      await this.refresh();
    } catch (err) {
      this.statusBar.error(String(err));
      this.cdr.detectChanges();
    }
  }
}
