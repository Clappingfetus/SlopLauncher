<script lang="ts">
  import { romFile } from "../lib/names";
  import { onMount } from "svelte";
  import type { Game } from "../lib/types";
  import { lastPlayedAt, activity } from "../lib/play-activity";
  import { mainExtraHours } from "../lib/game-facts";
  import { consensusScore } from "../lib/ratings";
  import { playTimeLabel } from "../lib/play-time";
  let { lookup }: { lookup: (id: string) => Game | undefined } = $props();
  let shown = $state.raw<{ game: Game; left: number; top: number }>();
  onMount(() => {
    let timer: ReturnType<typeof setTimeout>;
    let anchor: Element | null = null;
    const hide = () => {
      clearTimeout(timer);
      anchor = null;
      shown = undefined;
    };
    const over = (event: PointerEvent) => {
      const card = (event.target as Element).closest?.("[data-game-id]") ?? null;
      if (card === anchor) return;
      hide();
      if (!card || event.pointerType !== "mouse" || event.buttons) return;
      anchor = card;
      timer = setTimeout(() => {
        const game = lookup(card.getAttribute("data-game-id")!);
        if (!game || !card.isConnected) return;
        const r = card.getBoundingClientRect();
        const width = 220;
        const left = r.right + 8 + width < innerWidth ? r.right + 8 : r.left - width - 8;
        shown = { game, left, top: Math.max(8, Math.min(r.top, innerHeight - 170)) };
      }, 650);
    };
    const types = ["pointerdown", "keydown", "scroll", "wheel", "dragstart"];
    document.addEventListener("pointerover", over);
    for (const type of types) document.addEventListener(type, hide, true);
    return () => {
      hide();
      document.removeEventListener("pointerover", over);
      for (const type of types) document.removeEventListener(type, hide, true);
    };
  });
  function rows(game: Game): [string, string][] {
    const last = lastPlayedAt(game);
    // Steam's total already includes sessions started from here.
    const steam = activity(game)?.steam?.totalMinutes;
    const tracked = game.trackedPlay?.totalSeconds;
    const minutes = steam || (tracked ? tracked / 60 : undefined);
    const hours = mainExtraHours(game);
    const rating = consensusScore(game);
    return [
      ["Last played", last ? new Date(last).toLocaleDateString(undefined, { dateStyle: "medium" }) : "Not recorded"],
      ["Time played", minutes ? playTimeLabel(minutes) : "—"],
      ["Time to beat", hours ? `${Math.round(hours * 10) / 10} h` : "—"],
      ["Rating", rating ? `${Math.round(rating * 10) / 10} / 10` : "—"],
    ];
  }
</script>

{#if shown}<div class="hover-card" role="tooltip" style:left={`${shown.left}px`} style:top={`${shown.top}px`}>
    <strong>{shown.game.title}</strong>
    {#if romFile(shown.game)}<small>{romFile(shown.game)}</small>{/if}
    <dl>
      {#each rows(shown.game) as [label, value]}<dt>{label}</dt><dd>{value}</dd>{/each}
    </dl>
  </div>{/if}

<style>
  small {
    display: block;
    margin-top: 3px;
    color: var(--muted);
    font-size: 11px;
    overflow-wrap: anywhere;
  }
  .hover-card {
    position: fixed;
    z-index: 40;
    width: 220px;
    padding: 10px 12px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--surface);
    box-shadow: 0 10px 28px var(--shadow);
    pointer-events: none;
    font-size: 12px;
  }
  strong {
    display: block;
    margin-bottom: 8px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 10px;
    margin: 0;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    text-align: right;
  }
</style>
