<script lang="ts">
  import { untrack } from "svelte";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import type { Game } from "../lib/types";
  import { libraryStats, type PlayDay } from "../lib/stats";
  import { playTimeLabel } from "../lib/play-time";
  import Cover from "./Cover.svelte";
  let {
    games,
    members,
    demo,
    onopen,
  }: {
    games: Game[];
    members: (id: string) => Game[];
    demo: boolean;
    onopen: (game: Game) => void;
  } = $props();
  let log = $state.raw<PlayDay[]>([]);
  let error = $state("");
  // Reload when a session saves more time.
  let tracked = $derived(games.reduce((sum, g) => sum + (g.trackedPlay?.totalSeconds ?? 0), 0));
  $effect(() => {
    void tracked;
    if (demo || !isTauri()) return;
    untrack(() => {
      invoke<PlayDay[]>("play_log").then(
        (days) => ((log = days), (error = "")),
        (e) => (error = String(e)),
      );
    });
  });
  let stats = $derived(libraryStats(games, members, log));
  let peak = $derived(Math.max(1, ...stats.months.map((m) => m.hours)));
  const month = new Intl.DateTimeFormat(undefined, { month: "short" });
  const hours = (value: number) => (value < 10 ? Math.round(value * 10) / 10 : Math.round(value));
</script>

<main class="stats-page" aria-labelledby="stats-title">
  <div class="page-eyebrow">YOUR PLAY</div>
  <h1 id="stats-title">Stats</h1>
  <dl class="tiles">
    <div><dt>Time played</dt><dd>{stats.totalMinutes ? playTimeLabel(stats.totalMinutes) : "0 h"}</dd></div>
    <div><dt>Games played</dt><dd>{stats.playedCount}</dd></div>
    <div><dt>Completed</dt><dd>{stats.completed}</dd></div>
    <div>
      <dt>Backlog</dt>
      <dd>{stats.backlog}</dd>
      {#if stats.backlogTimed}<small>about {Math.round(stats.backlogHours)} h across {stats.backlogTimed} with estimates</small>{/if}
    </div>
  </dl>

  <section>
    <h2>Hours per month</h2>
    <div class="months">
      {#each stats.months as m (m.key)}
        <div title={`${month.format(m.date)} ${m.date.getFullYear()}: ${hours(m.hours)} h`}>
          <span>{m.hours ? hours(m.hours) : ""}</span>
          <i style:height={`${(m.hours / peak) * 90}px`}></i>
          <small>{month.format(m.date)}</small>
        </div>
      {/each}
    </div>
    <p>Monthly figures count sessions timed on this PC since this feature arrived.</p>
    {#if error}<p role="alert">Play history could not load: {error}</p>{/if}
  </section>

  <div class="columns">
    <section>
      <h2>Most played</h2>
      {#if stats.mostPlayed.length}
        <ol>
          {#each stats.mostPlayed as row (row.game.id)}
            <li>
              <button onclick={() => onopen(row.game)}>
                <span class="thumb"><Cover game={row.game} thumbnail={96} priority={0} /></span>
                <span class="name">{row.game.title}</span>
                <b>{playTimeLabel(row.minutes)}</b>
              </button>
            </li>
          {/each}
        </ol>
      {:else}<p>Play a game, or sync your Steam history, to see it here.</p>{/if}
    </section>
    <section>
      <h2>{stats.year.label} in review</h2>
      <p class="review">
        {#if stats.year.games}
          <strong>{playTimeLabel(stats.year.minutes)}</strong> across
          <strong>{stats.year.games}</strong> {stats.year.games === 1 ? "game" : "games"} on
          <strong>{stats.year.days}</strong> {stats.year.days === 1 ? "day" : "days"}.
        {:else}No timed sessions yet this year.{/if}
        {stats.year.added} {stats.year.added === 1 ? "game" : "games"} joined your library.
      </p>
      <ol>
        {#each stats.year.top as row (row.game.id)}
          <li>
            <button onclick={() => onopen(row.game)}>
              <span class="thumb"><Cover game={row.game} thumbnail={96} priority={0} /></span>
              <span class="name">{row.game.title}</span>
              <b>{playTimeLabel(row.minutes)}</b>
            </button>
          </li>
        {/each}
      </ol>
    </section>
  </div>
</main>

<style>
  .stats-page {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 22px 28px 40px;
  }
  h1 {
    margin: 4px 0 16px;
  }
  h2 {
    font-size: 14px;
    margin: 0 0 10px;
  }
  section,
  .tiles > div {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 14px;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 12px;
    margin: 0 0 12px;
  }
  dt,
  small,
  p {
    color: var(--muted);
    font-size: 11px;
  }
  dd {
    margin: 4px 0 0;
    font-size: 22px;
    font-weight: 600;
  }
  .months {
    display: grid;
    grid-template-columns: repeat(12, minmax(0, 1fr));
    align-items: end;
    gap: 6px;
  }
  .months div {
    display: grid;
    justify-items: center;
    gap: 4px;
    font-size: 10px;
  }
  .months i {
    width: 100%;
    max-width: 34px;
    min-height: 2px;
    border-radius: 4px 4px 0 0;
    background: var(--accent);
  }
  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 12px;
    margin-top: 12px;
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 4px 6px;
    border-radius: 6px;
    text-align: left;
    font-size: 13px;
  }
  li button:hover {
    background: var(--surface-hover);
  }
  .thumb {
    flex: none;
    width: 24px;
    height: 36px;
    overflow: hidden;
    border-radius: 3px;
  }
  .thumb :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  b {
    font-size: 12px;
    color: var(--muted);
  }
  .review {
    font-size: 13px;
    line-height: 1.6;
  }
  .review strong {
    color: var(--text);
  }
</style>
