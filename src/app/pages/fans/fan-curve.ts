export const CURVE_TEMPS = [30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85];

export const CURVE_PLOT = {
  width: 640,
  height: 280,
  left: 42,
  right: 16,
  top: 16,
  bottom: 36,
};

export function clampDuty(value: number): number {
  if (!Number.isFinite(value)) {
    return 0;
  }
  return Math.max(0, Math.min(100, Math.round(value)));
}

export function dutyAtTemp(temp: number, curve: number[]): number {
  if (!curve.length) {
    return 100;
  }
  if (temp >= 85) {
    return 100;
  }
  if (temp <= 35) {
    return clampDuty(curve[0]);
  }
  const last = curve.length - 1;
  const offset = temp - 30;
  const index = Math.min(last, Math.floor(offset / 5));
  const next = Math.min(last, index + 1);
  const frac = (offset % 5) / 5;
  const start = clampDuty(curve[index]);
  const end = clampDuty(curve[next]);
  return clampDuty(start + (end - start) * frac);
}

export function tempX(temp: number): number {
  const span = CURVE_PLOT.width - CURVE_PLOT.left - CURVE_PLOT.right;
  return CURVE_PLOT.left + ((temp - 30) / 55) * span;
}

export function dutyY(duty: number): number {
  const span = CURVE_PLOT.height - CURVE_PLOT.top - CURVE_PLOT.bottom;
  return CURVE_PLOT.height - CURVE_PLOT.bottom - (clampDuty(duty) / 100) * span;
}

export function dutyFromPlotY(y: number): number {
  const span = CURVE_PLOT.height - CURVE_PLOT.top - CURVE_PLOT.bottom;
  return clampDuty(((CURVE_PLOT.height - CURVE_PLOT.bottom - y) / span) * 100);
}

export function dutyFromClientY(
  clientY: number,
  rect: { top: number; height: number },
): number {
  if (rect.height <= 0) {
    return 0;
  }
  const y = ((clientY - rect.top) / rect.height) * CURVE_PLOT.height;
  return dutyFromPlotY(y);
}

export function curvePath(curve: number[]): string {
  return curve
    .map((duty, index) => {
      const temp = CURVE_TEMPS[index] ?? 30 + index * 5;
      const command = index === 0 ? "M" : "L";
      return `${command} ${tempX(temp).toFixed(1)} ${dutyY(duty).toFixed(1)}`;
    })
    .join(" ");
}
