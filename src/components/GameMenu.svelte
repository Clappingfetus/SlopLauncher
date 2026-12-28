<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import {
    MoreHorizontal,
    FolderPlus,
    Folder,
    ChevronRight,
    ArrowLeft,
    Check,
    Plus,
    Info,
    FolderOpen,
    Gamepad2,
    Play,
    Image,
    Trash2,
    Heart,
    EyeOff,
    FileText,
    ListPlus,
    Send,
    Link2,
  } from "@lucide/svelte";
  import type { GameCollection } from "../lib/types";
  let {
    gameId,
    copyId,
    browseUnavailable,
    ondetails,
    browseLabel = "Browse Game Files",
    banishLabel = "Banish…",
    onplay,
    playLabel = "Play",
    playUnavailable = "",
    onbrowse,
    onemulation,
    onsteam,
    steamUnavailable = "",
    onartwork,
    onfixmatch,
    onuninstall,
    uninstallUnavailable = "",
    onremove,
    removeLabel = "Remove from Library",
    onfilename,
    filenameLabel = "Use File Name",
    anchor,
    artworkOnly,
    onresetartwork,
    onclose,
    collections = [],
    onaddtocollection,
    onnewcollection,
    onbanish,
    onfavorite,
    onhide,
    favoriteLabel = "Add to Favorites",
    hideLabel = "Hide games",
    batchCount = 0,
    actions = [],
  }: {
    gameId: string;
    copyId?: string;
    browseUnavailable: string;
    browseLabel?: string;
    banishLabel?: string;
    ondetails: () => void;
    onplay?: () => void;
    playLabel?: string;
    playUnavailable?: string;
    onbrowse: () => void;
    onemulation?: () => void;
    onsteam?: () => void;
    steamUnavailable?: string;
    onartwork?: () => void;
    onfixmatch?: () => void;
    onuninstall?: () => void;
    uninstallUnavailable?: string;
    onremove?: () => void;
    removeLabel?: string;
    onfilename?: () => void;
    filenameLabel?: string;
    anchor?: { x: number; y: number; target?: HTMLElement };
    artworkOnly?: "cover" | "hero";
    onresetartwork?: () => void;
    onclose?: () => void;
    collections?: GameCollection[];
    onaddtocollection?: (id: string) => void;
    onnewcollection?: () => void;
    onbanish?: () => void;
    onfavorite?: () => void;
    onhide?: () => void;
    favoriteLabel?: string;
    hideLabel?: string;
    batchCount?: number;
    actions?: { id: string; label: string; run: () => void }[];
  } = $props();
  let trigger = $state<HTMLButtonElement>();
  let menu = $state<HTMLDivElement>();
  let expanded = $state(false);
  let choosingCollection = $state(false);
  async function collectionMenu(open: boolean) {
    choosingCollection = open;
    await tick();
    if (!menu) return;
    const rect = menu.getBoundingClientRect();
    menu.style.top = `${Math.max(12, Math.min(rect.top, innerHeight - rect.height - 12))}px`;
    menu
      .querySelector<HTMLButtonElement>(
        open ? "button:not(:disabled)" : "[data-collection-trigger]",
      )
      ?.focus();
  }
  let openedIdentity = $state("");
  let anchorTop = 0,
    anchorLeft = 0;
  const menuId = $props.id();
  function dismiss(restoreFocus = false) {
    if (menu?.matches(":popover-open")) menu.hidePopover();
    if (restoreFocus)
      (anchor?.target ?? trigger)?.focus({ preventScroll: true });
  }
  async function show(last = false) {
    if (!menu?.isConnected) return;
    choosingCollection = false;
    openedIdentity = JSON.stringify([gameId, copyId]);
    const rect = anchor
      ? { top: anchor.y, bottom: anchor.y, left: anchor.x, right: anchor.x }
      : trigger!.getBoundingClientRect();
    anchorTop = rect.top;
    anchorLeft = rect.left;
    menu.style.left = `${Math.max(12, Math.min(anchor ? rect.left : rect.right - 236, innerWidth - 248))}px`;
    menu.style.top = `${Math.max(12, rect.bottom + 4)}px`;
    if (!menu.matches(":popover-open")) menu.showPopover();
    const height = menu.getBoundingClientRect().height;
    menu.style.top = `${Math.max(12, Math.min(rect.bottom + 4, innerHeight - height - 12))}px`;
    await tick();
    const items = menu.querySelectorAll<HTMLButtonElement>(
      "button:not(:disabled)",
    );
    items[last ? items.length - 1 : 0]?.focus({ preventScroll: true });
  }
  function keyboard(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      if (choosingCollection) void collectionMenu(false);
      else dismiss(true);
    } else if (event.key === "ArrowLeft" && choosingCollection) {
      event.preventDefault();
      void collectionMenu(false);
    } else if (
      event.key === "ArrowRight" &&
      (event.target as HTMLElement).hasAttribute("data-collection-trigger")
    ) {
      event.preventDefault();
      void collectionMenu(true);
    } else if (["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) {
      event.preventDefault();
      const items = Array.from(
        menu!.querySelectorAll<HTMLButtonElement>("button:not(:disabled)"),
      );
      const index = items.indexOf(document.activeElement as HTMLButtonElement);
      const next =
        event.key === "Home"
          ? 0
          : event.key === "End"
            ? items.length - 1
            : (index + (event.key === "ArrowDown" ? 1 : -1) + items.length) %
              items.length;
      items[next]?.focus();
    } else if (event.key === "Tab") dismiss(true);
  }
  $effect(() => {
    void gameId;
    void copyId;
    void anchor;
    untrack(() => {
      if (anchor) void show();
      else if (openedIdentity !== JSON.stringify([gameId, copyId])) dismiss();
    });
  });
  // Entries that arrive after opening, such as Continue, must stay on screen.
  $effect(() => {
    void actions.length;
    void tick().then(() => {
      if (!menu?.matches(":popover-open")) return;
      const rect = menu.getBoundingClientRect();
      menu.style.top = `${Math.max(12, Math.min(rect.top, innerHeight - rect.height - 12))}px`;
    });
  });
  const playing = (id: string) => id === "continue" || id === "play-with";
  onMount(() => {
    const close = () => dismiss();
    const scroll = (event: Event) => {
      if (event.target instanceof Node && menu?.contains(event.target)) return;
      if (anchor) {
        dismiss();
        return;
      }
      if (!trigger) return;
      const rect = trigger.getBoundingClientRect();
      if (
        Math.abs(rect.top - anchorTop) > 1 ||
        Math.abs(rect.left - anchorLeft) > 1
      )
        dismiss();
    };
    document.addEventListener("scroll", scroll, true);
    window.addEventListener("resize", close);
    return () => {
      document.removeEventListener("scroll", scroll, true);
      window.removeEventListener("resize", close);
    };
  });
