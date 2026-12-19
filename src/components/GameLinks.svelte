<script lang="ts">
  import { emulatedOnly } from "../lib/names";
  import {
    BookOpen,
    Clock3,
    MessagesSquare,
    BookMarked,
    Store,
    Puzzle,
    Trophy,
  } from "@lucide/svelte";
  import type { Game } from "../lib/types";
  import { resourceLinks } from "../lib/enrichment";
  import { openResource } from "../lib/backend";
  import { preferredCopy } from "../lib/library";
  import { gameContextIdentity } from "../lib/versions";
  let {
    game,
    revision = 0,
    onerror = () => {},
    onopen,
  }: {
    game: Game;
    revision?: number;
    onerror?: (message: string) => void;
    onopen?: (url: string) => void;
  } = $props();
  let expiryTick = $state(0);
  let links = $derived.by(() => {
    void expiryTick;
    return resourceLinks(game, revision);
  });
  $effect(() => {
    const expiresAt = links.nexusExpiresAt;
    if (expiresAt === undefined) return;
    const delay = Math.min(Math.max(0, expiresAt - Date.now()), 0x7fffffff);
    const timer = setTimeout(() => expiryTick++, delay);
    return () => clearTimeout(timer);
  });
  let items = $derived(
    [
      // PCGamingWiki covers PC releases, so a ROM-only game has no use for it.
      {
        name: "PCGamingWiki",
        label: "Wiki",
        icon: BookOpen,
        url: emulatedOnly(game) ? undefined : links.pcgw,
      },
      { name: "HowLongToBeat", label: "How long to beat", icon: Clock3, url: links.hltb },
      {
        name: "Steam Discussions",
        label: "Discussions",
        icon: MessagesSquare,
        url: links.discussions,
      },
      {
        name: "Steam Guides",
        label: "Guides",
        icon: BookMarked,
        url: links.guides,
      },
      {
        name: links.storeName ?? "Store",
        label: links.storeLabel ?? "Store",
        icon: Store,
        url: links.store,
      },
      // Nexus lists mods for PC releases, not for an emulated copy.
      {
        name: "Nexus Mods",
        label: "Mods",
        icon: Puzzle,
        url: emulatedOnly(game) ? undefined : links.nexus,
      },
      {
        name: "RetroAchievements",
        label: "Achievements",
        icon: Trophy,
        url: links.retroAchievements,
      },
    ].filter((item) => item.url),
  );
  let linkIdentity = $derived(
    JSON.stringify([game.addedAt, gameContextIdentity(game, preferredCopy(game))]),
  );
  const pendingOpens = new Map<string, symbol>();
  $effect(() => {
    void linkIdentity;
    return () => pendingOpens.clear();
  });
  async function open(event: MouseEvent, name: string, url: string) {
    event.preventDefault();
    // Ctrl or Shift click still goes to the default browser.
    if (onopen && !event.ctrlKey && !event.metaKey && !event.shiftKey) {
      onopen(url);
      return;
    }
    const identity = linkIdentity;
    const request = Symbol();
    pendingOpens.set(name, request);
    try {
      await openResource(url);
    } catch (error) {
      if (
        pendingOpens.get(name) === request &&
        linkIdentity === identity &&
        items.some((item) => item.name === name && item.url === url)
      )
        onerror(String(error));
    } finally {
      if (pendingOpens.get(name) === request) pendingOpens.delete(name);
    }
  }
</script>

<nav class="game-links" aria-label="Game links">
  {#each items as item (item.name)}
    <a
      class="game-link-button"
      href={item.url}
      target="_blank"
      rel="noopener noreferrer"
      title={item.name}
      aria-label={item.name}
      onclick={(event) => void open(event, item.name, item.url!)}
    >
      <item.icon size={15} strokeWidth={1.65} /><span>{item.label}</span>
    </a>
  {/each}
</nav>
