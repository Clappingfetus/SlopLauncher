<script lang="ts">
  import { consoleOf } from "../lib/console-view";
  import { consoleName, profileServes, type ConsoleId, type EmulatorProfile } from "../lib/emulation";
  import { shownTitle } from "../lib/names";
  import type { Game } from "../lib/types";
  import Cover from "./Cover.svelte";

  let {
    system,
    games,
    profiles,
    onopen,
    onprofile,
  }: {
    system: string;
    games: Game[];
    profiles: EmulatorProfile[];
    onopen: (game: Game) => void;
    onprofile: (system: string, profileId: string) => void;
  } = $props();

  let mine = $derived(games.filter((g) => consoleOf(g) === system));
  let recent = $derived(
    mine
      .filter((g) => g.launcherActivity)
      .sort((a, b) => b.launcherActivity!.lastLaunchedAt - a.launcherActivity!.lastLaunchedAt)
      .slice(0, 6),
  );
  let launches = $derived(
    mine.reduce((sum, g) => sum + (g.launcherActivity?.launchCount ?? 0), 0),
  );
  let choices = $derived(profiles.filter((p) => profileServes(p, system as ConsoleId)));
  // The profile every game of this system uses, or none when they differ.
  let current = $derived.by(() => {
    const used = new Set(
      mine.flatMap((g) =>
        g.copies.filter((c) => c.emulation?.platform === system).map((c) => c.emulation!.profileId),
      ),
    );
    return used.size === 1 ? [...used][0] : "";
  });
  let backdrop = $derived(
    (recent[0] ?? mine.find((g) => g.hero))?.hero ?? mine.find((g) => g.hero)?.hero,
  );
</script>

<section class="system-hero">
  {#if backdrop}<div class="backdrop" style:background-image={`url("${backdrop}")`}></div>{/if}
  <div class="about">
    <h2>{consoleName(system)}</h2>
    <p>
      {mine.length} {mine.length === 1 ? "game file" : "game files"} · {launches}
      {launches === 1 ? "launch" : "launches"} from SlopLauncher
    </p>
    {#if choices.length}<label
        >Emulator for every game
        <select
          value={current}
          onchange={(e) => e.currentTarget.value && onprofile(system, e.currentTarget.value)}
        >
          {#if !current}<option value="">Different per game</option>{/if}
          {#each choices as profile (profile.id)}<option value={profile.id}>{profile.name}</option
            >{/each}
        </select></label
      >{/if}
  </div>
  {#if recent.length}<div class="recent" role="group" aria-label="Recently played">
      {#each recent as game (game.id)}<button
          title={shownTitle(game)}
          aria-label={`Open ${shownTitle(game)}`}
          onclick={() => onopen(game)}><Cover {game} /></button
        >{/each}
    </div>{/if}
</section>

<style>
  .system-hero {
    position: relative;
    overflow: hidden;
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    justify-content: space-between;
    align-items: flex-end;
    margin-bottom: 18px;
    padding: 18px 20px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--surface);
  }
  .backdrop {
    position: absolute;
    inset: 0;
    background-size: cover;
    background-position: center;
    opacity: 0.18;
  }
  .about,
  .recent {
    position: relative;
  }
  h2 {
    margin: 0 0 4px;
    font-size: 22px;
  }
  p {
    margin: 0 0 12px;
    color: var(--muted);
    font-size: 12px;
  }
  label {
    display: flex;
    gap: 10px;
    align-items: center;
    font-size: 12px;
    color: var(--muted);
  }
  select {
    background: var(--bg, var(--surface));
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 6px 8px;
    font-size: 12px;
  }
  .recent {
    display: flex;
    gap: 8px;
  }
  .recent button {
    width: 62px;
    aspect-ratio: 2 / 3;
    padding: 0;
    overflow: hidden;
    border-radius: 5px;
    font-size: 8px;
  }
  .recent button :global(*) {
    font-size: 8px !important;
  }
  .recent button :global(img),
  .recent button > :global(*) {
    width: 100%;
    height: 100%;
  }
</style>
