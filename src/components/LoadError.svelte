<script lang="ts">
  let {
    detail,
    onretry,
    onrestore,
  }: { detail: string; onretry: () => void; onrestore?: () => void } = $props();
</script>

<div class="load-error" role="alert">
  <h2>Your library could not open</h2>
  <p>
    Nothing has been deleted. Try again, or restore from a backup file; the
    current library file is set aside and kept.
  </p>
  <div>
    <button class="primary-button" onclick={onretry}>Retry opening library</button>
    {#if onrestore}<button class="secondary-button" onclick={onrestore}>Restore from backup…</button>{/if}
  </div>
  <details>
    <summary>Technical details</summary>
    <code>{detail}</code>
  </details>
</div>

<style>
  .load-error {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 48px 20px;
    text-align: center;
  }
  .load-error p {
    max-width: 52ch;
    color: var(--muted);
    font-size: 13px;
  }
  .load-error div {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
  }
  details {
    font-size: 12px;
    color: var(--muted);
  }
  summary {
    cursor: pointer;
  }
  code {
    display: block;
    margin-top: 8px;
    max-width: 70ch;
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
