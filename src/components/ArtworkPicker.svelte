<script lang="ts">
  import { CircleAlert, Check, FolderOpen, Image, LoaderCircle, Search } from "@lucide/svelte";
  import { acquireArtwork, chooseArtworkFile, searchArtwork } from "../lib/backend";
  import { preferredCopy } from "../lib/library";
  import Cover from "./Cover.svelte";
  import { onDestroy, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { currentResult } from "../lib/enrichment";
  import { isEmulated, selectedArtwork } from "../lib/artwork";
  import type { Game, ArtworkAsset, ArtworkChoice, ArtworkSearch } from "../lib/types";
  let {
    game,
    revision,
    gridConfigured,
    onselect,
    initialSlot = "cover",
  }: {
    game: Game;
    initialSlot?: "cover" | "hero";
    revision: number;
    gridConfigured: boolean;
    onselect: (
      slot: "cover" | "hero",
      asset: (ArtworkAsset & { source: ArtworkChoice["source"] }) | null,
    ) => void;
  } = $props();
  let slot = $state<"cover" | "hero">(untrack(() => initialSlot));
  let query = $state(untrack(() => game.title));
  let found = $state<ArtworkSearch>();
  let searching = $state(false);
  let failure = $state("");
  // A newer search, another artwork type or a closed picker drops older answers.
  let request = 0;
  function showSlot(next: "cover" | "hero") {
    if (slot === next) return;
    slot = next;
    request++;
    found = undefined;
    searching = false;
    failure = "";
  }
  async function search(event: SubmitEvent) {
    event.preventDefault();
    const current = ++request;
    searching = true;
    failure = "";
    found = undefined;
    try {
      const platform =
        (preferredCopy(game) ?? game.copies[0])?.emulation?.platform ??
        game.copies.find((c) => c.emulation)?.emulation?.platform ??
        "other";
      const answer = await searchArtwork(query, platform, slot);
      if (current === request) found = answer;
    } catch (error) {
      if (current === request) failure = String(error);
    } finally {
      if (current === request) searching = false;
    }
  }
  // One visible state for the pick in flight: applying, applied or failed.
  type Applied = ArtworkAsset & { source: ArtworkChoice["source"] };
  let applying = $state<{ slot: "cover" | "hero"; url: string; reset: boolean } | undefined>();
  let outcome = $state<{ kind: "done" | "failed"; text: string } | undefined>();
  let applyRequest = 0;
  let outcomeTimer: ReturnType<typeof setTimeout> | undefined;
  const slotName = (value: "cover" | "hero") => (value === "cover" ? "Box art" : "Background");
  function report(next: typeof outcome) {
    clearTimeout(outcomeTimer);
    outcome = next;
    if (next?.kind === "done") outcomeTimer = setTimeout(() => (outcome = undefined), 4000);
  }
  // Load the image before it replaces the current one, so a dead link never
  // leaves the game with a blank cover.
  async function apply(target: "cover" | "hero", asset: Applied | null) {
    const current = ++applyRequest;
    if (!asset) {
      applying = { slot: target, url: "", reset: true };
      report(undefined);
      onselect(target, null);
      applying = undefined;
      report({ kind: "done", text: `${slotName(target)} reset to default.` });
      return;
    }
    applying = { slot: target, url: asset.url, reset: false };
    report(undefined);
    const request = acquireArtwork(asset.url, 0, 0);
    try {
      await request.promise;
      if (closed || current !== applyRequest) return;
      onselect(target, asset);
      report({ kind: "done", text: `${slotName(target)} updated.` });
    } catch {
      if (closed || current !== applyRequest) return;
      report({
        kind: "failed",
        text: "That image could not be loaded, so your current artwork was kept. Try another one.",
      });
    } finally {
      request.release();
      if (current === applyRequest && !closed) applying = undefined;
    }
  }
  let choosingFile = $state(false);
  async function chooseFile() {
    const target = slot;
    failure = "";
    choosingFile = true;
    try {
      const url = await chooseArtworkFile();
      if (url && !closed) await apply(target, { url, source: "file" });
    } catch (error) {
      failure = String(error);
    } finally {
      choosingFile = false;
    }
  }
  let closed = false;
  let grid = $derived(currentResult(game, "steamgriddb", revision));
  let chosen = $derived(selectedArtwork(game, slot));
  const visiblePreviews = new SvelteSet<string>();
  let observer: IntersectionObserver | undefined;
  function observePreview(node: HTMLElement) {
    observer ??= new IntersectionObserver((entries, current) => {
      for (const entry of entries) {
        const url = (entry.target as HTMLElement).dataset.preview;
        if (url && entry.isIntersecting && entry.target.isConnected) {
          visiblePreviews.add(url);
          current.unobserve(entry.target);
        }
      }
    });
    observer.observe(node);
    return { destroy: () => observer?.unobserve(node) };
  }
  onDestroy(() => {
    closed = true;
    request++;
    applyRequest++;
    clearTimeout(outcomeTimer);
    observer?.disconnect();
  });
  let options = $derived.by(() => {
    const choices: (ArtworkAsset & {
      source: ArtworkChoice["source"];
      label: string;
    })[] = [];
    if (game[slot])
      choices.push({
        url: game[slot]!,
        source: "store",
        label: isEmulated(game)
          ? "Original artwork"
          : "Original / store artwork",
      });
    for (const source of ["screenscraper", "libretro", "launchbox", "igdb", "steamgriddb"] as const) {
      const data = currentResult(game, source, revision)?.data;
      const label =
        source === "steamgriddb"
          ? "SteamGridDB"
          : source === "igdb"
            ? "IGDB"
            : source === "libretro"
              ? "Libretro box art"
              : source === "launchbox"
                ? "LaunchBox"
              : "ScreenScraper";
      const assets =
        source === "steamgriddb"
          ? slot === "cover"
            ? data?.covers
            : data?.heroes
          : undefined;
      for (const asset of assets?.length
        ? assets
        : data?.[slot]
          ? [
              {
                url: data[slot]!,
                author: data.author,
                page: data.artworkPage ?? data.url,
              },
            ]
          : []) {
        if (!choices.some((c) => c.url === asset.url))
          choices.push({ ...asset, source, label });
      }
    }
    // Keep a deliberate choice visible even after provider credentials/cache change.
    if (chosen && !choices.some((c) => c.url === chosen!.url))
      choices.unshift({ ...chosen, label: "Your selection" });
    return choices;
  });
</script>

{#snippet choices(
  list: (ArtworkAsset & { source: ArtworkChoice["source"]; label: string })[],
)}
    <div class="artwork-options" class:backgrounds={slot === "hero"}>
      {#each list as option (option.url)}
        <button
          class="artwork-option"
          class:chosen={chosen?.url === option.url}
          class:applying={applying?.url === option.url}
          disabled={!!applying && applying.url !== option.url}
          aria-busy={applying?.url === option.url}
          aria-pressed={chosen?.url === option.url}
          aria-label={`Use ${option.label} ${slot === "cover" ? "box art" : "background"}${option.author ? ` by ${option.author}` : ""}`}
          onclick={() => void apply(slot, option)}
        >
          <span
            class="artwork-thumbnail"
            data-preview={option.url}
            use:observePreview
          >
            {#if visiblePreviews.has(option.url)}
              <Cover
                {game}
                preview={option.url}
                hero={slot === "hero"}
                thumbnail={slot === "hero" ? 512 : 256}
              />
            {/if}
            {#if applying?.url === option.url}<span class="applying-badge"
                ><LoaderCircle class="spin" size={18} />Applying…</span
              >{/if}
          </span>
          <span class="artwork-caption"
            ><span>{option.label}<small>{option.author ?? ""}</small></span
            >{#if chosen?.url === option.url}<Check size={16} /><small class="current-tag">Current</small>{/if}</span
          >
        </button>
      {/each}
    </div>
{/snippet}

<div class="artwork-picker">
  <p class="muted">{game.title}</p>
  <p class="artwork-policy">
    {isEmulated(game)
      ? "SteamGridDB never changes emulator artwork automatically. Check the game and platform before choosing an image."
      : "Store artwork is the default. SteamGridDB only fills missing covers. Your selections stay in place until you reset them."}
  </p>
  <div class="artwork-tabs" role="group" aria-label="Artwork type">
    <button
      class:active={slot === "cover"}
      aria-pressed={slot === "cover"}
      onclick={() => showSlot("cover")}>Box art</button
    >
    <button
      class:active={slot === "hero"}
      aria-pressed={slot === "hero"}
      onclick={() => showSlot("hero")}>Background</button
    >
  </div>
  <div class="artwork-outcome" role="status" aria-live="polite">
    {#if applying && !applying.reset}<p class="working"><LoaderCircle class="spin" size={15} />Applying {slotName(applying.slot).toLowerCase()}…</p
      >{:else if outcome?.kind === "done"}<p class="done"><Check size={15} />{outcome.text}</p
      >{:else if outcome?.kind === "failed"}<p class="failed" role="alert"><CircleAlert size={15} />{outcome.text}</p>{/if}
  </div>
  <button
    class="artwork-default"
    aria-pressed={!chosen}
    disabled={!!applying}
    onclick={() => void apply(slot, null)}
  >
    <span
      ><strong>Use default artwork</strong><small
        >{isEmulated(game)
          ? "Your artwork, then libretro box art and IGDB"
          : "Store first · fill gaps automatically"}</small
      ></span
    >
    {#if !chosen}<Check size={18} />{/if}
  </button>
  <form class="artwork-search" onsubmit={search}>
    <input
      type="search"
      aria-label="Game title to search for art"
      placeholder="Search art by game title"
      bind:value={query}
      maxlength="200"
    />
    <button type="submit" disabled={searching || query.trim().length < 2}>
      {#if searching}<LoaderCircle class="spin" size={15} />Searching…{:else}<Search size={15} />Search{/if}
    </button>
    <button type="button" disabled={choosingFile || !!applying} onclick={chooseFile}
      >{#if choosingFile}<LoaderCircle class="spin" size={15} />Waiting for file…{:else}<FolderOpen size={15} />Choose image file…{/if}</button
    >
  </form>
  {#if failure}<p class="muted" role="alert">{failure}</p>{/if}
  {#if searching}<div class="artwork-options skeleton" class:backgrounds={slot === "hero"} aria-hidden="true">
      {#each [1, 2, 3, 4] as n (n)}<span class="artwork-option placeholder"><span class="artwork-thumbnail"></span></span>{/each}
    </div>
    <p class="artwork-status" role="status"><LoaderCircle class="spin" size={16} />Searching for {slot === "cover" ? "box art" : "backgrounds"}…</p>
  {/if}
  {#if found && !searching}
    <div role="status">
      {#each found.errors as message}<p class="muted">{message}</p>{/each}
      {#if !found.results.length}<p class="muted">
          No {slot === "cover" ? "box art" : "backgrounds"} found for that title.
        </p>{/if}
    </div>
    {#if found.results.length}
      <h4>Search results</h4>
      {@render choices(
        found.results.map((r) => ({
          ...r,
          label: r.title,
        })),
      )}
      <h4>Suggested for this game</h4>
    {/if}
  {/if}
  {#if !gridConfigured}<p class="muted">
      Connect SteamGridDB in Settings to browse more artwork.
    </p>
  {:else if !grid}<p class="artwork-status" role="status">
      <LoaderCircle class="spin" size={16} />Loading SteamGridDB artwork…
    </p>
  {:else if grid.status !== "ready"}<p class="muted" role="status">
      {grid.message ?? "No SteamGridDB artwork is available for this match."}
      {grid.status === "unavailable"
        ? "Your current artwork is kept; a retry is scheduled."
        : ""}
    </p>{/if}
  {#if options.length}
    {@render choices(options)}
  {:else}<div class="artwork-empty">
      <Image size={28} />
      <p>No {slot === "cover" ? "box art" : "backgrounds"} available yet.</p>
      <small
        >Check the provider match in Game Details if this game was
        misidentified.</small
      >
    </div>{/if}
</div>

<style>
  .artwork-picker {
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-gutter: stable;
    scroll-padding-block: 8px;
    padding: 4px;
    margin-inline: -4px;
  }
  .artwork-policy {
    font-size: 13px;
    line-height: 1.6;
    color: var(--muted);
    margin: 12px 0 20px;
  }
  .artwork-tabs {
    display: flex;
    gap: 6px;
    margin-bottom: 16px;
  }
  .artwork-tabs button {
    padding: 9px 15px;
    border: 1px solid var(--line);
    border-radius: 7px;
    transition:
      background 0.12s,
      border-color 0.12s,
      color 0.12s;
  }
  .artwork-tabs button:hover {
    background: var(--surface);
    border-color: var(--muted);
  }
  .artwork-tabs .active {
    background: var(--surface-hover);
    color: var(--accent);
    border-color: var(--accent);
  }
  .artwork-default {
    display: flex;
    justify-content: space-between;
    align-items: center;
    width: 100%;
    padding: 14px;
    text-align: left;
    border: 1px solid var(--line);
    border-radius: 9px;
    margin-bottom: 18px;
    transition:
      background 0.12s,
      border-color 0.12s;
  }
  .artwork-default:hover {
    background: var(--surface);
    border-color: var(--muted);
  }
  .artwork-default[aria-pressed="true"] {
    border-color: var(--accent);
  }
  small {
    display: block;
    color: var(--muted);
    font-size: 11px;
    line-height: 1.5;
    margin-top: 4px;
  }
  .artwork-search {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 16px;
  }
  .artwork-search input {
    padding: 9px 11px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 7px;
    flex: 1;
    min-width: 160px;
  }
  .artwork-search button {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 9px 13px;
    border: 1px solid var(--line);
    border-radius: 7px;
  }
  .artwork-search button:not(:disabled):hover {
    background: var(--surface);
    border-color: var(--muted);
  }
  h4 {
    font-size: 13px;
    margin: 16px 0 10px;
  }
  .artwork-status {
    display: flex;
    gap: 8px;
    align-items: center;
    color: var(--muted);
    font-size: 13px;
  }
  .artwork-options {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(124px, 1fr));
    gap: 14px;
  }
  .artwork-options.backgrounds {
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  }
  .artwork-option {
    display: block;
    min-width: 0;
    padding: 0;
    text-align: left;
    border: 1px solid var(--line);
    border-radius: 9px;
    overflow: hidden;
    transition:
      border-color 0.12s,
      background 0.12s;
  }
  .artwork-option:hover {
    border-color: var(--muted);
    background: var(--surface);
  }
  .artwork-option.chosen {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }
  .artwork-option:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
  .artwork-thumbnail {
    position: relative;
    display: block;
    aspect-ratio: 2/3;
    background: var(--surface);
    overflow: hidden;
  }
  .backgrounds .artwork-thumbnail {
    aspect-ratio: 16/7;
  }
  .artwork-thumbnail :global(img) {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .artwork-caption {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 10px;
    font-size: 12px;
  }
  .artwork-caption > span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .artwork-thumbnail:empty,
  .placeholder .artwork-thumbnail {
    background: linear-gradient(100deg, var(--surface) 30%, var(--surface-hover, var(--line)) 50%, var(--surface) 70%);
    background-size: 200% 100%;
    animation: artwork-shimmer 1.4s linear infinite;
  }
  @keyframes artwork-shimmer {
    to { background-position: -200% 0; }
  }
  @media (prefers-reduced-motion: reduce) {
    .artwork-thumbnail:empty, .placeholder .artwork-thumbnail { animation: none; }
  }
  .applying-badge {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    font-size: 12px;
    background: color-mix(in srgb, var(--bg, #000) 70%, transparent);
  }
  .artwork-option.applying { border-color: var(--accent); }
  .artwork-option:disabled { opacity: 0.55; cursor: progress; }
  .current-tag { display: inline; margin: 0 0 0 4px; color: var(--accent); }
  .artwork-outcome { min-height: 22px; margin-bottom: 10px; }
  .artwork-outcome p { display: flex; gap: 7px; align-items: center; margin: 0; font-size: 13px; }
  .artwork-outcome .working { color: var(--muted); }
  .artwork-outcome .done { color: var(--accent); }
  .artwork-outcome .failed { color: var(--danger, #e5484d); }
  .artwork-empty {
    text-align: center;
    padding: 28px 12px;
    color: var(--muted);
  }
</style>
