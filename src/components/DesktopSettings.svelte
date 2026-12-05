<script lang="ts">
  import { onMount } from "svelte";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import type { InterfaceExtras } from "../lib/types";
  let {
    extras,
    onchange,
    onerror,
  }: {
    extras: InterfaceExtras;
    onchange: (patch: InterfaceExtras) => void;
    onerror: (message: string) => void;
  } = $props();
  const desktop = isTauri();
  let autostart = $state(false);
  onMount(() => {
    if (desktop) void invoke<boolean>("start_with_windows").then((value) => (autostart = value)).catch(() => {});
  });
  async function setAutostart(input: HTMLInputElement) {
    const enabled = input.checked;
    try {
      await invoke("set_start_with_windows", { enabled });
      autostart = enabled;
    } catch (error) {
      input.checked = autostart;
      onerror(String(error));
    }
  }
</script>

<div class="setting-row">
  <div>
    <strong>Minimize when a game starts</strong>
    <p>Get SlopLauncher out of the way after Play.</p>
  </div>
  <input type="checkbox" aria-label="Minimize when a game starts" disabled={!desktop}
    checked={!!extras.minimizeOnLaunch}
    onchange={(e) => onchange({ minimizeOnLaunch: e.currentTarget.checked })} />
</div>
<div class="setting-row">
  <div>
    <strong>Keep in the system tray</strong>
    <p>Closing the window keeps a tray icon with your recent games. Quit from its menu.</p>
  </div>
  <input type="checkbox" aria-label="Keep in the system tray" disabled={!desktop}
    checked={!!extras.tray}
    onchange={(e) => onchange({ tray: e.currentTarget.checked })} />
</div>
<div class="setting-row">
  <div>
    <strong>Start with Windows</strong>
    <p>Open SlopLauncher when you sign in.</p>
  </div>
  <input type="checkbox" aria-label="Start with Windows" disabled={!desktop}
    checked={autostart}
    onchange={(e) => void setAutostart(e.currentTarget)} />
</div>
<div class="setting-row">
  <div>
    <strong>Controller support</strong>
    <p>Browse and launch with a gamepad. Press ? for the buttons.</p>
  </div>
  <input type="checkbox" aria-label="Controller support"
    checked={extras.controller !== false}
    onchange={(e) => onchange({ controller: e.currentTarget.checked })} />
</div>
