<script lang="ts">
  import { FolderPlus } from "@lucide/svelte";
  import { tick, type Snippet } from "svelte";
  import type { Game, LibraryGroup } from "../lib/types";
  import GameCard from "./GameCard.svelte";
  import { gridLayout } from "../lib/grid-layout";
  import { setArtworkWindow, clearArtworkWindow } from "../lib/backend";
  import { artworkRowsWindow, thumbnailWidth } from "../lib/artwork-window";
  let {
    games,
    groups = [],
    coverSize,
    compact = true,
    initialScroll = 0,
    scrollReset = 0,
    onscroll,
    onopen,
    onfavorite,
    onhide,
    onlaunch,
    onsavegroup,
    oncontext,
    versionCount,
    draggable = true,
    selectionMode = false,
    selectedIds = new Set<string>(),
    onselect,
    header,
  }: {
    games: Game[];
    groups?: LibraryGroup[];
    coverSize: number;
    compact?: boolean;
    initialScroll?: number;
    scrollReset?: number;
    onscroll: (top: number) => void;
    onopen: (g: Game) => void;
    onfavorite: (g: Game) => void;
    onhide?: (g: Game) => void;
    onlaunch: (g: Game) => void;
    onsavegroup?: (id: string) => void;
    oncontext?: (event: MouseEvent, game: Game) => void;
    versionCount?: (game: Game) => number;
    draggable?: boolean;
    selectionMode?: boolean;
    selectedIds?: Set<string>;
    onselect?: (game: Game, event: MouseEvent) => void;
    /** Content that scrolls away above the first row, given a card's width and gap. */
    header?: Snippet<[number, number]>;
  } = $props();
  let width = $state(900),
    height = $state(700),
    top = $state(0),
    viewport = $state<HTMLDivElement>(),
    lead = $state(0);
  // Scroll position within the rows, past the header.
  let rowTop = $derived(Math.max(0, top - (header ? lead : 0)));
  let gap = $derived(compact ? 16 : 24);
  let minimumWidth = $derived(Math.round(coverSize * (compact ? 0.75 : 1)));
  const artworkOwner = {};
  let direction = $state(1);
  let dpr = $state(1);
  let columns = $derived(
    Math.max(1, Math.floor((width + gap) / (minimumWidth + gap))),
  );
  let cardWidth = $derived((width - gap * (columns - 1)) / columns);
  let thumbnail = $derived(thumbnailWidth(cardWidth, dpr));
  let rowHeight = $derived(cardWidth * 1.5 + (compact ? 60 : 78));
  let layout = $derived(gridLayout(games, groups, columns, rowHeight));
  let first = $derived(layout.rowAt(rowTop));
  let last = $derived(
    Math.min(layout.rowCount, layout.rowAt(rowTop + height) + 1),
  );
  let start = $derived(Math.max(0, first - 1));
  let end = $derived(Math.min(layout.rowCount, last + 1));
  let visible = $derived(
    Array.from({ length: end - start }, (_, i) => layout.row(start + i)!),
  );
  export async function jumpToGroup(id: string) {
    const offset = layout.groupOffsets.get(id);
    if (offset === undefined || !viewport) return;
    viewport.scrollTop = offset + (header ? lead : 0);
    if (viewport.scrollTop !== top) {
      direction = viewport.scrollTop > top ? 1 : -1;
      top = viewport.scrollTop;
      onscroll(top);
    }
    await tick();
    viewport
      ?.querySelector<HTMLElement>(`[data-group-id="${CSS.escape(id)}"]`)
      ?.focus({ preventScroll: true });
  }
  $effect(() => {
    setArtworkWindow(
      artworkOwner,
      artworkRowsWindow(layout.row, first, last, direction, thumbnail),
    );
  });
  $effect(() => () => clearArtworkWindow(artworkOwner));
  let restoredInitial = false;
  let lastReset = -1;
  $effect(() => {
    if (!viewport) return;
    void layout.height;
    void rowHeight;
    void lead;
    const measuredWidth = width,
      measuredHeight = height,
      reset = scrollReset,
      shouldRestore = !restoredInitial || reset !== lastReset,
      requested = shouldRestore ? initialScroll : viewport.scrollTop;
    let live = true;
    // Resize bindings may update before the spacer's DOM style. Clamp only
    // after both actual measurements and the resulting layout have settled.
    void tick().then(() => {
      if (
        !live ||
        !viewport ||
        measuredWidth !== viewport.clientWidth ||
        measuredHeight !== viewport.clientHeight
      )
        return;
      restoredInitial = true;
      lastReset = reset;
      const maximum = Math.max(
        0,
        viewport.scrollHeight - viewport.clientHeight,
      );
      const target = Math.min(Math.max(0, requested), maximum);
      if (Math.abs(viewport.scrollTop - target) >= 1) {
        viewport.scrollTop = target;
      }
      top = viewport.scrollTop;
    });
    return () => {
      live = false;
    };
  });
</script>

<svelte:window bind:devicePixelRatio={dpr} />

<div
  class="library-viewport"
  bind:this={viewport!}
  bind:clientWidth={width}
  bind:clientHeight={height}
  onscroll={() => {
    if (!viewport) return;
    if (viewport.scrollTop !== top)
      direction = viewport.scrollTop > top ? 1 : -1;
    top = viewport.scrollTop;
    onscroll(top);
  }}
>
  {#if header}<div class="virtual-lead" bind:offsetHeight={lead}>
      {@render header(cardWidth, gap)}
    </div>{/if}
  <div style:height={`${layout.height}px`} class="virtual-space">
    {#each visible as row (row.key)}
      {#if row.games}
        <div
          class="game-grid"
          style:grid-template-columns={`repeat(${columns},minmax(0,1fr))`}
          style:grid-auto-rows={`${rowHeight - gap}px`}
          style:column-gap={`${gap}px`}
          data-row-pitch={rowHeight}
          style:transform={`translateY(${row.top}px)`}
        >
          {#each row.games as game (game.id)}
            <GameCard
              {game}
              draggable={draggable && !selectionMode}
              {selectionMode}
              selected={selectedIds.has(game.id)}
              {onselect}
              thumbnail={row.top + row.height > rowTop && row.top < rowTop + height
                ? thumbnail
                : Math.min(thumbnail, 256)}
              priority={row.top + row.height > rowTop && row.top < rowTop + height
                ? 0
                : 1}
              {onopen}
              {onfavorite}
              {onhide}
              {onlaunch}
              {oncontext}
              versionCount={versionCount?.(game) ?? game.copies.length}
            />
          {/each}
        </div>
      {:else}
        <h2
          class="library-group-heading"
          data-group-id={row.groupId}
          tabindex="-1"
          aria-label={`${row.name} ${row.count}`}
          style:transform={`translateY(${row.top}px)`}
        >
          <span title={row.name}>{row.name}</span><span
            class="group-count">{row.count}</span
          >
          {#if onsavegroup}<button
              class="text-button save-group-collection"
              aria-label={`Save ${row.name} as Collection`}
              onclick={() => onsavegroup?.(row.groupId!)}
              ><FolderPlus size={14} />Save as Collection</button
            >{/if}
        </h2>
      {/if}
    {/each}
  </div>
</div>
