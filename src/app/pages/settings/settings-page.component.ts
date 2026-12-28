import { Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";
import { Capabilities } from "../../models";

@Component({
  selector: "app-settings-page",
  imports: [FormsModule],
  templateUrl: "./settings-page.component.html",
  styleUrl: "./settings-page.component.scss",
})
export class SettingsPageComponent implements OnInit, OnDestroy {
  caps: Capabilities | null = null;
  autostart = false;
  startMaximized = true;
  startTray = false;
  closeTray = false;
  fanBoot = false;
  activity = "Off";

  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly capSub = this.ec.caps$.subscribe((caps) => {
    this.caps = caps;
  });

  async ngOnInit() {
    this.caps = this.ec.caps$.value;
    try {
      this.autostart = await this.ec.getAutostart();
    } catch {
      this.autostart = false;
    }
    try {
      this.startMaximized = (await this.ec.storageGet("start_maximized")) !== "false";
      this.startTray = (await this.ec.storageGet("start_app_tray")) === "true";
      this.closeTray = (await this.ec.storageGet("app_tray")) === "true";
      this.fanBoot = (await this.ec.storageGet("fan_boot")) === "true";
    } catch {
      /* Preview without the desktop backend keeps the defaults. */
    }
  }

  ngOnDestroy() {
    this.capSub.unsubscribe();
  }

  async save() {
    this.statusBar.clear();
    try {
      await this.ec.autostart(this.autostart);
      await this.ec.storageSet("start_maximized", String(this.startMaximized));
      await this.ec.storageSet("start_app_tray", String(this.startTray));
      await this.ec.storageSet("app_tray", String(this.closeTray));
      const fanBoot = this.caps?.connected && !this.caps.fans ? false : this.fanBoot;
      await this.ec.storageSet("fan_boot", String(fanBoot));
      this.statusBar.info("Settings saved.");
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async reconnect() {
    await this.ec.reconnect();
    this.caps = this.ec.caps$.value;
  }

  async setLight(on: boolean) {
    try {
      if (this.caps?.lightbar) {
        await this.ec.setLightbar(on);
      }
      if (this.caps?.led) {
        await this.ec.setPowerLed(on);
      }
      if (this.caps?.activity_light) {
        await this.ec.setActivityLight(on ? this.activity : "Off");
      }
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async applyActivity() {
    try {
      await this.ec.setActivityLight(this.activity);
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async reset() {
    if (confirm("Reset settings and restore automatic fan control?")) {
      await this.ec.resetApp();
    }
  }
}
