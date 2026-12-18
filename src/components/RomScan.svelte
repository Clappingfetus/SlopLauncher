<script lang="ts">
  import { ScanSearch, Download, ChevronDown, ChevronRight } from "@lucide/svelte";
  import { consoleName } from "../lib/emulation";
  import { folderLabel, profileForFolder, type RomFolder } from "../lib/rom-folders";
  import type { EmulatorProfile } from "../lib/emulation";
  import * as api from "../lib/backend";
  let {
    folders,
    profiles,
    disabled = false,
    prepare,
    onimport,
    ongetfolders,
  }: {
    folders: RomFolder[];
    profiles: EmulatorProfile[];
    disabled?: boolean;
    prepare: () => Promise<void>;
    onimport: (
      picks: { title: string; path: string; discs?: string[] }[],
      profileId: string,
      platform: RomFolder["platform"],
    ) => Promise<{ added: number; failed: number; blocked: number } | undefined>;
    ongetfolders: () => void;
  } = $props();
  interface Row {
    path: string;
    discs?: string[];
    title: string;
    variant?: string;
    size?: number;
    inLibrary: boolean;
    pick: boolean;
  }
  interface Result {
    folder: RomFolder;
    profileId: string;
    rows: Row[];
    shown: number;
    open: boolean;
    truncated: boolean;
    error?: string;
  }
  const ready = $derived(
    folders.flatMap((f) => {
      const p = profileForFolder(f, profiles);
      return p ? [{ folder: f, profile: p }] : [];
    }),
  );
  const waiting = $derived(folders.filter((f) => !profileForFolder(f, profiles)));
  let chosen = $state<Record<string, boolean>>({});
  let results = $state<Result[]>([]),
    scanning = $state(""),
    importing = $state(false),
    message = $state(""),
    error = $state(""),
    filter = $state("");
  const isOn = (id: string) => chosen[id] !== false;
  const picked = $derived(
    results.reduce((n, r) => n + r.rows.filter((x) => x.pick && !x.inLibrary).length, 0),
  );
  const fresh = $derived(
    results.reduce((n, r) => n + r.rows.filter((x) => !x.inLibrary).length, 0),
  );
  const fileName = (path: string) => path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
  /** Hover text: the real file name, or every disc's file name. */
  const hover = (r: Row) =>
    r.discs?.length ? r.discs.map(fileName).join("\n") : fileName(r.path);
  const match = (r: Row) =>
    !filter.trim() || r.title.toLowerCase().includes(filter.trim().toLowerCase());
  const size = (n?: number) =>
    n === undefined ? "" : n > 1e9 ? `${(n / 1e9).toFixed(1)} GB` : `${Math.max(1, Math.round(n / 1e6))} MB`;

  async function scan(list: typeof ready) {
    if (scanning || importing || disabled || !list.length) return;
    error = message = "";
    try {
      await prepare();
    } catch (e) {
      error = String(e);
      return;
    }
    const out: Result[] = [];
    for (const { folder, profile } of list) {
      scanning = `${consoleName(folder.platform)} · ${folderLabel(folder.path)}`;
      try {
        const s = await api.scanRomFolder(folder.path, folder.platform, profile.id);
        out.push({
          folder,
          profileId: profile.id,
          rows: s.items.map((i) => ({ ...i, pick: false })),
          shown: 200,
          open: true,
          truncated: s.truncated,
        });
      } catch (e) {
        out.push({ folder, profileId: profile.id, rows: [], shown: 0, open: true, truncated: false, error: String(e) });
      }
      results = [...out];
    }
    scanning = "";
    const total = out.reduce((n, r) => n + r.rows.length, 0);
    message = `Found ${total} games in ${out.length} ${out.length === 1 ? "folder" : "folders"}. Nothing is imported until you choose.`;
  }
  function setAll(r: Result, on: boolean) {
    for (const x of r.rows) if (!x.inLibrary && match(x)) x.pick = on;
  }
  function setEvery(on: boolean) {
    for (const r of results) setAll(r, on);
  }
  async function run() {
    if (importing || scanning || disabled) return;
    importing = true;
    error = message = "";
    let added = 0,
      failed = 0,
      blocked = 0;
    try {
      await prepare();
      for (const r of results) {
        const rows = r.rows.filter((x) => !x.inLibrary && x.pick);
        if (!rows.length) continue;
        const res = await onimport(
          rows.map((x) => ({ title: x.title, path: x.path, discs: x.discs })),
          r.profileId,
          r.folder.platform,
        );
        if (!res) continue;
        added += res.added;
        failed += res.failed;
        blocked += res.blocked;
        for (const x of r.rows) if (rows.includes(x)) { x.inLibrary = true; x.pick = false; }
      }
      message = `Added ${added} ${added === 1 ? "game" : "games"} to your library.` +
        (failed ? ` ${failed} could not be added.` : "") +
        (blocked ? ` ${blocked} skipped because they are banished.` : "");
    } catch (e) {
      error = String(e);
    } finally {
      importing = false;
    }
  }
