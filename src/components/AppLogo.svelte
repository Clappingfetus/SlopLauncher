<script lang="ts">
  import mark from "../assets/cool-s.svg?no-inline";
  let { strokeWidth = 2.65 }: { strokeWidth?: number } = $props();
</script>

<svg class="app-logo" viewBox="0 0 64 64" fill="none" stroke-width={strokeWidth} aria-hidden="true"
  ><use href={`${mark}#cool-s`} /></svg
>

<style>
  .app-logo {
    display: block;
    width: 100%;
    height: 100%;
    overflow: visible;
  }
</style>
