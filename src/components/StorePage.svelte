<script lang="ts">
  import { RotateCw, Search, Tag } from "@lucide/svelte";
  import { sourceIcons } from "../lib/source-icons";
  import type { Source } from "../lib/types";
  import {
    desktop,
    listenStoreProgress,
    storeFeed,
    storeRecommendations,
    storeSearch,
  } from "../lib/backend";
  import {
    dedupeStores,
    genres,
    playerModes,
    prices,
    recentlyReleased,
    stillUpcoming,
    storefronts,
    storeKey,
    storePage,
    type Genre,
    type StoreFeed,
    type StoreFilter,
    type StoreGame,
  } from "../lib/store-feed";

  let {
    genre = $bindable(),
    query = $bindable(),
    filter = $bindable(),
    played,
    owned,
    showOwned,
    onshowowned,
    preferred,
    onopen,
  }: {
    genre: Genre;
    query: string;
    filter: StoreFilter;
    /** Recently played Steam IDs; empty until enough games have been played. */
    played: string;
    owned: (game: StoreGame) => boolean;
    showOwned: boolean;
    onshowowned: (show: boolean) => void;
    /** Where a game sold in several stores is listed from. */
    preferred?: Source;
    onopen: (url: string) => void;
  } = $props();

  let feed = $state.raw<StoreFeed | null>(null);
  let loading = $state(false);
  let error = $state("");
  let request = 0;
  // Long lists open a page at a time.
  const PAGE = 30;
  let limits = $state<Record<string, number>>({});

  async function load(value: Genre, within: StoreFilter, refresh = false) {
    const current = ++request;
    loading = true;
    error = "";
    try {
      let next = await storeFeed(value, within, refresh);
      if (current !== request) return;
      feed = next;
      // A saved copy shows at once, then is replaced if it was due.
      if (next.stale) {
        next = await storeFeed(value, within, true);
        if (current === request) feed = next;
      }
    } catch (cause) {
      if (current === request) error = String(cause);
    } finally {
      if (current === request) loading = false;
    }
  }
  $effect(() => {
    const value = genre;
    const within = filter;
    feed = null;
    limits = {};
    if (desktop) void load(value, within);
  });

  // The stores apply the player and price filters; ownership and the
  // preferred store are only known here.
  const visible = (games: StoreGame[]) =>
    dedupeStores(
      showOwned ? games : games.filter((game) => !owned(game)),
      preferred,
    );

  // Fetching a list takes a while, since the stores must not be asked too fast.
  let building = $state<{ done: number; total: number } | null>(null);
  $effect(() => {
    if (!desktop) return;
    let gone = false;
    let stop = () => {};
    void listenStoreProgress((progress) => {
      building = progress.active
        ? { done: progress.done, total: progress.total }
        : null;
    }).then((unlisten) => (gone ? unlisten() : (stop = unlisten)));
    return () => {
      gone = true;
      stop();
    };
  });
  let filtered = $derived(filter.mode !== "all" || filter.price !== "all");
  let recommended = $state.raw<StoreGame[] | null>(null);
  let recommendedError = $state("");
  let recommendRequest = 0;
  async function recommend(ids: string, refresh = false) {
    const current = ++recommendRequest;
    recommendedError = "";
    try {
      const next = await storeRecommendations(
        ids.split(",").map(Number),
        filter,
        refresh,
      );
      if (current === recommendRequest) recommended = next;
    } catch (cause) {
      if (current === recommendRequest) recommendedError = String(cause);
    }
  }
  $effect(() => {
    const ids = played;
    filter;
    recommended = null;
    recommendRequest++;
    if (ids && desktop) void recommend(ids);
  });

  // Results arrive after a pause in typing; a newer search replaces an older one.
  let term = $derived(query.trim());
  let results = $state.raw<StoreGame[] | null>(null);
  let searchError = $state("");
  let searchRequest = 0;
  let retries = $state(0);
  $effect(() => {
    const value = term;
    const within = genre;
    const matching = filter;
    retries;
    const current = ++searchRequest;
    results = null;
    searchError = "";
    if (!value || !desktop) return;
    const timer = setTimeout(async () => {
      try {
        const next = await storeSearch(value, within, matching);
        if (current === searchRequest) results = next;
      } catch (cause) {
        if (current === searchRequest) searchError = String(cause);
      }
    }, 450);
    return () => clearTimeout(timer);
  });
  let hiddenOwned = $derived(
    !showOwned && results ? results.filter((game) => owned(game)).length : 0,
  );

  let sections = $derived(
    term && desktop
      ? [
          {
            title: "Search results",
            empty: searchError
              ? searchError
              : !results
                ? "Searching…"
                : results.length
                  ? "Every match is hidden by your filters or already owned."
                  : "No games match that search.",
            games: visible(results ?? []),
          },
        ]
      : feed
      ? [
          // Recommendations draw on every genre, so they sit with "All".
          ...(played && genre === "all"
            ? [
                {
                  title: "Recommended",
                  note: "Based on recently played games",
                  empty: recommendedError
                    ? recommendedError
                    : recommended
                      ? "No new recommendations right now."
                      : "Finding games like the ones you play…",
                  games: visible(recommended ?? []),
                },
              ]
            : []),
          {
            title: "Trending",
            empty: "Nothing is trending here right now.",
            games: visible(feed.trending),
          },
          {
            title: "New releases",
            empty: "No popular releases here in the last few months.",
            games: visible(recentlyReleased(feed.released, Date.now())),
          },
          {
            title: "Top rated",
            empty: "No rated games here yet.",
            games: visible(feed.rated),
          },
          {
            title: "Coming soon",
            empty: "No upcoming games listed right now.",
            games: visible(stillUpcoming(feed.upcoming, Date.now())),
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
  {#if building}<div class="store-building" role="status">
      <span class="building-label"
        >Building your storefront<span class="count"
          >{building.done} of {building.total}</span
        ></span
      >
      <span
        class="building-track"
        role="progressbar"
        aria-label="Building your storefront"
        aria-valuemin="0"
        aria-valuemax={building.total}
        aria-valuenow={building.done}
        ><span
          class="building-fill"
          style:width="{Math.max(6, (building.done / Math.max(building.total, 1)) * 100)}%"
        ></span></span
      >
    </div>{/if}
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
  <div class="store-search">
    <Search size={15} />
    <input
      type="search"
      bind:value={query}
      maxlength="80"
      placeholder="Search Steam and GOG games"
      aria-label="Search Steam and GOG games"
      onkeydown={(event) => {
        if (event.key === "Escape" && query) {
          event.stopPropagation();
          query = "";
        }
      }}
    />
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
        onclick={() => {
          void load(genre, filter, true);
          if (played) void recommend(played, true);
        }}
        ><RotateCw size={15} class={loading ? "spin" : ""} /></button
      >{/if}
  </div>

  {#if !desktop}
    <p class="store-note">Open the desktop app to see what is new on Steam.</p>
  {:else if error || feed?.warning}
    <p class="store-note" role="alert">
      {feed ? `Showing the last saved list. ${feed.warning ?? error}` : error}
      <button class="text-button" onclick={() => load(genre, filter, true)}
        >Try again</button
      >
    </p>
  {:else if loading && !feed}
    <p class="store-note" role="status">Loading games…</p>
  {/if}

  {#if desktop}<div class="store-filters">
      <div class="segments" role="group" aria-label="Players">
        {#each playerModes as [id, label] (id)}<button
            class:active={filter.mode === id}
            aria-pressed={filter.mode === id}
            onclick={() => (filter = { ...filter, mode: id })}>{label}</button
          >{/each}
      </div>
      <div class="segments" role="group" aria-label="Price">
        {#each prices as [id, label] (id)}<button
            class:active={filter.price === id}
            aria-pressed={filter.price === id}
            onclick={() => (filter = { ...filter, price: id })}>{label}</button
          >{/each}
      </div>
    </div>{/if}
  {#if sections.length}<div class="store-bar">
      <div class="store-jump" role="group" aria-label="Store sections" class:hidden={!!term}>
        {#each sections as section (section.title)}<button
            class="text-button"
            onclick={() =>
              document
                .querySelector(`.store-page [aria-label="${section.title}"]`)
                ?.scrollIntoView()}>{section.title}</button
          >{/each}
      </div>
      <label class="store-owned"
        ><input
          type="checkbox"
          checked={showOwned}
          onchange={(event) => onshowowned(event.currentTarget.checked)}
        />Show owned games</label
      >
    </div>{/if}

  {#if term && searchError}<button class="text-button" onclick={() => retries++}
      >Search again</button
    >{/if}
  {#if term && hiddenOwned}<p class="store-note">
      {hiddenOwned}
      {hiddenOwned === 1 ? "match you own is" : "matches you own are"} hidden.
      <button class="text-button" onclick={() => onshowowned(true)}>Show owned games</button>
    </p>{/if}

  {#each sections as section (section.title)}
    <section aria-label={section.title}>
      <h2>
        {section.title}
        {#if "note" in section && section.note}<span class="count">({section.note})</span>{/if}
        <span class="count">{section.games.length || ""}</span>
      </h2>
      {#if section.games.length}
        <div class="store-grid">
          {#each section.games.slice(0, limits[section.title] ?? PAGE) as game (storeKey(game))}
            <button class="store-card" onclick={() => onopen(storePage(game))}>
              <img
                class:wide={!game.cover}
                src={game.cover ?? game.image}
                alt=""
                loading="lazy"
                onerror={(event) => fallback(event, game)}
              />
              <span class="store-title">
                <span class="store-name" title={game.title}>{game.title}</span>
                <img
                  class="store-from"
                  src={sourceIcons[game.source ?? "steam"]}
                  alt={game.source === "gog"
                    ? "GOG"
                    : game.source === "epic"
                      ? "Epic Games"
                      : "Steam"}
                  title={game.source === "gog"
                    ? "GOG"
                    : game.source === "epic"
                      ? "Epic Games"
                      : "Steam"}
                />
              </span>
              <span class="store-meta">
                <span>{game.released || "Date to be announced"}</span>
                {#if owned(game)}<span class="owned">In library</span>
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
      {:else}<p class="store-note">
          {filtered && !term && !("note" in section)
            ? "No games here match these filters."
            : section.empty}
        </p>{/if}
    </section>
  {/each}
  {#if feed}<p class="store-source">
      Lists and prices from Steam, GOG and Epic Games (US), updated {new Date(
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
  .store-building {
    position: sticky;
    top: 0;
    z-index: 3;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 7px 0;
    margin-bottom: 8px;
    background: var(--bg, #0f1115);
    font-size: 12px;
    color: var(--muted);
  }
  .building-label {
    display: flex;
    gap: 8px;
    white-space: nowrap;
  }
  .building-track {
    flex: 1;
    height: 4px;
    border-radius: 2px;
    overflow: hidden;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .building-fill {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: var(--accent);
    transition: width 0.5s ease;
  }
  :global(html.motion) .building-fill {
    background: linear-gradient(
      90deg,
      var(--accent),
      color-mix(in srgb, var(--accent) 45%, white),
      var(--accent)
    );
    background-size: 200% 100%;
    animation: building-shine 1.6s linear infinite;
  }
  @keyframes building-shine {
    to {
      background-position: -200% 0;
    }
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
  .store-search {
    display: flex;
    flex-direction: row;
    align-items: center;
    gap: 8px;
    max-width: 440px;
    margin-top: 12px;
    padding: 0 11px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--surface);
    color: var(--muted);
  }
  .store-search:focus-within {
    border-color: var(--accent);
  }
  :global(:root .workspace) .store-search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    box-shadow: none;
  }
  .store-jump.hidden {
    visibility: hidden;
  }
  .store-filters {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 10px;
  }
  .segments {
    display: flex;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 8px;
  }
  .segments button {
    padding: 5px 12px;
    border: 0;
    background: transparent;
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
  }
  .segments button + button {
    border-left: 1px solid var(--line);
  }
  .segments button:hover {
    color: var(--text);
  }
  .segments button.active {
    background: color-mix(in srgb, var(--accent) 24%, transparent);
    color: var(--text);
  }
  .store-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: 10px;
  }
  .store-jump {
    display: flex;
    flex-direction: row;
    flex-wrap: wrap;
    gap: 16px;
  }
  .store-owned {
    display: flex;
    flex-direction: row;
    align-items: center;
    gap: 7px;
    margin: 0;
    font-size: 12px;
    color: var(--muted);
    cursor: pointer;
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
  .store-meta {
    padding-inline: 9px;
  }
  .store-title {
    display: flex;
    align-items: center;
    gap: 6px;
    padding-inline: 9px;
    margin: 7px 0 3px;
  }
  .store-card img.store-from {
    width: 14px;
    height: 14px;
    flex: none;
    aspect-ratio: auto;
    object-fit: contain;
    background: none;
    border-radius: 3px;
    opacity: 0.85;
  }
  .store-name {
    flex: 1;
    min-width: 0;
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
