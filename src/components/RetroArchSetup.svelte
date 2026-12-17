<script lang="ts">
  import { untrack } from "svelte";
  import { ExternalLink, RefreshCw } from "@lucide/svelte";
  import { consoleName, type ConsoleId, type EmulatorProfile } from "../lib/emulation";
  import { analyzeCores, coreProfile, hasRetroArchProfile, otherCores, recommendedCores } from "../lib/retroarch-cores";
  import type { RomFolder } from "../lib/rom-folders";
  import type { Game } from "../lib/types";
  import * as api from "../lib/backend";
  let {
    profiles,
    folders,
    games,
    disabled = false,
    onprofiles,
    picked = $bindable(""),
    onnext,
  }: {
    profiles: EmulatorProfile[];
    folders: RomFolder[];
    games: Game[];
    disabled?: boolean;
    onprofiles: (profiles: EmulatorProfile[]) => Promise<void>;
    picked?: string;
    onnext?: () => void;
  } = $props();
  // One entry per RetroArch program; profiles for other systems share it.
  const installs = $derived(
    [...new Map(profiles.filter((p) => p.kind === "retroarch").map((p) => [p.executable.toLowerCase(), p])).values()],
  );
  let chosen = $state(""),
    scan = $state<{ dir: string; cores: string[] } | undefined>(),
    scanning = $state(false),
    error = $state(""),
    message = $state(""),
    everything = $state(false),
    skip = $state<Record<string, boolean>>({}),
    saving = $state(false);
  // A RetroArch the person pointed at before any profile exists.
  let found = $state<string[]>([]),
    looked = $state(false);
  const install = $derived<{ executable: string; workingDir?: string } | undefined>(
    installs.find((p) => p.executable.toLowerCase() === chosen) ??
      installs[0] ??
      (picked ? { executable: picked } : undefined),
  );
  async function detect() {
    error = "";
    try {
      found = await api.detectRetroArch();
    } catch (e) {
      error = String(e);
    }
    looked = true;
  }
  async function start() {
    if (found.length === 1) picked = found[0];
    else if (!found.length) await browse();
  }
  async function browse() {
    error = "";
    try {
      const path = await api.chooseExecutable();
      if (path) picked = path;
    } catch (e) {
      error = String(e);
    }
  }
  $effect(() => {
    if (!installs.length && !picked && !looked && api.desktop) untrack(() => void detect());
  });
  /** Systems the person actually has: games, ROM folders and other emulator profiles. */
  const mine = $derived.by(() => {
    const set = new Set<ConsoleId>();
    for (const g of games)
      for (const c of g.copies) if (c.source === "emulated" && c.emulation) set.add(c.emulation.platform);
    for (const f of folders) set.add(f.platform);
    for (const p of profiles) {
      set.add(p.platform);
      for (const x of p.extraPlatforms ?? []) set.add(x);
    }
    return [...set].filter((id) => recommendedCores[id]);
  });
  // With no games or folders yet, offer every system so a new setup is not empty.
  const wanted = $derived(everything || !mine.length ? (Object.keys(recommendedCores) as ConsoleId[]) : mine);
  const report = $derived(scan ? analyzeCores(scan.cores, wanted) : undefined);
  const extra = $derived(scan ? otherCores(scan.cores) : []);
  const todo = $derived(
    (report?.ready ?? []).filter((r) => !hasRetroArchProfile(profiles, r.platform) && !skip[r.platform]),
  );
  async function rescan() {
    if (!install || scanning) return;
    scanning = true;
    error = message = "";
    try {
      scan = await api.scanRetroArchCores(install.executable);
    } catch (e) {
      scan = undefined;
      error = String(e);
    } finally {
      scanning = false;
    }
  }
  $effect(() => {
    // Scan when the page opens and whenever a different RetroArch is picked.
    void install?.executable;
    if (install && api.desktop) untrack(() => void rescan());
  });
  async function setup() {
    if (!install || !scan || !todo.length || saving || disabled) return;
    saving = true;
    error = message = "";
    try {
      const made = todo.map((r) =>
        coreProfile(install, r.platform, r.core, scan!.dir, consoleName(r.platform)),
      );
      for (const p of made) await api.validateEmulatorProfile(p);
      await onprofiles([...profiles, ...made]);
      message = `Set up ${made.length} ${made.length === 1 ? "system" : "systems"}. They now appear in your emulator list and in ROM folders.`;
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<section class="ra" aria-label="RetroArch setup">
  {#if !install}
    <div class="hero">
      <h2>Set up RetroArch</h2>
      <p class="lead">
        One click finds RetroArch on this PC, reads its cores and gets your systems
        ready to play.
      </p>
      <button class="primary-button big" disabled={disabled || !looked} onclick={start}
        >{looked ? "Set up RetroArch" : "Looking for RetroArch…"}</button
      >
      {#if found.length > 1}
        <p class="hint">More than one RetroArch was found. Pick the one you use:</p>
        <ul>
          {#each found as path}
            <li>
              <span class="sys">{path}</span>
              <button class="secondary-button" onclick={() => (picked = path)}>Use this one</button>
            </li>
          {/each}
        </ul>
      {:else if looked && !found.length}
        <p class="hint">RetroArch wasn't found in the usual places. The button lets you choose retroarch.exe yourself.</p>
      {/if}
      <button class="text-button" onclick={() => api.openEmulatorSite("retroarch")}>Don't have RetroArch yet? Get it from retroarch.com</button>
      {#if error}<p class="form-error" role="alert">{error}</p>{/if}
    </div>
  {:else}
    <div class="head">
      <p class="lead">
        SlopLauncher reads the cores installed in RetroArch, sets up a profile for
        each system that has one, and tells you which cores to add for the rest.
      </p>
      <div class="pick">
        {#if !installs.length}<button class="text-button" onclick={() => (picked = "")}>Change</button>{/if}
        {#if installs.length > 1}
          <select aria-label="RetroArch program" bind:value={chosen}>
            {#each installs as i}<option value={i.executable.toLowerCase()}>{i.executable}</option>{/each}
          </select>
        {:else}<small>{install.executable}</small>{/if}
        <button class="secondary-button" disabled={scanning} onclick={rescan}
          ><RefreshCw size={14} class={scanning ? "spin" : ""} />Scan cores again</button
        >
      </div>
    </div>
    {#if error}<p class="form-error" role="alert">{error}</p>{/if}
    {#if scan}
      <p class="count">
        Found {scan.cores.length} {scan.cores.length === 1 ? "core" : "cores"} in <code>{scan.dir}</code>
      </p>
      <label class="toggle"
        ><input type="checkbox" bind:checked={everything} />Show every system, not only the ones I have</label
      >

      <div class="cols">
        <div class="card">
          <div class="card-head">
            <strong>Ready to set up</strong>
            <button class="primary-button" disabled={!todo.length || saving || disabled} onclick={setup}
              >Finish setup · {todo.length} {todo.length === 1 ? "system" : "systems"}</button
            >
          </div>
          {#if report?.ready.length}
            <ul>
              {#each report.ready as r (r.platform)}
                {@const done = hasRetroArchProfile(profiles, r.platform)}
                <li class:done>
                  <input type="checkbox" aria-label={`Set up ${consoleName(r.platform)}`} checked={!done && !skip[r.platform]} disabled={done}
                    onchange={(e) => (skip[r.platform] = !e.currentTarget.checked)} />
                  <span class="sys">{consoleName(r.platform)}</span>
                  <small>{done ? "Already set up" : r.core.name}</small>
                </li>
              {/each}
            </ul>
          {:else}<p class="hint">No installed core matches {everything ? "a system" : "your systems"} yet.</p>{/if}
          {#if message}<p class="ok" role="status">{message}</p>
            {#if onnext}<button class="secondary-button" onclick={onnext}>Next: add your ROM folders</button>{/if}{/if}
        </div>

        <div class="card">
          <div class="card-head">
            <strong>Cores to add</strong>
            <button class="secondary-button" onclick={() => api.openEmulatorSite("retroarch")}
              ><ExternalLink size={13} />RetroArch site</button
            >
          </div>
          {#if !mine.length && !everything}
            <p class="hint">Once you add ROM folders or games, the cores your systems still need are suggested here.</p>
          {:else if report?.missing.length}
            <p class="hint">
              In RetroArch open <em>Main Menu › Online Updater › Core Downloader</em>
              and install one of these, then scan again.
            </p>
            <ul>
              {#each report.missing as m (m.platform)}
                <li>
                  <span class="sys">{consoleName(m.platform)}</span>
                  <small>{m.suggested.map((s) => s.name).join(" or ")}</small>
                </li>
              {/each}
            </ul>
          {:else}<p class="hint">Every system you have is covered by an installed core.</p>{/if}
          {#if extra.length}
            <p class="hint other">
              Also installed, not matched to a system: {extra.map((f) => f.replace(/_libretro\.dll$/i, "")).join(", ")}
            </p>
          {/if}
        </div>
      </div>
    {:else if scanning}<p class="hint">Reading cores…</p>{/if}
  {/if}
</section>

<style>
  .head {
    display: flex;
    gap: 18px;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
  }
  .lead,
  .hint,
  .count {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.6;
    margin: 0;
    max-width: 62ch;
  }
  .count {
    margin: 4px 0 8px;
  }
  .hint {
    margin: 8px 0;
  }
  .other {
    font-size: 11px;
    color: var(--faint);
  }
  code {
    font-size: 11px;
    color: var(--text);
  }
  .pick {
    display: flex;
    gap: 10px;
    align-items: center;
    flex: none;
  }
  .pick small {
    font-size: 11px;
    color: var(--faint);
    max-width: 260px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .toggle {
    display: flex;
    gap: 8px;
    align-items: center;
    font-size: 12px;
    color: var(--muted);
    margin-bottom: 14px;
  }
  .hero {
    display: grid;
    justify-items: start;
    gap: 14px;
    max-width: 560px;
    padding: 28px 4px;
  }
  .hero h2 {
    margin: 0;
    font-size: 20px;
    font-weight: 500;
  }
  .big {
    padding: 14px 28px;
    font-size: 14px;
  }
  .hero ul {
    width: 100%;
  }
  .cols {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
    align-items: start;
  }
  .card {
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--bg);
    padding: 14px;
  }
  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 8px;
  }
  .card-head strong {
    font-size: 13px;
    font-weight: 500;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 420px;
    overflow: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 2px;
    border-bottom: 1px solid color-mix(in srgb, var(--line) 50%, transparent);
  }
  li.done {
    opacity: 0.55;
  }
  .sys {
    flex: 1;
    font-size: 12px;
  }
  small {
    font-size: 11px;
    color: var(--faint);
  }
  .ok {
    font-size: 12px;
    color: var(--accent);
    margin: 10px 0 0;
  }
  @media (max-width: 1250px) {
    .cols {
      grid-template-columns: minmax(0, 1fr);
    }
    .head {
      flex-direction: column;
      align-items: flex-start;
    }
  }
</style>
