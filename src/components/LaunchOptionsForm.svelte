<script lang="ts">
  import type { Copy } from "../lib/types";
  let {
    copy,
    onbrowse,
    onsave,
    oncancel,
  }: {
    copy: Copy;
    onbrowse: () => Promise<string | null>;
    onsave: (executable: string, args: string) => Promise<void>;
    oncancel: () => void;
  } = $props();
  // The parent remounts this form when the copy changes.
  // svelte-ignore state_referenced_locally
  // Saved paths may carry the Windows long-path prefix; do not show it.
  let executable = $state((copy.executable ?? "").replace(/^\\\\?\?\\(?!UNC)/, ""));
  // svelte-ignore state_referenced_locally
  let args = $state(copy.arguments ?? "");
  let error = $state("");
  let saving = $state(false);
  async function submit(event: SubmitEvent) {
    event.preventDefault();
    saving = true;
    error = "";
    try {
      await onsave(executable, args);
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<form onsubmit={submit}>
  <h2>Launch options</h2>
  <label
    >Program (.exe)
    <span>
      <input bind:value={executable} required aria-label="Program" />
      <button
        type="button"
        class="secondary-button"
        onclick={async () => (executable = (await onbrowse()) ?? executable)}>Browse</button
      >
    </span>
  </label>
  <label
    >Launch arguments
    <input bind:value={args} maxlength="2000" placeholder="-windowed -skipintro" aria-label="Launch arguments" />
  </label>
  {#if error}<p role="alert">{error}</p>{/if}
  <div>
    <button type="button" class="secondary-button" onclick={oncancel}>Cancel</button>
    <button class="primary-button" disabled={saving}>Save</button>
  </div>
</form>

<style>
  form,
  label {
    display: grid;
    gap: 6px;
  }
  form {
    gap: 14px;
  }
  label {
    font-size: 12px;
    color: var(--muted);
  }
  label span {
    display: flex;
    gap: 8px;
  }
  label span input {
    flex: 1;
    min-width: 0;
  }
  input {
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
  }
  form > div {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  p {
    color: var(--danger);
    font-size: 12px;
    margin: 0;
  }
</style>
