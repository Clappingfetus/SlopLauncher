<script lang="ts">
  import { Check, Minus } from "@lucide/svelte";
  import {
    sources,
    sourceNames,
    type Game,
    type ProviderStatus,
    type Source,
  } from "../lib/types";
  import { resolveTheme, type ThemeId } from "../lib/themes";
  let {
    tab,
    games,
    providers,
    theme,
    coverSize,
    compact,
    syncHours,
    banished,
    profiles,
  }: {
    tab: "appearance" | "library" | "desktop" | "accounts" | "emulation";
    games: Game[];
    providers: ProviderStatus;
    theme: ThemeId;
    coverSize: number;
    compact: boolean;
    syncHours: number;
    banished: number;
    profiles: number;
  } = $props();
  const visible = $derived(games.filter((g) => !g.hidden));
  const total = $derived(visible.length);
  const installed = $derived(
    visible.filter((g) => g.copies.some((c) => c.installed)).length,
  );
  const favorites = $derived(visible.filter((g) => g.favorite).length);
  const hidden = $derived(games.length - visible.length);
  const noCover = $derived(visible.filter((g) => !g.cover).length);
  const bySource = $derived(
    sources
      .map((s) => [
        s,
        visible.filter((g) => g.copies.some((c) => c.source === s)).length,
      ] as [Source, number])
      .filter(([, n]) => n > 0)
      .sort((a, b) => b[1] - a[1]),
  );
  const tile = $derived(Math.round(coverSize * (compact ? 0.75 : 1)));
  const covers = $derived(Math.max(2, Math.min(5, Math.floor(260 / (tile * 0.5 + 8)))));
  const accounts = $derived([
    ["SteamGridDB", "Extra covers and heroes", providers.steamGridDbConfigured],
    ["IGDB", "Descriptions, genres and dates", providers.igdbConfigured],
    [
      "RetroAchievements",
      providers.retroAchievementsUsername
        ? `Signed in as ${providers.retroAchievementsUsername}`
        : "Achievements for emulated games",
      !!providers.retroAchievementsConfigured,
    ],
    ["ScreenScraper", "Artwork for emulated games", !!providers.screenScraperConfigured],
    ["LaunchBox database", "Box art and details, kept on this PC", !!providers.launchboxInstalled],
  ] as [string, string, boolean][]);
  const sync = $derived(
    syncHours === 0
      ? "Manual only"
      : syncHours === 1
        ? "Every hour"
        : syncHours === 24
          ? "Daily"
          : `Every ${syncHours} hours`,
  );
</script>

