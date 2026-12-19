<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Game } from "../lib/types";
  import { shownTitle } from "../lib/names";
  import { driveUsage, sizeLabel } from "../lib/storage";
  let {
    games,
    desktop,
    onopen,
  }: { games: Game[]; desktop: boolean; onopen: (game: Game) => void } = $props();
  const step = 15;
  let drives = $derived(driveUsage(games));
  let roots = $derived(drives.map((d) => d.root).filter((r) => /^[A-Z]:$/.test(r)).join());
  let space = $state<Record<string, { total: number; free: number }>>({});
  let shown = $state<Record<string, number>>({});
  $effect(() => {
    const wanted = roots;
    if (!desktop || !wanted) return;
    let live = true;
    // A drive that cannot be asked simply shows no capacity bar.
    invoke<{ drive: string; total: number; free: number }[]>("drive_space", {
      drives: wanted.split(","),
    })
      .then((rows) => {
        if (live && Array.isArray(rows))
          space = Object.fromEntries(rows.map((r) => [r.drive, r]));
      })
      .catch(() => {});
    return () => (live = false);
  });
</script>

{#each drives as drive (drive.root)}
  {@const disk = space[drive.root]}
  {@const limit = shown[drive.root] ?? step}
  <div class="settings-group">
    <div class="settings-group-head">
      <h3>{drive.root || "Location unknown"}</h3>
      <p>
        {drive.items.length} installed · {sizeLabel(drive.bytes || 0)} of games{drive.unsized
          ? ` · ${drive.unsized} with no size recorded`
          : ""}{disk ? ` · ${sizeLabel(disk.free)} free of ${sizeLabel(disk.total)}` : ""}
      </p>
    </div>
    {#if disk && disk.total > 0}<div
        class="drive-bar"
        role="img"
        aria-label={`${Math.round(((disk.total - disk.free) / disk.total) * 100)}% of ${drive.root} is used`}
      >
        <i class="games" style:width={`${Math.min(100, (drive.bytes / disk.total) * 100)}%`}></i>
        <i
          class="other"
          style:width={`${Math.max(0, ((disk.total - disk.free - drive.bytes) / disk.total) * 100)}%`}
        ></i>
      </div>{/if}
    <div class="settings-group-body">
      <ul>
        {#each drive.items.slice(0, limit) as item, i (`${item.game.id}:${i}`)}
          <li>
            <button class="drive-game" onclick={() => onopen(item.game)}>{shownTitle(item.game)}</button>
            <span>{item.bytes ? sizeLabel(item.bytes) : "Size unknown"}</span>
          </li>
        {/each}
      </ul>
      {#if drive.items.length > limit}<button
          class="text-button drive-more"
          onclick={() => (shown = { ...shown, [drive.root]: limit + 100 })}
          >Show more ({drive.items.length - limit} left)</button
        >{/if}
    </div>
  </div>
{:else}
  <p class="field-hint">No installed games were found yet.</p>
{/each}

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 4px 0;
  }
  li {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 5px 0;
    font-size: 12px;
  }
  li span {
    color: var(--muted);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .drive-game {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: left;
    background: transparent;
  }
  .drive-game:hover {
    text-decoration: underline;
  }
  .drive-more {
    margin: 0 0 10px;
  }
  .drive-bar {
    display: flex;
    height: 6px;
    margin: 0 0 8px;
    border-radius: 4px;
    overflow: hidden;
    background: var(--line);
  }
  .drive-bar .games {
    background: var(--accent);
  }
  .drive-bar .other {
    background: color-mix(in srgb, var(--muted) 45%, transparent);
  }
</style>
