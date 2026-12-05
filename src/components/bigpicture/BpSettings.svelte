<script lang="ts">
  import { Check } from "@lucide/svelte";
  import type { BigPicturePrefs, InterfaceExtras, Settings } from "../../lib/types";
  import { themes, type ThemeId } from "../../lib/themes";

  let {
    settings,
    rows,
    onextras,
    ontheme,
    onreplay,
    onscan,
    ondesktop,
    onexit,
  }: {
    settings: Settings;
    /** Every Home row that can be shown or turned off. */
    rows: { id: string; title: string }[];
    onextras: (patch: InterfaceExtras) => void;
    ontheme: (id: ThemeId) => void;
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
      "Look",
      [
        { id: "scale", label: "Text and menu size", choices: pick("scale", prefs.scale ?? 1, [["Small", 0.85], ["Normal", 1], ["Large", 1.15], ["Extra large", 1.3]], (scale) => set({ scale })) },
        { id: "cards", label: "Cover size", choices: pick("cards", prefs.cards ?? "medium", [["Small", "small"], ["Medium", "medium"], ["Large", "large"]], (cards) => set({ cards })) },
        { id: "backdrop", label: "Background artwork", choices: pick("backdrop", prefs.backdrop ?? "normal", [["Off", "off"], ["Subtle", "normal"], ["Vivid", "vivid"]], (backdrop) => set({ backdrop })) },
        { id: "clock", label: "Clock", choices: pick("clock", prefs.clock ?? "auto", [["Windows format", "auto"], ["24 hour", "24"], ["Hidden", "off"]], (clock) => set({ clock })) },
        { id: "buttons", label: "Button labels", choices: pick("buttons", prefs.buttons ?? "xbox", [["Xbox", "xbox"], ["PlayStation", "playstation"], ["Keyboard", "keyboard"]], (buttons) => set({ buttons })) },
        { id: "hints", label: "Button hints", choices: toggle("hints", prefs.hints !== false, (hints) => set({ hints })) },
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
        { id: "start", label: "Opens on", choices: pick("start", prefs.start ?? "home", [["Home", "home"], ["Library", "library"]], (start) => set({ start })) },
        { id: "boot", label: "Start the app in big picture", choices: toggle("boot", !!prefs.onLaunch, (onLaunch) => set({ onLaunch })) },
      ],
    ],
    [
      "Color (shared with the desktop view)",
      [
        { id: "theme", label: "Theme", choices: themes.map((t) => ({ key: `theme-${t.id}`, label: t.name, on: settings.theme === t.id, run: () => ontheme(t.id) })) },
      ],
    ],
  ]);
</script>

<div class="settings">
  {#each groups as [title, lines] (title)}
    <h2>{title}</h2>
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
      <button data-item data-key="sources" onclick={() => ondesktop("sources")}>Sources and accounts…</button>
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
