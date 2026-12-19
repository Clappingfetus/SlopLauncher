<script lang="ts">
  import { tick } from "svelte";
  // A second click is needed before anything saved is thrown away.
  let {
    label,
    warning,
    confirm = "Yes, disconnect",
    disabled = false,
    onconfirm,
  }: {
    label: string;
    warning: string;
    confirm?: string;
    disabled?: boolean;
    onconfirm: () => void;
  } = $props();
  let asking = $state(false);
  let first = $state<HTMLButtonElement>();
  let keep = $state<HTMLButtonElement>();
  async function ask() {
    asking = true;
    await tick();
    // The safe answer takes focus, so a repeated Enter cannot confirm.
    keep?.focus();
  }
  async function cancel() {
    asking = false;
    await tick();
    first?.focus();
  }
</script>

{#if asking}<!-- svelte-ignore a11y_no_noninteractive_element_interactions --><span
    class="confirm-ask"
    role="group"
    aria-label={label}
    onkeydown={(event) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      event.stopPropagation();
      void cancel();
    }}
    ><span class="field-hint">{warning}</span><button
      type="button"
      class="text-button"
      bind:this={keep}
      onclick={cancel}>Cancel</button
    ><button
      type="button"
      class="text-button confirm-yes"
      {disabled}
      onclick={() => {
        asking = false;
        onconfirm();
      }}>{confirm}</button
    ></span
  >{:else}<button
    type="button"
    class="text-button"
    bind:this={first}
    {disabled}
    onclick={ask}>{label}</button
  >{/if}

<style>
  .confirm-ask {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
  }
  .confirm-yes {
    color: var(--danger);
  }
</style>
