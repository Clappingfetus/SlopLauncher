<script lang="ts">
  import { FolderPlus, FolderTree, Trash2, FolderOpen, X } from "@lucide/svelte";
  import { consoleGroups, consoleName, profileServes, type ConsoleId, type EmulatorProfile } from "../lib/emulation";
  import { detectSystem, folderLabel, looksLikeContainer, profileForFolder, type RomFolder } from "../lib/rom-folders";
  import * as api from "../lib/backend";
  let {
    folders,
    profiles,
    disabled = false,
    onchange,
    ongetemulators,
  }: {
    folders: RomFolder[];
    profiles: EmulatorProfile[];
    disabled?: boolean;
    onchange: (folders: RomFolder[]) => Promise<void>;
    ongetemulators: () => void;
  } = $props();
  interface Pending {
    path: string;
    name: string;
    platform: ConsoleId | "";
    include: boolean;
    guessed: boolean;
  }
  let pending = $state<Pending[]>([]),
    error = $state(""),
    busy = $state(false),
    note = $state("");
  const groups = consoleGroups().map((g) => ({
    ...g,
    items: g.items.filter((c) => c.id !== "other"),
  }));
  const norm = (p: string) => p.replace(/[\\/]+$/, "").toLowerCase();
  const have = (path: string) => folders.some((f) => norm(f.path) === norm(path));
  function row(path: string, name = folderLabel(path)): Pending {
    const platform = detectSystem(name) ?? "";
    return { path, name, platform, include: !!platform, guessed: !!platform };
  }
  async function addOne() {
    if (busy || disabled) return;
    error = note = "";
    try {
      const path = await api.chooseLibraryFolder();
      if (!path) return;
      if (have(path)) {
        error = "That folder is already in your list.";
        return;
      }
      const r = row(path);
      r.include = true;
      pending = [r];
    } catch (e) {
      error = String(e);
    }
  }
  async function addParent() {
    if (busy || disabled) return;
    error = note = "";
    try {
      const path = await api.chooseLibraryFolder();
      if (!path) return;
      const names = await api.listSubfolders(path);
      const join = (n: string) => path.replace(/[\\/]+$/, "") + "\\" + n;
      const own = detectSystem(folderLabel(path));
      if (!names.length || (own && !names.some((n) => detectSystem(n)))) {
        // The chosen folder is itself a system folder.
        if (have(path)) error = "That folder is already in your list.";
        else pending = [row(path)];
        return;
      }
      pending = names.filter((n) => !have(join(n))).map((n) => row(join(n), n));
      if (!pending.length) note = "Every folder in there is already in your list.";
      else if (looksLikeContainer(folderLabel(path)) || pending.some((p) => p.guessed))
        note = `Found ${pending.filter((p) => p.guessed).length} of ${pending.length} folders by name. Check the rest.`;
    } catch (e) {
      error = String(e);
    }
  }
  async function confirm() {
    const picks = pending.filter((p) => p.include && p.platform);
    if (!picks.length || busy) return;
    busy = true;
    error = "";
    try {
      const added: RomFolder[] = picks.map((p) => {
        const platform = p.platform as ConsoleId;
        return {
          id: crypto.randomUUID(),
          path: p.path,
          platform,
          profileId: profileForFolder({ platform }, profiles)?.id,
        };
      });
      await onchange([...folders, ...added]);
      pending = [];
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
  async function update(id: string, patch: Partial<RomFolder>) {
    busy = true;
    error = "";
    try {
      await onchange(
        folders.map((f) => {
          if (f.id !== id) return f;
          const next = { ...f, ...patch };
          if (patch.platform && patch.platform !== f.platform)
            next.profileId = profileForFolder({ platform: next.platform }, profiles)?.id;
          return next;
        }),
      );
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
  async function remove(id: string) {
    busy = true;
    error = "";
    try {
      await onchange(folders.filter((f) => f.id !== id));
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
  const options = (platform: ConsoleId) => profiles.filter((p) => profileServes(p, platform));
</script>

<section class="roms" aria-label="ROM folders">
  <div class="roms-head">
    <p>
      Tell SlopLauncher where your games live. Folders are matched to a system
      by name, like <em>SNES</em>, <em>Sony PlayStation</em>, <em>psx</em> or
      <em>Nintendo - Game Boy Advance</em>.
    </p>
    <div class="btns">
      <button class="secondary-button" disabled={disabled || busy || !api.desktop} onclick={addOne}
        ><FolderPlus size={14} />Add folder</button
      >
      <button class="secondary-button" disabled={disabled || busy || !api.desktop} onclick={addParent}
        ><FolderTree size={14} />Add a folder of systems</button
      >
    </div>
  </div>

  {#if pending.length}
    <div class="review" role="group" aria-label="New ROM folders">
      <div class="review-head">
        <strong>Add these folders</strong>
        {#if note}<span>{note}</span>{/if}
        <button class="icon-button" aria-label="Cancel" onclick={() => (pending = [])}><X size={14} /></button>
      </div>
      <ul>
        {#each pending as p (p.path)}
          <li>
            <input type="checkbox" aria-label={`Add ${p.name}`} bind:checked={p.include} disabled={!p.platform} />
            <div class="name"><strong>{p.name}</strong><small>{p.path}</small></div>
            <select
              aria-label={`System for ${p.name}`}
              bind:value={p.platform}
              onchange={() => (p.include = !!p.platform)}
            >
              <option value="">Choose a system…</option>
              {#each groups as g}<optgroup label={g.maker}
                  >{#each g.items as c}<option value={c.id}>{c.name}</option>{/each}</optgroup
                >{/each}
            </select>
          </li>
        {/each}
      </ul>
      <div class="review-foot">
        <span>{pending.filter((p) => p.include && p.platform).length} of {pending.length} selected</span>
        <button class="primary-button" disabled={busy || !pending.some((p) => p.include && p.platform)} onclick={confirm}
          >Add folders</button
        >
      </div>
    </div>
  {:else if note}<p class="hint">{note}</p>{/if}

  {#if folders.length}
    <ul class="saved">
      {#each folders as f (f.id)}
        {@const profile = profileForFolder(f, profiles)}
        <li>
          <FolderOpen size={16} />
          <div class="name"><strong>{folderLabel(f.path)}</strong><small>{f.path}</small></div>
          <select
            aria-label={`System for ${folderLabel(f.path)}`}
            value={f.platform}
            disabled={busy || disabled}
            onchange={(e) => update(f.id, { platform: e.currentTarget.value as ConsoleId })}
          >
            {#each groups as g}<optgroup label={g.maker}
                >{#each g.items as c}<option value={c.id}>{c.name}</option>{/each}</optgroup
              >{/each}
          </select>
          {#if profile}
            <select
              aria-label={`Emulator for ${folderLabel(f.path)}`}
              value={profile.id}
              disabled={busy || disabled}
              onchange={(e) => update(f.id, { profileId: e.currentTarget.value })}
            >
              {#each options(f.platform) as p}<option value={p.id}>{p.name}</option>{/each}
            </select>
          {:else}
            <button class="text-button warn" onclick={ongetemulators}
              >No {consoleName(f.platform)} emulator yet</button
            >
          {/if}
          <button class="icon-button" aria-label={`Remove ${folderLabel(f.path)}`} disabled={busy || disabled} onclick={() => remove(f.id)}
            ><Trash2 size={14} /></button
          >
        </li>
      {/each}
    </ul>
    <p class="hint">
      Removing a folder here never deletes files or games already in your library.
      Folders with an emulator appear in the Scan tab.
    </p>
  {:else if !pending.length}
    <div class="empty">
      <strong>No ROM folders yet</strong>
      <p>
        Pick one folder per system, or pick the folder that holds them all (like
        <em>D:\Roms</em>) and SlopLauncher will sort them out by name.
      </p>
    </div>
  {/if}
  {#if error}<p class="form-error" role="alert">{error}</p>{/if}
</section>

<style>
  .roms-head {
    display: flex;
    gap: 18px;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 14px;
  }
  .roms-head p,
  .hint,
  .empty p {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.6;
    margin: 0;
    max-width: 62ch;
  }
  .hint {
    margin-top: 12px;
    font-size: 11px;
    color: var(--faint);
  }
  .btns {
    display: flex;
    gap: 8px;
    flex: none;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--bg);
  }
  .name {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 2px;
  }
  .name strong {
    font-size: 13px;
    font-weight: 500;
  }
  .name small {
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
  .review {
    border: 1px solid var(--accent);
    border-radius: 10px;
    padding: 14px;
    margin-bottom: 16px;
    background: var(--surface);
  }
  .review-head {
    display: flex;
    gap: 12px;
    align-items: center;
    margin-bottom: 10px;
  }
  .review-head span {
    flex: 1;
    font-size: 11px;
    color: var(--muted);
  }
  .review-head strong {
    font-size: 13px;
    font-weight: 500;
  }
  .review ul {
    max-height: 340px;
    overflow: auto;
  }
  .review-foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-top: 12px;
    font-size: 11px;
    color: var(--muted);
  }
  .empty {
    padding: 26px 4px;
  }
  .empty strong {
    font-size: 14px;
    font-weight: 500;
  }
  .empty p {
    margin-top: 6px;
  }
  .warn {
    color: var(--accent);
    font-size: 12px;
    flex: none;
  }
  @media (max-width: 1250px) {
    .roms-head {
      flex-direction: column;
      align-items: flex-start;
    }
    li {
      flex-wrap: wrap;
    }
  }
</style>