</script>

<section class="scan" aria-label="Scan ROM folders">
  <p class="lead">
    Scan finds the games in a ROM folder using only the file types its emulator
    can run. Pictures, manuals, data lists, saves and videos are left out. You
    choose what to import.
  </p>

  {#if !folders.length}
    <div class="empty">
      <strong>No ROM folders yet</strong>
      <p>Add a folder first, then come back to scan it.</p>
      <button class="secondary-button" onclick={ongetfolders}>Add ROM folders</button>
    </div>
  {:else}
    <div class="folders">
      <div class="folders-head">
        <strong>Folders to scan</strong>
        <div class="acts">
          <button
            class="secondary-button"
            disabled={!!scanning || importing || disabled || !ready.some((r) => isOn(r.folder.id))}
            onclick={() => scan(ready.filter((r) => isOn(r.folder.id)))}
            ><ScanSearch size={14} />Scan selected</button
          >
          <button
            class="primary-button"
            disabled={!!scanning || importing || disabled || !ready.length}
            onclick={() => scan(ready)}>Scan all folders</button
          >
        </div>
      </div>
      <ul>
        {#each ready as { folder, profile } (folder.id)}
          <li>
            <label
              ><input
                type="checkbox"
                checked={isOn(folder.id)}
                onchange={(e) => (chosen[folder.id] = e.currentTarget.checked)}
              />
              <span class="name"
                ><strong>{folderLabel(folder.path)}</strong
                ><small>{consoleName(folder.platform)} · {profile.name}</small></span
              ></label
            >
          </li>
        {/each}
        {#each waiting as folder (folder.id)}
          <li class="wait">
            <span class="name"
              ><strong>{folderLabel(folder.path)}</strong
              ><small>{consoleName(folder.platform)} · needs an emulator profile first</small></span
            >
          </li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if scanning}<p class="status" role="status">Scanning {scanning}…</p>{/if}
  {#if message}<p class="status" role="status">{message}</p>{/if}
  {#if error}<p class="form-error" role="alert">{error}</p>{/if}

  {#if results.length}
    <div class="results">
      <div class="bar">
        <input type="search" aria-label="Filter scanned games" placeholder="Filter games" bind:value={filter} />
        <span>{picked} selected · {fresh} new</span>
        <button class="text-button" disabled={importing || !!scanning || !fresh} onclick={() => setEvery(true)}>Select all</button>
        <button class="text-button" disabled={!picked} onclick={() => setEvery(false)}>Clear</button>
        <button class="primary-button" disabled={importing || !!scanning || !picked} onclick={() => run()}
          ><Download size={14} />Import selected ({picked})</button
        >
      </div>
      {#each results as r (r.folder.id)}
        {@const newOnes = r.rows.filter((x) => !x.inLibrary).length}
        <div class="group">
          <div class="group-head">
            <button class="fold" aria-label={r.open ? "Collapse" : "Expand"} onclick={() => (r.open = !r.open)}
              >{#if r.open}<ChevronDown size={15} />{:else}<ChevronRight size={15} />{/if}</button
            >
            <strong>{consoleName(r.folder.platform)}</strong>
            <small>{folderLabel(r.folder.path)} · {r.rows.length} games{newOnes !== r.rows.length ? ` · ${newOnes} new` : ""}</small>
            <span class="sp"></span>
            {#if r.rows.length}
              <button class="text-button" onclick={() => setAll(r, true)}>Select all</button>
              <button class="text-button" onclick={() => setAll(r, false)}>None</button>
            {/if}
          </div>
          {#if r.error}<p class="form-error">{r.error}</p>{/if}
          {#if r.open}
            <ul class="games">
              {#each r.rows.filter(match).slice(0, r.shown) as x (x.path)}
                <li class:done={x.inLibrary} title={hover(x)}>
                  <label
                    ><input type="checkbox" bind:checked={x.pick} disabled={x.inLibrary} />
                    <span class="gt">{x.title}{#if x.variant}<small> {x.variant}</small>{/if}</span>
                    <small>{x.inLibrary ? "In library" : x.discs?.length ? `${x.discs.length} discs · ${size(x.size)}` : size(x.size)}</small></label
                  >
                </li>
              {/each}
            </ul>
            {#if r.rows.filter(match).length > r.shown}
              <button class="text-button more" onclick={() => (r.shown += 400)}
                >Show {Math.min(400, r.rows.filter(match).length - r.shown)} more</button
              >
            {/if}
            {#if !r.rows.length && !r.error}<p class="hint">No games for this emulator were found here.</p>{/if}
            {#if r.truncated}<p class="hint">This folder is very large, so only part of it was read.</p>{/if}
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .lead,
  .empty p,
  .hint {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.6;
    margin: 0 0 12px;
    max-width: 66ch;
  }
  .hint {
    font-size: 11px;
    color: var(--faint);
    margin: 6px 0 0 4px;
  }
  .empty {
    padding: 20px 4px;
  }
  .empty strong {
    font-size: 14px;
    font-weight: 500;
  }
  .folders {
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 14px;
    background: var(--bg);
  }
  .folders-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 10px;
  }
  .folders-head strong,
  .group-head strong {
    font-size: 13px;
    font-weight: 500;
  }
  .acts {
    display: flex;
    gap: 8px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .folders ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 8px;
  }
  .folders li {
    padding: 9px 11px;
    border: 1px solid var(--line);
    border-radius: 8px;
  }
  .folders li.wait {
    opacity: 0.6;
  }
  label {
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
    min-width: 0;
  }
  .name {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  .name strong {
    font-size: 12px;
    font-weight: 500;
  }
  small {
    font-size: 11px;
    color: var(--faint);
  }
  .status {
    margin: 14px 0 0;
    font-size: 12px;
    color: var(--accent);
  }
  .results {
    margin-top: 16px;
  }
  .bar {
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 0;
    background: var(--sidebar);
  }
  .bar input {
    flex: 1;
    min-width: 0;
    padding: 8px 11px;
    font-size: 12px;
  }
  .bar span {
    font-size: 11px;
    color: var(--muted);
    white-space: nowrap;
  }
  .group {
    border: 1px solid var(--line);
    border-radius: 10px;
    margin-bottom: 12px;
    background: var(--bg);
  }
  .group-head {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
  }
  .fold {
    display: grid;
    place-items: center;
    background: none;
    border: 0;
    color: var(--muted);
    padding: 0;
  }
  .sp {
    flex: 1;
  }
  .games {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0 18px;
    padding: 0 14px 10px;
    border-top: 1px solid var(--line);
    padding-top: 8px;
  }
  .games li {
    padding: 5px 0;
    border-bottom: 1px solid color-mix(in srgb, var(--line) 50%, transparent);
    content-visibility: auto;
    contain-intrinsic-size: auto 30px;
  }
  .games li.done {
    opacity: 0.5;
  }
  .games label {
    justify-content: flex-start;
  }
  .gt {
    flex: 1;
    min-width: 0;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .more {
    margin: 0 0 10px 14px;
  }
  @media (max-width: 1250px) {
    .games {
      grid-template-columns: minmax(0, 1fr);
    }
    .bar {
      flex-wrap: wrap;
    }
  }
</style>
