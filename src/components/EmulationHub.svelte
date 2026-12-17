<script lang="ts">
  import EmulatorSettings from "./EmulatorSettings.svelte";
  import EmulatorFinder from "./EmulatorFinder.svelte";
  import RetroArchSetup from "./RetroArchSetup.svelte";
  import RomFolders from "./RomFolders.svelte";
  import RomScan from "./RomScan.svelte";
  import type { Game } from "../lib/types";
  import type { EmulatorProfile } from "../lib/emulation";
  import type { RomFolder } from "../lib/rom-folders";
  let {
    profiles,
    games,
    folders,
    disabled = false,
    onprofiles,
    onfolders,
    prepare,
    onimport,
  }: {
    profiles: EmulatorProfile[];
    games: Game[];
    folders: RomFolder[];
    disabled?: boolean;
    onprofiles: (profiles: EmulatorProfile[]) => Promise<void>;
    onfolders: (folders: RomFolder[]) => Promise<void>;
    prepare: () => Promise<void>;
    onimport: (
      picks: { title: string; path: string }[],
      profileId: string,
      platform: RomFolder["platform"],
    ) => Promise<{ added: number; failed: number; blocked: number } | undefined>;
  } = $props();
  type Tab = "emulators" | "get" | "retroarch" | "folders" | "scan";
  let tab = $state<Tab>("emulators");
  const hasRetroArch = $derived(profiles.some((p) => p.kind === "retroarch"));
  $effect(() => {
    if (tab === "retroarch" && !hasRetroArch) tab = "emulators";
  });
  const tabs = $derived([
    ["emulators", "Emulators", profiles.length],
    ["get", "Get emulators", 0],
    ...(hasRetroArch ? [["retroarch", "RetroArch", 0]] : []),
    ["folders", "ROM folders", folders.length],
    ["scan", "Scan", 0],
  ] as [Tab, string, number][]);
</script>

<div class="hub">
  <div class="tabs" role="tablist" aria-label="Emulation sections">
    {#each tabs as [id, label, n]}
      <button
        role="tab"
        aria-selected={tab === id}
        class:active={tab === id}
        onclick={() => (tab = id)}>{label}{#if n}<i>{n}</i>{/if}</button
      >
    {/each}
  </div>
  <div hidden={tab !== "emulators"}>
    <EmulatorSettings {disabled} {profiles} {games} onchange={onprofiles} />
  </div>
  <div hidden={tab !== "get"}>
    <EmulatorFinder {profiles} onsetup={() => (tab = "emulators")} />
  </div>
  {#if hasRetroArch}<div hidden={tab !== "retroarch"}>
    <RetroArchSetup {profiles} folders={folders} {games} {disabled} onprofiles={onprofiles} />
  </div>{/if}
  <div hidden={tab !== "folders"}>
    <RomFolders
      {folders}
      {profiles}
      {disabled}
      onchange={onfolders}
      ongetemulators={() => (tab = "get")}
    />
  </div>
  <div hidden={tab !== "scan"}>
    <RomScan
      {folders}
      {profiles}
      {disabled}
      {prepare}
      {onimport}
      ongetfolders={() => (tab = "folders")}
    />
  </div>
</div>

<style>
  .tabs {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--line);
    margin-bottom: 18px;
  }
  .tabs button {
    display: inline-flex;
    gap: 7px;
    align-items: center;
    padding: 9px 14px;
    font-size: 13px;
    color: var(--muted);
    background: none;
    border: 0;
    border-bottom: 2px solid transparent;
    margin-bottom: -1px;
  }
  .tabs button:hover {
    color: var(--text);
  }
  .tabs button.active {
    color: var(--text);
    border-bottom-color: var(--accent);
  }
  .tabs i {
    font-style: normal;
    font-size: 10px;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--surface);
    color: var(--muted);
  }
</style>
