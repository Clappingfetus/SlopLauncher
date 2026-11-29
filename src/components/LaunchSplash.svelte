<script lang="ts">
  import { onMount } from "svelte";
  import AppLogo from "./AppLogo.svelte";

  let { oncomplete }: { oncomplete: () => void } = $props();
  let fill: HTMLSpanElement;
  let progress = $state(0);

  const echoes = Array.from({ length: 14 }, (_, index) => ({
    scale: 1.07 + index * 0.1,
    delay: index * 0.16,
  }));

  onMount(() => {
    // The fill supplies the clock for both the accessible value and Home reveal.
    const started = performance.now();
    const animation = fill.animate(
      [{ transform: "scaleX(0)" }, { transform: "scaleX(1)" }],
      { duration: 10_000, fill: "forwards" },
    );
    // Anchor the document-timeline animation before the browser's first paint.
    animation.startTime = started;
    const update = setInterval(() => {
      const elapsed = animation.effect?.getComputedTiming().progress ?? 0;
      progress = Math.floor(elapsed * 100);
    }, 100);
    let finishFrame = 0;
    void animation.finished.then(() => {
      clearInterval(update);
      progress = 100;
      finishFrame = requestAnimationFrame(oncomplete);
    }, () => {});
    return () => {
      clearInterval(update);
      cancelAnimationFrame(finishFrame);
      animation.cancel();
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
      <p class="launch-message" role="status">Opening your library…</p>
      <span class="launch-percent" aria-hidden="true">{progress}%</span>
    </div>
    <div
      class="launch-progress"
      role="progressbar"
      aria-label="Startup timer"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={progress}
    >
      <span class="launch-fill" bind:this={fill}></span>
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
