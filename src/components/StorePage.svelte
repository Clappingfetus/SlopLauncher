<script lang="ts">
  import { ExternalLink, RotateCw } from "@lucide/svelte";
  import { desktop, storeFeed } from "../lib/backend";
  import {
    genres,
    recentlyReleased,
    stillUpcoming,
    storefronts,
    storePage,
    type Genre,
    type StoreFeed,
    type StoreGame,
  } from "../lib/store-feed";

  let {
    genre = $bindable(),
    owned,
    onopen,
  }: {
    genre: Genre;
    owned: Set<number>;
    onopen: (url: string) => void;
  } = $props();

  let feed = $state.raw<StoreFeed | null>(null);
  let loading = $state(false);
  let error = $state("");
  let request = 0;

  async function load(value: Genre, refresh = false) {
    const current = ++request;
    loading = true;
    error = "";
    try {
      const next = await storeFeed(value, refresh);
      if (current === request) feed = next;
    } catch (cause) {
      if (current === request) error = String(cause);
    } finally {
      if (current === request) loading = false;
    }
  }
  $effect(() => {
    const value = genre;
    feed = null;
    if (desktop) void load(value);
  });

  let sections = $derived(
    feed
      ? [
          {
            title: "New releases",
            empty: "No popular releases here in the last few months.",
            games: recentlyReleased(feed.released, Date.now()).slice(0, 18),
          },
          {
            title: "Coming soon",
            empty: "No upcoming games listed right now.",
            games: stillUpcoming(feed.upcoming, Date.now()).slice(0, 18),
          },
        ]
      : [],
  );
  // The store's small capsule is soft on scaled displays; the header art is not.
  const sharp = (game: StoreGame) =>
    game.image.replace("capsule_231x87", "header");
  function fallback(event: Event, game: StoreGame) {
    const image = event.currentTarget as HTMLImageElement;
    if (image.src !== game.image) image.src = game.image;
  }
</script>

<main class="store-page" aria-labelledby="store-title">
  <div class="store-heading">
    <div>
      <div class="page-eyebrow">DISCOVER</div>
      <h1 id="store-title">Store</h1>
    </div>
    <div class="store-fronts" role="group" aria-label="Browse a storefront">
      {#each storefronts as store (store.id)}<button
          class="secondary-button"
          onclick={() => onopen(store.url)}
          >{store.name}<ExternalLink size={13} /></button
        >{/each}
    </div>
  </div>
  <div class="store-toolbar">
    <div class="genres" role="group" aria-label="Genre">
      {#each genres as [id, label] (id)}<button
          class:active={genre === id}
          aria-pressed={genre === id}
          onclick={() => (genre = id)}>{label}</button
        >{/each}
    </div>
    {#if desktop}<button
        class="icon-button"
        aria-label="Refresh store lists"
        title="Refresh store lists"
        disabled={loading}
        onclick={() => load(genre, true)}
        ><RotateCw size={15} class={loading ? "spin" : ""} /></button
      >{/if}
  </div>

  {#if !desktop}
    <p class="store-note">Open the desktop app to see what is new on Steam.</p>
  {:else if error || feed?.warning}
    <p class="store-note" role="alert">
      {feed ? `Showing the last saved list. ${feed.warning ?? error}` : error}
      <button class="text-button" onclick={() => load(genre, true)}
        >Try again</button
      >
    </p>
  {:else if loading && !feed}
    <p class="store-note" role="status">Loading games…</p>
  {/if}

  {#each sections as section (section.title)}
    <section aria-label={section.title}>
      <h2>{section.title}</h2>
      {#if section.games.length}
        <div class="store-grid">
          {#each section.games as game (game.appId)}
            <button class="store-card" onclick={() => onopen(storePage(game.appId))}>
              <img
                src={sharp(game)}
                alt=""
                loading="lazy"
                onerror={(event) => fallback(event, game)}
              />
              <span class="store-name" title={game.title}>{game.title}</span>
              <span class="store-meta">
                <span>{game.released || "Date to be announced"}</span>
                {#if owned.has(game.appId)}<span class="owned">In library</span>
                {:else if game.price}<span>{game.price}</span>{/if}
              </span>
            </button>
          {/each}
        </div>
      {:else}<p class="store-note">{section.empty}</p>{/if}
    </section>
  {/each}
  {#if feed}<p class="store-source">
      Lists and prices from the Steam store (US), updated {new Date(
        feed.fetchedAt,
      ).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}.
    </p>{/if}
</main>

<style>
  .store-page {
    flex: 1;
    min-height: 0;
    overflow: auto;
    scrollbar-width: thin;
    padding-bottom: 36px;
  }
  .store-heading,
  .store-toolbar {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 10px;
  }
  .store-toolbar {
    align-items: center;
    flex-wrap: nowrap;
    margin: 14px 0 4px;
  }
  .store-fronts,
  .genres {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .store-fronts button {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .genres button {
    padding: 5px 11px;
    border: 1px solid var(--line);
    border-radius: 999px;
    background: transparent;
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
  }
  .genres button:hover {
    color: var(--text);
  }
  .genres button.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--text);
  }
  h2 {
    font-size: 15px;
    margin: 18px 0 10px;
  }
  .store-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 10px;
  }
  .store-card {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    min-width: 0;
    padding: 0 0 8px;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--surface);
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .store-card:hover,
  .store-card:focus-visible {
    border-color: var(--accent);
  }
  .store-card img {
    width: 100%;
    aspect-ratio: 460 / 215;
    object-fit: cover;
  }
  .store-name,
  .store-meta {
    padding-inline: 9px;
  }
  .store-name {
    margin: 7px 0 3px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12.5px;
    font-weight: 600;
  }
  .store-meta {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 11px;
    color: var(--muted);
    white-space: nowrap;
  }
  .owned {
    color: var(--accent);
  }
  .store-note,
  .store-source {
    font-size: 12px;
    color: var(--muted);
    margin-top: 12px;
  }
  .store-source {
    color: var(--faint);
    font-size: 11px;
    margin-top: 18px;
  }
</style>
