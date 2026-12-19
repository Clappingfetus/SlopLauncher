<script lang="ts">
  import type { Game } from "../lib/types";
  import { activity } from "../lib/play-activity";
  import { currentRecords, playTimeLabel } from "../lib/play-time";
  import { RefreshCw } from "@lucide/svelte";
  let {
    game,
    refreshing = false,
    steamConnection,
    onrefresh,
  }: {
    game: Game;
    refreshing?: boolean;
    steamConnection: "connected" | "disconnected" | "reconnect";
    onrefresh?: () => void;
  } = $props();
  let summary = $derived(activity(game));
  const providerNames = {
    gog: "GOG Galaxy",
    epic: "Epic Games",
    itch: "itch app",
    retroarch: "RetroArch",
    retroachievements: "RetroAchievements",
  };
  let recorded = $derived(currentRecords(game));
  let hasSteam = $derived(
    game.copies.some((c) => c.source === "steam") || !!summary?.steam,
  );
  const date = (at?: number) =>
    at
      ? new Intl.DateTimeFormat(undefined, {
          dateStyle: "medium",
          timeStyle: "short",
        }).format(at)
      : "Not recorded";
  const hours = (minutes?: number) =>
    minutes !== undefined
      ? `${new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 }).format(minutes / 60)} h`
      : "Not available";
</script>

<section class="play-activity" aria-label="Play activity">
  <h2>Play activity</h2>
  <div class="activity-cards">
    <div class="activity-card">
      <h3>SlopLauncher</h3>
      <dl>
        <div>
          <dt>Last launcher activity</dt>
          <dd>{date(summary?.launcherLastAt)}</dd>
        </div>
        <div>
          <dt>Launches from this app</dt>
          <dd>{summary?.launcherLaunchCount ?? 0}</dd>
        </div>
        <div>
          <dt>Time tracked on this PC</dt>
          <dd>
            {game.trackedPlay?.sessionCount
              ? playTimeLabel(game.trackedPlay.totalSeconds / 60)
              : "Nothing timed yet"}
          </dd>
        </div>
      </dl>
      <p>Time counts while the game’s own program runs. Some store launchers can’t be timed.</p>
    </div>
    {#if recorded.length}<div class="activity-card">
        <h3>Recorded elsewhere</h3>
        <dl>
          {#each recorded as r (r.copyId + r.provider)}
            <div>
              <dt>{providerNames[r.provider]}</dt>
              <dd>{playTimeLabel(r.seconds / 60)}</dd>
            </div>
          {/each}
        </dl>
      </div>{/if}
    {#if hasSteam}<div class="activity-card">
        <h3>
          Steam {#if onrefresh}<button
              class="text-button"
              aria-disabled={refreshing}
              aria-label="Refresh Steam play history"
              onclick={() => {
                if (!refreshing) onrefresh?.();
              }}
              ><RefreshCw
                size={12}
                class={refreshing ? "spin" : ""}
              />{refreshing ? "Refreshing…" : "Refresh"}</button
            >{/if}
        </h3>
        <dl>
          <div>
            <dt>Last played on Steam</dt>
            <dd>
              {summary?.steam?.lastPlayedAt
                ? date(summary.steam.lastPlayedAt)
                : summary?.steam?.recentMinutes
                  ? "Within the last two weeks"
                  : "Not reported"}
            </dd>
          </div>
          <div>
            <dt>Total Steam playtime</dt>
            <dd>{hours(summary?.steam?.totalMinutes)}</dd>
          </div>
          <div
            title={summary?.steam?.recentCheckedAt
              ? `Steam two-week snapshot updated ${date(summary.steam.recentCheckedAt)}`
              : "Steam has not returned recent playtime"}
          >
            <dt>Steam · last two weeks</dt>
            <dd>{hours(summary?.steam?.recentMinutes)}</dd>
          </div>
        </dl>
        {#if summary?.steam}
          <p>Steam snapshot: {date(summary.steam.checkedAt)}</p>
        {/if}
        {#if steamConnection === "reconnect"}
          <p>Reconnect Steam in Manage sources to refresh play history.</p>
        {:else if !summary?.steam}
          <p>
            {steamConnection === "connected"
              ? "No Steam play history imported for this game. Check your Steam game details visibility if you expect activity here."
              : "Connect Steam in Manage sources to import play history."}
          </p>
        {/if}
      </div>{/if}
  </div>
</section>

<style>
  .play-activity {
    margin: 26px 0;
  }
  .play-activity h2 {
    margin-bottom: 14px;
  }
  .activity-cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 240px), 1fr));
    gap: 12px;
  }
  .activity-card {
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 16px;
    background: var(--surface);
  }
  .activity-card h3 {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 13px;
    margin: 0 0 12px;
  }
  .activity-card dl {
    margin: 0;
    font-size: 12px;
  }
  .activity-card dl > div {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    padding: 5px 0;
  }
  .activity-card dt {
    color: var(--muted);
    min-width: 0;
  }
  .activity-card dd {
    margin: 0;
    text-align: right;
    min-width: 0;
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  .activity-card p {
    font-size: 10px;
    color: var(--faint);
    margin: 12px 0 0;
    line-height: 1.5;
  }
  .activity-card .text-button {
    font-size: 10px;
  }
  .activity-card .text-button[aria-disabled="true"] {
    opacity: 0.6;
    cursor: default;
  }
</style>
