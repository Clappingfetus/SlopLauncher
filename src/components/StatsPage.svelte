<script lang="ts">
  import { untrack } from "svelte";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { sourceNames, type Game, type Source } from "../lib/types";
  import { libraryStats, type PlayDay } from "../lib/stats";
  import { playTimeLabel } from "../lib/play-time";
  import Cover from "./Cover.svelte";
  let {
    games,
    members,
    demo,
    onopen,
    big = false,
    onsurprise,
    showHidden = false,
  }: {
    games: Game[];
    members: (id: string) => Game[];
    demo: boolean;
    onopen: (game: Game) => void;
    /** The controller layout used inside big picture mode. */
    big?: boolean;
    onsurprise?: () => void;
    showHidden?: boolean;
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
  let stats = $derived(libraryStats(games, members, log, new Date(), showHidden));
  let peak = $derived(Math.max(1, ...stats.months.map((m) => m.hours)));
  const month = new Intl.DateTimeFormat(undefined, { month: "short" });
  const statusNames = { completed: "Completed", playing: "Playing", "on-hold": "On hold", played: "Played, no status", unplayed: "Not started" };
  const hours = (value: number) => (value < 10 ? Math.round(value * 10) / 10 : Math.round(value));
</script>

{#snippet gameList(rows: { game: Game; minutes: number }[], prefix: string)}
  {@const most = Math.max(1, ...rows.map((r) => r.minutes))}
  <ol>
    {#each rows as row, i (row.game.id)}
      <li data-row={big ? "" : undefined} data-center={big ? "" : undefined}>
        <button data-item={big ? "" : undefined} data-key={`${prefix}-${row.game.id}`} onclick={() => onopen(row.game)}>
          <em>{i + 1}</em>
          <span class="thumb"><Cover game={row.game} thumbnail={256} priority={0} /></span>
          <span class="name">{row.game.title}<span class="meter"><i style:width={`${(row.minutes / most) * 100}%`}></i></span></span>
          <b>{playTimeLabel(row.minutes)}</b>
        </button>
      </li>
    {/each}
  </ol>
{/snippet}

{#snippet bars(rows: { name: string; count: number }[])}
  {@const most = Math.max(1, ...rows.map((r) => r.count))}
  <ul>
    {#each rows as row (row.name)}
      <li class="bar"><span>{row.name}</span><span class="meter"><i style:width={`${(row.count / most) * 100}%`}></i></span><b>{row.count}</b></li>
    {/each}
  </ul>
{/snippet}

<main class="stats-page" class:big aria-label="Stats">
  <div class="wrap">
    {#if !big}
      <h1>Stats</h1>
    {/if}

    <section class="hero" data-row={big ? "" : undefined} data-center={big ? "" : undefined}>
      <div class="total">
        <small>Time played</small>
        <strong>{stats.totalMinutes ? playTimeLabel(stats.totalMinutes) : "0 h"}</strong>
        <small>across {stats.playedCount} of {stats.total} games</small>
      </div>
      <dl>
        <div><dt>Completed</dt><dd>{stats.completed}</dd></div>
        <div><dt>Backlog</dt><dd>{stats.backlog}</dd></div>
        <div><dt>To clear it</dt><dd>{stats.backlogTimed ? `${Math.round(stats.backlogHours)} h` : "—"}</dd>{#if stats.backlogTimed}<small>{stats.backlogTimed} with estimates</small>{/if}</div>
        <div><dt>Added in {stats.year.label}</dt><dd>{stats.year.added}</dd></div>
      </dl>
      {#if onsurprise}<button class="surprise" data-item data-key="surprise" onclick={onsurprise}>Pick something from my backlog</button>{/if}
    </section>

    <section data-row={big ? "" : undefined} data-center={big ? "" : undefined}>
      <h2>Library progress</h2>
      <div class="stack" aria-hidden="true">
        {#each stats.statuses as part (part.status)}{#if part.count}<i class={part.status} style:flex-grow={part.count}></i>{/if}{/each}
      </div>
      <p class="legend">
        {#each stats.statuses as part (part.status)}<span><i class={part.status}></i>{statusNames[part.status]} <b>{part.count}</b></span>{/each}
      </p>
    </section>

    <section data-row={big ? "" : undefined} data-center={big ? "" : undefined}>
      <h2>Hours per month</h2>
      {#if !stats.months.some((m) => m.hours >= 0.05)}<p class="note">No hours to chart yet. Play something and this fills in.</p>{:else}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="months" data-item={big ? "" : undefined} data-key="months" tabindex={big ? 0 : undefined}>
        {#each stats.months as m (m.key)}
          <div title={`${month.format(m.date)} ${m.date.getFullYear()}: ${hours(m.hours)} h`}>
            <span>{m.hours >= 0.05 ? hours(m.hours) : ""}</span>
            <i class:none={!m.hours} style:height={`${(m.hours / peak) * 100}%`}></i>
            <small>{month.format(m.date)}</small>
          </div>
        {/each}
      </div>
      <p class="note">Counts sessions timed on this PC.</p>
      {/if}
      {#if error}<p role="alert">Play history could not load: {error}</p>{/if}
    </section>

    <div class="columns">
      <section>
        <h2>Most played</h2>
        {#if stats.mostPlayed.length}{@render gameList(stats.mostPlayed.slice(0, 8), "top")}
        {:else}<p class="note">Play a game, or sync your Steam history, to see it here.</p>{/if}
      </section>
      <section>
        <h2>{stats.year.label} in review</h2>
        {#if stats.year.games}
          <p class="review">
            <strong>{playTimeLabel(stats.year.minutes)}</strong> across <strong>{stats.year.games}</strong>
            {stats.year.games === 1 ? "game" : "games"} on <strong>{stats.year.days}</strong> {stats.year.days === 1 ? "day" : "days"}.
          </p>
          {@render gameList(stats.year.top, "year")}
        {:else}<p class="note">No timed sessions yet this year.</p>{/if}
      </section>
    </div>

    <div class="columns thirds">
      <section>
        <h2>Where your games are</h2>
        {@render bars(stats.sources.map((s) => ({ name: sourceNames[s.name as Source] ?? s.name, count: s.count })))}
      </section>
      <section>
        <h2>Top genres</h2>
        {#if stats.genres.length}{@render bars(stats.genres)}{:else}<p class="note">No genre details yet.</p>{/if}
      </section>
      <section>
        <h2>Your ratings</h2>
        {@render bars(stats.ratings.map((r) => ({ name: `★ ${r.stars}`, count: r.count })))}
      </section>
    </div>
  </div>
</main>

<style>
  .stats-page {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 22px 28px 40px;
    --card: var(--surface);
    --edge: var(--line);
    --dim: var(--muted);
  }
  .big {
    overflow: visible;
    padding: 0;
    --card: #ffffff0d;
    --edge: #ffffff14;
    --dim: #9aa5b1;
    flex: none;
  }
  /* One em-based layout: the desktop sets a compact size, big picture inherits its own. */
  .wrap {
    display: grid;
    gap: 1em;
    max-width: 1100px;
    margin: 0 auto;
    font-size: 13px;
  }
  .big .wrap {
    max-width: 80em;
    font-size: 1em;
  }
  h1 {
    margin: 0;
    font-size: 24px;
  }
  h2 {
    margin: 0 0 0.9em;
    font-size: 1.05em;
  }
  section {
    min-width: 0;
    padding: 1.2em 1.3em;
    border: 1px solid var(--edge);
    border-radius: 0.9em;
    background: var(--card);
  }
  .hero {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2.5em;
    background: linear-gradient(120deg, color-mix(in srgb, var(--accent) 22%, transparent), transparent 70%), var(--card);
  }
  .total {
    display: grid;
  }
  .total strong {
    font-size: 3em;
    line-height: 1.15;
    color: var(--accent);
  }
  small,
  dt,
  .note {
    color: var(--dim);
    font-size: 0.85em;
  }
  .note {
    margin: 0.7em 0 0;
  }
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: 2.2em;
    margin: 0;
  }
  dd {
    margin: 0.15em 0 0;
    font-size: 1.7em;
    font-weight: 700;
  }
  dl small {
    display: block;
  }
  .surprise {
    width: auto;
    margin-left: auto;
    padding: 0.8em 1.3em;
    border-radius: 0.6em;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 700;
  }
  .stack {
    display: flex;
    gap: 2px;
    height: 0.9em;
    overflow: hidden;
    border-radius: 99px;
  }
  .completed {
    background: var(--accent);
  }
  .playing {
    background: color-mix(in srgb, var(--accent) 65%, #444);
  }
  .on-hold {
    background: color-mix(in srgb, var(--accent) 35%, #555);
  }
  .played {
    background: color-mix(in srgb, var(--accent) 18%, #666);
  }
  .unplayed {
    background: color-mix(in srgb, var(--dim) 35%, transparent);
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 1.6em;
    margin: 0.9em 0 0;
  }
  .legend span {
    display: flex;
    align-items: center;
    gap: 0.45em;
  }
  .legend i {
    width: 0.75em;
    height: 0.75em;
    border-radius: 3px;
  }
  .months {
    display: grid;
    grid-template-columns: repeat(12, minmax(0, 1fr));
    gap: 0.6em;
    border-radius: 0.5em;
  }
  .months:focus {
    outline: 2px solid var(--accent);
    outline-offset: 0.4em;
  }
  .months div {
    display: grid;
    grid-template-rows: 1.4em 10em 1.6em;
    justify-items: center;
    align-items: end;
  }
  .months i {
    width: 100%;
    max-width: 3em;
    min-height: 3px;
    border-radius: 0.35em 0.35em 0 0;
    background: linear-gradient(var(--accent), color-mix(in srgb, var(--accent) 45%, transparent));
  }
  .months i.none {
    background: var(--edge);
  }
  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(22em, 1fr));
    gap: 1em;
  }
  .thirds {
    grid-template-columns: repeat(auto-fit, minmax(18em, 1fr));
  }
  ol,
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  ol button {
    display: flex;
    justify-content: flex-start;
    align-items: center;
    gap: 0.9em;
    width: 100%;
    padding: 0.4em 0.5em;
    border-radius: 0.5em;
    text-align: left;
    font: inherit;
  }
  ol button:hover,
  ol button:focus {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .big button:focus {
    outline: 0.15em solid #fff;
  }
  em {
    width: 1.2em;
    color: var(--dim);
    font-style: normal;
    text-align: center;
  }
  .thumb {
    flex: none;
    width: 2.6em;
    height: 3.9em;
    overflow: hidden;
    border-radius: 0.3em;
  }
  /* Cover renders its image inside a display:contents wrapper, so a child
     selector never reaches it; target the image itself, as the library does. */
  .thumb :global(img.box-art),
  .thumb :global(.cover-frame.framed),
  .thumb :global(.cover-fallback) {
    width: 100%;
    height: 100%;
  }
  .thumb :global(img.box-art) {
    display: block;
  }
  .thumb :global(img.box-art) {
    object-fit: cover;
  }
  .thumb :global(.cover-frame.framed img.box-art) {
    object-fit: contain;
  }
  .thumb :global(.cover-fallback span),
  .thumb :global(.cover-fallback svg) {
    display: none;
  }
  .thumb :global(.cover-fallback) {
    background: var(--edge);
  }
  .name {
    flex: 1;
    display: grid;
    gap: 0.45em;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .meter {
    display: block;
    height: 0.4em;
    overflow: hidden;
    border-radius: 99px;
    background: var(--edge);
  }
  .meter i {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: var(--accent);
  }
  .bar {
    display: grid;
    grid-template-columns: 8em minmax(0, 1fr) 2.5em;
    align-items: center;
    gap: 0.8em;
    padding: 0.3em 0;
  }
  .bar > span:first-child {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .bar b {
    text-align: right;
  }
  b {
    color: var(--dim);
  }
  .review {
    margin: 0 0 0.8em;
    line-height: 1.6;
  }
</style>
