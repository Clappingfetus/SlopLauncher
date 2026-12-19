<script lang="ts">
  import { platformViews, type PlatformView } from "../lib/platform-view";
  let { value, onchange }: { value: PlatformView; onchange: (view: PlatformView) => void } =
    $props();
</script>

<div class="segmented platform-switch" role="group" aria-label="PC or emulated games">
  {#each platformViews as [id, label]}<button
      class:chosen={value === id}
      aria-pressed={value === id}
      title={id === "both" ? "Show PC and emulated games" : `${label} games only`}
      onclick={() => onchange(id)}>{label}</button
    >{/each}
</div>
