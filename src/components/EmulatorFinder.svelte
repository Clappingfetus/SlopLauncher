<script lang="ts">
  import { ExternalLink, Check } from "@lucide/svelte";
  import { emulatorCatalog } from "../lib/emulator-catalog";
  import type { EmulatorProfile } from "../lib/emulation";
  import * as api from "../lib/backend";
  let {
    profiles,
    onsetup,
  }: { profiles: EmulatorProfile[]; onsetup: () => void } = $props();
  const catalog = emulatorCatalog();
  let query = $state(""),
    error = $state("");
  const rows = $derived(
    catalog.filter((e) => {
      const q = query.trim().toLowerCase();
      return (
        !q ||
        e.name.toLowerCase().includes(q) ||
        e.consoles.some((c) => c.toLowerCase().includes(q))
      );
    }),
  );
  const ready = (id: string) => profiles.some((p) => p.kind === id);
  async function open(id: string) {
    error = "";
    try {
      await api.openEmulatorSite(id);
    } catch (e) {
      error = String(e);
    }
  }
</script>

<section class="finder" aria-label="Find emulators">
  <div class="finder-head">
    <p>
      Official download pages for the emulators SlopLauncher can launch. Download
      and unpack one, then add a profile that points at its program.
    </p>
    <input
      type="search"
      aria-label="Search emulators or systems"
      placeholder="Search by emulator or system"
      bind:value={query}
    />
  </div>
  <ul>
    {#each rows as e (e.id)}
      <li>
        <div class="who">
          <strong>{e.name}</strong>
          <span class="note">{e.note}</span>
          <span class="chips"
            >{#if e.consoles.length > 4}<i>{e.consoles.length} systems</i
              >{:else}{#each e.consoles as c}<i>{c}</i>{/each}{/if}</span
          >
        </div>
        <div class="acts">
          {#if ready(e.id)}<span class="done"><Check size={13} />Profile ready</span
            >{:else}<button class="text-button" onclick={onsetup}>Set up profile</button
            >{/if}
          {#if e.hasSite}<button class="secondary-button" onclick={() => open(e.id)}
              ><ExternalLink size={13} />Official site</button
            >{/if}
        </div>
      </li>
    {:else}
      <li class="none">No emulator matches that. Use a custom emulator for anything else.</li>
    {/each}
  </ul>
  {#if error}<p class="form-error" role="alert">{error}</p>{/if}
  <p class="foot">
    Only each project's own site is linked. Download emulators and game
    backups only from sources you trust, and only dump games you own.
  </p>
</section>

<style>
  .finder-head {
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
  }
  .finder-head p,
  .foot {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.6;
    margin: 0;
    max-width: 62ch;
  }
  .foot {
    margin-top: 14px;
    font-size: 11px;
    color: var(--faint);
  }
  input[type="search"] {
    width: 240px;
    flex: none;
    padding: 8px 11px;
    font-size: 12px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 12px 14px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--bg);
  }
  li.none {
    grid-column: 1 / -1;
    justify-content: center;
    color: var(--faint);
    font-size: 12px;
  }
  .who {
    display: grid;
    gap: 4px;
    min-width: 0;
  }
  strong {
    font-size: 13px;
    font-weight: 500;
  }
  .note {
    font-size: 11px;
    color: var(--muted);
    line-height: 1.5;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .chips i {
    font-style: normal;
    font-size: 10px;
    padding: 2px 7px;
    border: 1px solid var(--line);
    border-radius: 999px;
    color: var(--faint);
  }
  .acts {
    display: grid;
    gap: 6px;
    justify-items: end;
    flex: none;
  }
  .done {
    display: inline-flex;
    gap: 5px;
    align-items: center;
    font-size: 11px;
    color: var(--accent);
  }
  @media (max-width: 1250px) {
    ul {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
