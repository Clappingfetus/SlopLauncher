<script lang="ts">
  import { onMount } from "svelte";
  import { ExternalLink, X } from "@lucide/svelte";
  import { loadArticle, steamApp, type NewsItem } from "../lib/news-article";
  import type { Block } from "../lib/news-body";
  import type { Game } from "../lib/types";
  let {
    game,
    item,
    big = false,
    onclose,
    onexternal,
  }: {
    game: Game;
    item: NewsItem;
    /** Large text and controller layout for big picture mode. */
    big?: boolean;
    onclose: () => void;
    onexternal: (url: string) => void;
  } = $props();

  let blocks = $state<Block[]>();
  let failed = $state("");
  let dialog = $state<HTMLDialogElement>();
  let body = $state<HTMLElement>();
  const date = new Intl.DateTimeFormat(undefined, { year: "numeric", month: "long", day: "numeric" });

  // The article belongs to this game's current Steam copy and this item. If
  // either changes, or the reader goes away, a late answer is thrown away.
  $effect(() => {
    const app = steamApp(game);
    const id = item.id;
    let current = true;
    blocks = undefined;
    failed = "";
    if (!app) {
      failed = "This game has no Steam copy to read news from.";
      return;
    }
    loadArticle(app, id).then(
      (loaded) => current && (blocks = loaded),
      (e) => current && (failed = String(e?.message ?? e)),
    );
    return () => {
      current = false;
    };
  });

  onMount(() => {
    if (!big) dialog?.showModal();
  });
</script>

