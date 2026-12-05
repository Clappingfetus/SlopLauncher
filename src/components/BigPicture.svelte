<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { X, Volume2, VolumeX } from "@lucide/svelte";
  import type { Game } from "../lib/types";
  import type { PadAction } from "../lib/gamepad";
  import { preferredCopy } from "../lib/library";
  import { playMinutes, playTimeLabel } from "../lib/play-time";
  import { createAmbience } from "../lib/ambient";
  import AppLogo from "./AppLogo.svelte";
  import Cover from "./Cover.svelte";
  let {
    shelves,
    music,
    message,
    busy,
    onmusic,
    onplay,
    onopen,
    onclose,
  }: {
    shelves: { id: string; title: string; games: Game[] }[];
    music: boolean;
    message: string;
    busy: boolean;
    onmusic: (on: boolean) => void;
    onplay: (game: Game) => void;
    onopen: (game: Game) => void;
    onclose: () => void;
  } = $props();

  const INTRO_MS = 3400;
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
  let intro = $state(!reduced);
  let root = $state<HTMLDivElement>();
  let canvas = $state<HTMLCanvasElement>();
  let shelfId = $state("");
  let selectedId = $state("");
  let clock = $state(new Date());
  let away = $state(false);

  let tabs = $derived(shelves.filter((s) => s.games.length));
  let shelf = $derived(tabs.find((s) => s.id === shelfId) ?? tabs[0]);
  // Follow the chosen game by id, so library changes never move the selection.
  let index = $derived(Math.max(0, shelf?.games.findIndex((g) => g.id === selectedId) ?? 0));
  let game = $derived(shelf?.games[index]);
  let installed = $derived(!!game && !!preferredCopy(game)?.installed);
  let minutes = $derived(game ? playMinutes(game) : undefined);
  // Only the covers near the cursor exist, however large the library is.
  let visible = $derived(
    (shelf?.games ?? [])
      .map((g, i) => ({ g, offset: i - index }))
      .slice(Math.max(0, index - 3), index + 12),
  );
  // Covers that fly past during the opening.
  let flyers = untrack(() =>
    [...new Map(shelves.flatMap((s) => s.games).map((g) => [g.id, g])).values()]
      // Only games with artwork look like anything at speed.
      .filter((g, _, all) => g.cover || !all.some((other) => other.cover))
      .slice(0, 18),
  );

  function move(delta: number) {
    const count = shelf?.games.length ?? 0;
    if (count) selectedId = shelf!.games[Math.max(0, Math.min(count - 1, index + delta))].id;
  }
  function switchShelf(delta: number) {
    if (!tabs.length) return;
    const at = tabs.indexOf(shelf!);
    shelfId = tabs[(at + delta + tabs.length) % tabs.length].id;
    selectedId = "";
  }
  export function pad(action: PadAction) {
    if (intro) {
      intro = false;
      return;
    }
    if (action === "back") onclose();
    else if (action === "left") move(-1);
    else if (action === "right") move(1);
    else if (action === "up" || action === "previous") switchShelf(-1);
    else if (action === "down" || action === "next") switchShelf(1);
    else if (action === "accept" || action === "play") {
      if (game && !busy) onplay(game);
    } else if (action === "search") {
      if (game) onopen(game);
    } else if (action === "menu") onmusic(!music);
  }
  function keys(event: KeyboardEvent) {
    // Nothing behind this screen may react while it is open.
    event.stopPropagation();
    if (event.key === "Tab" || event.ctrlKey || event.metaKey || event.altKey) return;
    const action = (
      {
        Escape: "back",
        Backspace: "back",
        ArrowLeft: "left",
        ArrowRight: "right",
        ArrowUp: "up",
        ArrowDown: "down",
        Enter: "accept",
        " ": "accept",
        i: "search",
        m: "menu",
      } as Record<string, PadAction>
    )[event.key];
    if (!action) return;
    event.preventDefault();
    if (!(event.repeat && action === "accept")) pad(action);
  }

  /** Sparks stream in from the edges, snap into a ring, then burst. */
  function sparks(node: HTMLCanvasElement) {
    const context = node.getContext("2d");
    if (!context) return () => {};
    const ratio = Math.min(2, devicePixelRatio || 1);
    const width = (node.width = innerWidth * ratio);
    const height = (node.height = innerHeight * ratio);
    const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#9cc5ff";
    const ring = Math.min(width, height) * 0.16;
    const dots = Array.from({ length: 520 }, (_, i) => {
      const angle = (i / 520) * Math.PI * 2 + Math.random() * 0.05;
      const far = Math.max(width, height) * (0.6 + Math.random() * 0.5);
      const from = Math.random() * Math.PI * 2;
      return {
        angle,
        x: width / 2 + Math.cos(from) * far,
        y: height / 2 + Math.sin(from) * far,
        delay: Math.random() * 0.45,
        speed: 0.5 + Math.random(),
        size: (0.6 + Math.random() * 1.8) * ratio,
        white: Math.random() < 0.25,
      };
    });
    const started = performance.now();
    let frame = 0;
    const draw = (now: number) => {
      const t = (now - started) / 1000;
      context.globalCompositeOperation = "destination-out";
      context.fillStyle = "rgba(0,0,0,0.28)";
      context.fillRect(0, 0, width, height);
      context.globalCompositeOperation = "lighter";
      for (const dot of dots) {
        const gather = Math.min(1, Math.max(0, (t - dot.delay) / 1.1));
        const ease = 1 - (1 - gather) ** 4;
        const spin = dot.angle + (1 - ease) * 2.4;
        const burst = Math.max(0, t - 1.55);
        const radius = ring * (1 + burst * burst * 7 * dot.speed);
        const x = dot.x + (width / 2 + Math.cos(spin) * radius - dot.x) * ease;
        const y = dot.y + (height / 2 + Math.sin(spin) * radius - dot.y) * ease;
        context.globalAlpha = Math.max(0, gather - burst * 0.75);
        context.fillStyle = dot.white ? "#ffffff" : accent;
        context.beginPath();
        context.arc(x, y, dot.size, 0, Math.PI * 2);
        context.fill();
      }
      context.globalAlpha = 1;
      if (t < 3.2) frame = requestAnimationFrame(draw);
    };
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  }

  let ambience: ReturnType<typeof createAmbience>;
  let introPlayed = false;
  $effect(() => {
    const on = music && !away && !busy;
    const opening = intro;
    untrack(() => {
      if (!ambience && music) ambience = createAmbience();
      if (!ambience) return;
      if (opening && on && !introPlayed) {
        introPlayed = true;
        ambience.intro();
      }
      if (on) ambience.start();
      else ambience.stop();
    });
  });
  $effect(() => {
    if (intro && canvas) return sparks(canvas);
  });
  onMount(() => {
    const previous = document.activeElement as HTMLElement | null;
    void tick().then(() => root?.focus());
    const timer = setInterval(() => (clock = new Date()), 15_000);
    const done = setTimeout(() => (intro = false), INTRO_MS);
    // A game taking the screen silences the menus.
    const blur = () => (away = true);
    const focus = () => (away = false);
    const hidden = () => (away = document.hidden);
    window.addEventListener("blur", blur);
    window.addEventListener("focus", focus);
    document.addEventListener("visibilitychange", hidden);
    window.addEventListener("keydown", keys, true);
    return () => {
      clearInterval(timer);
      clearTimeout(done);
      window.removeEventListener("blur", blur);
      window.removeEventListener("focus", focus);
      document.removeEventListener("visibilitychange", hidden);
      window.removeEventListener("keydown", keys, true);
      ambience?.close();
      previous?.focus({ preventScroll: true });
    };
  });
