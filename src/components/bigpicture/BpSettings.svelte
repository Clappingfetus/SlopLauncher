<script lang="ts">
  import { tick } from "svelte";
  import { Check, ArrowLeft, ArrowRight } from "@lucide/svelte";
  import type { BigPicturePrefs, InterfaceExtras, Settings } from "../../lib/types";
  import { themes } from "../../lib/themes";
  import { defaultTabs, moveTab, resolveTabs, retarget, renameTab, settingsTab, type BpTab, type BpTabDef } from "../../lib/bp-tabs";
  import { focusItem } from "../../lib/bp-nav";

  let {
    settings,
    rows,
    tabs,
    defs,
    onsave,
    onrename,
    onsheet,
    onextras,
    onreplay,
    onscan,
    ondesktop,
    onexit,
  }: {
    settings: Settings;
    /** Every Home row that can be shown or turned off. */
    rows: { id: string; title: string }[];
    /** The top tabs as they are now, and everything a tab could show. */
    tabs: BpTab[];
    defs: BpTabDef[];
    onsave: (tabs: BpTab[]) => void;
    onrename: (id: string, key: string) => void;
    onsheet: (sheet: { title: string; options: { label: string; on?: boolean; run: () => void }[] }) => void;
    onextras: (patch: InterfaceExtras) => void;
    onreplay: () => void;
    onscan: () => void;
    ondesktop: (view: "add" | "sources" | "settings") => void;
    onexit: () => void;
  } = $props();

  const accents = ["#bed9c5", "#9cc5ff", "#7fe0d4", "#c9b0ff", "#ff9ec4", "#ffb178", "#ff7a6b", "#f2d479"];
  let extras = $derived(settings.extras ?? {});
  let prefs = $derived(extras.bigPicture ?? {});
  let volume = $derived(extras.bigPictureMusic === false ? 0 : (extras.bigPictureVolume ?? 2));
  let hidden = $derived(prefs.hiddenRows ?? []);
  const set = (patch: BigPicturePrefs) => onextras({ bigPicture: { ...prefs, ...patch } });

  const used = $derived(new Set(tabs.map((t) => t.id)));
  async function refocus(key: string) {
    await tick();
    await new Promise((done) => setTimeout(done));
    focusItem(document.querySelector<HTMLElement>(`.settings [data-key="${CSS.escape(key)}"]`));
  }
  function shift(i: number, delta: number) {
    const next = moveTab(tabs, i, delta);
    if (next === tabs) return;
    onsave(next);
    void refocus(`tab-${i + delta}-${delta < 0 ? "left" : "right"}`);
  }
  function drop(i: number) {
    onsave(tabs.filter((_, at) => at !== i));
    void refocus(`tab-${Math.min(i, tabs.length - 2)}-left`);
  }
  function showSheet(i: number) {
    onsheet({
      title: `What ${tabs[i].label} shows`,
      options: defs
        .filter((d) => d.id === tabs[i].id || !used.has(d.id))
        .map((d) => ({ label: `${d.label} · ${d.note}`, on: d.id === tabs[i].id, run: () => (onsave(retarget(tabs, i, d)), void refocus(`tab-${i}-shows`)) })),
    });
  }
  function addSheet() {
    onsheet({
      title: "Add a tab",
      options: defs
        .filter((d) => !used.has(d.id))
        .map((d) => ({ label: `${d.label} · ${d.note}`, run: () => (onsave([...tabs, { ...d, fallback: d.label, renamed: false }]), void refocus("tab-add")) })),
    });
  }
  const restoreTabs = () => (onsave(resolveTabs(defaultTabs, defs)), void refocus("tab-restore"));
  let spare = $derived(defs.some((d) => !used.has(d.id)));

  type Choice = { key: string; label: string; on: boolean; run: () => void };
  type Line = { id: string; label: string; note?: string; choices: Choice[] };
  function pick<T>(id: string, current: T, options: [string, NoInfer<T>][], apply: (value: T) => void): Choice[] {
    return options.map(([label, value]) => ({
      key: `${id}-${value}`,
      label,
      on: current === value,
      run: () => apply(value),
    }));
  }
  const toggle = (id: string, on: boolean, apply: (value: boolean) => void) =>
    pick(id, on, [["On", true], ["Off", false]], apply);

  let groups = $derived<[string, Line[]][]>([
    [
      "Layout",
      [
        { id: "scale", label: "Text and menu size", choices: pick("scale", prefs.scale ?? 1, [["Small", 0.85], ["Normal", 1], ["Large", 1.15], ["Extra large", 1.3]], (scale) => set({ scale })) },
        { id: "cards", label: "Cover size", choices: pick("cards", prefs.cards ?? "medium", [["Small", "small"], ["Medium", "medium"], ["Large", "large"]], (cards) => set({ cards })) },
        { id: "shape", label: "Cover shape", choices: pick("shape", prefs.shape ?? "poster", [["Poster", "poster"], ["Square", "square"], ["Wide", "wide"]], (shape) => set({ shape })) },
        { id: "titles", label: "Game names", choices: pick("titles", prefs.titles ?? "focus", [["When selected", "focus"], ["Always", "always"]], (titles) => set({ titles })) },
        { id: "backdrop", label: "Background artwork", choices: pick("backdrop", prefs.backdrop ?? "normal", [["Off", "off"], ["Subtle", "normal"], ["Vivid", "vivid"]], (backdrop) => set({ backdrop })) },
        { id: "clock", label: "Clock", choices: pick("clock", prefs.clock ?? "auto", [["Windows format", "auto"], ["24 hour", "24"], ["Hidden", "off"]], (clock) => set({ clock })) },
        { id: "buttons", label: "Button labels", choices: pick("buttons", prefs.buttons ?? "xbox", [["Xbox", "xbox"], ["PlayStation", "playstation"], ["Keyboard", "keyboard"]], (buttons) => set({ buttons })) },
        { id: "hints", label: "Button hints", choices: toggle("hints", prefs.hints !== false, (hints) => set({ hints })) },
      ],
    ],
    [
      "Color",
      [
        {
          id: "theme",
          label: "Big picture theme",
          note: "The desktop view keeps its own theme",
          choices: [
            { key: "theme-same", label: "Same as desktop", on: !prefs.theme, run: () => set({ theme: undefined }) },
            ...themes.map((t) => ({ key: `theme-${t.id}`, label: t.name, on: prefs.theme === t.id, run: () => set({ theme: t.id }) })),
          ],
        },
      ],
    ],
    [
      "Sound and motion",
      [
        { id: "volume", label: "Menu music", choices: pick("volume", volume, [["Off", 0], ["Low", 1], ["Medium", 2], ["High", 3]], (step) => onextras({ bigPictureVolume: step || 2, bigPictureMusic: step > 0 })) },
        { id: "sounds", label: "Menu sounds", choices: toggle("sounds", prefs.sounds !== false, (sounds) => set({ sounds })) },
        { id: "motion", label: "Animations", note: "Also the cover shine in the desktop view", choices: toggle("motion", extras.animations !== false, (animations) => onextras({ animations })) },
        {
          id: "opening",
          label: "Opening animation",
          choices: [...toggle("opening", prefs.opening !== false, (opening) => set({ opening })), { key: "replay", label: "Play it now", on: false, run: onreplay }],
        },
      ],
    ],
    [
      "Home and startup",
      [
        {
          id: "rows",
          label: "Home rows",
          choices: rows.map((row) => ({
            key: `row-${row.id}`,
            label: row.title,
            on: !hidden.includes(row.id),
            run: () => set({ hiddenRows: hidden.includes(row.id) ? hidden.filter((id) => id !== row.id) : [...hidden, row.id] }),
          })),
        },
        { id: "start", label: "Opens on", choices: pick("start", tabs.some((t) => t.id === prefs.start) ? prefs.start! : tabs[0].id, tabs.map((t) => [t.label, t.id] as [string, string]), (start) => set({ start })) },
        { id: "boot", label: "Start the app in big picture", choices: toggle("boot", !!prefs.onLaunch, (onLaunch) => set({ onLaunch })) },
      ],
    ],
  ]);
