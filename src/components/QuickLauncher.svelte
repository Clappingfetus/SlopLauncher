<script lang="ts">
  import { shownTitle } from "../lib/names";
  import { onMount } from "svelte";
  import { Search, Play, Download, ChevronRight } from "@lucide/svelte";
  import type { Game } from "../lib/types";
  import { quickMatches, commandMatches, type Command } from "../lib/quick";
  import { preferredCopy } from "../lib/library";
  import Cover from "./Cover.svelte";
  let {
    games,
    commands = [],
    onplay,
    onopen,
    onclose,
  }: {
    games: Game[];
    commands?: Command[];
    onplay: (game: Game) => void;
    onopen: (game: Game) => void;
    onclose: () => void;
  } = $props();
  let dialog = $state<HTMLDialogElement>();
  let input = $state<HTMLInputElement>();
  let query = $state("");
  let index = $state(0);
  let matches = $derived(quickMatches(games, query));
  let actions = $derived(commandMatches(commands, query));
  let total = $derived(matches.length + actions.length);
  let active = $derived(Math.min(index, Math.max(0, total - 1)));
  onMount(() => {
    dialog?.showModal();
    input?.focus();
  });
  function choose(game: Game | undefined, details: boolean) {
    if (!game) return;
    onclose();
    if (details) onopen(game);
    else onplay(game);
  }
  function run(command: Command | undefined) {
    if (!command) return;
    onclose();
    command.run();
  }
  function keys(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const count = total || 1;
      index = (active + (event.key === "ArrowDown" ? 1 : -1) + count) % count;
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (active < matches.length) choose(matches[active], event.shiftKey);
      else run(actions[active - matches.length]);
    } else if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      onclose();
    }
  }
</script>

<dialog
  bind:this={dialog}
  class="quick-launcher"
  aria-label="Quick launcher"
  {onclose}
  onclick={(event) => event.target === dialog && onclose()}
>
  <label>
    <Search size={17} />
    <input
      bind:this={input}
      bind:value={query}
      oninput={() => (index = 0)}
      onkeydown={keys}
      placeholder="Find a game or type a command"
      aria-label="Find a game or type a command"
    />
  </label>
  <ul>
    {#each matches as game, i (game.id)}
      {@const installed = !!preferredCopy(game)?.installed}
      <li class:active={i === active}>
        <button onclick={() => choose(game, true)} onpointermove={() => (index = i)}>
          <span class="thumb"><Cover {game} thumbnail={96} priority={0} /></span>
          <span class="name">{shownTitle(game)}</span>
        </button>
        <button
          class="go"
          aria-label={`${installed ? "Play" : "Install"} ${game.title}`}
          onclick={() => choose(game, false)}
          >{#if installed}<Play size={14} fill="currentColor" />{:else}<Download size={14} />{/if}</button
        >
      </li>
    {/each}
    {#each actions as command, i (command.id)}
      <li class:active={matches.length + i === active}>
        <button onclick={() => run(command)} onpointermove={() => (index = matches.length + i)}>
          <span class="thumb command"><ChevronRight size={14} /></span>
          <span class="name">{command.label}</span>
        </button>
      </li>
    {/each}
    {#if !total}<li class="none">Nothing matches.</li>{/if}
  </ul>
  <p><kbd>Enter</kbd> play or install · <kbd>Shift Enter</kbd> details · <kbd>Esc</kbd> close</p>
</dialog>

<style>
  .quick-launcher {
    width: min(520px, calc(100vw - 40px));
    margin: 12vh auto auto;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 18px 48px var(--shadow);
  }
  .quick-launcher::backdrop {
    background: #0008;
  }
  label {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--line);
  }
  input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: none;
    color: inherit;
    font-size: 15px;
    padding: 6px 0;
    outline: 0;
  }
  ul {
    list-style: none;
    margin: 6px 0;
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    border-radius: 8px;
  }
  li.active {
    background: var(--surface-hover);
  }
  li > button:first-child {
    display: flex;
    align-items: center;
    justify-content: flex-start;
    gap: 10px;
    flex: 1;
    min-width: 0;
    padding: 4px 8px;
    text-align: left;
  }
  .thumb {
    width: 24px;
    height: 36px;
    flex: none;
    overflow: hidden;
    border-radius: 3px;
  }
  .thumb :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .thumb.command {
    display: grid;
    place-items: center;
    height: 24px;
    color: var(--muted);
  }
  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: 13px;
  }
  .go {
    padding: 8px 12px;
  }
  .none,
  p {
    padding: 6px 10px;
    color: var(--muted);
    font-size: 11px;
    margin: 0;
  }
</style>
