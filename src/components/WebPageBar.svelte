<script lang="ts">
  import {
    ArrowLeft,
    ArrowRight,
    ExternalLink,
    RotateCw,
    Undo2,
  } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { openWebPage, placeWebPage, webPageAction } from "../lib/backend";
  let {
    url,
    area,
    back,
    onclose,
    onerror,
  }: {
    url: string;
    /** The element the page covers. */
    area: string;
    back: string;
    onclose: () => void;
    onerror: (message: string) => void;
  } = $props();
  const fail = (error: unknown) => onerror(`Could not show page: ${error}`);

  // The page is a native layer above the app, so it follows the details area
  // and steps aside for anything that has to be drawn over it.
  function bounds() {
    const rect = document.querySelector(area)?.getBoundingClientRect();
    if (!rect) return null;
    const toast = document.querySelector(".toast")?.getBoundingClientRect();
    const bottom = toast ? Math.min(rect.bottom, toast.top - 8) : rect.bottom;
    return {
      x: rect.left,
      y: rect.top,
      width: rect.width,
      height: Math.max(1, bottom - rect.top),
    };
  }
  const covered = () =>
    !!document.querySelector(
      "dialog[open], [popover]:popover-open, .library-operation",
    );

  onMount(() => {
    const start = bounds();
    if (!start) {
      onclose();
      return;
    }
    let frame = 0;
    let placed = "";
    const sync = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        const next = bounds();
        if (!next) return;
        const visible = !covered();
        const key = JSON.stringify([next, visible]);
        if (key === placed) return;
        placed = key;
        placeWebPage(next, visible).catch(fail);
      });
    };
    openWebPage(url, start).then(sync, (error) => {
      fail(error);
      onclose();
    });
    const resize = new ResizeObserver(sync);
    resize.observe(document.querySelector(area)!);
    const changes = new MutationObserver(sync);
    changes.observe(document.body, {
      subtree: true,
      childList: true,
      attributes: true,
      attributeFilter: ["open", "class", "style"],
    });
    document.addEventListener("toggle", sync, true);
    window.addEventListener("resize", sync);
    return () => {
      cancelAnimationFrame(frame);
      resize.disconnect();
      changes.disconnect();
      document.removeEventListener("toggle", sync, true);
      window.removeEventListener("resize", sync);
      webPageAction("close").catch(fail);
    };
  });
</script>

<div class="web-page-bar" role="toolbar" aria-label="Web page controls">
  <button class="web-page-return" onclick={onclose}
    ><Undo2 size={15} />{back}</button
  >
  {#each [{ action: "back", label: "Previous page", icon: ArrowLeft }, { action: "forward", label: "Next page", icon: ArrowRight }, { action: "reload", label: "Refresh page", icon: RotateCw }, { action: "external", label: "Open in your browser", icon: ExternalLink }] as const as item (item.action)}
    <button
      class="icon-button"
      aria-label={item.label}
      title={item.label}
      onclick={() => webPageAction(item.action).catch(fail)}
      ><item.icon size={16} /></button
    >
  {/each}
</div>

<style>
  .web-page-bar {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .web-page-return {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-right: 6px;
    padding: 7px 14px;
    border: 1px solid var(--accent);
    border-radius: 8px;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }
  .web-page-return:hover {
    background: color-mix(in srgb, var(--accent) 36%, transparent);
  }
</style>
