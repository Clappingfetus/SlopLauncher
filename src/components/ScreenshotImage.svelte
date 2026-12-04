<script lang="ts">
  import { untrack } from "svelte";
  import { onlineVersion } from "../lib/online";

  let {
    src,
    alt = "",
    thumbnailErrorId,
  }: { src: string; alt?: string; thumbnailErrorId?: string } = $props();
  let failed = $state(false);
  let connectionAtAttempt = untrack(() => $onlineVersion);

  $effect(() => {
    if (!failed || connectionAtAttempt === $onlineVersion) return;
    connectionAtAttempt = $onlineVersion;
    failed = false;
  });
</script>

{#if !failed}
  <img
    {src}
    {alt}
    class:full-screenshot={!thumbnailErrorId}
    loading={thumbnailErrorId ? "lazy" : "eager"}
    onerror={() => (failed = true)}
  />
{:else if thumbnailErrorId}
  <span id={thumbnailErrorId}>Screenshot unavailable</span>
{/if}
{#if !thumbnailErrorId}
  <div role="status">
    {#if failed}<p class="screenshot-load-error">Screenshot couldn’t load.</p>{/if}
  </div>
{/if}

<style>
  span {
    display: grid;
    place-items: center;
    height: 100%;
    padding-inline: 8px;
    color: var(--muted);
    font-size: 12px;
    text-align: center;
  }
</style>
