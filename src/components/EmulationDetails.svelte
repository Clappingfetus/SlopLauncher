<script lang="ts">
  import { Play, TriangleAlert } from "@lucide/svelte";
  import { emulationStatus, type SaveState } from "../lib/backend";
  import type { EmulatorProfile } from "../lib/emulation";
  import type { Copy } from "../lib/types";

  let {
    gameId,
    copy,
    profile,
    revision,
    busy,
    onplay,
  }: {
    gameId: string;
    copy: Copy;
    profile?: EmulatorProfile;
    revision: number;
    busy: boolean;
    onplay: (slot: number) => void;
  } = $props();

  let saves = $state.raw<SaveState[]>([]);
  let warnings = $state.raw<string[]>([]);
  let screenshots = $state.raw<string[]>([]);
  let enlarged = $state<number>();
  let focused = $state(0);
  let shownFor = "";
  // Changes with anything that moves the save files or the files a core needs.
  let identity = $derived(
    JSON.stringify([gameId, copy.id, copy.emulation, profile?.executable, profile?.corePath]),
  );
  $effect(() => {
    const key = identity;
    void revision;
    void focused;
    if (shownFor !== key) {
      saves = [];
      warnings = [];
      screenshots = [];
      enlarged = undefined;
      shownFor = key;
    }
    let current = true;
    emulationStatus(gameId, copy.id)
      .then((status) => {
        if (!current) return;
        saves = status.saves;
        warnings = status.warnings;
        screenshots = status.screenshots ?? [];
      })
      .catch(() => {});
    return () => (current = false);
  });
  const when = (ms: number) =>
    new Date(ms).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
  const slotName = (slot: number) => (slot < 0 ? "Automatic save" : `Slot ${slot}`);
</script>

<svelte:window onfocus={() => focused++} />

{#each warnings as warning}<p class="emulation-warning" role="alert">
    <TriangleAlert size={16} />{warning}
  </p>{/each}
{#if saves.length}<section class="save-states">
    <h2>Continue where you left off</h2>
    <div>
      {#each saves as save, i (save.slot)}<button
          disabled={busy}
          aria-label={`Play from ${slotName(save.slot)}, saved ${when(save.modifiedMs)}`}
          onclick={() => onplay(save.slot)}
        >
          {#if save.thumbnail}<img src={save.thumbnail} alt="" />{:else}<span
              class="no-picture"><Play size={20} /></span
            >{/if}
          <strong>{i === 0 ? "Latest · " : ""}{slotName(save.slot)}</strong>
          <small>{when(save.modifiedMs)}</small>
        </button>{/each}
    </div>
  </section>{/if}

{#if screenshots.length}<section class="shots">
    <h2>Your screenshots</h2>
    <div>
      {#each screenshots as shot, i}<button
          class:enlarged={enlarged === i}
          aria-label={enlarged === i ? "Shrink screenshot" : `Enlarge screenshot ${i + 1}`}
          onclick={() => (enlarged = enlarged === i ? undefined : i)}
          ><img src={shot} alt={`Your screenshot ${i + 1}`} /></button
        >{/each}
    </div>
  </section>{/if}

<style>
  .emulation-warning {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    margin: 0 0 18px;
    padding: 12px 14px;
    border: 1px solid var(--line);
    border-left: 3px solid #d9a441;
    border-radius: 6px;
    background: var(--surface);
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  .emulation-warning :global(svg) {
    flex: none;
    color: #d9a441;
  }
  .save-states {
    margin-bottom: 26px;
  }
  .shots {
    margin-bottom: 26px;
  }
  .shots div {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 10px;
  }
  .shots button.enlarged {
    grid-column: 1 / -1;
  }
  .shots button.enlarged img {
    aspect-ratio: auto;
  }
  .save-states div {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 10px;
  }
  button {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 6px;
    border: 1px solid var(--line);
    border-radius: 7px;
    text-align: left;
  }
  button:hover:enabled {
    border-color: var(--accent);
    background: var(--surface);
  }
  img,
  .no-picture {
    width: 100%;
    aspect-ratio: 4 / 3;
    object-fit: contain;
    border-radius: 4px;
    background: #000;
  }
  .no-picture {
    display: grid;
    place-items: center;
    color: var(--muted);
  }
  strong {
    font-size: 12px;
  }
  small {
    font-size: 11px;
    color: var(--muted);
  }
</style>
