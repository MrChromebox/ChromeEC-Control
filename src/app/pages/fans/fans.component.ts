import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";
import { FanProfile, StatusSnapshot } from "../../models";

const RPM_HISTORY = 60;
const GRAPH_WIDTH = 600;
const GRAPH_HEIGHT = 120;

const DEFAULT_PROFILES: FanProfile[] = [
  {
    id: 0,
    name: "Default",
    array: [0, 10, 25, 40, 60, 80, 95, 100, 100, 100, 100, 100],
    selected: true,
  },
  {
    id: 1,
    name: "Aggressive",
    array: [0, 10, 40, 50, 60, 90, 100, 100, 100, 100, 100, 100],
    selected: false,
  },
  {
    id: 2,
    name: "Quiet",
    array: [0, 15, 20, 30, 40, 55, 90, 100, 100, 100, 100, 100],
    selected: false,
  },
];

@Component({
  selector: "app-fans",
  imports: [FormsModule],
  templateUrl: "./fans.component.html",
  styleUrl: "./fans.component.scss",
})
export class FansComponent implements OnInit, OnDestroy {
  status: StatusSnapshot | null = null;
  mode = "default";
  profiles: FanProfile[] = [];
  selected = 0;
  rpmHistory: { index: number; samples: number[] }[] = [];
  readonly graphWidth = GRAPH_WIDTH;
  readonly graphHeight = GRAPH_HEIGHT;
  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);
  private sub = this.ec.status$.subscribe((status) => {
    this.status = status;
    this.recordRpm(status);
    this.cdr.markForCheck();
  });

  async ngOnInit() {
    try {
      this.profiles = await this.ec.loadProfiles();
    } catch {
      this.profiles = DEFAULT_PROFILES.map((profile) => ({
        ...profile,
        array: [...profile.array],
      }));
    }
    const current = this.profiles.findIndex((profile) => profile.selected);
    this.selected = current >= 0 ? current : 0;
    try {
      const stored = await this.ec.storageGet("fan_mode");
      if (stored === "auto" || stored === "custom" || stored === "default") {
        this.mode = stored;
      }
    } catch {
      this.mode = "default";
    }
    this.cdr.detectChanges();
  }

  ngOnDestroy() {
    this.sub.unsubscribe();
  }

  curve(): number[] {
    return this.profiles[this.selected]?.array ?? [];
  }

  graphMax(): number {
    const peak = Math.max(0, ...this.rpmHistory.flatMap((series) => series.samples));
    return Math.max(1000, Math.ceil(peak / 500) * 500);
  }

  graphLine(samples: number[]): string {
    if (samples.length < 2) {
      return "";
    }
    const max = this.graphMax();
    const last = samples.length - 1;
    return samples
      .map((rpm, index) => {
        const x = (index / last) * GRAPH_WIDTH;
        const y = GRAPH_HEIGHT - (Math.max(0, rpm) / max) * GRAPH_HEIGHT;
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(" ");
  }

  private recordRpm(status: StatusSnapshot | null) {
    if (!status?.fans?.length) {
      return;
    }
    for (const fan of status.fans) {
      let series = this.rpmHistory.find((entry) => entry.index === fan.index);
      if (!series) {
        series = { index: fan.index, samples: [] };
        this.rpmHistory.push(series);
      }
      if (fan.rpm === null) {
        continue;
      }
      series.samples.push(fan.rpm);
      if (series.samples.length > RPM_HISTORY) {
        series.samples.shift();
      }
    }
  }

  async apply(mode: string) {
    this.statusBar.clear();
    try {
      await this.ec.setFanMode(mode, mode === "custom" ? this.curve() : undefined);
      this.mode = mode;
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async selectProfile() {
    const current = this.profiles[this.selected];
    if (!current) {
      return;
    }
    this.profiles.forEach((profile) => (profile.selected = profile.id === current.id));
    try {
      const stored = await this.ec.loadProfiles();
      if (!stored.some((profile) => profile.id === current.id)) {
        stored.push({ ...current, selected: true });
      }
      stored.forEach((profile) => (profile.selected = profile.id === current.id));
      await this.ec.saveProfiles(stored);
      if (this.mode === "custom") {
        await this.apply("custom");
      }
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async saveProfile() {
    this.statusBar.clear();
    const current = this.profiles[this.selected];
    if (!current) {
      return;
    }
    try {
      const stored = await this.ec.loadProfiles();
      const index = stored.findIndex((profile) => profile.id === current.id);
      const next = { ...current, array: [...current.array], selected: true };
      if (index >= 0) {
        stored[index] = next;
      } else {
        stored.push(next);
      }
      stored.forEach((profile) => (profile.selected = profile.id === current.id));
      await this.ec.saveProfiles(stored);
      this.profiles.forEach((profile) => (profile.selected = profile.id === current.id));
      if (this.mode === "custom") {
        await this.apply("custom");
      }
      this.statusBar.info("Profile saved.");
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  async addProfile() {
    const id = this.profiles.reduce((max, profile) => Math.max(max, profile.id), -1) + 1;
    this.profiles.push({
      id,
      name: `Profile ${id + 1}`,
      array: [0, 10, 25, 40, 60, 80, 95, 100, 100, 100, 100, 100],
      selected: false,
    });
    this.selected = this.profiles.length - 1;
    await this.selectProfile();
  }
}
