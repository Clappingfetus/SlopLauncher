<script lang="ts">
  import { onMount } from "svelte";
  import { highlights } from "../lib/whats-new";
  let { version, onclose }: { version: string; onclose: () => void } = $props();
  let dialog = $state<HTMLDialogElement>();
  onMount(() => dialog?.showModal());
</script>

<dialog bind:this={dialog} aria-labelledby="whats-new-title" {onclose}>
  <h2 id="whats-new-title">What’s new in {version}</h2>
  <ul>
    {#each highlights as line}<li>{line}</li>{/each}
  </ul>
  <button class="primary-button" onclick={onclose}>Got it</button>
</dialog>

<style>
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
    margin: 0 0 10px;
    font-size: 17px;
  }
  ul {
    margin: 0;
    padding-left: 18px;
    font-size: 13px;
    line-height: 1.6;
  }
  button {
    display: block;
    margin: 14px 0 0 auto;
  }
</style>
