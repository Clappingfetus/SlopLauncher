<script lang="ts">
  import { shownTitle } from "../../lib/names";
  import {
    Play,
    Download,
    Heart,
    ListPlus,
    ListCheck,
    Star,
    FolderPlus,
    Eye,
    EyeOff,
    Monitor,
    Trophy,
  } from "@lucide/svelte";
  import { sourceNames, type Game } from "../../lib/types";
  import { preferredCopy } from "../../lib/library";
  import { currentResult, hours, resourceLinks } from "../../lib/enrichment";
  import { launchAction } from "../../lib/launch-action";
  import { playMinutes, playTimeLabel } from "../../lib/play-time";
  import { releaseLabel } from "../../lib/release-date";
  import Cover from "../Cover.svelte";
  import type { NewsItem } from "../../lib/news-article";
  import ScreenshotImage from "../ScreenshotImage.svelte";
  let {
    game,
    revision,
    achievementRevision,
    queued,
    state: playing,
    busy,
    onplay,
    onfavorite,
    onqueue,
    onrate,
    onstatus,
    oncollections,
    onhide,
    ondesktop,
    onshot,
    onlink,
    onnews,
  }: {
    game: Game;
    revision: number;
    achievementRevision: number;
    queued: boolean;
    state?: string;
    busy: boolean;
    onplay: () => void;
    onfavorite: () => void;
    onqueue: () => void;
    onrate: () => void;
    onstatus: () => void;
    oncollections: () => void;
    onhide: () => void;
    ondesktop: () => void;
    onshot: (index: number) => void;
    onlink: (url: string) => void;
    onnews: (item: NewsItem) => void;
  } = $props();

  const statuses = { unplayed: "Not started", playing: "Playing", completed: "Completed", "on-hold": "On hold" };
  const date = new Intl.DateTimeFormat(undefined, { month: "short", day: "numeric", year: "numeric" });
  let expanded = $state(false);
  let copy = $derived(preferredCopy(game));
  let action = $derived(launchAction(game));
  let minutes = $derived(playMinutes(game));
  let provider = $derived(copy?.source === "emulated" ? ("retroachievements" as const) : ("achievements" as const));
  let achievements = $derived(currentResult(game, provider, achievementRevision)?.data?.achievements);
  let unlocked = $derived(achievements?.items.filter((a) => a.unlocked).length ?? 0);
  let news = $derived(currentResult(game, "news")?.data?.news ?? []);
  let hltb = $derived(currentResult(game, "hltb")?.data);
  let links = $derived(resourceLinks(game, revision));
  let linkList = $derived(
    [
      ["PCGamingWiki", links.pcgw],
      ["HowLongToBeat", links.hltb],
      [links.storeName ?? "Store page", links.store],
      ["Discussions", links.discussions],
      ["Guides", links.guides],
      ["Nexus Mods", links.nexus],
    ].filter((entry): entry is [string, string] => !!entry[1]),
  );
</script>

