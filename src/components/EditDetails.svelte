<script lang="ts">
  import { untrack } from "svelte";
  import type { Game } from "../lib/types";
  import { detailDraft, type DetailDraft } from "../lib/edit-details";
  let {
    game,
    onsave,
    onartwork,
    onmatch,
    oncancel,
  }: {
    game: Game;
    onsave: (before: DetailDraft, after: DetailDraft) => void;
    onartwork: (slot: "cover" | "hero") => void;
    onmatch: () => void;
    oncancel: () => void;
  } = $props();
  // Lookups may finish while this is open; the draft keeps what was typed.
  const before = untrack(() => detailDraft(game));
  let draft = $state({ ...before });
</script>

<form
  class="edit-details"
  onsubmit={(event) => {
    event.preventDefault();
    onsave(before, draft);
  }}
>
  <label>Title<input bind:value={draft.title} maxlength="200" required /></label>
  <label>Description<textarea bind:value={draft.description} rows="6" maxlength="4000"></textarea></label>
  <div class="pair">
    <label>Developer<input bind:value={draft.developer} maxlength="200" /></label>
    <label>Publisher<input bind:value={draft.publisher} maxlength="200" /></label>
  </div>
  <div class="pair">
    <label>Release date<input type="date" bind:value={draft.released} /></label>
    <label>Genres<input bind:value={draft.genres} placeholder="Separate with commas" maxlength="400" /></label>
  </div>
  <p class="field-hint">
    What you change stays as typed. Empty a field to let lookups fill it again.
  </p>
  <div class="links">
    <button type="button" class="text-button" onclick={() => onartwork("cover")}>Change box art…</button>
    <button type="button" class="text-button" onclick={() => onartwork("hero")}>Change background…</button>
    <button type="button" class="text-button" onclick={onmatch}>Match a different game…</button>
  </div>
  <div class="dialog-footer">
    <button type="button" class="secondary-button" onclick={oncancel}>Cancel</button>
    <button type="submit" class="primary-button">Save</button>
  </div>
</form>

<style>
  .edit-details {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 10px;
  }
  .edit-details label {
    display: flex;
    flex-direction: column;
    gap: 5px;
    margin: 0;
    min-width: 0;
    font-size: 11px;
    color: var(--muted);
  }
  textarea {
    width: 100%;
    resize: vertical;
    font: inherit;
    font-size: 13px;
    line-height: 1.5;
    padding: 8px 10px;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 6px;
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
  }
</style>