</script>

<div class="settings">
  {#each groups as [title, lines] (title)}
    <h2>{title}</h2>
    {#if title === "Layout"}
      <p class="hint">The tabs along the top. Settings always stays so you can come back here.</p>
      {#each tabs as tab, i (tab.id)}
        <div class="setting" data-row data-center>
          <span class="label">{tab.label}<small>{tab.renamed ? `${tab.fallback} · ` : ""}{tab.note}</small></span>
          <div class="options">
            <button data-item data-key={`tab-${i}-left`} aria-label={`Move ${tab.label} left`} onclick={() => shift(i, -1)}><ArrowLeft size="1em" />Left</button>
            <button data-item data-key={`tab-${i}-right`} aria-label={`Move ${tab.label} right`} onclick={() => shift(i, 1)}>Right<ArrowRight size="1em" /></button>
            <button data-item data-key={`tab-${i}-rename`} onclick={() => onrename(tab.id, `tab-${i}-rename`)}>Rename…</button>
            {#if tab.renamed}<button data-item data-key={`tab-${i}-reset`} onclick={() => (onsave(renameTab(tabs, tab.id, "")), void refocus(`tab-${i}-rename`))}>Reset name</button>{/if}
            <button data-item data-key={`tab-${i}-shows`} onclick={() => showSheet(i)}>Shows…</button>
            {#if tab.id !== settingsTab}<button data-item data-key={`tab-${i}-remove`} onclick={() => drop(i)}>Remove</button>{/if}
          </div>
        </div>
      {/each}
      <div class="setting" data-row data-center>
        <span class="label">Tabs</span>
        <div class="options">
          {#if spare}<button data-item data-key="tab-add" onclick={addSheet}>Add a tab…</button>{/if}
          <button data-item data-key="tab-restore" onclick={restoreTabs}>Restore default tabs</button>
        </div>
      </div>
    {/if}
    {#each lines as line (line.id)}
      <div class="setting" data-row data-center>
        <span class="label">{line.label}{#if line.note}<small>{line.note}</small>{/if}</span>
        <div class="options">
          {#each line.choices as choice (choice.key)}
            <button data-item data-key={choice.key} class:on={choice.on} aria-pressed={choice.on} onclick={choice.run}>
              {#if line.id === "rows" && choice.on}<Check size="1em" />{/if}{choice.label}
            </button>
          {/each}
        </div>
      </div>
    {/each}
  {/each}

  <div class="setting" data-row data-center>
    <span class="label">Accent color</span>
    <div class="options">
      <button data-item data-key="accent-none" class:on={!extras.accent} onclick={() => onextras({ accent: undefined })}>Theme's own</button>
      {#each accents as accent}
        <button class="color" data-item data-key={`accent-${accent}`} aria-label={`Accent ${accent}`} class:on={extras.accent === accent} style:background={accent} onclick={() => onextras({ accent })}>
          {#if extras.accent === accent}<Check size="1.2em" />{/if}
        </button>
      {/each}
    </div>
  </div>

  <h2>Library and app</h2>
  <div class="setting" data-row data-center>
    <span class="label">Games<small>Items ending in … open in the desktop view</small></span>
    <div class="options">
      <button data-item data-key="rescan" onclick={onscan}>Scan for games</button>
      <button data-item data-key="add" onclick={() => ondesktop("add")}>Add a game…</button>
      <button data-item data-key="sources" onclick={() => ondesktop("sources")}>Manage sources…</button>
      <button data-item data-key="all-settings" onclick={() => ondesktop("settings")}>All settings…</button>
    </div>
  </div>
  <div class="setting" data-row data-center>
    <span class="label">Big picture</span>
    <div class="options">
      <button data-item data-key="reset" onclick={() => onextras({ bigPicture: {}, bigPictureVolume: 2, bigPictureMusic: true, animations: true })}>Reset these settings</button>
      <button data-item data-key="exit" onclick={onexit}>Exit big picture</button>
    </div>
  </div>
</div>
