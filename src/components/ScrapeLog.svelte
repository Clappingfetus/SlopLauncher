<script lang="ts">
  import { scrapeLog, scrapeServiceNames, type ScrapeEntry } from "../lib/scrape-log";
  let {
    queued,
    onscan,
    disabled = false,
  }: { queued: number; onscan: () => void; disabled?: boolean } = $props();
  let scope = $state<"emulated" | "all">("emulated");
  let shown = $derived(
    scope === "all" ? $scrapeLog : $scrapeLog.filter((e) => e.emulated),
  );
  let running = $derived($scrapeLog.filter((e) => e.status === "searching").length);
  const statusNames: Record<ScrapeEntry["status"], string> = {
    searching: "Searching",
    ready: "Found",
    "not-found": "No match",
    "needs-match": "Needs match",
    unavailable: "Failed",
    "needs-key": "Needs key",
  };
  const clock = new Intl.DateTimeFormat(undefined, {
    hour: "numeric",
    minute: "2-digit",
    second: "2-digit",
  });
</script>

<div class="settings-group scrape-log">
  <div class="scrape-head">
    <p role="status">{running} running · {queued} waiting</p>
    <div class="segmented" role="group" aria-label="Lookups to show">
      <button
        class:chosen={scope === "emulated"}
        aria-pressed={scope === "emulated"}
        onclick={() => (scope = "emulated")}>Emulated</button
      ><button
        class:chosen={scope === "all"}
        aria-pressed={scope === "all"}
        onclick={() => (scope = "all")}>All games</button
      >
    </div>
    <button class="secondary-button" {disabled} onclick={onscan}>Scan missing metadata</button>
    <button class="text-button" disabled={!$scrapeLog.length} onclick={scrapeLog.clear}
      >Clear</button
    >
  </div>
  {#if shown.length}
    <ol>
      {#each shown as entry (entry.id)}<li data-status={entry.status}>
          <time>{clock.format(entry.at)}</time>
          <span class="scrape-status">{statusNames[entry.status]}</span>
          <div>
            <strong>{entry.title}</strong>{#if entry.system}<small>{entry.system}</small>{/if}
            <p>
              {scrapeServiceNames[entry.provider]}{entry.detail ? ` · ${entry.detail}` : ""}
              {#if entry.ms !== undefined}<span class="scrape-time"
                  >{(entry.ms / 1000).toFixed(1)} s</span
                >{/if}
            </p>
          </div>
        </li>{/each}
    </ol>
  {:else}<p class="scrape-empty">
      Nothing has been looked up {scope === "emulated" ? "for emulated games " : ""}since the app
      opened. Lookups appear here as they happen.
    </p>{/if}
</div>

<style>
  .scrape-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    margin-bottom: 10px;
  }
  .scrape-head p {
    margin: 0 auto 0 0;
    color: var(--muted);
    font-size: 12px;
  }
  .scrape-head .segmented button {
    font-size: 12px;
    padding: 4px 10px;
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: max(260px, 100vh - 360px);
    overflow: auto;
    scrollbar-width: thin;
  }
  li {
    display: grid;
    grid-template-columns: 76px 84px minmax(0, 1fr);
    gap: 10px;
    padding: 7px 0;
    border-top: 1px solid var(--line);
    font-size: 12px;
  }
  time,
  small,
  .scrape-time {
    color: var(--faint);
    font-variant-numeric: tabular-nums;
  }
  small {
    margin-left: 8px;
  }
  li p {
    margin: 2px 0 0;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .scrape-time {
    margin-left: 6px;
  }
  li[data-status="ready"] .scrape-status {
    color: var(--accent);
  }
  li[data-status="unavailable"] .scrape-status,
  li[data-status="needs-key"] .scrape-status {
    color: var(--danger);
  }
  .scrape-empty {
    color: var(--muted);
    font-size: 12px;
  }
</style>