</script>

{#snippet extra(action: { id: string; label: string; run: () => void })}<button
    role="menuitem"
    onclick={() => {
      dismiss();
      action.run();
    }}
    >{#if action.id === "continue"}<Play size={16} />{:else if action.id === "play-with"}<Gamepad2
        size={16}
      />{:else}<ListPlus size={16} />{/if}{action.label}</button
  >{/snippet}

{#if !anchor}<button
    bind:this={trigger}
    class="icon-button detail-more"
    aria-label="Game menu"
    title="Game menu"
    aria-haspopup="menu"
    aria-expanded={expanded}
    aria-controls={menuId}
    onclick={() => (expanded ? dismiss() : void show())}
    onkeydown={(event) => {
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        void show(event.key === "ArrowUp");
      }
    }}><MoreHorizontal size={20} /></button
  >{/if}
<div
  bind:this={menu}
  id={menuId}
  class="game-menu"
  data-game-menu
  popover="auto"
  role="menu"
  aria-label="Game actions"
  tabindex="-1"
  ontoggle={(event) => {
    expanded = event.newState === "open";
    if (!expanded) onclose?.();
  }}
  onkeydown={keyboard}
>
  {#if artworkOnly}
    <button
      role="menuitem"
      onclick={() => {
        dismiss();
        onartwork?.();
      }}
      ><Image size={16} />{artworkOnly === "cover"
        ? "Change Box Art"
        : "Change Background"}</button
    >
    <button
      role="menuitem"
      onclick={() => {
        dismiss();
        onresetartwork?.();
      }}
      ><Image size={16} />{artworkOnly === "cover"
        ? "Use Default Box Art"
        : "Use Default Background"}</button
    >
  {:else if choosingCollection}
    <button role="menuitem" onclick={() => void collectionMenu(false)}
      ><ArrowLeft size={16} />Add to Collection</button
    >
    <div class="collection-menu-list">
      {#each collections as collection (collection.id)}
        {@const included = batchCount <= 1 && collection.gameIds.includes(gameId)}
        <button
          role="menuitem"
          disabled={!!collection.rule || included}
          title={collection.rule
            ? "Automatic collection: membership follows its saved rules"
            : included
              ? "Already in this collection"
              : `Add to ${collection.name}`}
          onclick={() => {
            onaddtocollection?.(collection.id);
            dismiss();
          }}
        >
          <Folder size={16} /><span
            >{collection.name}<small
              >{collection.rule
                ? "Automatic"
                : included
                  ? "Already added"
                  : ""}</small
            ></span
          >
          {#if included}<Check
              size={14}
            />{/if}
        </button>
      {:else}<p class="collection-menu-empty">
          Create your first collection below.
        </p>{/each}
    </div>
    {#if onnewcollection}<button
        role="menuitem"
        onclick={() => {
          onnewcollection?.();
          dismiss();
        }}><Plus size={16} />New Collection…</button
      >{/if}
  {:else}
    {#if batchCount > 1}<p class="collection-menu-empty">
        {batchCount} games selected
      </p>{/if}
    {#if batchCount <= 1 && onplay}<button
        role="menuitem"
        disabled={!!playUnavailable}
        title={playUnavailable || undefined}
        onclick={() => {
          dismiss();
          onplay?.();
        }}><Play size={16} />{playLabel}</button
      >{/if}
    {#if batchCount <= 1}{#each actions.filter((a) => playing(a.id)) as action (action.id)}{@render extra(
          action,
        )}{/each}<hr />{/if}
    {#if batchCount <= 1}<button
        role="menuitem"
        onclick={() => {
          dismiss();
          ondetails();
        }}><Info size={16} />Game Details</button
      >
    {/if}
    {#if onfavorite}<button
        role="menuitem"
        onclick={() => {
          onfavorite?.();
          dismiss();
        }}><Heart size={16} />{favoriteLabel}</button
      >{/if}
    {#if onhide}<button
        role="menuitem"
        onclick={() => {
          onhide?.();
          dismiss();
        }}><EyeOff size={16} />{hideLabel}</button
      >{/if}
    <hr />
    {#if batchCount <= 1}{#each actions.filter((a) => !playing(a.id)) as action (action.id)}{@render extra(
          action,
        )}{/each}{/if}
    {#if onaddtocollection}<button
        role="menuitem"
        data-collection-trigger
        aria-haspopup="menu"
        aria-expanded={choosingCollection}
        onclick={() => void collectionMenu(true)}
        ><FolderPlus size={16} />Add to Collection<ChevronRight
          size={14}
        /></button
      >{/if}
    <hr />
    {#if batchCount <= 1}
      <button
        role="menuitem"
        disabled={!!browseUnavailable}
        title={browseUnavailable ||
          "Open this copy’s installation folder in Explorer"}
        onclick={() => {
          dismiss(true);
          onbrowse();
        }}><FolderOpen size={16} />{browseLabel}</button
      >
      {#if onartwork}<button
          role="menuitem"
          onclick={() => {
            dismiss();
            onartwork?.();
          }}><Image size={16} />Change Artwork</button
        >{/if}
      {#if onfixmatch}<button
          role="menuitem"
          onclick={() => {
            dismiss();
            onfixmatch?.();
          }}><Link2 size={16} />Fix Match…</button
        >{/if}
      {#if onemulation}<button
          role="menuitem"
          onclick={() => {
            dismiss();
            onemulation?.();
          }}><Gamepad2 size={16} />Emulator Setup</button
        >{/if}
      {#if onfilename}<button
          role="menuitem"
          onclick={() => {
            dismiss();
            onfilename?.();
          }}><FileText size={16} />{filenameLabel}</button
        >{/if}
      {#if onsteam}<button
          role="menuitem"
          disabled={!!steamUnavailable}
          title={steamUnavailable ||
            "Add this game to your Steam library, with its artwork"}
          onclick={() => {
            dismiss();
            onsteam?.();
          }}><Send size={16} />Send to Steam</button
        >{/if}
      <hr />
      {#if onremove}<button
          role="menuitem"
          title="Takes it out of the launcher. Game files are kept."
          onclick={() => {
            dismiss();
            onremove?.();
          }}><Trash2 size={16} />{removeLabel}</button
        >{:else if onuninstall}<button
          role="menuitem"
          disabled={!!uninstallUnavailable}
          title={uninstallUnavailable || "Uninstall the selected version"}
          onclick={() => {
            dismiss();
            onuninstall?.();
          }}><Trash2 size={16} />Uninstall…</button
        >{/if}
    {/if}
    {#if batchCount > 1 && onremove}<button
        role="menuitem"
        onclick={() => {
          dismiss();
          onremove?.();
        }}><Trash2 size={16} />{removeLabel}</button
      >{/if}
    {#if batchCount > 1 && onfilename}<button
        role="menuitem"
        onclick={() => {
          dismiss();
          onfilename?.();
        }}><FileText size={16} />{filenameLabel}</button
      >{/if}
    {#if onbanish}<button
        role="menuitem"
        class="banish-action"
        onclick={() => {
          onbanish?.();
          dismiss();
        }}><Trash2 size={16} />{banishLabel}</button
      >{/if}
  {/if}
</div>

<style>
  .banish-action {
    color: var(--danger);
  }
  .game-menu hr {
    border: 0;
    border-top: 1px solid var(--line);
    margin: 4px 6px;
  }
  /* An empty group leaves no doubled or dangling line. */
  .game-menu hr:first-child,
  .game-menu hr:last-child,
  .game-menu hr + hr {
    display: none;
  }
  .banish-action :global(svg) {
    color: var(--danger);
  }
  .game-menu {
    position: fixed;
    inset: auto;
    margin: 0;
    width: 236px;
    padding: 6px;
    max-height: calc(100vh - 24px);
    overflow: auto;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 10px;
    box-shadow: 0 12px 32px var(--shadow);
  }
  .game-menu button {
    display: flex;
    justify-content: flex-start;
    gap: 10px;
    width: 100%;
    padding: 8px 10px;
    border-radius: 6px;
    font-size: 13px;
    text-align: left;
  }
  .game-menu button:hover:not(:disabled),
  .game-menu button:focus-visible {
    background: var(--surface-hover);
    outline-offset: -2px;
  }
  .collection-menu-list {
    max-height: min(330px, 48vh);
    overflow-y: auto;
    border-block: 1px solid var(--line);
    margin-block: 4px;
  }
  .collection-menu-list button span {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .collection-menu-list small {
    display: block;
    font-size: 10px;
    color: var(--muted);
    margin-top: 3px;
  }
  .collection-menu-empty {
    padding: 10px;
    color: var(--muted);
    font-size: 12px;
  }
  .game-menu button :global(svg) {
    color: var(--muted);
  }
</style>
