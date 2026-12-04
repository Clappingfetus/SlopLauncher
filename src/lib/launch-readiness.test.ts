import { describe, expect, it } from "vitest";
import { launchTracker, type LaunchSample } from "./launch-readiness";

const base: Omit<LaunchSample, "now"> = {
  libraryReady: true,
  failed: false,
  fontsReady: true,
  images: 10,
  pendingImages: 0,
  pendingDecodes: 0,
  layout: "a",
};
function run(
  sample: (now: number) => Partial<LaunchSample>,
  frameMs = 16,
  until = 20_000,
) {
  const track = launchTracker(0);
  const progress: number[] = [];
  for (let now = frameMs; now <= until; now += frameMs) {
    const state = track({ ...base, now, ...sample(now) });
    progress.push(state.progress);
    if (state.done) return { ...state, at: now, all: progress };
  }
  throw new Error("never finished");
}

describe("launch readiness", () => {
  it("finishes at 100 shortly after the minimum when everything is warm", () => {
    const result = run(() => ({}));
    expect(result.ready).toBe(true);
    expect(result.progress).toBe(100);
    expect(result.at).toBeLessThan(1_000);
  });
  it("waits for visible artwork and reports it as progress", () => {
    const result = run((now) => ({
      pendingImages: Math.max(0, 10 - Math.floor(now / 300)),
    }));
    expect(result.ready).toBe(true);
    expect(result.at).toBeGreaterThan(3_000);
    expect(result.all).toEqual([...result.all].sort((a, b) => a - b));
    expect(result.all.slice(0, -1).every((p) => p < 100)).toBe(true);
  });
  it("waits for the decode queue and a stable layout", () => {
    expect(run((now) => ({ pendingDecodes: now < 2_000 ? 3 : 0 })).at)
      .toBeGreaterThan(2_000);
    expect(run((now) => ({ layout: String(Math.min(now, 2_000)) })).at)
      .toBeGreaterThan(2_000);
  });
  it("gives up on a stuck image without claiming 100 percent", () => {
    const result = run(() => ({ pendingImages: 1 }));
    expect(result.ready).toBe(false);
    expect(result.progress).toBeLessThan(100);
    expect(result.at).toBeGreaterThanOrEqual(5_000);
    expect(result.at).toBeLessThan(5_100);
  });
  it("has a hard limit when the library never arrives", () => {
    const result = run(() => ({ libraryReady: false }));
    expect(result.ready).toBe(false);
    expect(result.at).toBeGreaterThanOrEqual(15_000);
    expect(result.at).toBeLessThan(15_100);
  });
  it("opens a settled page even if frames stay slow", () => {
    const result = run(() => ({}), 100);
    expect(result.ready).toBe(true);
    expect(result.at).toBeLessThan(2_500);
  });
  it("reveals a load error without waiting", () => {
    const result = run(() => ({ libraryReady: false, failed: true }));
    expect(result.at).toBeLessThan(1_000);
    expect(result.ready).toBe(false);
  });
});
