import { Component, OnInit, inject } from "@angular/core";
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
export class UsbcComponent implements OnInit {
  ports: UsbPortStatus[] = [];
  chargeMode = 0;

  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);

  async ngOnInit() {
    await this.refresh();
  }

  async refresh() {
    try {
      this.ports = await this.ec.usbPorts();
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async applyChargeMode(port: number) {
    this.statusBar.clear();
    try {
      await this.ec.setUsbChargeMode(port, this.chargeMode);
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }
}
