<script lang="ts">
  import LoadError from "./LoadError.svelte";
  import { onDestroy, tick } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import {
    GripVertical,
    ArrowUp,
    ArrowDown,
    ArrowUpRight,
    ChevronDown,
    Ellipsis,
  } from "@lucide/svelte";
  import HomeShelf from "./HomeShelf.svelte";
  import PlatformSwitch from "./PlatformSwitch.svelte";
  import type { PlatformView } from "../lib/platform-view";
  import {
    HOME_ROW_DRAG,
    moveHomeRow,
    type HomeShelf as Shelf,
  } from "../lib/home";
  import type { Game } from "../lib/types";
  let {
    platform,
    onplatform,
    shelves,
    orderChanged,
    cardWidth,
    ready,
    error,
    draggable = true,
    onorder,
    onbrowse,
    onretry,
    onrestore,
    onopen,
    onfavorite,
    onhide,
    onlaunch,
    oncontext,
    versionCount,
    onsources,
    initialTop = 0,
    scrolls = new Map<string, number>(),
    onscroll,
  }: {
    platform: PlatformView;
    onplatform: (view: PlatformView) => void;
    shelves: Shelf[];
    orderChanged: boolean;
    cardWidth: number;
    ready: boolean;
    error?: string;
    draggable?: boolean;
    onorder: (ids: string[]) => void;
    onbrowse: (id: string) => void;
    onretry: () => void;
    onrestore?: () => void;
    onopen: (g: Game) => void;
    onfavorite: (g: Game) => void;
    onhide: (g: Game) => void;
    onlaunch: (g: Game) => void;
    oncontext: (event: MouseEvent, g: Game) => void;
    versionCount: (g: Game) => number;
    onsources: () => void;
    initialTop?: number;
    scrolls?: Map<string, number>;
    onscroll?: (top: number) => void;
  } = $props();
  let dragging = $state(""),
    over = $state(""),
    after = $state(false),
    page = $state<HTMLElement>(),
    more = $state<HTMLDetailsElement>();
  let count = $derived(
    shelves.find((s) => s.id === "added")?.games.length ?? 0,
  );
  let announcement = $state("");
  const near = new SvelteMap<string, boolean>();
  let shelfObserver: IntersectionObserver | undefined;
  let focusedShelf = $state("");
  let pageBox = $state<ResizeObserverSize[]>();
  function observeShelf(section: HTMLElement, id: string) {
    shelfObserver ??= new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          const row = entry.target as HTMLElement;
          if (row.isConnected) near.set(row.dataset.homeShelf!, entry.isIntersecting);
        }
      },
      { root: section.parentElement, rootMargin: "350px 0px" },
    );
    shelfObserver.observe(section);
    return {
      destroy() {
        shelfObserver?.unobserve(section);
        near.delete(id);
        if (focusedShelf === id) focusedShelf = "";
      },
    };
  }
  onDestroy(() => shelfObserver?.disconnect());
  function move(moving: string, target: string, below: boolean, control?: HTMLButtonElement) {
    if (moving === target) return;
    const next = moveHomeRow(
      shelves.map((s) => s.id),
      moving,
      target,
      below,
    );
    onorder(next);
    const index = next.indexOf(moving);
    const title = shelves.find((s) => s.id === moving)?.title ?? "Shelf";
    announcement = `${title} moved to row ${index + 1} of ${next.length}.`;
    if (control) void tick().then(() => {
      const focusTarget = control.disabled
        ? control.closest("section")?.querySelector<HTMLButtonElement>(".shelf-title")
        : control;
      focusTarget?.focus();
    });
  }
  function finish() {
    dragging = "";
    over = "";
  }
  // A row is a taster; "View all" opens everything.
  const SHELF_LIMIT = 80;
  let rows = $derived(
    new Map(
      shelves.map((s) => [
        s.id,
        s.games.length > SHELF_LIMIT ? s.games.slice(0, SHELF_LIMIT) : s.games,
      ]),
    ),
  );
  function jumpToShelf(select: HTMLSelectElement) {
    const section = page?.querySelector<HTMLElement>(
      `[data-home-shelf="${CSS.escape(select.value)}"]`,
    );
    select.value = "";
    section?.scrollIntoView({ block: "start" });
    section?.querySelector<HTMLButtonElement>(".shelf-title")?.focus({
      preventScroll: true,
    });
  }
  $effect(() => {
    if (page) page.scrollTop = initialTop;
  });