<div class="bp-details">
  <header class="head">
    <div class="poster"><Cover {game} /></div>
    <div class="identity">
      <p class="eyebrow">{game.genres.slice(0, 3).join(" · ") || "Game"}</p>
      <h1>{shownTitle(game)}</h1>
      <p class="facts">
        <span>{game.developer ?? "Unknown developer"}</span>
        <span>{game.year || game.releasedAt !== undefined ? releaseLabel(game) : "Release date unknown"}</span>
        {#each [...new Set(game.copies.map((c) => c.source))] as source}<span class="tag">{sourceNames[source] ?? source}</span>{/each}
      </p>
      <dl>
        <div><dt>Status</dt><dd>{playing === "running" ? "Running" : copy?.installed ? "Installed" : "Not installed"}</dd></div>
        <div><dt>Played</dt><dd>{minutes ? playTimeLabel(minutes) : "—"}</dd></div>
        <div><dt>Main + Extras</dt><dd>{hours(hltb?.extraHours)}</dd></div>
        <div><dt>Achievements</dt><dd>{achievements?.progressAvailable ? `${unlocked} / ${achievements.items.length}` : "—"}</dd></div>
        <div><dt>Your progress</dt><dd>{statuses[game.status] ?? game.status}</dd></div>
        <div><dt>Your rating</dt><dd class="stars">{game.userRating ? `★ ${game.userRating}/10` : "—"}</dd></div>
      </dl>
    </div>
  </header>

  <div class="actions" data-row>
    <button class="play" data-item data-key="play" aria-disabled={!!action.unavailable || busy} title={action.unavailable} onclick={onplay}>
      {#if copy?.installed}<Play size="1.2em" fill="currentColor" />{:else}<Download size="1.2em" />{/if}
      {playing === "running" ? "Running" : busy || playing ? "Starting…" : action.label}
    </button>
    <button data-item data-key="favorite" class:on={game.favorite} onclick={onfavorite}><Heart size="1.2em" fill={game.favorite ? "currentColor" : "none"} />{game.favorite ? "Favorited" : "Favorite"}</button>
    <button data-item data-key="queue" class:on={queued} onclick={onqueue}>{#if queued}<ListCheck size="1.2em" />In Play Next{:else}<ListPlus size="1.2em" />Play Next{/if}</button>
    <button data-item data-key="rate" onclick={onrate}><Star size="1.2em" />Rate</button>
    <button data-item data-key="status" onclick={onstatus}><Trophy size="1.2em" />Progress</button>
    <button data-item data-key="collections" onclick={oncollections}><FolderPlus size="1.2em" />Collections</button>
    <button data-item data-key="hide" onclick={onhide}>{#if game.hidden}<Eye size="1.2em" />Unhide{:else}<EyeOff size="1.2em" />Hide{/if}</button>
    <button data-item data-key="desktop" onclick={ondesktop}><Monitor size="1.2em" />Desktop view</button>
  </div>

  <section data-row data-center>
    <h2>About</h2>
    <button class="panel text" class:clamped={!expanded} aria-expanded={expanded} data-item data-key="about" onclick={() => (expanded = !expanded)}>
      <span>{game.description ?? "No description yet."}</span>
      {#if (game.description?.length ?? 0) > 420}<small>{expanded ? "Show less" : "Read more"}</small>{/if}
    </button>
  </section>

  {#if game.screenshots.length}
    <section data-row data-center>
      <h2>Screenshots</h2>
      <div class="track" data-track>
        {#each game.screenshots as image, i (image)}
          <button class="shot" data-item data-key={`shot-${i}`} aria-label={`Screenshot ${i + 1}`} onclick={() => onshot(i)}>
            <ScreenshotImage src={image} thumbnailErrorId={`bp-shot-${i}`} />
          </button>
        {/each}
      </div>
    </section>
  {/if}

  {#if achievements?.items.length}
    <section data-row data-center>
      <h2>Achievements</h2>
      {#if achievements.progressAvailable}<progress value={unlocked} max={achievements.items.length}></progress>{/if}
      <div class="track" data-track>
        {#each [...achievements.items].sort((a, b) => Number(!!b.unlocked) - Number(!!a.unlocked)).slice(0, 30) as item (item.id)}
          <button class="panel achievement" class:locked={!item.unlocked} data-item data-key={`ach-${item.id}`}>
            <strong>{item.hidden && !item.unlocked ? "Hidden achievement" : item.name}</strong>
            <small>{item.unlocked ? "Unlocked" : "Locked"}</small>
          </button>
        {/each}
      </div>
    </section>
  {/if}

  {#if news.length}
    <section data-row data-center>
      <h2>Latest news</h2>
      <div class="track" data-track>
        {#each news as item (item.id)}
          <button class="panel news" data-item data-key={`news-${item.id}`} onclick={() => onnews(item)}>
            <small>{item.date ? date.format(item.date) : ""}</small>
            <strong>{item.title}</strong>
            <span>{item.summary}</span>
          </button>
        {/each}
      </div>
    </section>
  {/if}

  {#if game.notes}
    <section data-row data-center>
      <h2>Your notes</h2>
      <button class="panel text" data-item data-key="notes">{game.notes}</button>
    </section>
  {/if}

  <section data-row data-center>
    <h2>Links <small>open in your browser</small></h2>
    <div class="track" data-track>
      {#each linkList as [name, url] (name)}
        <button class="panel link" data-item data-key={`link-${name}`} onclick={() => onlink(url)}>{name}</button>
      {/each}
    </div>
  </section>
</div>

<style>
  .bp-details {
    height: 100%;
    overflow-y: auto;
    padding: 0.5em 3em 5em;
    scrollbar-width: none;
    mask-image: linear-gradient(transparent, #000 1.6em, #000 calc(100% - 1.5em), transparent);
  }
  /* The same frame for every game, however much is known about it. */
  .head {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: end;
    gap: 2.2em;
    height: 24em;
    padding-bottom: 1.2em;
  }
  .poster {
    height: 22em;
    aspect-ratio: 2 / 3;
    overflow: hidden;
    border-radius: 0.7em;
    box-shadow:
      0 1.2em 3em #000c,
      0 0 3em color-mix(in srgb, var(--accent) 30%, transparent);
    animation: poster 0.7s cubic-bezier(0.2, 0.9, 0.2, 1) both;
  }
  .poster :global(> *) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .identity {
    min-width: 0;
  }
  .identity > * {
    animation: rise 0.55s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .identity > :nth-child(2) {
    animation-delay: 0.06s;
  }
  .identity > :nth-child(3) {
    animation-delay: 0.12s;
  }
  .identity > :nth-child(4) {
    animation-delay: 0.18s;
  }
  h1 {
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    margin: 0.15em 0 0.35em;
    padding-bottom: 0.08em;
    font-size: 3em;
    line-height: 1.12;
    color: #fff;
    text-shadow: 0 0.1em 0.7em #000c;
  }
  .eyebrow {
    margin: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: var(--accent);
    text-transform: uppercase;
    letter-spacing: 0.15em;
    font-size: 0.8em;
    font-weight: 700;
  }
  .facts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 1em;
    margin: 0 0 1.4em;
    color: #cfd6de;
  }
  .tag {
    padding: 0.15em 0.7em;
    border: 1px solid #ffffff30;
    border-radius: 99px;
    font-size: 0.85em;
  }
  dl {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 0.7em;
    max-width: 62em;
    margin: 0;
  }
  dl div {
    padding: 0.7em 0.9em;
    border-radius: 0.6em;
    background: #ffffff0d;
  }
  dt {
    color: #8b95a1;
    font-size: 0.68em;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    white-space: nowrap;
  }
  dd {
    margin: 0.25em 0 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-weight: 600;
  }
  .stars {
    color: var(--accent);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.7em;
    padding: 0.8em 0 1.4em;
    animation: rise 0.55s 0.2s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .actions button {
    display: flex;
    align-items: center;
    gap: 0.55em;
    width: auto;
    padding: 0.75em 1.3em;
    border-radius: 0.55em;
    background: #ffffff17;
    color: #fff;
    font-size: 1em;
    font-weight: 600;
  }
  .actions .on {
    color: var(--accent);
  }
  .actions .play {
    min-width: 11em;
    justify-content: center;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 1.15em;
    font-weight: 800;
  }
  .play[aria-disabled="true"] {
    opacity: 0.6;
  }
  button:focus {
    outline: 0;
    transform: scale(1.05);
    box-shadow:
      0 0 0 0.17em #fff,
      0 0 2em var(--accent);
  }
  button {
    transition:
      transform 0.28s cubic-bezier(0.2, 1.5, 0.4, 1),
      box-shadow 0.25s,
      background 0.2s;
  }
  section {
    margin-bottom: 1.6em;
  }
  h2 {
    margin: 0 0 0.6em;
    font-size: 1.15em;
    color: #fff;
  }
  h2 small {
    color: #8b95a1;
    font-weight: 400;
    font-size: 0.7em;
  }
  .panel {
    display: grid;
    gap: 0.3em;
    justify-items: start;
    align-content: start;
    padding: 1em 1.2em;
    border-radius: 0.7em;
    background: #ffffff0f;
    color: #e8ecf1;
    text-align: left;
    font-size: 0.95em;
  }
  .panel.text {
    display: block;
    width: 100%;
    line-height: 1.6;
    white-space: pre-wrap;
  }
  .panel.text span {
    display: block;
  }
  .panel.text.clamped span {
    display: -webkit-box;
    -webkit-line-clamp: 4;
    line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .panel.text:focus {
    transform: scale(1.01);
  }
  .track {
    display: flex;
    gap: 1em;
    overflow-x: auto;
    padding: 1.8em 3em 2.2em;
    margin: -1.8em -3em -2.2em;
    scrollbar-width: none;
  }
  .shot {
    flex: none;
    width: clamp(220px, 25vw, 520px);
    aspect-ratio: 16 / 9;
    padding: 0;
    overflow: hidden;
    border-radius: 0.6em;
    background: #ffffff0f;
  }
  .shot :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .achievement,
  .link {
    flex: none;
    width: 15em;
  }
  .achievement.locked {
    opacity: 0.55;
  }
  .achievement.locked:focus {
    opacity: 1;
  }
  .news {
    flex: none;
    width: 24em;
  }
  .news span {
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
    color: #aeb6c0;
    font-size: 0.85em;
  }
  small {
    color: #8b95a1;
  }
  progress {
    width: min(30em, 100%);
    margin-bottom: 0.8em;
    accent-color: var(--accent);
  }
  @keyframes poster {
    from {
      opacity: 0;
      transform: perspective(900px) rotateY(-35deg) translateX(-2em);
    }
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(1.2em);
    }
  }
</style>
