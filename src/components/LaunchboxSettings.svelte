<script lang="ts">
  import { ExternalLink, LoaderCircle } from "@lucide/svelte";
  import * as api from "../lib/backend";
  import type { ProviderStatus } from "../lib/types";

  let { onchange }: { onchange: (status: ProviderStatus) => void } = $props();
  let database = $state<api.LaunchboxStatus>({ installed: false, games: 0, updatedAt: 0 }),
    busy = $state(false),
    error = $state("");
  void api.launchboxStatus().then((s) => (database = s)).catch((e) => (error = String(e)));

  async function change(action: () => Promise<api.LaunchboxStatus>) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      database = await action();
      onchange(await api.providerStatus());
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="provider-setting">
  <div class="provider-setting-title">
    <strong>LaunchBox Games Database</strong><span
      >{database.installed ? "Downloaded" : "Not downloaded"}</span
    >
  </div>
  <p class="field-hint">
    Box art, descriptions and community scores for emulated games. It downloads
    about 110 MB once, keeps a searchable copy on this PC, and needs no account.
  </p>
  {#if database.installed}<p class="field-hint">
      {database.games.toLocaleString()} console games, downloaded {new Date(
        database.updatedAt,
      ).toLocaleDateString()}.
    </p>{/if}
  {#if busy}<p class="field-hint" role="status">
      <LoaderCircle size={13} class="spin" /> Downloading and preparing. This can take a
      few minutes.
    </p>{/if}
  {#if error}<p class="form-error" role="alert">{error}</p>{/if}
  <div class="provider-setting-actions">
    <button
      class="text-button"
      onclick={() => void api.openResource("https://gamesdb.launchbox-app.com/")}
      >Website <ExternalLink size={12} /></button
    ><button
      class="text-button"
      disabled={busy || !api.desktop}
      onclick={() => change(api.downloadLaunchbox)}
      >{database.installed ? "Update database" : "Download database"}</button
    >{#if database.installed}<button
        class="text-button"
        disabled={busy}
        onclick={() => change(api.removeLaunchbox)}>Remove</button
      >{/if}
  </div>
</div>
