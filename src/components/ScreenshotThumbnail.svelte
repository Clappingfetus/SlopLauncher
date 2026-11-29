<script lang="ts">
  let { src, errorId }: { src: string; errorId: string } = $props();
  let failed = $state(false);
</script>

{#if failed}
  <span id={errorId}>Screenshot unavailable</span>
{:else}
  <img {src} alt="" loading="lazy" onerror={() => (failed = true)} />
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
