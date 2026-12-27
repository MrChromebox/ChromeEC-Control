import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { FanProfile, StatusSnapshot } from "../../models";

@Component({
  selector: "app-fans",
  imports: [FormsModule],
  templateUrl: "./fans.component.html",
  styleUrl: "./fans.component.scss",
})
export class FansComponent implements OnInit, OnDestroy {
  status: StatusSnapshot | null = null;
  mode = "auto";
  profiles: FanProfile[] = [];
  selected = 0;
  message = "";
  private readonly ec = inject(EcService);
  private readonly cdr = inject(ChangeDetectorRef);
  private sub = this.ec.status$.subscribe((status) => {
    this.status = status;
    this.cdr.markForCheck();
  });

  async ngOnInit() {
    this.profiles = await this.ec.loadProfiles();
    const current = this.profiles.findIndex((profile) => profile.selected);
    this.selected = current >= 0 ? current : 0;
    const stored = await this.ec.storageGet("fan_mode");
    if (stored) {
      this.mode = stored;
    }
  }

  ngOnDestroy() {
    this.sub.unsubscribe();
  }

  curve(): number[] {
    return this.profiles[this.selected]?.array ?? [];
  }

  async apply(mode: string) {
    this.message = "";
    try {
      await this.ec.setFanMode(mode, mode === "custom" ? this.curve() : undefined);
      this.mode = mode;
    } catch (err) {
      this.message = String(err);
    }
  }

  async saveProfiles() {
    this.profiles.forEach((profile, index) => (profile.selected = index === this.selected));
    await this.ec.saveProfiles(this.profiles);
    if (this.mode === "custom") {
      await this.apply("custom");
    }
  }

  addProfile() {
    const id = this.profiles.length;
    this.profiles.push({
      id,
      name: `Profile ${id + 1}`,
      array: [0, 10, 25, 40, 60, 80, 95, 100, 100, 100, 100, 100],
      selected: false,
    });
    this.selected = id;
  }
}
