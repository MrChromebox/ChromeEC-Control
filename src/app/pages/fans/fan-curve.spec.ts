import {
  clampDuty,
  curvePath,
  dutyAtTemp,
  dutyFromClientY,
  dutyFromPlotY,
  dutyY,
  tempX,
} from "./fan-curve";

const curve = [0, 10, 25, 40, 60, 80, 95, 100, 100, 100, 100, 100];

describe("fan-curve", () => {
  it("forces 100% at 85 °C and uses the first point at or below 35 °C", () => {
    expect(dutyAtTemp(85, curve)).toBe(100);
    expect(dutyAtTemp(90, curve)).toBe(100);
    expect(dutyAtTemp(30, curve)).toBe(0);
    expect(dutyAtTemp(35, curve)).toBe(0);
  });

  it("interpolates between 5 °C points", () => {
    const duty = dutyAtTemp(37, curve);
    expect(duty).toBeGreaterThan(10);
    expect(duty).toBeLessThan(25);
  });

  it("maps plot coordinates and client Y onto duty", () => {
    expect(tempX(30)).toBe(42);
    expect(dutyY(100)).toBe(16);
    expect(dutyY(0)).toBe(244);
    expect(dutyFromPlotY(16)).toBe(100);
    expect(dutyFromPlotY(244)).toBe(0);
    expect(dutyFromClientY(16, { top: 0, height: 280 })).toBe(100);
    expect(clampDuty(140)).toBe(100);
    expect(clampDuty(-4)).toBe(0);
  });

  it("builds a path through every curve point", () => {
    const path = curvePath(curve);
    expect(path.startsWith("M ")).toBeTrue();
    expect(path.split(" L ").length).toBe(12);
  });
});
