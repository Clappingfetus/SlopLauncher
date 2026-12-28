<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { X, Check, Delete, Space } from "@lucide/svelte";
  import { sourceNames, type Game, type GameCollection, type InterfaceExtras, type Settings } from "../../lib/types";
  import type { PadAction } from "../../lib/gamepad";
  import { preferredCopy, sortGames, sortOptions } from "../../lib/library";
  import { quickMatches } from "../../lib/quick";
  import { playMinutes, playTimeLabel } from "../../lib/play-time";
  import type { ThemeId } from "../../lib/themes";
  import { playStates } from "../../lib/play-state";
  import { focusItem, moveWithin } from "../../lib/bp-nav";
  import { createAmbience } from "../../lib/ambient";
  import { resolveTabs, tabDefs, toPrefs, renameTab, type BpTab } from "../../lib/bp-tabs";
  import { currentResult } from "../../lib/enrichment";
  import type { NewsItem } from "../../lib/news-article";
  import NewsReader from "../NewsReader.svelte";
  import AppLogo from "../AppLogo.svelte";
  import Cover from "../Cover.svelte";
  import StatsPage from "../StatsPage.svelte";
  import BpCard from "./BpCard.svelte";
  import BpDetails from "./BpDetails.svelte";
  import BpSettings from "./BpSettings.svelte";
  import Opening from "./Opening.svelte";
  import "./big-picture.css";

  type Sheet = { title: string; options: { label: string; on?: boolean; run: () => void; keep?: boolean }[] };

  let {
    shelves,
    games,
    collections,
    detail,
    members,
    queue,
    settings,
    revision,
    achievementRevision,
    message,
    busy,
    demo,
    actions,
  }: {
    shelves: { id: string; title: string; games: Game[] }[];
    games: Game[];
    collections: GameCollection[];
    /** The game whose page is open, as the app presents it. */
    detail: Game | undefined;
    members: (id: string) => Game[];
    queue: string[];
    settings: Settings;
    revision: number;
    achievementRevision: number;
    message: string;
    busy: boolean;
    demo: boolean;
    actions: {
      open: (id: string | null) => void;
      play: (game: Game) => void;
      favorite: (game: Game) => void;
      hide: (game: Game) => void;
      queue: (game: Game) => void;
      rate: (id: string, value: number | undefined) => void;
      status: (id: string, status: Game["status"]) => void;
      collect: (collectionId: string, game: Game, add: boolean) => void;
      link: (url: string) => void;
      scan: () => void;
      extras: (patch: InterfaceExtras) => void;
      theme: (id: ThemeId) => void;
      desktop: (view: "details" | "library" | "sources" | "settings" | "add", game?: Game) => void;
      exit: () => void;
    };
  } = $props();

  const letters = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"];

  let extras = $derived(settings.extras ?? {});
  let volume = $derived(extras.bigPictureMusic === false ? 0 : (extras.bigPictureVolume ?? 2));
  let calm = $derived(extras.animations === false);
  let prefs = $derived(extras.bigPicture ?? {});

  let intro = $state(untrack(() => !calm && prefs.opening !== false));
  let root = $state<HTMLDivElement>();
  let screenNode = $state<HTMLDivElement>();
  let tab = $state<string>(
    untrack(() => {
      const list = resolveTabs(prefs.tabs, tabDefs(games, collections));
      return list.find((t) => t.id === prefs.start)?.id ?? list[0].id;
    }),
  );
  let naming = $state<{ id: string; text: string; back?: string }>();
  let direction = $state(1);
  let spotlightId = $state("");
  let detailOpen = $state(false);
  let sheet = $state<Sheet>();
  let shot = $state<number>();
  let article = $state<{ gameId: string; item: NewsItem }>();
  let starting = $state<Game>();
  let startTimer: ReturnType<typeof setTimeout>;
  let clock = $state(new Date());
  let query = $state("");
  let libraryFilter = $state("all");
  let librarySort = $state("title");
  let limit = $state(48);
  let width = $state(innerWidth);
  let away = $state(false);
  const returnKeys = new Map<string, string>();

  let defs = $derived(tabDefs(games, collections));
  let tabList = $derived(resolveTabs(prefs.tabs, defs));
  let current = $derived(defs.find((d) => d.id === tab));
  /** A tab that lists games shows the library grid with its own fixed filter. */
  let view = $derived(current?.view === "filter" ? "library" : (current?.view ?? "home"));
  let fixedFilter = $derived(current?.view === "filter" ? current.filter : undefined);
  let activeFilter = $derived(fixedFilter ?? libraryFilter);
  let byId = $derived(new Map(games.map((g) => [g.id, g])));
  let visible = $derived(settings.showHiddenGames ? games : games.filter((g) => !g.hidden));
  let homeRows = $derived(shelves.filter((s) => s.games.length && !prefs.hiddenRows?.includes(s.id)));
  let spotlight = $derived(byId.get(spotlightId) ?? homeRows[0]?.games[0] ?? visible[0]);
  let art = $derived(detailOpen ? detail : spotlight);
  let columns = $derived(Math.max(3, Math.floor((width * 0.94) / (Math.max(150, width * 0.12) * ({ small: 0.78, medium: 1, large: 1.3 }[prefs.cards ?? "medium"])))));
  let filters = $derived([
    ["all", "All games"],
    ["installed", "Installed"],
    ["favorites", "Favorites"],
    ["unplayed", "Not started"],
    ["hidden", "Hidden"],
    ...[...new Set(games.flatMap((g) => g.copies.map((c) => c.source)))].map((s) => [`source:${s}`, sourceNames[s] ?? s]),
    ...collections.map((c) => [`collection:${c.id}`, c.name]),
  ] as [string, string][]);
  let library = $derived.by(() => {
    if (view !== "library") return [];
    const libraryFilter = activeFilter;
    const collection = libraryFilter.startsWith("collection:")
      ? new Set(collections.find((c) => `collection:${c.id}` === libraryFilter)?.gameIds)
      : undefined;
    const keep = (g: Game) => {
      if (libraryFilter === "hidden") return !!g.hidden;
      if (g.hidden && !settings.showHiddenGames) return false;
      if (collection) return members(g.id).some((m) => collection.has(m.id)) || collection.has(g.id);
      if (libraryFilter === "installed") return !!preferredCopy(g)?.installed;
      if (libraryFilter === "favorites") return g.favorite;
      if (libraryFilter === "unplayed") return g.status === "unplayed";
      if (libraryFilter.startsWith("source:")) return g.copies.some((c) => `source:${c.source}` === libraryFilter);
      return true;
    };
    return sortGames(games.filter(keep), librarySort);
  });
  let results = $derived(view === "search" && query ? quickMatches(visible, query, 40) : []);
  const chunk = <T,>(list: T[], size: number) =>
    Array.from({ length: Math.ceil(list.length / size) }, (_, i) => list.slice(i * size, i * size + size));
  let hints = $derived(
    article
      ? [["▲ ▼", "Scroll"], ["A", "Select"], ["B", "Close"]]
      : shot !== undefined
      ? [["◀ ▶", "Screenshot"], ["B", "Close"]]
      : sheet
        ? [["A", "Choose"], ["B", "Close"]]
        : detailOpen
          ? [["A", "Select"], ["X", "Play"], ["Y", "Options"], ["B", "Back"], ["LB RB", "Previous / next game"]]
          : [["A", "Open"], ["X", "Play"], ["Y", "Options"], ["B", "Back"], ["LB RB", "Switch tab"], ["LT RT", "Jump"], ["Start", "Settings"]],
  );

  let ambience: ReturnType<typeof createAmbience>;
  const cue = (kind: "move" | "select" | "back") => prefs.sounds !== false && ambience?.cue(kind);
  const glyphs = {
    xbox: {},
    playstation: { A: "✕", B: "○", X: "□", Y: "△", "LB RB": "L1 R1", "LT RT": "L2 R2", Start: "Options", LB: "L1", RB: "R1" },
    keyboard: { A: "Enter", B: "Esc", X: "P", Y: "O", "LB RB": "Q E", "LT RT": "PgUp PgDn", Start: "M", LB: "Q", RB: "E", "◀ ▶": "◀ ▶" },
  } as Record<string, Record<string, string>>;
  let glyph = $derived((button: string) => glyphs[prefs.buttons ?? "xbox"]?.[button] ?? button);

  async function settle(key?: string) {
    await tick();
    const scope = (root?.querySelector("[data-layer]") as HTMLElement | null) ?? screenNode;
    if (!scope) return;
    const wanted = key ? scope.querySelector<HTMLElement>(`[data-key="${CSS.escape(key)}"]`) : null;
    focusItem(wanted ?? scope.querySelector<HTMLElement>("[data-autofocus]") ?? scope.querySelector<HTMLElement>("[data-item]"));
  }
  const focusedKey = () => (document.activeElement as HTMLElement | null)?.dataset.key;
  const focusedGame = () => byId.get(focusedKey() ?? "");

  function go(next: string) {
    if (next === tab && !detailOpen) return;
    if (!detailOpen && focusedKey()) returnKeys.set(tab, focusedKey()!);
    closeDetail(false);
    direction = tabList.findIndex((t) => t.id === next) >= tabList.findIndex((t) => t.id === tab) ? 1 : -1;
    tab = next;
    sheet = undefined;
    cue("select");
    void settle(returnKeys.get(next));
  }
  function openDetail(game: Game) {
    if (!detailOpen && focusedKey()) returnKeys.set(tab, focusedKey()!);
    spotlightId = game.id;
    actions.open(game.id);
    detailOpen = true;
    cue("select");
    void settle("play");
  }
  function closeDetail(restore = true) {
    if (!detailOpen) return;
    detailOpen = false;
    shot = undefined;
    article = undefined;
    actions.open(null);
    if (restore) void settle(returnKeys.get(tab));
  }
  function play(game: Game) {
    cue("select");
    if (preferredCopy(game)?.installed && !demo && !busy) {
      starting = game;
      clearTimeout(startTimer);
      startTimer = setTimeout(() => (starting = undefined), 7000);
    }
    actions.play(game);
  }
  /** Next or previous game from the list the page was opened from. */
  function stepDetail(delta: number) {
    const list = view === "library" ? library : view === "search" ? results : (homeRows.find((r) => r.games.some((g) => g.id === detail?.id))?.games ?? []);
    const at = list.findIndex((g) => g.id === detail?.id);
    const next = at < 0 ? undefined : list[at + delta];
    if (!next) return;
    returnKeys.set(tab, next.id);
    spotlightId = next.id;
    actions.open(next.id);
    cue("move");
    void settle("play");
  }

  function startNaming(id: string, back: string) {
    naming = { id, text: tabList.find((t) => t.id === id)?.renamed ? tabList.find((t) => t.id === id)!.label : "", back };
    cue("select");
    void settle("name-A");
  }
  function typeName(char: string) {
    if (!naming || naming.text.length >= 18) return;
    const first = !naming.text || naming.text.endsWith(" ");
    naming.text += first ? char.toUpperCase() : char;
  }
  function finishNaming(save: boolean) {
    const done = naming;
    naming = undefined;
    if (done && save) saveTabs(renameTab(tabList, done.id, done.text));
    cue(save ? "select" : "back");
    void settle(done?.back);
  }
  const saveTabs = (next: BpTab[]) => actions.extras({ bigPicture: { ...prefs, tabs: toPrefs(next) } });

  let sheetReturn: string | undefined;
  let articleReturn: string | undefined;
  function openArticle(item: NewsItem) {
    if (!detail) return;
    articleReturn = focusedKey();
    article = { gameId: detail.id, item };
    cue("select");
    void settle("news-close");
  }
  function closeArticle() {
    if (!article) return;
    article = undefined;
    cue("back");
    void settle(articleReturn);
  }
  // The reader belongs to one game's current news; a different game, a removed
  // game or a refreshed feed without that item closes it.
  $effect(() => {
    if (!article) return;
    const listed = detail ? (currentResult(detail, "news")?.data?.news ?? []) : [];
    if (detail?.id !== article.gameId || !listed.some((entry) => entry.id === article!.item.id)) {
      untrack(() => ((article = undefined), void settle()));
    }
  });
  function openSheet(next: Sheet) {
    if (!sheet) sheetReturn = focusedKey();
    sheet = next;
    cue("select");
    void settle();
  }
  function closeSheet() {
    sheet = undefined;
    void settle(sheetReturn);
  }
  function rateSheet(game: Game) {
    openSheet({
      title: `Rate ${game.title}`,
      options: [10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0].map((n) => ({
        label: n ? `★ ${n}/10` : "No rating",
        on: (game.userRating ?? 0) === n,
        run: () => actions.rate(game.id, n || undefined),
      })),
    });
  }
  function statusSheet(game: Game) {
    openSheet({
      title: "Your progress",
      options: (
        [["unplayed", "Not started"], ["playing", "Playing"], ["completed", "Completed"], ["on-hold", "On hold"]] as const
      ).map(([id, label]) => ({ label, on: game.status === id, run: () => actions.status(game.id, id) })),
    });
  }
  function collectionSheet(game: Game) {
    const ids = [game.id, ...members(game.id).map((m) => m.id)];
    const build = (): Sheet => ({
      title: "Collections",
      options: [
        ...collections
          .filter((c) => !c.rule)
          .map((c) => {
            const on = ids.some((id) => c.gameIds.includes(id));
            return {
              label: c.name,
              on,
              keep: true,
              run: () => {
                actions.collect(c.id, game, !on);
                void tick().then(() => (sheet = build()));
              },
            };
          }),
        { label: "Create a collection in desktop view…", run: () => actions.desktop("details", game) },
      ],
    });
    openSheet(build());
  }
  function optionsSheet(game: Game) {
    openSheet({
      title: game.title,
      options: [
        { label: preferredCopy(game)?.installed ? "Play" : "Install", run: () => play(game) },
        { label: "Game page", run: () => openDetail(game) },
        { label: game.favorite ? "Remove from Favorites" : "Add to Favorites", run: () => actions.favorite(game) },
        { label: members(game.id).concat(game).some((m) => queue.includes(m.id)) ? "Remove from Play Next" : "Add to Play Next", run: () => actions.queue(game) },
        { label: "Rate…", keep: true, run: () => rateSheet(game) },
        { label: "Your progress…", keep: true, run: () => statusSheet(game) },
        { label: "Collections…", keep: true, run: () => collectionSheet(game) },
        { label: game.hidden ? "Unhide" : "Hide", run: () => actions.hide(game) },
        { label: "Open in desktop view", run: () => actions.desktop("details", game) },
      ],
    });
  }
  function choose(option: Sheet["options"][number]) {
    cue("select");
    if (!option.keep) closeSheet();
    option.run();
  }
  function filterSheet() {
    openSheet({
      title: "Show",
      options: filters.map(([id, label]) => ({
        label,
        on: libraryFilter === id,
        run: () => ((libraryFilter = id), (limit = 48), void settle()),
      })),
    });
  }
  function sortSheet() {
    openSheet({
      title: "Sort by",
      options: sortOptions.map(([id, label]) => ({
        label,
        on: librarySort === id,
        run: () => ((librarySort = id), (limit = 48)),
      })),
    });
  }
  function surprise() {
    const pool = games.filter((g) => preferredCopy(g)?.installed && !g.hidden && g.status !== "completed" && g.id !== spotlightId);
    const pick = pool[Math.floor(Math.random() * pool.length)];
    if (pick) openDetail(pick);
  }

  function grow() {
    const at = library.findIndex((g) => g.id === focusedKey());
    if (at > limit - columns * 3) limit += columns * 6;
  }
  function move(to: "up" | "down" | "left" | "right") {
    const scope = (root?.querySelector("[data-layer]") as HTMLElement | null) ?? root;
    if (scope && moveWithin(scope, to)) cue("move");
    // Text without anything to select is still reachable by scrolling.
    else if (!sheet && (to === "up" || to === "down")) {
      const pane = screenNode?.querySelector<HTMLElement>(".bp-details, .stats-body") ?? screenNode;
      pane?.scrollBy({ top: (to === "up" ? -0.5 : 0.5) * pane.clientHeight, behavior: "smooth" });
    }
    grow();
  }

  export function pad(action: PadAction) {
    ambience?.wake();
    if (intro) {
      intro = false;
      void settle();
      return;
    }
    if (naming) {
      if (action === "back") finishNaming(false);
      else if (action === "accept") (document.activeElement as HTMLElement | null)?.click();
      else if (action === "up" || action === "down" || action === "left" || action === "right") move(action);
      return;
    }
    if (starting) {
      if (action === "back" || action === "accept") starting = undefined;
      return;
    }
    if (article) {
      if (action === "back") closeArticle();
      else if (action === "accept") (document.activeElement as HTMLElement | null)?.click();
      else if (action === "left" || action === "right") move(action);
      else if (action === "up" || action === "down" || action === "pageup" || action === "pagedown") {
        const body = root?.querySelector<HTMLElement>("[data-news-body]");
        const step = action === "pageup" || action === "pagedown" ? 0.9 : 0.4;
        body?.scrollBy({ top: (action === "up" || action === "pageup" ? -step : step) * body.clientHeight, behavior: "smooth" });
      }
      return;
    }
    if (shot !== undefined) {
      const count = detail?.screenshots.length ?? 0;
      if (action === "left" || action === "right") {
        shot = (shot + (action === "left" ? count - 1 : 1)) % count;
        cue("move");
      } else if (action === "back" || action === "accept") {
        const at = shot;
        shot = undefined;
        cue("back");
        void settle(`shot-${at}`);
      }
      return;
    }
    if (action === "up" || action === "down" || action === "left" || action === "right") move(action);
    else if (action === "accept") (document.activeElement as HTMLElement | null)?.click();
    else if (action === "back") {
      cue("back");
      if (sheet) closeSheet();
      else if (detailOpen) closeDetail();
      else if (view === "search" && query) query = query.slice(0, -1);
      else if (tab !== tabList[0].id) go(tabList[0].id);
      else
        openSheet({
          title: "Leave big picture?",
          options: [
            { label: "Stay", run: () => {} },
            { label: "Exit to desktop view", run: actions.exit },
          ],
        });
    } else if (sheet) return;
    else if (action === "play") {
      const game = detailOpen ? detail : focusedGame();
      if (game) play(game);
    } else if (action === "search") {
      const game = detailOpen ? detail : focusedGame();
      if (game) optionsSheet(game);
    } else if (action === "previous" || action === "next") {
      const delta = action === "next" ? 1 : -1;
      if (detailOpen) stepDetail(delta);
      else go(tabList[(Math.max(0, tabList.findIndex((t) => t.id === tab)) + delta + tabList.length) % tabList.length].id);
    } else if (action === "pageup" || action === "pagedown") {
      for (let i = 0; i < 3; i++) move(action === "pageup" ? "up" : "down");
    } else if (action === "menu") go("settings");
    else if (action === "view") go("search");
  }

  function keys(event: KeyboardEvent) {
    // Nothing behind this screen may react while it is open.
    event.stopPropagation();
    if (event.key === "Tab" || event.ctrlKey || event.metaKey || event.altKey) return;
    ambience?.wake();
    if (event.key === "F11") {
      event.preventDefault();
      actions.exit();
      return;
    }
    // The search tab takes typing from a real keyboard.
    if (naming) {
      if (event.key.length === 1) {
        event.preventDefault();
        typeName(event.key);
        return;
      }
      if (event.key === "Backspace") {
        event.preventDefault();
        naming.text = naming.text.slice(0, -1);
        return;
      }
    }
    if (view === "search" && !detailOpen && !sheet && !naming && !intro) {
      if (event.key.length === 1 && event.key !== " ") {
        event.preventDefault();
        query += event.key;
        return;
      }
      if (event.key === "Backspace" && query) {
        event.preventDefault();
        query = query.slice(0, -1);
        return;
      }
    }
    const action = (
      {
        Escape: "back",
        Backspace: "back",
        ArrowLeft: "left",
        ArrowRight: "right",
        ArrowUp: "up",
        ArrowDown: "down",
        Enter: "accept",
        " ": "accept",
        p: "play",
        o: "search",
        q: "previous",
        e: "next",
        PageUp: "pageup",
        PageDown: "pagedown",
        m: "menu",
      } as Record<string, PadAction>
    )[event.key];
    if (!action) return;
    event.preventDefault();
    if (!(event.repeat && (action === "accept" || action === "back"))) pad(action);
  }

  // A tab whose content no longer exists (a deleted collection) falls back to the first tab.
  $effect(() => {
    if (!defs.some((d) => d.id === tab)) untrack(() => go(tabList[0].id));
  });
  $effect(() => {
    if (detailOpen && !detail) untrack(() => ((detailOpen = false), void settle()));
  });

  let introPlayed = false;
  $effect(() => {
    const level = volume;
    const audible = level > 0 || prefs.sounds !== false;
    const quiet = away || busy || [...$playStates.values()].includes("running");
    const opening = intro;
    untrack(() => {
      if (!ambience && audible) ambience = createAmbience();
      if (!ambience) return;
      ambience.setVolume(level);
      if (opening && level && !introPlayed) {
        introPlayed = true;
        ambience.intro();
      }
      if (level && !quiet) ambience.start();
      else ambience.stop();
    });
  });
  // If a library change removes the focused item, put the cursor back.
  $effect(() => {
    void games;
    untrack(() =>
      tick().then(() => {
        if (!intro && root && !root.contains(document.activeElement)) void settle();
      }),
    );
  });
  onMount(() => {
    const previous = document.activeElement as HTMLElement | null;
    root?.focus();
    if (!intro) void settle();
    const timer = setInterval(() => (clock = new Date()), 15_000);
    const hidden = () => (away = document.hidden);
    const resize = () => (width = innerWidth);
    document.addEventListener("visibilitychange", hidden);
    window.addEventListener("keydown", keys, true);
    window.addEventListener("resize", resize);
    // The native window knows when a game has taken over; page blur events do not.
    const stop = isTauri()
      ? getCurrentWindow().onFocusChanged(({ payload }) => (away = !payload))
      : undefined;
    return () => {
      clearInterval(timer);
      clearTimeout(startTimer);
      document.removeEventListener("visibilitychange", hidden);
      window.removeEventListener("keydown", keys, true);
      window.removeEventListener("resize", resize);
      void stop?.then((off) => off()).catch(() => {});
      ambience?.close();
      previous?.focus({ preventScroll: true });
    };
  });
