<script lang="ts">
  import { Search, Check, LoaderCircle } from "@lucide/svelte";
  import { consoleName, type ConsoleId } from "../lib/emulation";
  import * as api from "../lib/backend";
  import { searchName } from "../lib/names";
  let {
    title,
    file,
    platform,
    currentId,
    configured,
    disabled = false,
    onpick,
    onedit,
  }: {
    title: string;
    /** The game file, offered as another thing to search for. */
    file?: string;
    platform: ConsoleId;
    currentId?: number;
    configured: boolean;
    disabled?: boolean;
    /** Pin this IGDB game, or undefined to go back to automatic matching. */
    onpick: (id: number | undefined, title?: string) => void;
    /** Open the emulator settings to change the title, system or game file. */
    onedit: () => void;
  } = $props();
  // The search box starts with the current title; the person edits it freely.
  // svelte-ignore state_referenced_locally
  let query = $state(title),
    results = $state<{ id: number; title: string; year?: number; platforms: string[] }[]>([]),
    searched = $state(false),
    busy = $state(false),
    error = $state("");
  let fileQuery = $derived(file ? searchName(file) : "");
  function fill(value: string) {
    query = value;
    results = [];
    searched = false;
    error = "";
  }
  async function search() {
    if (busy || !query.trim()) return;
    busy = true;
    error = "";
    try {
      results = await api.searchIgdbGames(query.trim(), platform);
      searched = true;
    } catch (e) {
      error = String(e);
      results = [];
    } finally {
      busy = false;
    }
  }
</script>

<div class="console-match">
  <p class="dialog-description">
    Pick the right {consoleName(platform)} game to load its artwork, description and
    release details. Your game file and launch settings stay the same.
  </p>
  {#if !configured}
    <p class="field-hint">Connect IGDB in Settings to search for matches.</p>
  {:else}
    <label
      >Find the right game
      <div class="input-with-button">
        <input
          aria-label="Find the right game"
          bind:value={query}
          onkeydown={(e) => {
            if (e.key === "Enter" && !e.isComposing) {
              e.preventDefault();
              void search();
            }
          }}
        /><button type="button" class="secondary-button" disabled={busy || disabled || !query.trim()} onclick={search}
          >{#if busy}<LoaderCircle size={15} class="spin" />{:else}<Search size={15} />{/if}Search</button
        >
      </div></label
    >
    {#if file}<p class="field-hint">
        Search for
        <button type="button" class="text-button" disabled={busy} onclick={() => fill(title)}
          >the title</button
        >
        or
        <button type="button" class="text-button" title={file} disabled={busy} onclick={() => fill(fileQuery)}
          >the file name</button
        >
      </p>{/if}
    {#if error}<p class="form-error" role="alert">{error}</p>{/if}
    {#if results.length}
      <div class="metadata-results">
        {#each results as r (r.id)}
          <button type="button" disabled={disabled} onclick={() => onpick(r.id, r.title)}>
            <span>{r.title}{r.year ? ` (${r.year})` : ""}<small> {r.platforms.join(", ")}</small></span>
            {#if r.id === currentId}<Check size={14} />{/if}
          </button>
        {/each}
      </div>
    {:else if searched}<p class="field-hint" role="status">
        No {consoleName(platform)} games found. Try a shorter title.
      </p>{/if}
    {#if currentId}<button type="button" class="text-button" {disabled} onclick={() => onpick(undefined)}
        >Go back to automatic matching</button
      >{/if}
  {/if}
  <p class="field-hint">
    Wrong name, system or game file?
    <button type="button" class="text-button" onclick={onedit}>Edit emulator settings</button>
  </p>
</div>
