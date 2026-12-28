<script lang="ts">
  import { Newspaper, ChevronRight } from "@lucide/svelte";
  import type { Game } from "../lib/types";
  import { currentResult } from "../lib/enrichment";
  import type { NewsItem } from "../lib/news-article";
  let {
    game,
    busy,
    onread,
  }: { game: Game; busy: boolean; onread: (item: NewsItem) => void } = $props();
  let record = $derived(currentResult(game, "news"));
  let items = $derived(record?.data?.news ?? []);
  const date = new Intl.DateTimeFormat(undefined, { month: "short", day: "numeric", year: "numeric" });
</script>

<section class="news-section" aria-label="Latest news">
  <h2><Newspaper size={17} />Latest news</h2>
  {#if items.length}
    <ul>
      {#each items as item (item.id)}
        <li>
          <button onclick={() => onread(item)}>
            <strong>{item.title}<ChevronRight size={12} /></strong>
            {#if item.date}<time>{date.format(item.date)}</time>{/if}
            {#if item.summary}<span>{item.summary}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {:else}<p>
      {busy
        ? "Checking Steam for news…"
        : record?.status === "unavailable"
          ? (record.message ?? "Steam news could not be loaded.")
          : "No recent announcements."}
    </p>{/if}
</section>

<style>
  h2 {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 6px;
  }
  button {
    display: grid;
    justify-items: start;
    gap: 3px;
    width: 100%;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    text-align: left;
  }
  button:hover {
    background: var(--surface-hover);
  }
  strong {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  time,
  p {
    color: var(--muted);
    font-size: 11px;
  }
  span {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.45;
  }
</style>