</script>

<div
  bind:this={root}
  class={`big-picture cards-${prefs.cards ?? "medium"} art-${prefs.backdrop ?? "normal"} shape-${prefs.shape ?? "poster"} names-${prefs.titles ?? "focus"}`}
  style={`--scale:${prefs.scale ?? 1}`}
  class:calm
  role="dialog"
  aria-modal="true"
  aria-label="Big picture mode"
  tabindex="-1"
>
  <div class="backdrop" class:strong={detailOpen} aria-hidden="true">
    {#if art}{#key art.id}<div class="art"><Cover game={art} hero /></div>{/key}{/if}
  </div>
  <div class="aurora" aria-hidden="true"></div>

  {#if !intro}
    <header>
      <span class="logo"><AppLogo /></span>
      <kbd>{glyph("LB")}</kbd>
      <div class="tabs" role="group" aria-label="Sections" style={`--at:${tabList.findIndex((t) => t.id === tab)};--count:${tabList.length}`}>
        {#if tabList.some((t) => t.id === tab)}<span class="indicator" aria-hidden="true"></span>{/if}
        {#each tabList as { id, label } (id)}
          <button tabindex="-1" class:active={tab === id} aria-current={tab === id} onclick={() => go(id)}>{label}</button>
        {/each}
      </div>
      <kbd>{glyph("RB")}</kbd>
      <time>{prefs.clock === "off" ? "" : clock.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit", ...(prefs.clock === "24" ? { hourCycle: "h23" as const } : {}) })}</time>
      <button class="round" tabindex="-1" aria-label="Exit big picture mode" onclick={actions.exit}><X size="1.2em" /></button>
    </header>

    <main style={`--dir:${direction}`}>
      {#if detailOpen && detail}
        {#key detail.id}
          <div class="screen detail" bind:this={screenNode}>
            <BpDetails
              game={detail}
              {revision}
              {achievementRevision}
              queued={members(detail.id).concat(detail).some((m) => queue.includes(m.id))}
              state={$playStates.get(detail.id)}
              {busy}
              onplay={() => play(detail!)}
              onfavorite={() => (cue("select"), actions.favorite(detail!))}
              onqueue={() => (cue("select"), actions.queue(detail!))}
              onrate={() => rateSheet(detail!)}
              onstatus={() => statusSheet(detail!)}
              oncollections={() => collectionSheet(detail!)}
              onhide={() => (cue("select"), actions.hide(detail!))}
              ondesktop={() => actions.desktop("details", detail)}
              onshot={(index) => ((shot = index), cue("select"))}
              onlink={actions.link}
              onnews={openArticle}
            />
          </div>
        {/key}
      {:else}
        {#key tab}
          <div class={`screen on-${view}`} bind:this={screenNode}>
            {#if view === "home"}
              <div class="spotlight">
                {#if spotlight}
                  {#key spotlight.id}
                    <div class="info">
                      <h1>{spotlight.title}</h1>
                      <p class="meta">
                        <span>{preferredCopy(spotlight)?.installed ? "Installed" : "Not installed"}</span>
                        {#if spotlight.year}<span>{spotlight.year}</span>{/if}
                        {#if playMinutes(spotlight)}<span>{playTimeLabel(playMinutes(spotlight)!)} played</span>{/if}
                        {#if spotlight.userRating}<span class="accent">★ {spotlight.userRating}/10</span>{/if}
                        {#each spotlight.genres.slice(0, 3) as genre}<span class="chip">{genre}</span>{/each}
                      </p>
                      {#if spotlight.description}<p class="description">{spotlight.description}</p>{/if}
                    </div>
                  {/key}
                {/if}
              </div>
              <div class="rows">
                {#each homeRows as row (row.id)}
                  <section data-row data-center>
                    <h2>{row.title}</h2>
                    <div class="track" data-track>
                      {#each row.games.slice(0, 20) as game, i (game.id)}
                        <BpCard {game} index={i} state={$playStates.get(game.id)} onopen={openDetail} onfocus={(g) => (spotlightId = g.id)} />
                      {/each}
                      <button
                        class="more"
                        data-item
                        data-key={`more-${row.id}`}
                        onclick={() => {
                          libraryFilter = row.id === "favorites" || row.id === "installed" ? row.id : "all";
                          go("library");
                        }}>See all</button
                      >
                    </div>
                  </section>
                {/each}
                <section data-row data-center>
                  <h2>Do something</h2>
                  <div class="track" data-track>
                    <button class="tile" data-item data-key="surprise" onclick={surprise}>Surprise me</button>
                    <button class="tile" data-item data-key="go-library" onclick={() => go("library")}>Browse library</button>
                    <button class="tile" data-item data-key="go-search" onclick={() => go("search")}>Search</button>
                    <button class="tile" data-item data-key="scan" onclick={actions.scan}>Scan for games</button>
                  </div>
                </section>
              </div>
            {:else if view === "library"}
              <div class="toolbar" data-row>
                {#if !fixedFilter}<button class="pill" data-item data-key="filter" onclick={filterSheet}>Show: {filters.find(([id]) => id === libraryFilter)?.[1]}</button>{/if}
                <button class="pill" data-item data-key="sort" onclick={sortSheet}>Sort: {sortOptions.find(([id]) => id === librarySort)?.[1]}</button>
                <span>{library.length} games</span>
              </div>
              <div class="grid" style={`--columns:${columns}`}>
                {#each chunk(library.slice(0, limit), columns) as line, r (line[0].id)}
                  <div class="line" data-row data-grid data-center>
                    {#each line as game, i (game.id)}
                      <BpCard {game} index={r * 2 + i} state={$playStates.get(game.id)} onopen={openDetail} onfocus={(g) => ((spotlightId = g.id), grow())} />
                    {/each}
                  </div>
                {:else}<p class="empty">No games here yet.</p>{/each}
              </div>
            {:else if view === "search"}
              <div class="keyboard">
                <output aria-label="Search">{query || "Type to search"}<i></i></output>
                {#each chunk(letters, 12) as line}
                  <div class="keys" data-row data-grid>
                    {#each line as letter}
                      <button data-item data-key={`key-${letter}`} onclick={() => ((query += letter.toLowerCase()), cue("move"))}>{letter}</button>
                    {/each}
                  </div>
                {/each}
                <div class="keys wide" data-row data-grid>
                  <button data-item data-key="space" onclick={() => (query += " ")}><Space size="1.2em" />Space</button>
                  <button data-item data-key="delete" onclick={() => (query = query.slice(0, -1))}><Delete size="1.2em" />Delete</button>
                  <button data-item data-key="clear" onclick={() => (query = "")}>Clear</button>
                </div>
              </div>
              <div class="grid" style={`--columns:${columns}`}>
                {#each chunk(results, columns) as line (line[0].id)}
                  <div class="line" data-row data-grid data-center>
                    {#each line as game, i (game.id)}
                      <BpCard {game} index={i} onopen={openDetail} onfocus={(g) => (spotlightId = g.id)} />
                    {/each}
                  </div>
                {:else}{#if query}<p class="empty">No games match.</p>{/if}{/each}
              </div>
            {:else if view === "stats"}
              <div class="stats-body"><StatsPage {games} showHidden={!!settings.showHiddenGames} {members} {demo} onopen={openDetail} big onsurprise={surprise} /></div>
            {:else}
              <BpSettings
                {settings}
                rows={shelves}
                tabs={tabList}
                {defs}
                onsave={saveTabs}
                onrename={startNaming}
                onsheet={openSheet}
                onextras={actions.extras}
                ontheme={actions.theme}
                onreplay={() => ((introPlayed = false), (intro = true))}
                onscan={actions.scan}
                ondesktop={actions.desktop}
                onexit={actions.exit}
              />
            {/if}
          </div>
        {/key}
      {/if}
    </main>

    <footer>
      <span class="message" aria-live="polite">{message}</span>
      {#each hints as [button, label]}{#if prefs.hints !== false}<span><kbd>{glyph(button)}</kbd>{label}</span>{/if}{/each}
    </footer>
  {/if}

  {#if shot !== undefined && detail}
    <button class="viewer" data-layer data-item aria-label="Close screenshot" onclick={() => pad("back")}>
      {#key shot}<img src={detail.screenshots[shot]} alt="" />{/key}
      <span>{shot + 1} / {detail.screenshots.length}</span>
    </button>
  {/if}

  {#if article && detail}
    <NewsReader big game={detail} item={article.item} onclose={closeArticle} onexternal={actions.link} />
  {/if}

  {#if starting}
    <button class="launching" tabindex="-1" onclick={() => (starting = undefined)}>
      <span class="poster"><Cover game={starting} /></span>
      <strong>Starting {starting.title}</strong>
      <small>{message || `Press ${glyph("B")} to go back to the menu`}</small>
    </button>
  {/if}

  {#if naming}
    <div class="shade centered">
      <div class="namer" data-layer role="dialog" aria-label="Rename tab">
        <h2>Name this tab</h2>
        <output aria-label="Tab name">{naming.text || "Type a name"}<i></i></output>
        {#each chunk(letters, 12) as line}
          <div class="keys" data-row data-grid>
            {#each line as letter}
              <button data-item data-key={`name-${letter}`} onclick={() => (typeName(letter.toLowerCase()), cue("move"))}>{letter}</button>
            {/each}
          </div>
        {/each}
        <div class="keys wide" data-row data-grid>
          <button data-item data-key="name-space" onclick={() => typeName(" ")}><Space size="1.2em" />Space</button>
          <button data-item data-key="name-delete" onclick={() => (naming!.text = naming!.text.slice(0, -1))}><Delete size="1.2em" />Delete</button>
          <button data-item data-key="name-clear" onclick={() => (naming!.text = "")}>Clear</button>
        </div>
        <div class="keys wide" data-row data-grid>
          <button data-item data-key="name-cancel" onclick={() => finishNaming(false)}>Cancel</button>
          <button data-item data-key="name-done" onclick={() => finishNaming(true)}><Check size="1.2em" />Save name</button>
        </div>
      </div>
    </div>
  {/if}

  {#if sheet}
    <div class="shade">
      <div class="sheet" data-layer role="menu" aria-label={sheet.title}>
        <h2>{sheet.title}</h2>
        {#each sheet.options as option, i (option.label)}
          <button role="menuitem" data-row style={`--i:${i}`} onclick={() => choose(option)} data-item data-key={`option-${i}`} data-autofocus={option.on ? "" : undefined}>
            <span>{option.label}</span>{#if option.on}<Check size="1.2em" />{/if}
          </button>
        {/each}
      </div>
    </div>
  {/if}

  {#if intro}<Opening games={visible} ondone={() => ((intro = false), void settle())} />{/if}
</div>

