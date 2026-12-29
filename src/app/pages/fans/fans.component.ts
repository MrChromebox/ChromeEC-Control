import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { EcService } from "../../services/ec.service";
import { StatusBarService } from "../../services/status-bar.service";
import { Capabilities, FanProfile, StatusSnapshot } from "../../models";
import {
  CURVE_PLOT,
  CURVE_TEMPS,
  clampDuty,
  curvePath,
  dutyAtTemp,
  dutyFromClientY,
  dutyY,
  tempX,
} from "./fan-curve";

const RPM_HISTORY = 120;
const GRAPH_WIDTH = 600;
const GRAPH_HEIGHT = 120;
const GRAPH_MAX_RPM = 6000;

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
  caps: Capabilities | null = null;
  status: StatusSnapshot | null = null;
  mode = "default";
  customKind = "curve";
  targetRpm = 3000;
  dutyPercent = 40;
  profiles: FanProfile[] = [];
  selected = 0;
  rpmHistory: { index: number; samples: number[] }[] = [];
  selectedPoint = 0;
  readonly graphWidth = GRAPH_WIDTH;
  readonly graphHeight = GRAPH_HEIGHT;
  readonly graphMaxRpm = GRAPH_MAX_RPM;
  readonly curveTemps = CURVE_TEMPS;
  readonly plot = CURVE_PLOT;
  readonly dutyTicks = [0, 25, 50, 75, 100];
  private dragging = false;
  private readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);
  private capSub = this.ec.caps$.subscribe((caps) => {
    this.caps = caps;
    this.ensureCustomKind();
    this.cdr.markForCheck();
  });
  private sub = this.ec.status$.subscribe((status) => {
    this.status = status;
    this.recordRpm(status);
    this.cdr.markForCheck();
  });

  async ngOnInit() {
    try {
      this.profiles = await this.ec.loadProfiles();
    } catch {
      this.profiles = [];
    }
    if (!this.profiles.length) {
      this.profiles = DEFAULT_PROFILES.map((profile) => ({
        ...profile,
        array: [...profile.array],
      }));
    }
    const current = this.profiles.findIndex((profile) => profile.selected);
    this.selected = current >= 0 ? current : 0;
    this.caps = this.ec.caps$.value;
    try {
      const stored = await this.ec.storageGet("fan_mode");
      if (stored === "auto" || stored === "custom" || stored === "default") {
        this.mode = stored;
      }
    } catch {
      this.mode = "default";
    }
    try {
      const kind = await this.ec.storageGet("fan_custom_kind");
      if (kind === "rpm" || kind === "duty" || kind === "curve") {
        this.customKind = kind;
      } else if (!this.caps?.fan_duty_control && this.caps?.fan_rpm_control) {
        this.customKind = "rpm";
      }
      const rpm = Number(await this.ec.storageGet("fan_rpm"));
      if (rpm > 0) {
        this.targetRpm = rpm;
      }
      const duty = Number(await this.ec.storageGet("fan_duty"));
      if (duty > 0) {
        this.dutyPercent = duty;
      }
    } catch {
      this.customKind = this.caps?.fan_duty_control ? "curve" : "rpm";
    }
    this.ensureCustomKind();
    this.cdr.detectChanges();
  }

  ngOnDestroy() {
    this.capSub.unsubscribe();
    this.sub.unsubscribe();
  }

  curve(): number[] {
    return this.profiles[this.selected]?.array ?? [];
  }

  tempX(temp: number): number {
    return tempX(temp);
  }

  dutyY(duty: number): number {
    return dutyY(duty);
  }

  curvePath(): string {
    return curvePath(this.curve());
  }

  liveTemp(): number | null {
    return this.status?.max_temp ?? null;
  }

  liveDuty(): number | null {
    const temp = this.liveTemp();
    if (temp === null) {
      return null;
    }
    return dutyAtTemp(temp, this.curve());
  }

  liveRpm(): number | null {
    return this.status?.fans?.[0]?.rpm ?? null;
  }

  selectPoint(index: number) {
    this.selectedPoint = index;
  }

  onPointPointerDown(index: number, event: PointerEvent) {
    event.preventDefault();
    this.selectedPoint = index;
    this.dragging = true;
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
    this.setDutyFromPointer(event);
    this.focusPlot(event);
    this.cdr.detectChanges();
  }

  onPlotPointerMove(event: PointerEvent) {
    if (!this.dragging) {
      return;
    }
    this.setDutyFromPointer(event);
    this.cdr.detectChanges();
  }

  onPlotPointerUp() {
    this.dragging = false;
  }

  onPlotKeydown(event: KeyboardEvent) {
    const index = this.selectedPoint;
    if (event.key === "ArrowRight") {
      this.selectedPoint = Math.min(this.curve().length - 1, index + 1);
    } else if (event.key === "ArrowLeft") {
      this.selectedPoint = Math.max(0, index - 1);
    } else if (event.key === "ArrowUp") {
      this.setPointDuty(index, this.curve()[index] + 1);
    } else if (event.key === "ArrowDown") {
      this.setPointDuty(index, this.curve()[index] - 1);
    } else {
      return;
    }
    event.preventDefault();
    this.cdr.detectChanges();
    const svg = ((event.currentTarget as Element).closest("svg") ??
      event.currentTarget) as SVGSVGElement;
    svg.focus();
  }

  private focusPlot(event: PointerEvent) {
    const svg =
      (event.currentTarget as SVGElement).ownerSVGElement ??
      (event.currentTarget as SVGSVGElement);
    svg.focus();
  }

  private setDutyFromPointer(event: PointerEvent) {
    const svg = (event.currentTarget as SVGElement).ownerSVGElement
      ?? (event.currentTarget as SVGSVGElement);
    this.setPointDuty(
      this.selectedPoint,
      dutyFromClientY(event.clientY, svg.getBoundingClientRect()),
    );
  }

  private setPointDuty(index: number, duty: number) {
    const curve = this.curve();
    if (index < 0 || index >= curve.length) {
      return;
    }
    curve[index] = clampDuty(duty);
  }

  private ensureCustomKind() {
    if (this.customKind === "rpm" && this.caps?.fan_rpm_control) {
      return;
    }
    if (
      (this.customKind === "duty" || this.customKind === "curve") &&
      this.caps?.fan_duty_control
    ) {
      return;
    }
    if (this.caps?.fan_duty_control) {
      this.customKind = "curve";
    } else if (this.caps?.fan_rpm_control) {
      this.customKind = "rpm";
    }
  }

  graphLine(samples: number[]): string {
    if (samples.length < 2) {
      return "";
    }
    return samples
      .map((rpm, index) => {
        const slot = RPM_HISTORY - samples.length + index;
        const x = (slot / (RPM_HISTORY - 1)) * GRAPH_WIDTH;
        const clamped = Math.min(GRAPH_MAX_RPM, Math.max(0, rpm));
        const y = GRAPH_HEIGHT - (clamped / GRAPH_MAX_RPM) * GRAPH_HEIGHT;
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
      if (mode === "custom") {
        this.mode = "custom";
        this.cdr.detectChanges();
        return;
      }
      await this.ec.setFanMode(mode);
      this.mode = mode;
      this.cdr.detectChanges();
    } catch (err) {
      this.statusBar.error(String(err));
    }
  }

  selectCustom(kind: string) {
    this.customKind = kind;
    this.cdr.detectChanges();
  }

  async applyCustom() {
    this.statusBar.clear();
    if (this.customKind === "rpm" && this.targetRpm === 0) {
      if (!confirm("Set the fan target to 0 RPM?")) {
        return;
      }
    }
    if (this.customKind === "duty" && this.dutyPercent === 0) {
      if (!confirm("Set the fan duty cycle to 0%?")) {
        return;
      }
    }
    try {
      await this.ec.setFanMode("custom", {
        curve: this.customKind === "curve" ? this.curve() : undefined,
        customKind: this.customKind,
        rpm: this.customKind === "rpm" ? this.targetRpm : undefined,
        duty: this.customKind === "duty" ? this.dutyPercent : undefined,
      });
      this.mode = "custom";
      this.cdr.detectChanges();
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
