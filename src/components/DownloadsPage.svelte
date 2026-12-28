<script lang="ts">
  import { Download, ExternalLink, Play } from "@lucide/svelte";
  import { sourceNames, type Game } from "../lib/types";
  import { formatBytes, stateLabel, type DownloadRow } from "../lib/downloads";
  import Cover from "./Cover.svelte";
  let {
    rows,
    games,
    onopen,
    onstart,
    onshow,
  }: {
    rows: DownloadRow[];
    games: Game[];
    onopen: (game: Game) => void;
    onstart: (row: DownloadRow) => void;
    onshow: () => void;
  } = $props();
  const gameOf = (row: DownloadRow) => games.find((g) => g.id === row.gameId);
  let running = $derived(rows.filter((r) => r.state === "active"));
  let queued = $derived(rows.filter((r) => r.state === "queued" || r.state === "waiting"));
  let pending = $derived(rows.filter((r) => r.state === "pending" || r.state === "paused"));
  let groups = $derived([
    { id: "active", title: "Downloading", items: running },
    { id: "queued", title: "Queued", items: queued },
    { id: "pending", title: "Pending updates and paused", items: pending },
  ]);
</script>

<div class="downloads-page">
  <div class="wrap">
    <header>
      <h1>Downloads</h1>
      <button class="secondary-button" onclick={onshow}
        ><ExternalLink size={15} />Open Steam downloads</button
      >
    </header>
    <p class="note">
      Steam installs and updates show real progress. Epic, GOG, itch and Amazon hand the
      install to their own app, so they appear here as waiting until the game is detected.
    </p>
    {#if !rows.length}
      <section class="empty"><Download size={22} /><p>Nothing downloading, queued or waiting.</p></section>
    {/if}
    {#each groups as group (group.id)}
      {#if group.items.length}
        <section aria-label={group.title}>
          <h2>{group.title} <span>{group.items.length}</span></h2>
          <ul>
            {#each group.items as row (row.copyId)}
              {@const game = gameOf(row)}
              <li data-state={row.state}>
                <button class="thumb" disabled={!game} onclick={() => game && onopen(game)} aria-label={`View ${row.title}`}
                  >{#if game}<Cover {game} thumbnail={90} priority={0} />{/if}</button
                >
                <div class="body">
                  <strong>{row.title}</strong>
                  <span class="meta"
                    >{row.kind === "update" ? "Update" : "Install"} · {(sourceNames as Record<string, string>)[row.source] ??
                      row.source} · {stateLabel[row.state]}{#if row.bytesTotal}{" "}
                      · {formatBytes(row.bytesDone ?? 0)} of {formatBytes(row.bytesTotal)}{/if}</span
                  >
                  {#if row.state === "active" || row.state === "paused" || row.state === "queued"}
                    <div
                      class="bar"
                      role="progressbar"
                      aria-valuemin="0"
                      aria-valuemax="100"
                      aria-valuenow={row.progress === null ? undefined : Math.round(row.progress * 100)}
                      aria-label={`${row.title} progress`}
                    >
                      <span
                        class:indeterminate={row.progress === null && row.state === "active"}
                        style:width={row.progress === null ? undefined : `${row.progress * 100}%`}
                      ></span>
                    </div>
                  {/if}
                </div>
                {#if row.progress !== null}<span class="percent">{Math.round(row.progress * 100)}%</span>{/if}
                {#if row.source === "steam" && (row.state === "pending" || row.state === "paused")}
                  <button class="secondary-button" onclick={() => onstart(row)}
                    ><Play size={14} />{row.state === "paused" ? "Resume" : "Update"}</button
                  >
                {/if}
              </li>
            {/each}
          </ul>
        </section>
      {/if}
    {/each}
  </div>
</div>

<style>
  .downloads-page {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 22px 28px 40px;
  }
  .wrap {
    display: grid;
    gap: 14px;
    max-width: 900px;
    margin: 0 auto;
    font-size: 13px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  h1 {
    margin: 0;
    font-size: 24px;
  }
  h2 {
    margin: 0 0 10px;
    font-size: 1.05em;
  }
  h2 span {
    color: var(--muted);
    font-weight: 400;
  }
  .note {
    margin: 0;
    color: var(--muted);
  }
  section {
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--surface);
  }
  .empty {
    display: grid;
    justify-items: center;
    gap: 6px;
    color: var(--muted);
  }
  ul {
    display: grid;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .thumb {
    flex: none;
    width: 46px;
    aspect-ratio: 3 / 4;
    padding: 0;
    overflow: hidden;
    border: 0;
    border-radius: 6px;
    background: var(--surface-2, #0002);
  }
  /* A game without art shows its fallback tile; the title text does not fit in 46px. */
  .thumb :global(img.box-art),
  .thumb :global(.cover-frame),
  .thumb :global(.cover-fallback) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .thumb :global(.cover-fallback span) {
    display: none;
  }
  .thumb :global(.cover-fallback svg) {
    width: 55%;
    height: auto;
  }
  .body {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 4px;
  }
  .meta {
    color: var(--muted);
    font-size: 12px;
  }
  .percent {
    width: 3em;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .bar {
    height: 6px;
    overflow: hidden;
    border-radius: 3px;
    background: #ffffff1a;
  }
  .bar span {
    display: block;
    height: 100%;
    background: var(--accent, #4c9aff);
    transition: width 0.4s linear;
  }
  li[data-state="paused"] .bar span,
  li[data-state="queued"] .bar span {
    opacity: 0.45;
  }
  .indeterminate {
    width: 35%;
    animation: slide 1.4s ease-in-out infinite;
  }
  @keyframes slide {
    from { transform: translateX(-100%); }
    to { transform: translateX(300%); }
  }
  @media (prefers-reduced-motion: reduce) {
    .indeterminate { animation: none; width: 100%; opacity: 0.5; }
    .bar span { transition: none; }
  }
</style>
