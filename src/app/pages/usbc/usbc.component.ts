import { Component, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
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
  message = "";

  private readonly ec = inject(EcService);

  async ngOnInit() {
    await this.refresh();
  }

  async refresh() {
    try {
      this.ports = await this.ec.usbPorts();
    } catch (err) {
      this.message = String(err);
    }
  }

  async applyChargeMode(port: number) {
    this.message = "";
    try {
      await this.ec.setUsbChargeMode(port, this.chargeMode);
    } catch (err) {
      this.message = String(err);
    }
  }
}
