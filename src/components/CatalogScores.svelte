<script lang="ts">
  import { ArrowUpRight } from "@lucide/svelte";
  import { openResource } from "../lib/backend";
  import { catalogScores } from "../lib/catalog-scores";
  import { currentResult } from "../lib/enrichment-identity";
  import type { Game } from "../lib/types";

  let {
    game,
    versions,
    revision,
    heading,
    onmatch,
    reviewPages = false,
  }: {
    game: Game;
    versions: Game[];
    revision: number;
    heading: string;
    onmatch: () => void;
    /** PC ratings apply, so the button matches store and critic pages. */
    reviewPages?: boolean;
  } = $props();
  let found = $derived(catalogScores(game, versions, revision));
  let igdb = $derived(currentResult(game, "igdb", revision));
  let wiki = $derived(currentResult(game, "wikipedia"));
  let waiting = $derived(
    !wiki
      ? "Looking up scores…"
      : igdb?.status === "needs-key"
        ? "No scores on Wikipedia. Connect IGDB in Settings to check there too."
        : igdb?.status === "not-found" || igdb?.status === "needs-match"
          ? "No scores found yet. Picking the game on IGDB may help."
          : "No published scores found for this game yet.",
  );
</script>

<section class="scores" aria-label={heading}>
  <div class="heading">
    <h2>{heading}</h2>
    {#if reviewPages || !igdb?.data}<button class="text-button" onclick={onmatch}
        >{reviewPages ? "Match review pages" : "Find on IGDB"}
        <ArrowUpRight size={12} /></button
      >{/if}
  </div>
  {#if found.length}<div class="values">
      {#each found as score (score.label)}<button
          class="score-row"
          disabled={!score.url}
          title={score.url ? `Open the source for ${score.label}` : undefined}
          onclick={() => void openResource(score.url!)}
        >
          <strong>{score.label}</strong>
          <span>{score.value}</span>
          {#if score.note}<small>{score.note}</small>{/if}
        </button>{/each}
    </div>
    {#if wiki?.data}<p>Magazine and site scores come from Wikipedia's review table.</p>{/if}
  {:else}<p>{waiting}</p>{/if}
</section>

<style>
  .scores {
    margin-bottom: 26px;
    padding: 18px 20px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--surface);
  }
  .heading {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    margin: 0 0 10px;
    font-size: 13px;
  }
  .values {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 8px;
  }
  .score-row {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: 7px;
    background: none;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  strong {
    font-size: 11px;
  }
  span {
    font-size: 20px;
  }
  small,
  p {
    color: var(--muted);
    font-size: 11px;
  }
  p {
    margin: 8px 0 0;
  }
</style>
