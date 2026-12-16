<script lang="ts">
  import { RotateCw, Tag } from "@lucide/svelte";
  import { sourceIcons } from "../lib/source-icons";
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
  // Long lists open a page at a time.
  const PAGE = 30;
  let limits = $state<Record<string, number>>({});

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
    limits = {};
    if (desktop) void load(value);
  });

  let sections = $derived(
    feed
      ? [
          {
            title: "Trending",
            empty: "Nothing is trending here right now.",
            games: feed.trending,
          },
          {
            title: "New releases",
            empty: "No popular releases here in the last few months.",
            games: recentlyReleased(feed.released, Date.now()),
          },
          {
            title: "Top rated",
            empty: "No rated games here yet.",
            games: feed.rated,
          },
          {
            title: "Coming soon",
            empty: "No upcoming games listed right now.",
            games: stillUpcoming(feed.upcoming, Date.now()),
          },
        ]
      : [],
  );
  // Games without portrait art show the wide listing image, uncropped.
  function fallback(event: Event, game: StoreGame) {
    const image = event.currentTarget as HTMLImageElement;
    if (image.src === game.image) return;
    image.src = game.image;
    image.classList.add("wide");
  }
</script>

<main class="store-page" aria-labelledby="store-title">
  <div class="store-fronts" role="group" aria-label="Browse a storefront">
    {#each storefronts as store (store.id)}<button
        data-store={store.id}
        onclick={() => onopen(store.url)}
      >
        <span class="front-icon" aria-hidden="true"
          >{#if store.id === "ggdeals"}<Tag size={22} />{:else}<img
              src={sourceIcons[store.id]}
              alt=""
            />{/if}</span
        >
        <span>{store.name}</span>
      </button>{/each}
  </div>
  <div class="page-eyebrow">DISCOVER</div>
  <h1 id="store-title">Store</h1>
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

  {#if sections.length}<div class="store-jump" role="group" aria-label="Store sections">
      {#each sections as section (section.title)}<button
          class="text-button"
          onclick={() =>
            document
              .querySelector(`.store-page [aria-label="${section.title}"]`)
              ?.scrollIntoView()}>{section.title}</button
        >{/each}
    </div>{/if}

  {#each sections as section (section.title)}
    <section aria-label={section.title}>
      <h2>{section.title} <span class="count">{section.games.length || ""}</span></h2>
      {#if section.games.length}
        <div class="store-grid">
          {#each section.games.slice(0, limits[section.title] ?? PAGE) as game (game.appId)}
            <button class="store-card" onclick={() => onopen(storePage(game.appId))}>
              <img
                class:wide={!game.cover}
                src={game.cover ?? game.image}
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
        {#if section.games.length > (limits[section.title] ?? PAGE)}<button
            class="secondary-button store-more"
            onclick={() =>
              (limits[section.title] = (limits[section.title] ?? PAGE) + PAGE)}
            >Show more ({section.games.length - (limits[section.title] ?? PAGE)} left)</button
          >{/if}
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
  .store-toolbar {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    margin: 14px 0 4px;
  }
  .genres {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .store-fronts {
    display: flex;
    justify-content: center;
    gap: 12px;
    margin-bottom: 18px;
  }
  .store-fronts button {
    --brand: #2a75bb;
    display: flex;
    flex: 1 1 0;
    min-width: 0;
    max-width: 176px;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 14px 8px 11px;
    border: 1px solid color-mix(in srgb, var(--brand) 55%, transparent);
    border-radius: 12px;
    background: linear-gradient(
      165deg,
      color-mix(in srgb, var(--brand) 45%, var(--surface)),
      var(--surface) 80%
    );
    box-shadow: 0 6px 16px #0005;
    color: var(--text);
    font-size: 13.5px;
    font-weight: 700;
    white-space: nowrap;
    cursor: pointer;
    transition:
      transform 0.15s,
      box-shadow 0.15s,
      border-color 0.15s;
  }
  .store-fronts button[data-store="epic"] {
    --brand: #8a8a94;
  }
  .store-fronts button[data-store="gog"] {
    --brand: #8e44c9;
  }
  .store-fronts button[data-store="itch"] {
    --brand: #fa5c5c;
  }
  .store-fronts button[data-store="ggdeals"] {
    --brand: #16a8c7;
  }
  .store-fronts button:hover,
  .store-fronts button:focus-visible {
    transform: translateY(-2px);
    border-color: var(--brand);
    box-shadow: 0 8px 22px color-mix(in srgb, var(--brand) 40%, transparent);
  }
  .front-icon {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 10px;
    background: #0006;
  }
  .front-icon img {
    width: 26px;
    height: 26px;
    object-fit: contain;
  }
  .genres button {
    padding: 4px 10px;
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
  .store-jump {
    display: flex;
    flex-direction: row;
    flex-wrap: wrap;
    gap: 16px;
    margin-top: 10px;
  }
  h2 {
    font-size: 15px;
    margin: 18px 0 10px;
  }
  .store-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(136px, 1fr));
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
    aspect-ratio: 2 / 3;
    object-fit: cover;
    background: #000;
  }
  .store-card img.wide {
    object-fit: contain;
  }
  .count {
    font-size: 11px;
    font-weight: 400;
    color: var(--faint);
  }
  .store-more {
    display: block;
    margin: 12px auto 0;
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
