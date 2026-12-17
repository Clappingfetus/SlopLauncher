<script lang="ts">
  import { RotateCw, Search, Tag, X } from "@lucide/svelte";
  import { slide } from "svelte/transition";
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
    genres as genreList,
    MOST_GENRES,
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
    genres = $bindable(),
    query = $bindable(),
    filter = $bindable(),
    played,
    owned,
    showOwned,
    onshowowned,
    preferred,
    onopen,
  }: {
    /** One genre, or several picked with right-click; ["all"] when none. */
    genres: Genre[];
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

  async function load(value: Genre[], within: StoreFilter, refresh = false) {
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
    const value = [...genres];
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

  let picked = $derived(genres.filter((id) => id !== "all"));
  let tooMany = $state(false);
  // Right-click adds a genre to the ones chosen, or takes it away again.
  function toggle(id: Genre) {
    tooMany = false;
    if (id === "all") {
      genres = ["all"];
      return;
    }
    if (picked.includes(id)) {
      const rest = picked.filter((other) => other !== id);
      genres = rest.length ? rest : ["all"];
    } else if (picked.length >= MOST_GENRES) {
      tooMany = true;
    } else {
      genres = [...picked, id];
    }
  }
  const genreNames = (ids: Genre[]) =>
    ids.map((id) => genreList.find(([other]) => other === id)?.[1] ?? id);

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
    const within = [...genres];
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
          ...(played && genres.length === 1 && genres[0] === "all"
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
  {#if building}
    {@const percent = Math.round((building.done / Math.max(building.total, 1)) * 100)}
    <div class="store-building" role="status" transition:slide={{ duration: 240 }}>
      <div class="building-head">
        <span class="building-bars" aria-hidden="true"
          ><i></i><i></i><i></i><i></i></span
        >
        <span class="building-title">Building your storefront</span>
        <span class="building-step"
          >{building.done} of {building.total}<b>{percent}%</b></span
        >
      </div>
      <div
        class="building-track"
        role="progressbar"
        aria-label="Building your storefront"
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={percent}
      >
        <span class="building-fill" style:width="{Math.max(4, percent)}%"
          ><span class="building-spark"></span></span
        >
      </div>
      <p class="building-note">
        Asking each store politely, one list at a time. Once built, this genre
        opens instantly next time.
      </p>
    </div>
  {/if}
  <div class="page-eyebrow">DISCOVER</div>
  <h1 id="store-title">Store</h1>
  <div class="store-searchrow">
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
    <span class="store-hint" id="genre-hint"
      >Right-click (or Ctrl-click) genres to pick several. Games that match the
      most of them are listed first.</span
    >
  </div>
  <div class="store-toolbar">
    <div class="genres" role="group" aria-label="Genre">
      {#each genreList as [id, label] (id)}<button
          class:active={genres.includes(id)}
          aria-pressed={genres.includes(id)}
          aria-describedby="genre-hint"
          onclick={(event) =>
            event.ctrlKey || event.shiftKey || event.metaKey
              ? toggle(id)
              : (genres = [id])}
          oncontextmenu={(event) => {
            event.preventDefault();
            toggle(id);
          }}>{label}</button
        >{/each}
    </div>
    {#if desktop}<div class="store-tools">{#if picked.length}<button
          class="text-button clear-genres"
          onclick={() => (genres = ["all"])}
          ><X size={13} />Clear selections{picked.length > 1
            ? ` (${picked.length})`
            : ""}</button
        >{/if}<button
        class="icon-button"
        aria-label="Refresh store lists"
        title="Refresh store lists"
        disabled={loading}
        onclick={() => {
          void load(genres, filter, true);
          if (played) void recommend(played, true);
        }}
        ><RotateCw size={15} class={loading ? "spin" : ""} /></button
      ></div>{/if}
  </div>

  {#if picked.length > 1}<p class="store-note genre-note">
      Showing {genreNames(picked).join(" + ")}. Games that match more of these
      genres are listed first.
    </p>{/if}
  {#if tooMany}<p class="store-note" role="alert">
      You can pick up to {MOST_GENRES} genres at once.
    </p>{/if}

  {#if !desktop}
    <p class="store-note">Open the desktop app to see what is new on Steam.</p>
  {:else if error || feed?.warning}
    <p class="store-note" role="alert">
      {feed ? `Showing the last saved list. ${feed.warning ?? error}` : error}
      <button class="text-button" onclick={() => load(genres, filter, true)}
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
    --steam: #2a75bb;
    --gog: #8e44c9;
    --epic: #8a8a94;
    --itch: #fa5c5c;
    --deals: #16a8c7;
    width: 100%;
    max-width: 928px;
    margin: 0 auto 18px;
    padding: 12px 16px 10px;
    border: 1px solid color-mix(in srgb, var(--gog) 45%, transparent);
    border-radius: 12px;
    background:
      linear-gradient(
        120deg,
        color-mix(in srgb, var(--steam) 16%, var(--surface)),
        color-mix(in srgb, var(--gog) 16%, var(--surface)) 55%,
        color-mix(in srgb, var(--deals) 14%, var(--surface))
      );
    box-shadow: 0 6px 24px color-mix(in srgb, var(--gog) 22%, transparent);
    overflow: hidden;
  }
  .building-head {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 9px;
    font-size: 13px;
  }
  .building-title {
    flex: 1;
    font-weight: 700;
    letter-spacing: 0.02em;
  }
  .building-step {
    display: flex;
    align-items: baseline;
    gap: 10px;
    font-size: 12px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .building-step b {
    min-width: 3ch;
    text-align: right;
    font-size: 14px;
    color: var(--text);
  }
  .building-bars {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 16px;
  }
  .building-bars i {
    width: 3px;
    height: 60%;
    border-radius: 2px;
    background: var(--deals);
  }
  .building-bars i:nth-child(2) {
    background: var(--steam);
  }
  .building-bars i:nth-child(3) {
    background: var(--gog);
  }
  .building-bars i:nth-child(4) {
    background: var(--itch);
  }
  .building-track {
    position: relative;
    height: 12px;
    border-radius: 6px;
    background: #0007;
    box-shadow: inset 0 1px 3px #000a;
  }
  .building-fill {
    position: relative;
    display: block;
    height: 100%;
    border-radius: 6px;
    background: linear-gradient(
      90deg,
      var(--steam),
      var(--gog) 35%,
      var(--itch) 68%,
      var(--deals)
    );
    background-size: 100% 100%;
    transition: width 0.6s cubic-bezier(0.22, 1, 0.36, 1);
    box-shadow: 0 0 14px color-mix(in srgb, var(--gog) 70%, transparent);
  }
  .building-spark {
    position: absolute;
    right: -5px;
    top: 50%;
    width: 14px;
    height: 14px;
    margin-top: -7px;
    border-radius: 50%;
    background: radial-gradient(circle, #fff, #fff0 70%);
  }
  .building-note {
    margin: 8px 0 0;
    font-size: 11px;
    color: var(--faint);
  }
  :global(html.motion) .store-building {
    animation: building-glow 2.4s ease-in-out infinite;
  }
  :global(html.motion) .building-bars i {
    animation: building-eq 0.9s ease-in-out infinite;
  }
  :global(html.motion) .building-bars i:nth-child(2) {
    animation-delay: -0.3s;
  }
  :global(html.motion) .building-bars i:nth-child(3) {
    animation-delay: -0.6s;
  }
  :global(html.motion) .building-bars i:nth-child(4) {
    animation-delay: -0.15s;
  }
  :global(html.motion) .building-title {
    background: linear-gradient(
      90deg,
      var(--text) 30%,
      color-mix(in srgb, var(--deals) 70%, white) 50%,
      var(--text) 70%
    );
    background-size: 250% 100%;
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    animation: building-text 2.2s linear infinite;
  }
  :global(html.motion) .building-fill::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: repeating-linear-gradient(
      -45deg,
      #fff3 0 8px,
      #fff0 8px 16px
    );
    background-size: 22.6px 22.6px;
    animation: building-stripes 0.8s linear infinite;
  }
  :global(html.motion) .building-fill::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: linear-gradient(100deg, #fff0 30%, #fff6 50%, #fff0 70%);
    background-size: 220% 100%;
    animation: building-sweep 1.8s ease-in-out infinite;
  }
  :global(html.motion) .building-spark {
    animation: building-pulse 0.9s ease-in-out infinite;
  }
  @keyframes building-eq {
    0%,
    100% {
      height: 25%;
    }
    50% {
      height: 100%;
    }
  }
  @keyframes building-text {
    to {
      background-position: -250% 0;
    }
  }
  @keyframes building-stripes {
    to {
      background-position: 22.6px 0;
    }
  }
  @keyframes building-sweep {
    from {
      background-position: 120% 0;
    }
    to {
      background-position: -120% 0;
    }
  }
  @keyframes building-pulse {
    50% {
      transform: scale(1.7);
      opacity: 0.6;
    }
  }
  @keyframes building-glow {
    50% {
      box-shadow: 0 6px 34px color-mix(in srgb, var(--deals) 38%, transparent);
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
  .store-searchrow {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 16px;
    margin-top: 12px;
  }
  .store-searchrow .store-search {
    flex: 0 1 440px;
    margin-top: 0;
  }
  .store-hint {
    flex: 1 1 240px;
    max-width: 420px;
    font-size: 11px;
    line-height: 1.4;
    color: var(--faint);
  }
  .store-tools {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
  }
  .clear-genres {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    white-space: nowrap;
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
