<script lang="ts">
  import { Play } from "@lucide/svelte";
  import { shownTitle } from "../lib/names";
  import type { Game } from "../lib/types";
  import Cover from "./Cover.svelte";

  let {
    games,
    cardWidth,
    gap,
    busy,
    onopen,
    onplay,
    oncontext,
  }: {
    games: Game[];
    /** The library's card width and spacing, so both sections line up. */
    cardWidth: number;
    gap: number;
    busy: boolean;
    onopen: (game: Game) => void;
    onplay: (game: Game) => void;
    oncontext: (event: MouseEvent, game: Game) => void;
  } = $props();
</script>

<section
  class="recently-played"
  aria-label="Recently played"
  style:--card={`${cardWidth}px`}
  style:--gap={`${gap}px`}
>
  <h2>Recently played</h2>
  {#if games.length}<div>
      {#each games as game (game.id)}<article
          oncontextmenu={(event) => oncontext(event, game)}
        >
          <button
            class="art"
            aria-label={`Open ${shownTitle(game)}`}
            onclick={() => onopen(game)}><Cover {game} /></button
          >
          <button
            class="resume"
            disabled={busy}
            title={`Play ${shownTitle(game)}`}
            aria-label={`Play ${shownTitle(game)}`}
            onclick={() => onplay(game)}><Play size={13} fill="currentColor" /></button
          >
          <span title={shownTitle(game)}>{shownTitle(game)}</span>
        </article>{/each}
    </div>{:else}<p>Games you play from SlopLauncher show up here.</p>{/if}
</section>

<style>
  .recently-played {
    margin-bottom: 18px;
    padding-bottom: 14px;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    margin: 0 0 8px;
    font-size: 13px;
  }
  p {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }
  div {
    display: flex;
    gap: var(--gap);
    overflow-x: auto;
    padding-bottom: 4px;
  }
  article {
    position: relative;
    flex: none;
    width: var(--card);
  }
  .art {
    display: block;
    width: 100%;
    aspect-ratio: 2/3;
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 6px;
  }
  .art:hover {
    border-color: var(--accent);
  }
  .art > :global(*) {
    width: 100%;
    height: 100%;
  }
  /* A plain cover's wrapper takes no box, so the picture needs its own size. */
  .art :global(img) {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .resume {
    position: absolute;
    right: 8px;
    /* Just inside the bottom edge of the 2:3 art. */
    top: calc(var(--card) * 1.5 - 40px);
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border-radius: 50%;
    background: var(--accent);
    color: #08110b;
    opacity: 0;
  }
  article:hover .resume,
  .resume:focus-visible {
    opacity: 1;
  }
  span {
    display: block;
    margin-top: 7px;
    overflow: hidden;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
