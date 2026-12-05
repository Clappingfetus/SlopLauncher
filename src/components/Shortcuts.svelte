<script lang="ts">
  import { onMount } from "svelte";
  let { onclose }: { onclose: () => void } = $props();
  let dialog = $state<HTMLDialogElement>();
  onMount(() => dialog?.showModal());
  const groups: [string, [string, string][]][] = [
    ["Anywhere", [
      ["Ctrl K", "Quick launcher"],
      ["/", "Search the library"],
      ["F11", "Big picture mode"],
      ["Alt ← / →", "Back and forward (also mouse side buttons)"],
      ["Esc", "Close or go back"],
      ["?", "This list"],
    ]],
    ["Covers", [
      ["Arrows", "Move between games"],
      ["Enter", "Open the game"],
      ["Right-click", "Game actions"],
      ["Ctrl + scroll", "Resize covers"],
      ["Ctrl / Shift click", "Select several"],
    ]],
    ["Controller", [
      ["D-pad / stick", "Move"],
      ["A / B", "Open / back"],
      ["X", "Play or install"],
      ["Y", "Quick launcher"],
      ["LB / RB", "Switch page"],
    ]],
  ];
</script>

<dialog
  bind:this={dialog}
  aria-labelledby="shortcuts-title"
  {onclose}
  onclick={(event) => event.target === dialog && onclose()}
>
  <h2 id="shortcuts-title">Shortcuts</h2>
  {#each groups as [name, rows]}
    <h3>{name}</h3>
    <dl>
      {#each rows as [keys, what]}<dt><kbd>{keys}</kbd></dt><dd>{what}</dd>{/each}
    </dl>
  {/each}
  <button class="secondary-button" onclick={onclose}>Close</button>
</dialog>

<style>
  dialog {
    width: min(440px, calc(100vw - 40px));
    max-height: calc(100vh - 40px);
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
    margin: 0 0 6px;
    font-size: 17px;
  }
  h3 {
    margin: 12px 0 6px;
    font-size: 11px;
    text-transform: uppercase;
    color: var(--muted);
  }
  dl {
    display: grid;
    grid-template-columns: 130px 1fr;
    gap: 5px 12px;
    margin: 0;
    font-size: 12px;
  }
  dd {
    margin: 0;
  }
  button {
    display: block;
    margin: 14px 0 0 auto;
  }
</style>
