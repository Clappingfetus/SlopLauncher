<script lang="ts">
  import { Star } from "@lucide/svelte";
  import type { Game } from "../lib/types";
  import { consensus, ratingRows } from "../lib/ratings";
  import { gameScore } from "../lib/card-score";
  import { usesCatalogScores } from "../lib/catalog-scores";
  let { game, revision }: { game: Game; revision: number } = $props();
  let store = $derived(
    usesCatalogScores(game) ? undefined : consensus(game.reviewSummary ?? ratingRows([game])),
  );
  let rated = $derived(gameScore(game, revision));
  let score = $derived(rated === undefined ? undefined : Math.round(rated * 10) / 10);
</script>

<div class="fact consensus" role="group" aria-label="Consensus score">
  <span>Consensus score</span>
  <div class="score" class:empty={score === undefined}>
    {score ?? "—"}<small>/ 10</small>
  </div>
  <div
    class="stars"
    role="img"
    aria-label={score !== undefined
      ? `${score} out of 10 stars`
      : "No consensus rating yet"}
  >
    {#each Array.from({ length: 10 }, (_, i) => i) as i}<span class="star"
        ><Star size={16} /><span
          class="star-fill"
          style:width={`${Math.max(0, Math.min(1, (score ?? 0) - i)) * 100}%`}
          ><Star size={16} fill="currentColor" /></span
        ></span
      >{/each}
  </div>
  <p>
    {store
      ? `${store.coverage} · ${store.sources} of 5 sources`
      : score !== undefined
        ? "Average of the review scores on this page"
        : "Ratings load in the background."}
  </p>
</div>

<style>
  .score {
    font-size: 28px;
    line-height: 1.3;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .score.empty {
    color: var(--muted);
    font-weight: 400;
  }
  .consensus .score small {
    font-size: 13px;
    font-weight: 400;
    margin-left: 7px;
    opacity: 0.55;
  }
  p {
    font-size: 10px;
    color: var(--muted);
    line-height: 1.6;
    margin: 7px 0 0;
  }
  .stars {
    display: flex;
    gap: 2px;
    margin-top: 4px;
    color: var(--accent);
  }
  .star {
    position: relative;
    display: block;
    width: 16px;
    height: 16px;
  }
  .star > :global(svg) {
    opacity: 0.25;
  }
  .star-fill {
    position: absolute;
    left: 0;
    top: 0;
    overflow: hidden;
    display: block;
    height: 16px;
  }
  .star-fill :global(svg) {
    max-width: none;
    display: block;
  }
</style>
