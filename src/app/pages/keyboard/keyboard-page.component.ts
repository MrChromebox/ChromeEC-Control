import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";
import { Capabilities, StatusSnapshot } from "../../models";

interface RemapKey {
  make_code: number;
  make_code_hex?: string;
}

interface RemapConfig {
  index: number;
  left_ctrl: string;
  left_alt: string;
  search: string;
  assistant: string;
  left_shift: string;
  right_ctrl: string;
  right_alt: string;
  right_shift: string;
  original_key?: RemapKey;
  remapped_key?: RemapKey | null;
  remap_vivaldi_to_fn: boolean;
}

interface ConfigFileJson {
  configs: RemapConfig[];
  remappings: number;
}

@Component({
  selector: "app-keyboard-page",
  imports: [FormsModule],
  templateUrl: "./keyboard-page.component.html",
  styleUrl: "./keyboard-page.component.scss",
})
export class KeyboardPageComponent implements OnInit, OnDestroy {
  caps: Capabilities | null = null;
  status: StatusSnapshot | null = null;
  brightness = 50;
  rgbColor = "#ffffff";
  rgbBrightness = 100;
  rgbMode = "static";
  cycleTimer: ReturnType<typeof setInterval> | null = null;
  os = "linux";
  linuxHelp = "";
  remap: ConfigFileJson | null = null;
  dragging = false;
  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);
  private capSub = this.ec.caps$.subscribe((caps) => {
    this.caps = caps;
    this.cdr.detectChanges();
  });
  private statusSub = this.ec.status$.subscribe((status) => {
    this.status = status;
    if (!this.dragging && status?.keyboard_backlight != null) {
      this.brightness = status.keyboard_backlight;
    }
    this.cdr.detectChanges();
  });

  async ngOnInit() {
    try {
      this.os = await this.ec.os();
    } catch {
      this.os = "linux";
    }
    try {
      const stored = await this.ec.storageGet("rgb_profile");
      if (stored) {
        const profile = JSON.parse(stored) as { mode: string; color: string; brightness: number };
        this.rgbMode = profile.mode;
        this.rgbColor = profile.color;
        this.rgbBrightness = profile.brightness;
      }
    } catch {
      /* keep defaults */
    }
    if (this.os === "windows") {
      await this.loadRemap(false);
    } else {
      try {
        this.linuxHelp = await this.ec.linuxKeymapHelp();
      } catch {
        this.linuxHelp =
          "On Linux, remap Search, Fn, and top-row keys with desktop keyboard settings, hwdb, or keyd.";
      }
    }
    this.cdr.detectChanges();
  }

  ngOnDestroy() {
    this.capSub.unsubscribe();
    this.statusSub.unsubscribe();
    this.stopCycle();
  }

  async setTopRow(mode: string) {
    this.statusBar.clear();
    try {
      await this.ec.setTopRowMode(mode);
      await this.ec.poll();
      this.cdr.detectChanges();
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async setBacklight() {
    this.statusBar.clear();
    try {
      await this.ec.setKeyboardBacklight(this.brightness);
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async endDrag() {
    this.dragging = false;
    await this.setBacklight();
  }

  keyLabel(key?: RemapKey | null): string {
    if (!key || (!key.make_code && !key.make_code_hex)) {
      return "—";
    }
    return key.make_code_hex || `0x${key.make_code.toString(16).toUpperCase()}`;
  }

  async applyRgb() {
    this.statusBar.clear();
    this.stopCycle();
    try {
      if (this.rgbMode === "cycle") {
        this.startCycle();
      } else {
        await this.ec.setRgb(this.rgbMode, this.rgbColor, this.rgbBrightness);
      }
      await this.ec.storageSet(
        "rgb_profile",
        JSON.stringify({
          mode: this.rgbMode,
          color: this.rgbColor,
          brightness: this.rgbBrightness,
        })
      );
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  startCycle() {
    const colors = ["#ff0000", "#00ff00", "#0000ff", "#ffff00", "#ff00ff", "#00ffff"];
    let index = 0;
    this.cycleTimer = setInterval(() => {
      void this.ec.setRgb("static", colors[index % colors.length], this.rgbBrightness);
      index += 1;
    }, 800);
  }

  stopCycle() {
    if (this.cycleTimer) {
      clearInterval(this.cycleTimer);
      this.cycleTimer = null;
    }
  }

  async loadRemap(hardReset: boolean) {
    try {
      this.remap = JSON.parse(await this.ec.remapJson(hardReset)) as ConfigFileJson;
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async saveRemap() {
    if (!this.remap) {
      return;
    }
    this.statusBar.clear();
    try {
      await this.ec.setRemap(JSON.stringify(this.remap));
      this.statusBar.info("Remap saved.");
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async resetRemap() {
    try {
      await this.ec.resetRemap();
      await this.loadRemap(true);
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }
}
