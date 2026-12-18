<script lang="ts">
  import { scanRetroArchCores, type PlayWith } from "../lib/backend";
  import { profileServes, type EmulatorProfile } from "../lib/emulation";
  import { recommendedCores } from "../lib/retroarch-cores";
  import type { EmulatedCopy } from "../lib/emulation";

  let {
    emulation,
    profiles,
    onplay,
    oncancel,
  }: {
    emulation: EmulatedCopy;
    profiles: EmulatorProfile[];
    onplay: (choice: PlayWith, remember: boolean) => void;
    oncancel: () => void;
  } = $props();

  let installed = $state.raw<Record<string, string[]>>({});
  let chosen = $state("");
  let remember = $state(false);
  let serving = $derived(profiles.filter((p) => profileServes(p, emulation.platform)));
  $effect(() => {
    for (const p of serving.filter((p) => p.kind === "retroarch"))
      scanRetroArchCores(p.executable)
        .then(({ cores }) => (installed = { ...installed, [p.executable]: cores }))
        .catch(() => {});
  });
  const fileOf = (path?: string) => path?.split(/[\\/]/).pop() ?? "";
  let choices = $derived.by(() => {
    const list: { key: string; label: string; choice: PlayWith }[] = [];
    const cores = new Set<string>();
    for (const p of serving) {
      if (p.kind !== "retroarch") {
        list.push({ key: p.id, label: p.name, choice: { profileId: p.id } });
        continue;
      }
      const own = fileOf(p.corePath);
      const have = new Set((installed[p.executable] ?? []).map((c) => c.toLowerCase()));
      const known = recommendedCores[emulation.platform] ?? [];
      const options = [
        {
          file: own,
          name: known.find((c) => c.file === own)?.name ?? own.replace(/_libretro\.dll$/i, ""),
        },
        ...known.filter((c) => c.file !== own && have.has(c.file)),
      ];
      for (const core of options) {
        if (cores.has(`${p.executable}|${core.file}`)) continue;
        cores.add(`${p.executable}|${core.file}`);
        list.push({
          key: `${p.id}|${core.file}`,
          label: `RetroArch: ${core.name}`,
          choice: { profileId: p.id, core: core.file === own ? undefined : core.file },
        });
      }
    }
    return list;
  });
  let current = $derived(
    choices.find(
      (c) => c.choice.profileId === emulation.profileId && c.choice.core === emulation.core,
    )?.key ?? "",
  );
  let picked = $derived(chosen || current || choices[0]?.key);
</script>

<form
  onsubmit={(event) => {
    event.preventDefault();
    const found = choices.find((c) => c.key === picked);
    if (found) onplay(found.choice, remember);
  }}
>
  <fieldset>
    <legend>Emulator or core</legend>
    {#each choices as option (option.key)}<label
        ><input
          type="radio"
          name="play-with"
          value={option.key}
          checked={picked === option.key}
          onchange={() => (chosen = option.key)}
        />{option.label}{option.key === current ? " (current)" : ""}</label
      >{/each}
  </fieldset>
  <label><input type="checkbox" bind:checked={remember} />Always use this for this game</label>
  <p>Save states belong to the core that made them.</p>
  <div class="actions">
    <button type="button" class="secondary-button" onclick={oncancel}>Cancel</button>
    <button type="submit" class="primary-button" disabled={!choices.length}>Play</button>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: 14px;
  }
  fieldset {
    display: grid;
    gap: 8px;
    border: 1px solid var(--line);
    border-radius: 7px;
    padding: 12px;
  }
  label {
    display: flex;
    gap: 9px;
    align-items: center;
    font-size: 13px;
  }
  input {
    width: auto;
    margin: 0;
  }
  p {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
  }
</style>