</script>

<div bind:this={root} class="big-picture" class:intro role="dialog" aria-modal="true" aria-label="Big picture mode" tabindex="-1">
  <div class="backdrop" aria-hidden="true">
    {#if game}{#key game.id}<div class="art"><Cover {game} hero /></div>{/key}{/if}
  </div>
  <div class="aurora" aria-hidden="true"></div>

  <header>
    <span class="logo"><AppLogo /></span>
    <div class="tabs" role="group" aria-label="Shelves">
      {#each tabs as tab (tab.id)}
        <button
          class:active={tab === shelf}
          aria-current={tab === shelf}
          onclick={() => ((shelfId = tab.id), (selectedId = ""))}>{tab.title}</button
        >
      {/each}
    </div>
    <time>{clock.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" })}</time>
    <button class="round" aria-label={music ? "Turn menu music off" : "Turn menu music on"} aria-pressed={music} onclick={() => onmusic(!music)}>
      {#if music}<Volume2 size={20} />{:else}<VolumeX size={20} />{/if}
    </button>
    <button class="round" aria-label="Exit big picture mode" onclick={onclose}><X size={20} /></button>
  </header>

  {#if game}
    <div class="stage">
      {#key game.id}
        <div class="info">
          <h1>{game.title}</h1>
          <p class="meta">
            <span>{installed ? "Installed" : "Not installed"}</span>
            {#if game.year}<span>{game.year}</span>{/if}
            {#if minutes}<span>{playTimeLabel(minutes)} played</span>{/if}
            {#if game.userRating}<span>{"★".repeat(game.userRating)}</span>{/if}
          </p>
          {#if game.description}<p class="description">{game.description}</p>{/if}
        </div>
      {/key}
      <div class="actions">
        <button class="play" disabled={busy} onclick={() => onplay(game!)}>{busy ? "Starting…" : installed ? "Play" : "Install"}</button>
        <button class="details" onclick={() => onopen(game!)}>Details</button>
      </div>
    </div>
    <ul class="row" aria-label={shelf?.title}>
      {#each visible as { g, offset } (g.id)}
        <li style={`--offset:${offset}`} class:current={offset === 0} class:past={offset < 0}>
          <button
            aria-label={g.title}
            aria-current={offset === 0}
            onclick={() => (offset === 0 ? onplay(g) : (selectedId = g.id))}
          >
            <Cover game={g} />
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <div class="stage"><h1>Nothing to show yet</h1></div>
  {/if}

  <footer>
    <span aria-live="polite">{message}</span>
    <span class="hints"><b>A</b>/<b>Enter</b> play <b>B</b>/<b>Esc</b> exit <b>Y</b>/<b>I</b> details <b>LB RB</b>/<b>↑↓</b> shelf <b>Start</b>/<b>M</b> music</span>
  </footer>

  {#if intro}
    <!-- Any key, button or click skips the opening. -->
    <button class="opening" aria-label="Skip opening" onclick={() => (intro = false)}>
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
  {/if}
</div>

<style>
  .big-picture {
    --glow: var(--accent);
    position: fixed;
    inset: 0;
    z-index: 1000;
    display: grid;
    grid-template-rows: auto 1fr auto auto;
    overflow: hidden;
    background: #05070a;
    color: #f4f6f8;
    font-size: clamp(13px, 1.25vw, 22px);
    outline: 0;
  }
  .backdrop,
  .art,
  .aurora {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  .art {
    animation: fade 0.9s ease both, drift 24s ease-in-out infinite alternate;
  }
  .art :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.55;
  }
  .backdrop::after {
    content: "";
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, #05070af2 8%, #05070a80 55%, #05070a30),
      linear-gradient(0deg, #05070a 4%, #05070a00 55%);
  }
  .aurora {
    inset: -30%;
    background:
      radial-gradient(40% 30% at 20% 80%, color-mix(in srgb, var(--glow) 30%, transparent), transparent 70%),
      radial-gradient(35% 30% at 80% 20%, color-mix(in srgb, var(--glow) 18%, transparent), transparent 70%);
    animation: aurora 18s ease-in-out infinite alternate;
  }
  header,
  .stage,
  .row,
  footer {
    position: relative;
  }
  header {
    display: flex;
    align-items: center;
    gap: 1.4em;
    padding: 1.3em 3em;
  }
  .logo {
    width: 2.4em;
    height: 2.4em;
    stroke: var(--glow);
    filter: drop-shadow(0 0 0.5em var(--glow));
  }
  .tabs {
    display: flex;
    flex: 1;
    gap: 0.4em;
    min-width: 0;
    overflow: hidden;
  }
  .tabs button {
    flex: none;
    width: auto;
    padding: 0.45em 1em;
    border-radius: 99px;
    color: #c3cad2;
    font-size: 1em;
    transition: background 0.2s, color 0.2s;
  }
  .tabs button.active {
    background: #ffffff1f;
    color: #fff;
    box-shadow: inset 0 0 0 1px #ffffff30;
  }
  .round {
    display: grid;
    place-items: center;
    width: 2.6em;
    height: 2.6em;
    border-radius: 50%;
    background: #ffffff14;
    color: #fff;
  }
  .stage {
    align-self: end;
    padding: 0 3em 1.6em;
    min-height: 0;
  }
  .info {
    animation: rise 0.45s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  h1 {
    margin: 0 0 0.2em;
    max-width: 18em;
    font-size: 3.2em;
    line-height: 1.05;
    color: #fff;
    text-shadow: 0 0.1em 0.6em #000a;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 1.2em;
    margin: 0 0 0.6em;
    color: #cfd6de;
  }
  .description {
    display: -webkit-box;
    max-width: 48em;
    margin: 0 0 1em;
    overflow: hidden;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    color: #aeb6c0;
    line-height: 1.5;
  }
  .actions {
    display: flex;
    gap: 0.8em;
  }
  .play,
  .details {
    padding: 0.7em 2.4em;
    border-radius: 0.4em;
    font-size: 1.1em;
    font-weight: 700;
  }
  .play {
    background: var(--glow);
    color: var(--on-accent);
    box-shadow: 0 0 1.8em color-mix(in srgb, var(--glow) 55%, transparent);
    animation: breathe 3s ease-in-out infinite alternate;
  }
  .details {
    background: #ffffff1a;
    color: #fff;
  }
  .row {
    --width: clamp(90px, 10vw, 200px);
    height: calc(var(--width) * 1.5 + 2.4em);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    position: absolute;
    top: 1.2em;
    left: 3em;
    width: var(--width);
    height: calc(var(--width) * 1.5);
    transform: translateX(calc(var(--offset) * (var(--width) + 1em)));
    transition: transform 0.35s cubic-bezier(0.2, 0.8, 0.2, 1), opacity 0.35s;
  }
  li:not(.current) {
    opacity: 0.6;
  }
  li.past {
    opacity: 0.12;
  }
  li:not(.current):not(.past) {
    transform: translateX(calc(var(--offset) * (var(--width) + 1em) + var(--width) * 0.14));
  }
  li button {
    width: 100%;
    height: 100%;
    padding: 0;
    overflow: hidden;
    border-radius: 0.5em;
    background: #141a21;
    transform-origin: left center;
    transition: transform 0.35s cubic-bezier(0.2, 0.8, 0.2, 1), box-shadow 0.35s;
  }
  li.current button {
    transform: scale(1.12);
    box-shadow:
      0 0 0 0.18em #fff,
      0 0 2.2em var(--glow);
  }
  li :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  footer {
    display: flex;
    justify-content: space-between;
    gap: 2em;
    padding: 0.6em 3em 1.2em;
    color: #8b95a1;
    font-size: 0.8em;
  }
  footer b {
    margin-left: 0.5em;
    color: #dfe4ea;
  }

  /* Opening: covers rush past, sparks form a ring, it bursts, the name lands. */
  .opening {
    position: absolute;
    inset: 0;
    z-index: 5;
    display: grid;
    place-items: center;
    width: 100%;
    padding: 0;
    overflow: hidden;
    border: 0;
    border-radius: 0;
    background: radial-gradient(circle at center, #0d141d, #020304 70%);
    animation: leave 0.6s ease-in 2.8s forwards;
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
    box-shadow: 0 0 30px color-mix(in srgb, var(--glow) 45%, transparent);
    animation: fly 1.4s cubic-bezier(0.5, 0, 0.9, 0.5) calc(var(--i) * 60ms) forwards;
  }
  .flyer :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .flash {
    width: 100%;
    height: 100%;
    background: radial-gradient(circle, #fff, color-mix(in srgb, var(--glow) 60%, transparent) 25%, transparent 60%);
    opacity: 0;
    animation: flash 0.8s ease-out 1.5s forwards;
  }
  .shockwave {
    width: 20vmin;
    height: 20vmin;
    border: 3px solid var(--glow);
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
    filter: drop-shadow(0 0 2vmin var(--glow)) drop-shadow(0 0 6vmin var(--glow));
    animation: slam 0.7s cubic-bezier(0.2, 1.6, 0.35, 1) 1.5s forwards;
  }
  .word {
    display: flex;
    color: #fff;
    font-size: 4.2vmin;
    font-weight: 800;
    letter-spacing: 0.45em;
    text-shadow: 0 0 0.8em var(--glow);
  }
  .word i {
    font-style: normal;
    opacity: 0;
    animation: letter 0.45s ease-out calc(1.75s + var(--i) * 40ms) forwards;
  }
  .big-picture:not(.intro) header,
  .big-picture:not(.intro) .stage,
  .big-picture:not(.intro) .row,
  .big-picture:not(.intro) footer {
    animation: rise 0.6s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .big-picture:not(.intro) .row {
    animation-delay: 0.12s;
  }

  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  @keyframes drift {
    from {
      transform: scale(1.03);
    }
    to {
      transform: scale(1.12) translate(-1.5%, -1%);
    }
  }
  @keyframes aurora {
    to {
      transform: translate(8%, -6%) rotate(8deg);
    }
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(1.2em);
    }
  }
  @keyframes breathe {
    to {
      box-shadow: 0 0 0.8em color-mix(in srgb, var(--glow) 35%, transparent);
    }
  }
  @keyframes fly {
    0% {
      opacity: 0;
      transform: rotate(var(--angle)) translateY(-8vmin) rotate(calc(var(--angle) * -1)) translateZ(-1800px);
    }
    25% {
      opacity: 0.9;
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
  @media (max-height: 560px) {
    .description {
      display: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .art,
    .aurora,
    .info,
    .play,
    .big-picture:not(.intro) header,
    .big-picture:not(.intro) .stage,
    .big-picture:not(.intro) .row,
    .big-picture:not(.intro) footer {
      animation: none;
    }
    li,
    li button {
      transition: none;
    }
  }
</style>
