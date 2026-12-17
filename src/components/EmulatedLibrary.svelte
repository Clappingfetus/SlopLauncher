<script lang="ts">
  import { ChevronDown, ChevronRight, Trash2 } from "@lucide/svelte";
  import { consoleName, type ConsoleId } from "../lib/emulation";
  import type { Game } from "../lib/types";
  let {
    games,
    disabled = false,
    onremove,
  }: {
    games: Game[];
    disabled?: boolean;
    /** Removes games from the library only; game files are never touched. */
    onremove: (ids: string[]) => void;
  } = $props();
  interface Entry {
    id: string;
    title: string;
  }
  // Only games that exist solely as emulated copies can be removed here.
  const groups = $derived.by(() => {
    const map = new Map<ConsoleId, Entry[]>();
    for (const g of games) {
      const copy = g.copies[0];
      if (!g.copies.length || !g.copies.every((c) => c.source === "emulated") || !copy.emulation) continue;
      const list = map.get(copy.emulation.platform) ?? [];
      list.push({ id: g.id, title: g.title });
      map.set(copy.emulation.platform, list);
    }
    return [...map.entries()]
      .map(([platform, items]) => ({
        platform,
        items: items.sort((a, b) => a.title.localeCompare(b.title)),
      }))
      .sort((a, b) => consoleName(a.platform).localeCompare(consoleName(b.platform)));
  });
  let picked = $state<Record<string, boolean>>({}),
    open = $state<Record<string, boolean>>({}),
    filter = $state(""),
    confirming = $state<ConsoleId | "selected" | "">("");
  const total = $derived(groups.reduce((n, g) => n + g.items.length, 0));
  const chosen = $derived(
    groups.flatMap((g) => g.items.filter((i) => picked[i.id]).map((i) => i.id)),
  );
  const shown = (items: Entry[]) => {
    const q = filter.trim().toLowerCase();
    return q ? items.filter((i) => i.title.toLowerCase().includes(q)) : items;
  };
  function setGroup(items: Entry[], on: boolean) {
    for (const i of shown(items)) picked[i.id] = on;
  }
  function run(ids: string[]) {
    confirming = "";
    if (!ids.length || disabled) return;
    onremove(ids);
    for (const id of ids) delete picked[id];
  }
</script>

<section aria-label="Imported games">
  <p class="lead">
    Games you imported from emulation, by system. Removing a game takes it out of
    your library only. Your ROM files are never deleted, and you can undo right after.
  </p>
  {#if !total}
    <div class="empty"><strong>No imported games yet</strong><p>Games you scan or add will be listed here.</p></div>
  {:else}
    <div class="bar">
      <input type="search" aria-label="Filter imported games" placeholder="Filter games" bind:value={filter} />
      <span>{chosen.length} selected · {total} total</span>
      <button class="danger-button" disabled={!chosen.length || disabled} onclick={() => (confirming = "selected")}
        ><Trash2 size={14} />Remove selected ({chosen.length})</button
      >
    </div>
    {#if confirming === "selected"}
      <div class="confirm" role="alertdialog" aria-label="Confirm removal">
        <span>Remove {chosen.length} {chosen.length === 1 ? "game" : "games"} from your library? Files stay on disk.</span>
        <button class="secondary-button" onclick={() => (confirming = "")}>Cancel</button>
        <button class="danger-button" onclick={() => run(chosen)}>Remove</button>
      </div>
    {/if}
    {#each groups as g (g.platform)}
      <div class="group">
        <div class="head">
          <button class="fold" aria-label={open[g.platform] ? "Collapse" : "Expand"} onclick={() => (open[g.platform] = !open[g.platform])}
            >{#if open[g.platform]}<ChevronDown size={15} />{:else}<ChevronRight size={15} />{/if}</button
          >
          <strong>{consoleName(g.platform)}</strong>
          <small>{g.items.length} {g.items.length === 1 ? "game" : "games"}</small>
          <span class="sp"></span>
          <button class="text-button" onclick={() => { open[g.platform] = true; setGroup(g.items, true); }}>Select all</button>
          <button class="text-button" onclick={() => setGroup(g.items, false)}>None</button>
          <button class="text-button warn" {disabled} onclick={() => (confirming = g.platform)}>Remove all {g.items.length}</button>
        </div>
        {#if confirming === g.platform}
          <div class="confirm" role="alertdialog" aria-label="Confirm removal">
            <span>Remove all {g.items.length} {consoleName(g.platform)} games from your library? Files stay on disk.</span>
            <button class="secondary-button" onclick={() => (confirming = "")}>Cancel</button>
            <button class="danger-button" onclick={() => run(g.items.map((i) => i.id))}>Remove all</button>
          </div>
        {/if}
        {#if open[g.platform]}
          <ul>
            {#each shown(g.items) as i (i.id)}
              <li><label><input type="checkbox" bind:checked={picked[i.id]} /><span>{i.title}</span></label></li>
            {/each}
          </ul>
        {/if}
      </div>
    {/each}
  {/if}
</section>

<style>
  .lead,
  .empty p {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.6;
    margin: 0 0 14px;
    max-width: 66ch;
  }
  .empty strong {
    font-size: 14px;
    font-weight: 500;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }
  .bar input {
    flex: 1;
    min-width: 0;
    padding: 8px 11px;
    font-size: 12px;
  }
  .bar span {
    font-size: 11px;
    color: var(--muted);
    white-space: nowrap;
  }
  .confirm {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
    margin-bottom: 12px;
    border: 1px solid var(--line);
    border-radius: 9px;
    font-size: 12px;
  }
  .confirm span {
    flex: 1;
  }
  .group {
    border: 1px solid var(--line);
    border-radius: 10px;
    margin-bottom: 10px;
    background: var(--bg);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
  }
  .head strong {
    font-size: 13px;
    font-weight: 500;
  }
  small {
    font-size: 11px;
    color: var(--faint);
  }
  .sp {
    flex: 1;
  }
  .fold {
    display: grid;
    place-items: center;
    background: none;
    border: 0;
    color: var(--muted);
    padding: 0;
  }
  .warn {
    color: var(--danger, #e08a8a);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 8px 14px 10px;
    border-top: 1px solid var(--line);
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0 18px;
    max-height: 420px;
    overflow: auto;
  }
  li {
    padding: 5px 0;
    content-visibility: auto;
    contain-intrinsic-size: auto 28px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    cursor: pointer;
  }
  label span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  @media (max-width: 1250px) {
    ul {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
