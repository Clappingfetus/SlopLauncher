<script lang="ts">
  import { Star } from "@lucide/svelte";
  let { value, onchange }: { value?: number; onchange: (value: number | undefined) => void } = $props();
</script>

<span class="stars" role="group" aria-label="Your rating">
  {#each [1, 2, 3, 4, 5] as star}
    <button
      type="button"
      aria-label={`Rate ${star} of 5`}
      aria-pressed={value === star}
      title={value === star ? "Clear your rating" : `${star} of 5`}
      onclick={() => onchange(value === star ? undefined : star)}
      ><Star size={16} fill={star <= (value ?? 0) ? "currentColor" : "none"} /></button
    >
  {/each}
</span>

<style>
  .stars {
    display: inline-flex;
    gap: 2px;
  }
  button {
    padding: 2px;
    color: var(--faint);
  }
  .stars:hover button,
  button:has(:global(svg[fill="currentColor"])) {
    color: var(--accent);
  }
</style>
