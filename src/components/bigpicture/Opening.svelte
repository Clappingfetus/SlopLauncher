<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Game } from "../../lib/types";
  import { sparks } from "../../lib/sparks";
  import AppLogo from "../AppLogo.svelte";
  import Cover from "../Cover.svelte";
  let { games, ondone }: { games: Game[]; ondone: () => void } = $props();
  let canvas = $state<HTMLCanvasElement>();
  // Only games with artwork look like anything at speed.
  const flyers = untrack(() => games.filter((g, _, all) => g.cover || !all.some((o) => o.cover)).slice(0, 22));
  onMount(() => {
    const stop = canvas ? sparks(canvas) : undefined;
    const done = setTimeout(ondone, 3500);
    return () => {
      stop?.();
      clearTimeout(done);
    };
  });
</script>

<!-- Any key, button or click skips the opening. -->
<button class="opening" aria-label="Skip opening" tabindex="-1" onclick={ondone}>
  <span class="tunnel">
    {#each flyers as flyer, i (flyer.id)}
      <span class="flyer" style={`--i:${i};--angle:${(i * 137.5) % 360}deg`}><Cover game={flyer} /></span>
    {/each}
  </span>
  <canvas bind:this={canvas}></canvas>
  <span class="flash"></span>
  <span class="shockwave"></span>
  <span class="title">
    <span class="mark"><AppLogo strokeWidth={2.2} /></span>
    <span class="word">{#each "SLOPLAUNCHER" as letter, i}<i style={`--i:${i}`}>{letter}</i>{/each}</span>
  </span>
</button>

<style>
  .opening {
    position: absolute;
    inset: 0;
    z-index: 40;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    padding: 0;
    overflow: hidden;
    border: 0;
    border-radius: 0;
    background: radial-gradient(circle at center, #0d141d, #020304 70%);
    animation: leave 0.7s ease-in 2.8s forwards;
  }
  .opening > span,
  canvas {
    grid-area: 1 / 1;
  }
  canvas {
    width: 100%;
    height: 100%;
  }
  .tunnel {
    position: relative;
    width: 100%;
    height: 100%;
    perspective: 700px;
  }
  .flyer {
    position: absolute;
    top: calc(50% - 15vmin);
    left: calc(50% - 10vmin);
    width: 20vmin;
    height: 30vmin;
    overflow: hidden;
    border-radius: 8px;
    opacity: 0;
    box-shadow: 0 0 30px color-mix(in srgb, var(--accent) 45%, transparent);
    animation: fly 1.4s cubic-bezier(0.5, 0, 0.9, 0.5) calc(var(--i) * 55ms) forwards;
  }
  .flyer :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .flash {
    width: 100%;
    height: 100%;
    background: radial-gradient(circle, #fff, color-mix(in srgb, var(--accent) 60%, transparent) 25%, transparent 60%);
    opacity: 0;
    animation: flash 0.8s ease-out 1.5s forwards;
  }
  .shockwave {
    width: 20vmin;
    height: 20vmin;
    border: 3px solid var(--accent);
    border-radius: 50%;
    opacity: 0;
    animation: shockwave 1s cubic-bezier(0.1, 0.6, 0.2, 1) 1.55s forwards;
  }
  .title {
    display: grid;
    justify-items: center;
    gap: 3vmin;
  }
  .mark {
    width: 20vmin;
    height: 20vmin;
    stroke: #fff;
    opacity: 0;
    filter: drop-shadow(0 0 2vmin var(--accent)) drop-shadow(0 0 6vmin var(--accent));
    animation: slam 0.7s cubic-bezier(0.2, 1.6, 0.35, 1) 1.5s forwards;
  }
  .word {
    display: flex;
    color: #fff;
    font-size: 4.2vmin;
    font-weight: 800;
    letter-spacing: 0.45em;
    text-shadow: 0 0 0.8em var(--accent);
  }
  .word i {
    font-style: normal;
    opacity: 0;
    animation: letter 0.45s ease-out calc(1.75s + var(--i) * 40ms) forwards;
  }
  @keyframes fly {
    0% {
      opacity: 0;
      transform: rotate(var(--angle)) translateY(-8vmin) rotate(calc(var(--angle) * -1)) translateZ(-1800px);
    }
    25% {
      opacity: 0.95;
    }
    100% {
      opacity: 0;
      transform: rotate(var(--angle)) translateY(-34vmin) rotate(calc(var(--angle) * -1)) translateZ(520px);
    }
  }
  @keyframes flash {
    15% {
      opacity: 0.85;
    }
    100% {
      opacity: 0;
    }
  }
  @keyframes shockwave {
    0% {
      opacity: 1;
      transform: scale(0.8);
    }
    100% {
      opacity: 0;
      transform: scale(11);
    }
  }
  @keyframes slam {
    from {
      opacity: 0;
      transform: scale(3.2) rotate(-12deg);
    }
    to {
      opacity: 1;
      transform: scale(1);
    }
  }
  @keyframes letter {
    from {
      opacity: 0;
      transform: translateY(0.8em) scale(1.4);
      filter: blur(8px);
    }
    to {
      opacity: 1;
      transform: none;
      filter: none;
    }
  }
  @keyframes leave {
    to {
      opacity: 0;
      transform: scale(1.15);
    }
  }
</style>