{#snippet inline(parts: { text: string; bold?: boolean; italic?: boolean; href?: string }[])}
  {#each parts as part}
    {#if part.href && !big}
      <button class="link" class:bold={part.bold} class:italic={part.italic} onclick={() => onexternal(part.href!)}>{part.text}</button>
    {:else}
      <span class:bold={part.bold} class:italic={part.italic} class:link={!!part.href}>{part.text}</span>
    {/if}
  {/each}
{/snippet}

{#snippet content()}
  <div class="head">
    <div>
      <h2 id="news-reader-title">{item.title}</h2>
      {#if item.date}<time>{date.format(item.date)}</time>{/if}
    </div>
    {#if !big}<button class="close" aria-label="Close news" onclick={onclose}><X size={18} /></button>{/if}
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="body" bind:this={body} tabindex={big ? -1 : 0} data-news-body aria-label="Announcement text" role="region">
    {#if blocks}
      {#each blocks as block}
        {#if block.kind === "heading"}
          <h3 class={`h${block.level}`}>{@render inline(block.text)}</h3>
        {:else if block.kind === "paragraph"}
          <p>{@render inline(block.text)}</p>
        {:else if block.kind === "quote"}
          <blockquote>{@render inline(block.text)}</blockquote>
        {:else if block.kind === "list"}
          {#if block.ordered}
            <ol>{#each block.items as li}<li>{@render inline(li)}</li>{/each}</ol>
          {:else}
            <ul>{#each block.items as li}<li>{@render inline(li)}</li>{/each}</ul>
          {/if}
        {:else if block.kind === "image"}
          <img src={block.src} alt="" loading="lazy" referrerpolicy="no-referrer" onerror={(e) => ((e.currentTarget as HTMLImageElement).hidden = true)} />
        {:else}
          <hr />
        {/if}
      {:else}
        <p class="note">This announcement has no text. Open it in your browser to see its pictures or video.</p>
      {/each}
    {:else}
      {#if item.summary}<p>{item.summary}</p>{/if}
      <p class="note" aria-live="polite">{failed || "Loading the full announcement…"}</p>
    {/if}
  </div>
  <div class="foot" data-row>
    <button class={big ? "" : "primary-button"} data-item data-key="news-close" data-autofocus onclick={onclose}>Close</button>
    <button data-item data-key="news-external" onclick={() => onexternal(item.url)}><ExternalLink size={big ? 20 : 14} /> Open in browser</button>
  </div>
{/snippet}

{#if big}
  <div class="shade">
    <div class="reader big" data-layer role="dialog" aria-modal="true" aria-labelledby="news-reader-title">
      {@render content()}
    </div>
  </div>
{:else}
  <dialog bind:this={dialog} class="reader" aria-labelledby="news-reader-title" {onclose} onclick={(e) => e.target === dialog && onclose()}>
    {@render content()}
  </dialog>
{/if}

<style>
  .reader {
    display: flex;
    flex-direction: column;
    gap: 12px;
    width: min(760px, calc(100vw - 40px));
    max-height: min(82vh, 900px);
    padding: 18px 20px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--surface);
    color: var(--text);
  }
  dialog.reader:not([open]) {
    display: none;
  }
  dialog::backdrop {
    background: #0009;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: start;
    gap: 12px;
  }
  h2 {
    margin: 0;
    font-size: 18px;
    line-height: 1.3;
  }
  time {
    color: var(--muted);
    font-size: 12px;
  }
  .close {
    flex: none;
    padding: 4px;
  }
  .body {
    min-height: 0;
    flex: 1;
    overflow-y: auto;
    padding-right: 6px;
    font-size: 14px;
    line-height: 1.6;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .body > :first-child {
    margin-top: 0;
  }
  p,
  blockquote,
  ul,
  ol {
    margin: 0 0 10px;
  }
  h3 {
    margin: 16px 0 6px;
    font-size: 15px;
  }
  h3.h1 {
    font-size: 17px;
  }
  blockquote {
    padding-left: 12px;
    border-left: 3px solid var(--line);
    color: var(--muted);
  }
  ul,
  ol {
    padding-left: 22px;
  }
  img {
    display: block;
    max-width: 100%;
    height: auto;
    margin: 10px 0;
    border-radius: 8px;
  }
  hr {
    border: 0;
    border-top: 1px solid var(--line);
    margin: 14px 0;
  }
  .bold {
    font-weight: 700;
  }
  .italic {
    font-style: italic;
  }
  .link {
    color: var(--accent);
    text-decoration: underline;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    cursor: pointer;
  }
  .note {
    color: var(--muted);
    font-size: 12px;
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .foot button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  /* Big picture: sized for a television across the room. */
  /* The shared big picture .shade pushes content to the right; the reader sits in the middle. */
  :global(.big-picture) .shade {
    position: absolute;
    inset: 0;
    z-index: 36;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #000c;
    backdrop-filter: blur(6px);
  }
  .reader.big {
    width: min(46em, 92vw);
    max-height: 88vh;
    gap: 0.9em;
    padding: 1.6em 2em;
    border: 0;
    border-radius: 1em;
    background: linear-gradient(160deg, #151d29, #0a0e14);
    color: #e8ecf1;
    font-size: 1.3em;
    box-shadow: 0 2em 5em #000c;
  }
  .big h2 {
    font-size: 1.35em;
  }
  .big time {
    color: #9fb0c3;
    font-size: 0.8em;
  }
  .big .body {
    font-size: 1em;
    line-height: 1.65;
    user-select: none;
    scrollbar-width: none;
    mask-image: linear-gradient(transparent, #000 1em, #000 calc(100% - 1em), transparent);
    padding: 0.6em 0;
  }
  .big h3 {
    font-size: 1.15em;
  }
  .big .note {
    color: #9fb0c3;
    font-size: 0.85em;
  }
  .big .link {
    color: #8cc4ff;
  }
  .big blockquote {
    color: #b8c4d2;
    border-color: #ffffff30;
  }
  .big .foot {
    justify-content: center;
    gap: 1em;
  }
  .big .foot button {
    gap: 0.5em;
    padding: 0.7em 1.4em;
    border: 0.12em solid #ffffff30;
    border-radius: 0.6em;
    background: #ffffff10;
    color: inherit;
    font-size: inherit;
  }
  .big .foot button:focus {
    outline: 0;
    background: var(--accent);
    color: var(--on-accent);
    transform: scale(1.05);
  }
</style>
