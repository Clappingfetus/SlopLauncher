<script lang="ts">
  import { onMount } from "svelte";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { Download, LoaderCircle } from "@lucide/svelte";

  type Update = { version: string; notes: string; size: number };
  let {
    version,
    beforeinstall,
  }: { version: string; beforeinstall: () => Promise<boolean> } = $props();

  const desktop = isTauri();
  let update = $state<Update | null>(null);
  let checking = $state(false);
  let installing = $state(false);
  let message = $state("");
  let error = $state("");
  let dialog = $state<HTMLDialogElement>();

  // Background checks stay silent on failure; only a click reports problems.
  async function check(manual = false) {
    if (!desktop || checking || installing) return;
    checking = true;
    if (manual) message = "";
    try {
      update = await invoke<Update | null>("check_update");
      if (manual && !update) message = "Up to date";
      else if (manual) dialog?.showModal();
    } catch {
      if (manual) message = "Check failed";
    } finally {
      checking = false;
    }
  }

  async function install() {
    if (!update || installing) return;
    installing = true;
    error = "";
    try {
      if (!(await beforeinstall()))
        throw "Your latest changes are not saved yet. Use Retry save in Settings, then try again.";
      await invoke("install_update", { version: update.version });
    } catch (e) {
      error = String(e);
      installing = false;
    }
  }

  onMount(() => {
    const first = setTimeout(check, 8000);
    const repeat = setInterval(check, 6 * 60 * 60 * 1000);
    return () => {
      clearTimeout(first);
      clearInterval(repeat);
    };
  });
</script>

{#if update}<button class="update-button" onclick={() => dialog?.showModal()}
    ><Download size={14} />Update to v{update.version}</button
  >{/if}
<div class="sidebar-footer">
  <span class="status-dot"></span>{desktop
    ? "Local library"
    : "Browser preview"}{#if desktop}<button
      class="version"
      title="Check for updates"
      aria-label="Version {version}. Check for updates"
      disabled={checking}
      onclick={() => check(true)}
      >{checking ? "Checking…" : message || `v${version}`}</button
    >{:else}<span>v{version}</span>{/if}
</div>

{#if update}<dialog
    bind:this={dialog}
    aria-labelledby="update-title"
    oncancel={(event) => installing && event.preventDefault()}
  >
    <h2 id="update-title">SlopLauncher {update.version}</h2>
    <p>
      You have {version}. The download is {(update.size / 1048576).toFixed(1)} MB.
      SlopLauncher restarts when it finishes, and your library, artwork and
      settings stay as they are.
    </p>
    {#if update.notes}<pre>{update.notes}</pre>{/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="actions">
      {#if error}<button
          class="text-button"
          onclick={() => invoke("open_releases_page")}>Download manually</button
        >{/if}
      <button
        class="secondary-button"
        disabled={installing}
        onclick={() => dialog?.close()}>Later</button
      >
      <button class="primary-button" disabled={installing} onclick={install}
        >{#if installing}<LoaderCircle
            size={15}
            class="spin"
          />Updating…{:else}Install and restart{/if}</button
      >
    </div>
  </dialog>{/if}

<style>
  .update-button {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
    padding: 7px 12px;
    border: 1px solid var(--accent);
    border-radius: 8px;
    background: color-mix(in srgb, var(--accent) 14%, transparent);
    color: var(--text);
    font-size: 12px;
    cursor: pointer;
  }
  .version {
    margin-left: auto;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .version:hover:not(:disabled) {
    color: var(--text);
  }
  dialog {
    width: min(460px, calc(100vw - 40px));
    padding: 20px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--surface);
    color: var(--text);
  }
  dialog::backdrop {
    background: #0009;
  }
  h2 {
    margin: 0 0 8px;
    font-size: 17px;
  }
  p {
    margin: 0 0 12px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.5;
  }
  pre {
    max-height: 220px;
    margin: 0 0 12px;
    overflow: auto;
    white-space: pre-wrap;
    font: inherit;
    font-size: 12px;
    line-height: 1.5;
  }
  .error {
    color: var(--text);
    font-weight: 600;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
