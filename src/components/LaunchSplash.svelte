<script lang="ts">
  import { onMount } from "svelte";
  import AppLogo from "./AppLogo.svelte";
  import { artworkStats } from "../lib/backend";
  import { launchLimits, launchTracker, type LaunchState } from "../lib/launch-readiness";

  let {
    ready,
    failed,
    oncomplete,
  }: { ready: boolean; failed: boolean; oncomplete: () => void } = $props();
  let progress = $state(0);
  let stage = $state<LaunchState["stage"]>("library");
  const messages = {
    library: "Opening your library…",
    artwork: "Loading artwork…",
    settling: "Almost ready…",
  };

  const echoes = Array.from({ length: 14 }, (_, index) => ({
    scale: 1.07 + index * 0.1,
    delay: index * 0.16,
  }));

  onMount(() => {
    const track = launchTracker(performance.now());
    const decoded = new WeakMap<HTMLImageElement, string>();
    const decoding = new WeakMap<HTMLImageElement, string>();
    let fontsReady = !document.fonts;
    void document.fonts?.ready.then(() => (fontsReady = true));
    let frame = 0;
    let finished = false;
    const finish = () => {
      if (finished) return;
      finished = true;
      // Let the final bar value paint before the splash leaves.
      frame = requestAnimationFrame(oncomplete);
    };

    const inView = (element: Element) => {
      const box = element.getBoundingClientRect();
      return box.width > 0 && box.height > 0 &&
        box.bottom > 0 && box.top < innerHeight &&
        box.right > 0 && box.left < innerWidth;
    };
    // Reads the live page, so any library size, source or later addition counts.
    function observe() {
      const page = document.querySelector(".app-shell main");
      let images = 0;
      let pendingImages = 0;
      for (const element of page?.querySelectorAll("img, .cover-fallback") ?? []) {
        if (!inView(element)) continue;
        if (element instanceof HTMLImageElement) {
          images++;
          const src = element.currentSrc || element.src;
          if (decoded.get(element) === src) continue;
          pendingImages++;
          if (element.complete && decoding.get(element) !== src) {
            decoding.set(element, src);
            // A broken image settles too: its card swaps to a fallback.
            const settle = () => decoded.set(element, src);
            void element.decode().then(settle, settle);
          }
        } else if (element.classList.contains("loading-art")) {
          images++;
          pendingImages++;
        }
      }
      const shelves = [...(page?.querySelectorAll(".home-shelf") ?? [])];
      const { active, queued } = artworkStats();
      return {
        images,
        pendingImages,
        pendingDecodes: active + queued,
        layout: [
          page?.scrollHeight,
          page?.clientWidth,
          page?.querySelectorAll(".game-card").length,
          ...shelves.slice(0, 4).map((s) => Math.round(s.getBoundingClientRect().top)),
        ].join(),
      };
    }
    function step(now: number) {
      const state = track({
        now,
        libraryReady: ready,
        failed,
        fontsReady,
        ...observe(),
      });
      progress = state.progress;
      stage = state.stage;
      if (state.done) finish();
      else frame = requestAnimationFrame(step);
    }
    frame = requestAnimationFrame(step);
    // Frames pause in a hidden window; the safety limit must not.
    const timeout = setTimeout(() => {
      cancelAnimationFrame(frame);
      finished = true;
      oncomplete();
    }, launchLimits.maximumMs + 250);
    return () => {
      finished = true;
      cancelAnimationFrame(frame);
      clearTimeout(timeout);
    };
  });
</script>

<div class="launch-splash">
  <div class="launch-status" aria-hidden="true">
    <span class="launch-wave expanding" aria-hidden="true"><AppLogo strokeWidth={2.2} /></span>
    {#each echoes as echo}
      <span
        class="launch-wave fading"
        style:--wave-delay={`${echo.delay}s`}
        style:--wave-scale={echo.scale}
        aria-hidden="true"
      ><AppLogo strokeWidth={1.8} /></span>
    {/each}
    <span class="launch-mark" aria-hidden="true"><AppLogo strokeWidth={4.8} /></span>
  </div>
  <div class="launch-caption">
    <div class="launch-caption-text">
      <p class="launch-message" role="status">{messages[stage]}</p>
      <span class="launch-percent" aria-hidden="true">{progress}%</span>
    </div>
    <div
      class="launch-progress"
      role="progressbar"
      aria-label="Startup progress"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={progress}
    >
      <span class="launch-fill" style:transform={`scaleX(${progress / 100})`}></span>
    </div>
  </div>
</div>

<style>
  .launch-splash {
    position: fixed;
    z-index: 150;
    inset: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
    background: radial-gradient(
      ellipse at center,
      color-mix(in srgb, var(--accent) 15%, var(--bg)),
      var(--bg) 69%
    );
  }
  .launch-status {
    position: relative;
    isolation: isolate;
    width: clamp(198px, 28vmin, 310px);
    aspect-ratio: 1;
  }
  .launch-wave,
  .launch-mark {
    position: absolute;
    inset: 0;
  }
  .launch-wave {
    z-index: -1;
    color: var(--accent);
    opacity: 0;
    filter: blur(2.5px);
  }
  .launch-wave.expanding {
    animation: launch-radiate 3.3s cubic-bezier(.28, 0, .22, 1) infinite;
  }
  .launch-wave.fading {
    display: none;
  }
  .launch-mark {
    color: color-mix(in srgb, var(--accent) 72%, var(--text));
    filter: drop-shadow(0 0 15px color-mix(in srgb, var(--accent) 54%, transparent));
  }
  .launch-caption {
    --progress-width: clamp(184px, 28vmin, 280px);
    position: fixed;
    inset: auto 12% clamp(28px, 7vmin, 66px);
    display: grid;
    justify-items: center;
    gap: 14px;
  }
  .launch-caption-text {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    width: var(--progress-width);
  }
  .launch-message {
    color: var(--muted);
    font-size: clamp(13px, 1.6vmin, 16px);
    letter-spacing: .035em;
    text-shadow: 0 1px 9px var(--bg);
  }
  .launch-percent {
    color: var(--accent);
    font-size: 13px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    text-shadow: 0 0 12px color-mix(in srgb, var(--accent) 48%, transparent);
  }
  .launch-progress {
    width: var(--progress-width);
    height: 8px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--accent) 22%, var(--bg));
  }
  .launch-fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    filter: drop-shadow(0 0 6px color-mix(in srgb, var(--accent) 70%, transparent))
      drop-shadow(0 0 12px color-mix(in srgb, var(--accent) 42%, transparent));
    transform: scaleX(0);
    transform-origin: left center;
    transition: transform .18s ease-out;
  }
  @keyframes launch-radiate {
    from { transform: scale(1); opacity: 0; }
    18% { opacity: .75; }
    to { transform: scale(2.45); opacity: 0; }
  }
  @media (prefers-reduced-motion: reduce) {
    .launch-wave.expanding {
      display: none;
    }
    .launch-wave.fading {
      display: block;
      scale: var(--wave-scale);
      /* Closely spaced contours crossfade without moving the logo. */
      animation: launch-echo 3.9s ease-in-out var(--wave-delay) infinite !important;
    }
    @keyframes launch-echo {
      0%, 43%, 100% { opacity: 0; }
      17% { opacity: .37; }
    }
  }
</style>
