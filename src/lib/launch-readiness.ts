// Turns per-frame observations of the page under the launch splash into real
// startup progress. Pure so the finish and give-up rules can be tested.
export interface LaunchSample {
  now: number;
  libraryReady: boolean;
  failed: boolean;
  fontsReady: boolean;
  // Artwork inside the first viewport, plus the loader's bounded lookahead.
  images: number;
  pendingImages: number;
  pendingDecodes: number;
  layout: string;
}
export interface LaunchState {
  progress: number;
  stage: "library" | "artwork" | "settling";
  done: boolean;
  // True only when the page was observed ready; false after a safety timeout.
  ready: boolean;
}
export const launchLimits = {
  minimumMs: 900,
  maximumMs: 15_000,
  stallMs: 5_000,
  settledMs: 2_000,
  smoothFrameMs: 50,
  smoothFrames: 20,
};

export function launchTracker(startedAt: number, limits = launchLimits) {
  let previousAt = startedAt;
  let layout = "";
  let smooth = 0;
  let settledAt: number | undefined;
  let advancedAt: number | undefined;
  let bestImages = 0;
  let bestDecodes = Infinity;
  let progress = 0;
  return (s: LaunchSample): LaunchState => {
    const frameMs = s.now - previousAt;
    previousAt = s.now;
    const elapsed = s.now - startedAt;
    const sameLayout = s.layout === layout;
    layout = s.layout;

    const loaded = s.images - s.pendingImages;
    if (s.libraryReady) {
      if (
        advancedAt === undefined ||
        loaded > bestImages ||
        s.pendingDecodes < bestDecodes
      )
        advancedAt = s.now;
      bestImages = Math.max(bestImages, loaded);
      bestDecodes = Math.min(bestDecodes, s.pendingDecodes);
    }

    const settled =
      s.libraryReady &&
      s.fontsReady &&
      !s.pendingImages &&
      !s.pendingDecodes &&
      sameLayout;
    if (!settled) {
      settledAt = undefined;
      smooth = 0;
    } else {
      settledAt ??= s.now;
      smooth = frameMs <= limits.smoothFrameMs ? smooth + 1 : 0;
    }

    // A machine that never holds the frame budget still opens once settled.
    const ready =
      settled &&
      (smooth >= limits.smoothFrames || s.now - settledAt! >= limits.settledMs);
    const stalled =
      s.libraryReady &&
      !settled &&
      s.now - advancedAt! >= limits.stallMs;
    const done =
      elapsed >= limits.maximumMs ||
      (elapsed >= limits.minimumMs && (s.failed || ready || stalled));

    // 10 fonts, 35 library, 40 visible artwork, 15 decode queue and frames.
    let value = s.fontsReady ? 10 : 0;
    if (s.libraryReady) {
      value += 35 + 40 * (s.images ? loaded / s.images : 1);
      value += 14 * Math.min(1, smooth / limits.smoothFrames);
    }
    progress = Math.max(progress, done && ready ? 100 : Math.min(99, value));
    return {
      progress: Math.floor(progress),
      stage: !s.libraryReady
        ? "library"
        : s.pendingImages || s.pendingDecodes
          ? "artwork"
          : "settling",
      done,
      ready: done && ready,
    };
  };
}