{#if tab === "appearance"}
  <section class="rail-card" aria-label="Live preview">
    <h3>Live preview</h3>
    <div class="mini-app" style:--tile={`${Math.max(26, tile / 4)}px`}>
      <div class="mini-side">
        <i class="on"></i><i></i><i></i><i></i>
      </div>
      <div class="mini-main">
        <div class="mini-bar"><b></b><span></span></div>
        <div class="mini-grid" class:tight={compact}>
          {#each Array(covers * 3) as _, n}<i style:--n={n}></i>{/each}
        </div>
        <div class="mini-chips"><u>Play</u><u class="ghost">Favorite</u></div>
      </div>
    </div>
    <p>
      {resolveTheme(theme).name} theme · {tile}px covers · {compact
        ? "compact"
        : "comfortable"} spacing
    </p>
  </section>
  <section class="rail-card">
    <h3>Tips</h3>
    <ul class="rail-list">
      <li>Themes apply instantly, so you can try a few.</li>
      <li>Your accent color works on every theme. Reset returns to the theme's own.</li>
      <li>Compact spacing fits more games on screen.</li>
    </ul>
  </section>
{:else if tab === "library"}
  <section class="rail-card" aria-label="Library at a glance">
    <h3>At a glance</h3>
    <div class="rail-stats">
      <div><b>{total}</b><span>Games</span></div>
      <div><b>{installed}</b><span>Installed</span></div>
      <div><b>{favorites}</b><span>Favorites</span></div>
      <div><b>{hidden}</b><span>Hidden</span></div>
    </div>
    <ul class="rail-bars">
      {#each bySource as [source, n]}
        <li>
          <span>{sourceNames[source]}</span>
          <div><i style:width={`${Math.max(4, (n / (bySource[0]?.[1] || 1)) * 100)}%`}></i></div>
          <em>{n}</em>
        </li>
      {/each}
    </ul>
  </section>
  <section class="rail-card">
    <h3>Upkeep</h3>
    <dl class="rail-facts">
      <dt>Store sync</dt><dd>{sync}</dd>
      <dt>Missing covers</dt><dd class:warn={noCover > 0}>{noCover}</dd>
      <dt>Banished games</dt><dd>{banished}</dd>
    </dl>
  </section>
{:else if tab === "desktop"}
  <section class="rail-card" aria-label="Your data">
    <h3>Your data</h3>
    <div class="rail-stats">
      <div><b>{games.length}</b><span>Games stored</span></div>
      <div><b>{profiles}</b><span>Emulator profiles</span></div>
    </div>
    <p>Everything stays on this PC. Nothing is uploaded.</p>
  </section>
  <section class="rail-card">
    <h3>What a backup holds</h3>
    <ul class="rail-list">
      <li>Your games, notes and ratings</li>
      <li>Collections and play history</li>
      <li>Launch settings and emulator profiles</li>
      <li class="no">Accounts and API keys are never included</li>
    </ul>
  </section>
{:else if tab === "accounts"}
  <section class="rail-card" aria-label="Connection status">
    <h3>Connections</h3>
    <ul class="rail-status">
      {#each accounts as [name, note, ok]}
        <li class:ok>
          <span class="dot">{#if ok}<Check size={11} />{:else}<Minus size={11} />{/if}</span>
          <div><strong>{name}</strong><small>{ok ? "Connected" : note}</small></div>
        </li>
      {/each}
    </ul>
  </section>
  <section class="rail-card">
    <h3>Good to know</h3>
    <ul class="rail-list">
      <li>Every connection is optional. SlopLauncher works without them.</li>
      <li>Keys are kept in Windows' protected storage, never in the library file.</li>
    </ul>
  </section>
{/if}

<style>
  .rail-card {
    padding: 16px 18px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--sidebar);
    margin-bottom: 14px;
  }
  h3 {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent);
    margin: 0 0 12px;
  }
  p {
    font-size: 11px;
    color: var(--faint);
    line-height: 1.6;
    margin: 10px 0 0;
  }
  .mini-app {
    display: grid;
    grid-template-columns: 34px 1fr;
    height: 190px;
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
    background: var(--bg);
  }
  .mini-side {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 10px 8px;
    background: var(--sidebar);
    border-right: 1px solid var(--line);
  }
  .mini-side i {
    height: 7px;
    border-radius: 3px;
    background: var(--line);
  }
  .mini-side i.on {
    background: var(--accent);
  }
  .mini-main {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 10px;
    min-width: 0;
  }
  .mini-bar {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .mini-bar b {
    width: 38px;
    height: 7px;
    border-radius: 3px;
    background: var(--text);
    opacity: 0.8;
  }
  .mini-bar span {
    flex: 1;
    height: 7px;
    border-radius: 3px;
    background: var(--surface);
  }
  .mini-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--tile), 1fr));
    gap: 8px;
    flex: 1;
    overflow: hidden;
    align-content: start;
  }
  .mini-grid.tight {
    gap: 4px;
  }
  .mini-grid i {
    aspect-ratio: 3 / 4;
    border-radius: 4px;
    background: linear-gradient(
      160deg,
      color-mix(in srgb, var(--accent) calc(18% + var(--n) * 7%), var(--surface)),
      var(--surface)
    );
    border: 1px solid var(--line);
  }
  .mini-chips {
    display: flex;
    gap: 6px;
  }
  .mini-chips u {
    text-decoration: none;
    font-size: 9px;
    padding: 3px 9px;
    border-radius: 4px;
    background: var(--accent);
    color: var(--on-accent);
  }
  .mini-chips u.ghost {
    background: transparent;
    color: var(--muted);
    border: 1px solid var(--line);
  }
  .rail-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 9px;
    font-size: 12px;
    color: var(--muted);
    line-height: 1.5;
  }
  .rail-list li {
    padding-left: 14px;
    position: relative;
  }
  .rail-list li::before {
    content: "";
    position: absolute;
    left: 0;
    top: 7px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
  }
  .rail-list li.no::before {
    background: var(--faint);
  }
  .rail-stats {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
  }
  .rail-stats div {
    padding: 10px 12px;
    border-radius: 8px;
    background: var(--bg);
    border: 1px solid var(--line);
  }
  .rail-stats b {
    display: block;
    font-size: 20px;
    font-weight: 500;
  }
  .rail-stats span {
    font-size: 10px;
    color: var(--faint);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .rail-bars {
    list-style: none;
    margin: 14px 0 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  .rail-bars li {
    display: grid;
    grid-template-columns: 86px 1fr 26px;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    color: var(--muted);
  }
  .rail-bars div {
    height: 5px;
    border-radius: 3px;
    background: var(--line);
    overflow: hidden;
  }
  .rail-bars i {
    display: block;
    height: 100%;
    background: var(--accent);
    border-radius: 3px;
  }
  .rail-bars em {
    font-style: normal;
    text-align: right;
    color: var(--text);
  }
  .rail-facts {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 9px 12px;
    margin: 0;
    font-size: 12px;
  }
  .rail-facts dt {
    color: var(--muted);
  }
  .rail-facts dd {
    margin: 0;
    text-align: right;
  }
  .rail-facts dd.warn {
    color: var(--accent);
  }
  .rail-status {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 12px;
  }
  .rail-status li {
    display: flex;
    gap: 11px;
    align-items: center;
  }
  .rail-status .dot {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    border: 1px solid var(--line);
    color: var(--faint);
    flex: none;
  }
  .rail-status li.ok .dot {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }
  .rail-status strong {
    display: block;
    font-size: 12px;
    font-weight: 500;
  }
  .rail-status small {
    font-size: 11px;
    color: var(--faint);
  }
</style>