</script>

<main
  class="home-page"
  aria-label="Home"
  bind:this={page}
  bind:contentBoxSize={pageBox}
  onscroll={(event) => onscroll?.(event.currentTarget.scrollTop)}
>
  <div class="home-heading">
    <div>
      <h1>Home</h1>
    </div>
    <div>
      {#if ready && !error}<PlatformSwitch value={platform} onchange={onplatform} />{/if}
      {#if ready && count && !error}
        <label class="shelf-jump sort-control">
          <select
            aria-label="Jump to shelf"
            onchange={(event) => jumpToShelf(event.currentTarget)}
          >
            <option value="" selected disabled>Jump to shelf</option>
            {#each shelves as shelf (shelf.id)}
              <option value={shelf.id}>{shelf.title} ({rows.get(shelf.id)!.length})</option>
            {/each}
          </select><ChevronDown size={12} />
        </label>
      {/if}
      <!-- Escape and focus leaving close the menu; summary stays the control. -->
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <details class="home-more" bind:this={more} onfocusout={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget as Node | null)) event.currentTarget.open = false;
        }} onkeydown={(event) => {
          if (event.key !== "Escape" || !more?.open) return;
          event.preventDefault();
          event.stopPropagation();
          more.open = false;
          more.querySelector("summary")?.focus();
        }}>
        <summary class="icon-button" aria-label="More Home options" title="More options"><Ellipsis size={17} /></summary>
        <div>
          <button
            type="button"
            aria-disabled={!ready || !count || !orderChanged}
            onclick={() => {
              if (!ready || !count || !orderChanged) return;
              onorder([]);
              announcement = "Default Home row order restored.";
              if (more) more.open = false;
            }}>Reset row order</button
          >
        </div>
      </details>
    </div>
  </div>
  <span class="sr-only" role="status">{announcement}</span>
  {#if error}<LoadError detail={error} {onretry} {onrestore} />
  {:else if !ready}<div class="home-empty">Opening your library…</div>
  {:else if !count && platform !== "both"}<div class="home-empty">
      <h2>No {platform === "pc" ? "PC" : "emulated"} games yet</h2>
      <button class="secondary-button" onclick={() => onplatform("both")}>Show all games</button>
    </div>
  {:else if !count}<div class="home-empty">
      <h2>Your library is ready</h2>
      <p>Connect a source or add a game to fill your shelves.</p>
      <button class="primary-button" onclick={onsources}>Connect sources</button
      >
    </div>
  {:else}
    {#each shelves as shelf, index (shelf.id)}
      {@const shown = rows.get(shelf.id)!}
      <section
        class="home-shelf"
        class:row-dragging={dragging === shelf.id}
        class:drop-before={over === shelf.id && !after && dragging !== shelf.id}
        class:drop-after={over === shelf.id && after && dragging !== shelf.id}
        data-home-shelf={shelf.id}
        use:observeShelf={shelf.id}
        onfocusin={() => (focusedShelf = shelf.id)}
        onfocusout={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget as Node | null)) focusedShelf = "";
        }}
        aria-label={shelf.title}
        ondragover={(event) => {
          if (!dragging || !event.dataTransfer?.types.includes(HOME_ROW_DRAG))
            return;
          event.preventDefault();
          event.dataTransfer.dropEffect = "move";
          over = shelf.id;
          const r = event.currentTarget.getBoundingClientRect();
          after = event.clientY > r.top + r.height / 2;
        }}
        ondragleave={(event) => {
          if (
            !(event.relatedTarget instanceof Node) ||
            !event.currentTarget.contains(event.relatedTarget)
          )
            over = "";
        }}
        ondrop={(event) => {
          if (
            !dragging ||
            event.dataTransfer?.getData(HOME_ROW_DRAG) !== dragging
          )
            return;
          event.preventDefault();
          event.stopPropagation();
          move(dragging, shelf.id, after);
          finish();
        }}
      >
        <div class="shelf-heading">
          <div>
            <h2>
              <button
                class="shelf-title"
                draggable="true"
                aria-label={`Browse ${shelf.title}`}
                title={`${shelf.title} · Click to browse, drag or use the up and down arrow keys to reorder`}
                onclick={() => onbrowse(shelf.id)}
                onkeydown={(event) => {
                  if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
                  event.preventDefault();
                  const below = event.key === "ArrowDown";
                  const target = shelves[index + (below ? 1 : -1)];
                  if (target) move(shelf.id, target.id, below, event.currentTarget);
                }}
                ondragstart={(event) => {
                  event.stopPropagation();
                  if (!event.dataTransfer) return;
                  dragging = shelf.id;
                  event.dataTransfer.setData(HOME_ROW_DRAG, shelf.id);
                  event.dataTransfer.effectAllowed = "move";
                }}
                ondragend={finish}
                ><GripVertical size={16} /><span>{shelf.title}</span></button
              ><span class="shelf-count">{shown.length}</span>
            </h2>
            <p>{shelf.description}</p>
          </div>
          <div class="shelf-controls">
            <button
              class="row-move"
              aria-label={`Move ${shelf.title} up`}
              disabled={index === 0}
              onclick={(event) => move(shelf.id, shelves[index - 1].id, false, event.currentTarget)}
              ><ArrowUp size={13} /></button
            ><button
              class="row-move"
              aria-label={`Move ${shelf.title} down`}
              disabled={index === shelves.length - 1}
              onclick={(event) => move(shelf.id, shelves[index + 1].id, true, event.currentTarget)}
              ><ArrowDown size={13} /></button
            ><button class="text-button view-all" onclick={() => onbrowse(shelf.id)}
              >View all{#if shelf.games.length > shown.length}<span aria-hidden="true">{shelf.games.length.toLocaleString()}</span>{/if}<ArrowUpRight size={15} /></button
            >
          </div>
        </div>
        {#if shelf.games.length && ((near.get(shelf.id) ?? index < 2) || focusedShelf === shelf.id)}<HomeShelf
            games={shown}
            {cardWidth}
            width={pageBox?.[0]?.inlineSize ?? 900}
            {draggable}
            {onopen}
            {onfavorite}
            {onhide}
            {onlaunch}
            {oncontext}
            {versionCount}
            initialScroll={scrolls.get(shelf.id) ?? 0}
            onscroll={(value) => scrolls.set(shelf.id, value)}
          />
        {:else if shelf.games.length}
          <!-- Reserve the same scrollable width and height, including a scrollbar
               when present, so jumping and restoring deep rows keep their position. -->
          <div class="deferred-track" inert>
            <div style:width={`${shown.length * (cardWidth + 16) - 16}px`}
              style:height={`${cardWidth * 1.5 + 52}px`}></div>
          </div>
        {:else}<div class="shelf-empty">
            {shelf.id === "played"
              ? "Play a game to start this shelf."
              : shelf.id === "short" || shelf.id === "long"
                ? "Games appear here when their Main + Extras time is available."
                : "No games on this shelf yet."}
          </div>{/if}
      </section>
    {/each}
  {/if}
</main>

<style>
  .home-page {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 30px 28px 36px;
    scrollbar-width: thin;
    scrollbar-color: var(--line) transparent;
    scrollbar-gutter: stable;
    overscroll-behavior: contain;
  }
  .home-heading {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 20px;
    margin-bottom: 28px;
  }
  .home-heading h1 {
    font-size: 28px;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .home-heading > div:last-child {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 18px;
  }
  .shelf-jump {
    position: relative;
  }
  .shelf-jump select {
    width: 116px;
    padding: 9px 24px 9px 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
  }
  .shelf-jump :global(svg) {
    position: absolute;
    right: 9px;
    pointer-events: none;
  }
  .home-more {
    position: relative;
  }
  .home-more summary {
    list-style: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 1px solid var(--line);
    border-radius: 8px;
    cursor: pointer;
  }
  .home-more summary::-webkit-details-marker {
    display: none;
  }
  .home-more > div {
    position: absolute;
    right: 0;
    top: calc(100% + 4px);
    z-index: 20;
    padding: 4px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 8px;
    box-shadow: 0 10px 24px var(--shadow);
  }
  .home-more > div button {
    white-space: nowrap;
    padding: 7px 12px;
    font-size: 12px;
    border-radius: 5px;
  }
  .home-more > div button:hover {
    background: var(--surface-hover);
  }
  .home-more > div button[aria-disabled="true"] {
    color: var(--muted);
    opacity: 0.55;
    cursor: default;
  }
  .home-shelf {
    position: relative;
    scroll-margin-top: 12px;
    margin-bottom: 26px;
    border-radius: 8px;
  }
  .deferred-track {
    overflow: auto hidden;
    padding: 4px 3px 8px;
    scrollbar-width: thin;
    pointer-events: none;
  }
  .row-dragging {
    opacity: 0.38;
  }
  .drop-before::before,
  .drop-after::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    height: 3px;
    background: var(--accent);
    border-radius: 4px;
    box-shadow: 0 0 0 3px var(--bg);
    z-index: 8;
  }
  .drop-before::before {
    top: -13px;
  }
  .drop-after::after {
    bottom: -13px;
  }
  .shelf-heading {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 10px;
    gap: 16px;
  }
  .shelf-heading > div:first-child {
    min-width: 0;
    flex: 1;
  }
  .shelf-heading h2 {
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 15px;
    font-weight: 600;
  }
  .shelf-title {
    min-width: 0;
    max-width: 100%;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 2px 0;
    cursor: grab;
  }
  .shelf-title span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .shelf-title:active {
    cursor: grabbing;
  }
  .shelf-title :global(svg) {
    flex-shrink: 0;
    color: var(--faint);
  }
  .shelf-count {
    flex-shrink: 0;
    font-size: 11px;
    color: var(--muted);
    font-weight: 400;
  }
  .shelf-heading p {
    font-size: 11px;
    color: var(--muted);
    margin: 4px 0 0 23px;
  }
  .shelf-controls {
    display: flex;
    align-items: center;
    gap: 7px;
    flex-shrink: 0;
  }
  .row-move {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    color: var(--muted);
    border: 1px solid var(--line);
    border-radius: 5px;
    opacity: 0;
  }
  .home-shelf:hover .row-move,
  .shelf-heading:focus-within .row-move {
    opacity: 1;
  }
  .shelf-title:hover span,
  .shelf-title:focus-visible span {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  @media (hover: none) {
    .row-move { opacity: 1; }
  }
  .view-all span {
    margin-left: 4px;
  }
  .shelf-controls .view-all {
    font-size: 14px;
    font-weight: 600;
    margin-left: 7px;
    padding: 4px 6px;
    white-space: nowrap;
  }
  .shelf-empty {
    padding: 23px;
    border: 1px dashed var(--line);
    border-radius: 8px;
    font-size: 12px;
    color: var(--muted);
  }
  .home-empty {
    padding: 60px 20px;
    text-align: center;
    display: grid;
    justify-items: center;
    gap: 18px;
  }
  .home-empty p {
    color: var(--muted);
    font-size: 13px;
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
