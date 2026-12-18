<script lang="ts">
  import { shownTitle } from "../../lib/names";
  import type { Game } from "../../lib/types";
  import { Heart } from "@lucide/svelte";
  import Cover from "../Cover.svelte";
  let {
    game,
    index = 0,
    state,
    onopen,
    onfocus,
  }: {
    game: Game;
    index?: number;
    state?: string;
    onopen: (game: Game) => void;
    onfocus?: (game: Game) => void;
  } = $props();
</script>

<button
  class="bp-card"
  style={`--i:${Math.min(index, 14)}`}
  data-item
  data-key={game.id}
  aria-label={shownTitle(game)}
  onclick={() => onopen(game)}
  onfocus={() => onfocus?.(game)}
  onpointerenter={(event) => event.currentTarget.focus({ preventScroll: true })}
>
  <span class="art"><Cover {game} thumbnail={384} /></span>
  {#if game.favorite}<span class="heart"><Heart size={14} fill="currentColor" /></span>{/if}
  {#if state}<span class="state">{state === "running" ? "Running" : "Starting…"}</span>{/if}
  <span class="name">{shownTitle(game)}</span>
</button>
