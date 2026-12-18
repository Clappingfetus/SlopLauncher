<script lang="ts">
  import { consoleOf } from "../lib/console-view";
  import { consoleName, profileServes, type ConsoleId, type EmulatorProfile } from "../lib/emulation";
  import { screenLooks } from "../lib/rom-info";
  import type { Game } from "../lib/types";

  let {
    system,
    games,
    profiles,
    onprofile,
    look,
    onlook,
  }: {
    system: string;
    games: Game[];
    profiles: EmulatorProfile[];
    onprofile: (system: string, profileId: string) => void;
    look?: string;
    onlook: (system: string, look: string) => void;
  } = $props();

  let mine = $derived(games.filter((g) => consoleOf(g) === system));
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
  let retroarch = $derived(choices.some((p) => p.kind === "retroarch"));
  let backdrop = $derived(mine.find((g) => g.hero)?.hero);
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
    {#if retroarch}<label
        >Screen look
        <select value={look ?? ""} onchange={(e) => onlook(system, e.currentTarget.value)}>
          <option value="">RetroArch default</option>
          {#each screenLooks as [value, label]}<option {value}>{label}</option>{/each}
        </select></label
      >{/if}
  </div>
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
  .about {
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
    margin-top: 6px;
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
</style>
