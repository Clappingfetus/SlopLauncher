<script lang="ts">
  import ConnectionHelp from "./ConnectionHelp.svelte";
  import { Plus, Pencil, Trash2, FolderOpen, X } from "@lucide/svelte";
  import {
    consoleGroups,
    consoleName,
    presetsFor,
    emulatorPresets,
    type ConsoleId,
    type EmulatorKind,
    type EmulatorProfile,
  } from "../lib/emulation";
  import type { Game } from "../lib/types";
  import * as api from "../lib/backend";
  let {
    profiles,
    games,
    onchange,
    disabled = false,
  }: {
    profiles: EmulatorProfile[];
    games: Game[];
    onchange: (profiles: EmulatorProfile[]) => Promise<void>;
    disabled?: boolean;
  } = $props();
  let raNote = $state(""),
    raError = $state("");
  const raKinds = ["retroarch", "duckstation", "pcsx2"];
  async function turnOnAchievements() {
    raNote = raError = "";
    try {
      raNote = await api.enableEmulatorAchievements(id);
    } catch (e) {
      raError = String(e);
    }
  }
  let editing = $state(false),
    id = $state(""),
    name = $state(""),
    platform = $state<ConsoleId>("ps1"),
    kind = $state<EmulatorKind>("duckstation"),
    executable = $state(""),
    core = $state(""),
    args = $state(""),
    alsoRuns = $state<ConsoleId[]>([]),
    fileTypes = $state(""),
    workingDir = $state(""),
    error = $state(""),
    busy = $state(false);
  const pickerRequest = { executable: 0, core: 0, folder: 0 };
  function invalidatePickers() {
    pickerRequest.executable++;
    pickerRequest.core++;
    pickerRequest.folder++;
  }
  const profileUsage = $derived.by(() => {
    const counts = new Map<string, number>();
    const seenProfiles = new Set<string>();
    for (const game of games) {
      seenProfiles.clear();
      for (const copy of game.copies) {
        const profileId = copy.emulation?.profileId;
        if (!profileId || seenProfiles.has(profileId)) continue;
        seenProfiles.add(profileId);
        counts.set(profileId, (counts.get(profileId) ?? 0) + 1);
      }
    }
    return counts;
  });
  const used = (profileId: string) => profileUsage.get(profileId) ?? 0;
  function edit(profile?: EmulatorProfile) {
    if (busy || disabled) return;
    id = profile?.id ?? crypto.randomUUID();
    name = profile?.name ?? "";
    platform = profile?.platform ?? "ps1";
    kind = profile?.kind ?? "duckstation";
    executable = profile?.executable ?? "";
    core = profile?.corePath ?? "";
    args = (profile?.arguments ?? emulatorPresets[0].args).join("\n");
    alsoRuns = [...(profile?.extraPlatforms ?? [])];
    fileTypes = (profile?.extensions ?? []).join(", ");
    workingDir = profile?.workingDir ?? "";
    error = "";
    raNote = raError = "";
    editing = true;
  }
  function preset(next: EmulatorKind) {
    invalidatePickers();
    kind = next;
    if (next !== "custom") {
      alsoRuns = [];
      fileTypes = "";
    }
    args = emulatorPresets.find((p) => p.id === kind)!.args.join("\n");
  }
  async function choose(event: MouseEvent, field: keyof typeof pickerRequest) {
    if (busy || disabled || !editing) return;
    const form = (event.currentTarget as HTMLButtonElement).form;
    const request = ++pickerRequest[field];
    const isCurrent = () =>
      form?.isConnected &&
      editing &&
      !busy &&
      !disabled &&
      request === pickerRequest[field];
    try {
      const result = await (field === "core"
        ? api.chooseEmulatorCore()
        : field === "folder"
          ? api.chooseLibraryFolder()
          : api.chooseExecutable());
      if (result && isCurrent()) {
        if (field === "core") core = result;
        else if (field === "folder") workingDir = result;
        else executable = result;
      }
    } catch (e) {
      if (isCurrent()) error = String(e);
    }
  }
  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy || disabled) return;
    const form = event.currentTarget as HTMLFormElement;
    invalidatePickers();
    error = "";
    busy = true;
    try {
      const profile: EmulatorProfile = {
        id,
        name: name.trim(),
        platform,
        kind,
        executable,
        corePath: core || undefined,
        arguments: args
          .split(/\r?\n/)
          .map((a) => a.trim())
          .filter(Boolean),
        extraPlatforms:
          kind === "custom" ? alsoRuns.filter((c) => c !== platform) : undefined,
        extensions:
          kind === "custom"
            ? fileTypes
                .split(/[\s,;]+/)
                .map((e) => e.replace(/^\*?\./, "").toLowerCase())
                .filter(Boolean)
            : undefined,
        workingDir: workingDir.trim() || undefined,
      };
      await api.validateEmulatorProfile(profile);
      if (!form.isConnected || disabled) return;
      await onchange(
        profiles.some((p) => p.id === id)
          ? profiles.map((p) => (p.id === id ? profile : p))
          : [...profiles, profile],
      );
      editing = false;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
  async function remove(profileId: string) {
    if (used(profileId) || busy || disabled) return;
    error = "";
    busy = true;
    try {
      await onchange(profiles.filter((p) => p.id !== profileId));
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<section class="emulator-settings" aria-labelledby="emulators-heading">
  <div class="emulator-heading">
    <div>
      <h3 id="emulators-heading">
        Emulators <span class="alpha-badge">Experimental alpha</span>
      </h3>
      <p>
        Emulator support is an early feature and may not work with every game.
        Create one profile for each emulator and console.
      </p>
    </div>
    <button
      class="secondary-button"
      disabled={disabled || busy || editing || !api.desktop}
      onclick={() => edit()}><Plus size={14} />Add profile</button
    >
  </div>
  <ConnectionHelp service="emulators" />
  <div class="emu-split" class:has-editor={editing}>
   <div class="emu-list">
  {#if profiles.length}<ul>
      {#each profiles as profile (profile.id)}
        {@const gameCount = used(profile.id)}
        <li class:active={editing && id === profile.id}>
          <div>
            <strong>{profile.name}</strong><span
              >{consoleName(profile.platform)} · {gameCount} games</span
            >
          </div>
          <button
            class="icon-button"
            aria-label={`Edit ${profile.name}`}
            disabled={disabled || busy || editing}
            onclick={() => edit(profile)}><Pencil size={14} /></button
          ><button
            class="icon-button"
            aria-label={`Remove ${profile.name}`}
            disabled={disabled || busy || editing || gameCount > 0}
            title={gameCount
              ? "Choose a different profile for its games before removing this profile."
              : "Remove emulator profile"}
            onclick={() => remove(profile.id)}><Trash2 size={14} /></button
          >
        </li>{/each}
    </ul>{:else}<p class="field-hint">
      No profiles yet. Add one, then choose Emulated game under Add game.
    </p>{/if}
   </div>
   <div class="emu-detail">
  {#if editing}<form class="emulator-editor" onsubmit={save}>
      <fieldset disabled={busy || disabled}>
        <label
          >Profile name<input
            bind:value={name}
            required
            maxlength="200"
            placeholder="e.g. PlayStation · DuckStation"
          /></label
        >
        <label
          >Console<select
            aria-label="Profile console"
            bind:value={platform}
            disabled={!!used(id)}
            onchange={() => preset(presetsFor(platform)[0].id)}
            >{#each consoleGroups() as group}<optgroup label={group.maker}
                >{#each group.items as console}<option value={console.id}
                  >{console.name}</option
                >{/each}</optgroup
              >{/each}</select
          ></label
        >
        <label
          >Emulator<select
            aria-label="Emulator preset"
            value={kind}
            onchange={(e) => preset(e.currentTarget.value as EmulatorKind)}
            >{#each presetsFor(platform) as emulator}<option value={emulator.id}
                >{emulator.name}</option
              >{/each}</select
          ></label
        >
        <label
          >Emulator executable
          <div class="input-with-button">
            <input
              aria-label="Emulator executable"
              bind:value={executable}
              oninput={() => {
                pickerRequest.executable++;
              }}
              required
              placeholder="C:\Emulators\emulator.exe"
            /><button
              type="button"
              class="secondary-button"
              aria-label="Choose emulator executable"
              onclick={(event) => choose(event, "executable")}><FolderOpen size={15} /></button
            >
          </div></label
        >
        {#if kind === "retroarch"}<label
            >RetroArch core DLL
            <div class="input-with-button">
              <input
                aria-label="RetroArch core DLL"
                bind:value={core}
                oninput={() => {
                  pickerRequest.core++;
                }}
                required
                placeholder="C:\RetroArch\cores\core_libretro.dll"
              /><button
                type="button"
                class="secondary-button"
                aria-label="Choose RetroArch core"
                onclick={(event) => choose(event, "core")}><FolderOpen size={15} /></button
              >
            </div></label
          >
          <p class="field-hint">
            Select an installed core for this console. RetroArch compatibility
            depends on that core.
          </p>{/if}
        {#if kind === "custom"}
          <fieldset class="also-runs">
            <legend>Also runs games for</legend>
            {#each consoleGroups() as group}
              {#each group.items.filter((c) => c.id !== platform) as console}
                <label class="check-chip"
                  ><input
                    type="checkbox"
                    value={console.id}
                    bind:group={alsoRuns}
                  />{console.name}</label
                >
              {/each}
            {/each}
          </fieldset>
          <p class="field-hint">
            Tick every other console this emulator can play. When you add a
            game, you pick which console it belongs to.
          </p>
          <label
            >Game file types (optional)<input
              aria-label="Game file types"
              bind:value={fileTypes}
              placeholder="e.g. iso, chd, rom"
            /></label
          >
          <p class="field-hint">
            Only these file types are accepted for this emulator. Leave empty to
            use each console's usual types.
          </p>
        {/if}
        <details>
          <summary>Launch arguments and working folder</summary><label
            >Arguments, one per line<textarea
              aria-label="Emulator launch arguments"
              bind:value={args}
              rows="4"
              required></textarea></label
          >
          <p class="field-hint">
            Use {"{game}"} for the game path and {"{core}"} for a core. Each line
            is one argument; paths do not need quotes.
          </p>
          <label
            >Working folder (optional)
            <div class="input-with-button">
              <input
                aria-label="Emulator working folder"
                bind:value={workingDir}
                oninput={() => {
                  pickerRequest.folder++;
                }}
                placeholder="Defaults to the emulator's own folder"
              /><button
                type="button"
                class="secondary-button"
                aria-label="Choose working folder"
                onclick={(event) => choose(event, "folder")}><FolderOpen size={15} /></button
              >
            </div></label
          >
        </details>
        {#if raKinds.includes(kind) && profiles.some((p) => p.id === id && p.kind === kind)}
          <div class="ra-box">
            <div>
              <strong>RetroAchievements</strong>
              <p class="field-hint">
                Switch on this emulator's own RetroAchievements setting. You
                still sign in inside the emulator; this app never sees that login.
              </p>
            </div>
            <button type="button" class="secondary-button" onclick={turnOnAchievements}
              >Turn on in emulator</button
            >
          </div>
          {#if raNote}<p class="field-hint" role="status">{raNote}</p>{/if}
          {#if raError}<p class="form-error" role="alert">{raError}</p>{/if}
        {/if}
        <div class="editor-actions">
          <button
            class="secondary-button"
            type="button"
            disabled={busy}
            onclick={() => {
              error = "";
              editing = false;
            }}><X size={14} />Cancel</button
          ><button class="primary-button" disabled={busy}>Save profile</button>
        </div>
      </fieldset>
    </form>{:else}<div class="emu-empty">
      <strong>{profiles.length ? "Pick a profile to edit" : "No emulator profiles yet"}</strong>
      <p>
        {profiles.length
          ? "Select a profile on the left, or add a new one."
          : "A profile tells SlopLauncher which emulator opens a console's games."}
      </p>
      <ul>
        <li>Choose a console, then a ready-made emulator preset.</li>
        <li>Use Custom emulator for anything else, with your own arguments.</li>
        <li>One custom emulator can serve several consoles.</li>
      </ul>
    </div>{/if}
   </div>
  </div>
  {#if error}<p class="form-error" role="alert">{error}</p>{/if}
</section>

<style>
  .emu-split {
    display: grid;
    grid-template-columns: minmax(220px, 300px) minmax(0, 1fr);
    gap: 22px;
    align-items: start;
    margin-top: 14px;
  }
  .emu-list ul {
    margin-top: 0;
  }
  .emu-list li {
    padding: 10px 12px;
    margin-bottom: 8px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--bg);
  }
  .emu-list li > div {
    flex: 1;
    min-width: 0;
  }
  .emu-list li strong {
    display: block;
    font-size: 13px;
    font-weight: 500;
  }
  .emu-list li span {
    font-size: 11px;
    color: var(--faint);
  }
  .emu-list li.active {
    border-color: var(--accent);
    background: var(--surface);
  }
  .emu-detail {
    min-width: 0;
    padding: 4px 22px 18px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--bg);
    min-height: 180px;
  }
  .emu-detail :global(.emulator-editor) {
    border: 0 !important;
    background: none !important;
    padding: 0 !important;
    margin: 0 !important;
  }
  .emu-detail form fieldset {
    margin-top: 14px;
  }
  .emu-empty {
    padding: 22px 0;
  }
  .emu-empty strong {
    font-size: 14px;
    font-weight: 500;
  }
  .emu-empty ul {
    margin: 12px 0 0;
    font-size: 12px;
    color: var(--muted);
    display: grid;
    gap: 6px;
  }
  .emu-empty li {
    display: block;
    padding: 0;
    border: 0;
    background: none;
  }
  @media (max-width: 900px) {
    .emu-split {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  form fieldset {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px 18px;
    border: 0;
    padding: 0;
    margin: 18px 0 0;
    min-width: 0;
  }
  form fieldset > :is(.also-runs, .field-hint, details, .editor-actions, label:has(.input-with-button)) {
    grid-column: 1 / -1;
  }
  @media (max-width: 1250px) {
    form fieldset {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  form fieldset > label,
  form details label {
    display: grid;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
  }
  form fieldset input:not([type="checkbox"]),
  form fieldset select,
  form fieldset textarea {
    width: 100%;
    font-size: 13px;
    padding: 9px 11px;
    box-sizing: border-box;
  }
  form fieldset textarea {
    font-family: ui-monospace, Consolas, monospace;
    min-height: 84px;
  }
  form details summary {
    cursor: pointer;
    font-size: 12px;
    color: var(--muted);
    margin-bottom: 10px;
  }
  form details {
    display: grid;
    gap: 10px;
  }
  .also-runs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-height: 140px;
    overflow: auto;
    padding: 10px;
    margin: 0;
    border: 1px solid var(--line);
    border-radius: 8px;
  }
  .also-runs legend {
    font-size: 11px;
    color: var(--muted);
    padding: 0 6px;
  }
  .check-chip {
    display: inline-flex;
    flex-direction: row;
    align-items: center;
    gap: 6px;
    width: auto;
    margin: 0;
    padding: 4px 9px;
    border: 1px solid var(--line);
    border-radius: 999px;
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
  }
  .check-chip:has(input:checked) {
    border-color: var(--accent);
    color: var(--text);
  }
  .check-chip input {
    width: 13px;
    height: 13px;
    margin: 0;
  }
  .emulator-settings {
    padding: 22px 0;
    border-bottom: 1px solid var(--line);
  }
  .emulator-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  h3 {
    font-size: 13px;
    font-weight: 500;
    margin: 0;
  }
  .alpha-badge {
    display: inline-block;
    margin-left: 8px;
    padding: 3px 7px;
    border: 1px solid var(--line);
    border-radius: 5px;
    color: var(--muted);
    font-size: 10px;
    font-weight: 600;
  }
  p {
    font-size: 11px;
    color: var(--faint);
    line-height: 1.7;
    margin-top: 5px;
  }
  ul {
    list-style: none;
    padding: 0;
    margin: 14px 0 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 12px 0;
    border-top: 1px solid var(--line);
  }
  li > div {
    flex: 1;
    min-width: 0;
  }
  strong {
    display: block;
    font-size: 12px;
    font-weight: 500;
    overflow-wrap: anywhere;
  }
  li span {
    display: block;
    font-size: 11px;
    color: var(--faint);
    margin-top: 5px;
  }
  .emulator-editor {
    margin-top: 18px;
    padding: 14px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--surface);
  }
  select {
    width: 100%;
    margin-top: 8px;
    padding: 10px;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 6px;
  }
  .editor-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 18px;
  }
  summary {
    font-size: 12px;
    cursor: pointer;
    margin-top: 16px;
  }
  textarea {
    font-family: ui-monospace, monospace;
    font-size: 12px;
  }
  .ra-box {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 12px 14px;
    border: 1px solid var(--line);
    border-radius: 9px;
    margin-top: 10px;
  }
  .ra-box p {
    margin: 4px 0 0;
  }
</style>
