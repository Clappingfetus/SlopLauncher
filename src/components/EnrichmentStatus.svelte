<script lang="ts">
  import { Library, Image, Database, Layers } from "@lucide/svelte";
  import { onDestroy } from "svelte";
  import { ActivityLatch } from "../lib/activity-latch";
  import type { AccountSource } from "../lib/types";
  import type { EnrichmentProgress } from "../lib/enrichment";
  let {
    progress,
    syncing = [],
    downloads = 0,
    catalog = { total: 0, prepared: 0, working: false },
  }: {
    progress: EnrichmentProgress;
    syncing?: AccountSource[];
    downloads?: number;
    catalog?: {
      total: number;
      prepared: number;
      working: boolean;
      retrying?: number;
      pending?: number;
      nextRetryAt?: number;
    };
  } = $props();
  let libraryWorking = $state(false),
    downloadWorking = $state(false);
  const libraries = new ActivityLatch((v) => (libraryWorking = v)),
    artwork = new ActivityLatch((v) => (downloadWorking = v));
  $effect(() => libraries.update(syncing.length > 0));
  $effect(() => artwork.update(downloads > 0));
  onDestroy(() => {
    libraries.dispose();
    artwork.dispose();
  });
  let active = $derived(progress.running + progress.queued > 0);
  let settled = $derived(
    Math.min(catalog.total, catalog.prepared + (catalog.retrying ?? 0)),
  );
  // Covers waiting on a retry timer are not work in progress.
  let cacheActive = $derived(catalog.working && (catalog.pending ?? 0) > 0);
  let busy = $derived(libraryWorking || downloadWorking || active || cacheActive);
</script>

{#if busy}<section class="activity-bar" aria-label="Background activity">
  {#if libraryWorking}<div class="activity-item" title="Connected library synchronization">
    <Library size={13} class="item-icon" />
    <span class="item-label">Libraries</span>
    <span class="item-state working">Syncing</span>
  </div>{/if}
  {#if downloadWorking}<div class="activity-item" title="Artwork download activity">
    <Image size={13} class="item-icon" />
    <span class="item-label">Downloads</span>
    <span class="item-state working">Working</span>
  </div>{/if}
  {#if active}<div class="activity-item progress-item">
    <Database size={13} class="item-icon" />
    <span class="item-label">Metadata</span>
    <progress
      aria-label="Metadata and resource checks"
      max={Math.max(progress.total, 1)}
      value={progress.completed}
    ></progress>
    <span class="item-state progress-state">{progress.completed} / {progress.total}</span>
  </div>{/if}
  {#if cacheActive}<div class="activity-item progress-item cache-item">
    <Layers size={13} class="item-icon" />
    <span class="item-label">Cover cache</span>
    <progress
      aria-label="Cover cache preparation"
      max={Math.max(catalog.total, 1)}
      value={settled}
    ></progress>
    <span class="item-state progress-state">{settled} / {catalog.total}</span>
  </div>{/if}
</section>{/if}

<style>
  .activity-bar {
    flex-shrink: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 4px 26px;
    align-items: center;
    min-height: 28px;
    padding: 3px 16px;
    border-top: 1px solid color-mix(in srgb, var(--line) 75%, transparent);
    background: var(--bg);
    color: var(--faint);
  }
  .activity-item {
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .activity-item :global(.item-icon) {
    color: var(--faint);
    flex-shrink: 0;
  }
  .item-label,
  .item-state {
    white-space: nowrap;
    font-size: 10px;
    line-height: 1;
  }
  .item-label {
    color: var(--muted);
    font-weight: 600;
  }
  .item-state {
    color: var(--faint);
    font-variant-numeric: tabular-nums;
  }
  .item-state.working {
    color: var(--accent);
  }
  progress {
    width: 140px;
    height: 3px;
    border: 0;
    border-radius: 4px;
    overflow: hidden;
    background: var(--line);
    accent-color: var(--accent);
  }
  progress::-webkit-progress-bar {
    background: var(--line);
  }
  progress::-webkit-progress-value {
    background: var(--accent);
  }
</style>
