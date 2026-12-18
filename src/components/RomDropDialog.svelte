<script lang="ts">
  import { consoleGroups, consoleName, type ConsoleId, type EmulatorProfile } from "../lib/emulation";
  import { profileForFolder } from "../lib/rom-folders";
  import type { DroppedRom } from "../lib/backend";
  let {
    items,
    profiles,
    onimport,
    onsetup,
    onclose,
  }: {
    items: DroppedRom[];
    profiles: EmulatorProfile[];
    onimport: (
      picks: { title: string; path: string; discs?: string[] }[],
      profileId: string,
      platform: ConsoleId,
    ) => Promise<{ added: number; failed: number; blocked: number } | undefined>;
    /** Close this and open emulator setup; the drop is offered again afterwards. */
    onsetup: (platform: ConsoleId) => void;
    onclose: () => void;
  } = $props();
  interface Row extends DroppedRom {
    include: boolean;
    platform: ConsoleId | "";
  }
  const groups = consoleGroups().map((g) => ({ ...g, items: g.items.filter((c) => c.id !== "other") }));
  // The dialog is recreated for each drop, so the first value is the one to use.
  // svelte-ignore state_referenced_locally
  let rows = $state<Row[]>(
    items.map((i) => ({
      ...i,
      platform: (i.platforms.length && i.platforms.length <= 2 ? i.platforms[0] : "") as ConsoleId | "",
      include: !i.inLibrary,
    })),
  );
  /** Arcade zips are named by set code, so swap in the real title once that system is chosen. */
  function retitle(r: Row) {
    if (!r.arcadeTitle) return;
    const arcade = r.platform === "arcade" || r.platform === "neogeo";
    const original = items.find((i) => i.path === r.path)!.title;
    if (arcade && r.title === original) r.title = r.arcadeTitle;
    else if (!arcade && r.title === r.arcadeTitle) r.title = original;
  }
  // svelte-ignore state_referenced_locally
  rows.forEach(retitle);
  let busy = $state(false),
    error = $state(""),
    done = $state("");
  let dialog: HTMLDialogElement;
  $effect(() => {
    if (!dialog.open) dialog.showModal();
  });
  const chosen = $derived(rows.filter((r) => r.include && !r.inLibrary));
  const platformsUsed = $derived([...new Set(chosen.map((r) => r.platform).filter(Boolean))] as ConsoleId[]);
  const missing = $derived(platformsUsed.filter((p) => !profileForFolder({ platform: p }, profiles)));
  const unset = $derived(chosen.some((r) => !r.platform));
  const ready = $derived(chosen.length > 0 && !unset && !missing.length);
  async function add() {
    if (!ready || busy) return;
    busy = true;
    error = done = "";
    let added = 0,
      failed = 0,
      blocked = 0;
    try {
      for (const platform of platformsUsed) {
        const profile = profileForFolder({ platform }, profiles)!;
        const res = await onimport(
          chosen.filter((r) => r.platform === platform).map((r) => ({ title: r.title.trim() || "Untitled", path: r.path })),
          profile.id,
          platform,
        );
        if (!res) return onclose();
        added += res.added;
        failed += res.failed;
        blocked += res.blocked;
      }
      if (!failed && !blocked) return onclose();
      done = `Added ${added}. ${failed ? `${failed} could not be added (wrong file type for that system?). ` : ""}${blocked ? `${blocked} skipped because they are banished.` : ""}`;
      rows = rows.filter((r) => !(r.include && !r.inLibrary) || false);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<dialog bind:this={dialog} class="rom-drop" aria-labelledby="rom-drop-title" onclose={onclose}>
  <h2 id="rom-drop-title">Add {items.length === 1 ? "this game" : `${items.length} games`} to your library</h2>
  <p class="lead">
    Check the system and title for each one. SlopLauncher guessed from the file type
    and cleaned the name.
  </p>
  <ul>
    {#each rows as r (r.path)}
      <li class:old={r.inLibrary}>
        <input type="checkbox" aria-label={`Add ${r.title}`} bind:checked={r.include} disabled={r.inLibrary} />
        <div class="body">
          <input class="title" aria-label="Game title" bind:value={r.title} disabled={r.inLibrary} />
          <small>{r.inLibrary ? "Already in your library" : r.path}</small>
        </div>
        <select aria-label={`System for ${r.title}`} bind:value={r.platform} onchange={() => retitle(r)} disabled={r.inLibrary}>
          <option value="">Choose a system…</option>
          {#each groups as g}<optgroup label={g.maker}
              >{#each g.items as c}<option value={c.id}>{c.name}</option>{/each}</optgroup
            >{/each}
        </select>
      </li>
    {/each}
  </ul>
  {#each missing as platform}
    <p class="need" role="status">
      You have no emulator for {consoleName(platform)} yet.
      <button class="text-button" onclick={() => onsetup(platform)}>Set one up</button>
      and this will come back so you can finish adding.
    </p>
  {/each}
  {#if done}<p class="lead">{done}</p>{/if}
  {#if error}<p class="form-error" role="alert">{error}</p>{/if}
  <div class="actions">
    <button class="secondary-button" onclick={onclose}>Cancel</button>
    <button class="primary-button" disabled={!ready || busy} onclick={add}
      >Add {chosen.length || ""} {chosen.length === 1 ? "game" : "games"}</button
    >
  </div>
</dialog>

<style>
  dialog {
    width: min(720px, 92vw);
    max-height: 86vh;
    padding: 22px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--sidebar);
    color: var(--text);
    overflow: auto;
  }
  dialog::backdrop {
    background: rgba(0, 0, 0, 0.55);
  }
  h2 {
    margin: 0 0 6px;
    font-size: 16px;
    font-weight: 500;
  }
  .lead {
    margin: 0 0 14px;
    font-size: 12px;
    color: var(--muted);
    line-height: 1.6;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
    max-height: 46vh;
    overflow: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--bg);
  }
  li.old {
    opacity: 0.55;
  }
  .body {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 3px;
  }
  .title {
    font-size: 13px;
    padding: 6px 8px;
  }
  small {
    font-size: 11px;
    color: var(--faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  select {
    width: 190px;
    flex: none;
    font-size: 12px;
    padding: 7px 9px;
  }
  .need {
    margin: 12px 0 0;
    font-size: 12px;
    color: var(--accent);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
  }
</style>
