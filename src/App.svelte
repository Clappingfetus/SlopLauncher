<script lang="ts">
  import MetadataStatus from "./components/MetadataStatus.svelte";
  import { releaseLabel, exactReleaseDate } from "./lib/release-date";
  import {
    baselineMetadata,
    discoveryIdentity,
    metadataAttemptPatch,
    needsDiscovery,
    recordMetadataAttempt,
    ManualMetadataScan,
  } from "./lib/metadata-scan";
  import { steamId } from "./lib/enrichment-identity";
  import ConsoleMatch from "./components/ConsoleMatch.svelte";
  import RomDropDialog from "./components/RomDropDialog.svelte";
  import EmulationHub from "./components/EmulationHub.svelte";
  import PlatformSwitch from "./components/PlatformSwitch.svelte";
  import ScrapeLog from "./components/ScrapeLog.svelte";
  import { scrapeLog } from "./lib/scrape-log";
  import { scoreRevision, setScoreReleases } from "./lib/card-score";
  import {
    hasPlatformSwitch,
    onPlatform,
    platformCopyMatcher,
    type PlatformView,
  } from "./lib/platform-view";
  import type { RomFolder } from "./lib/rom-folders";
  import SettingsRail from "./components/SettingsRail.svelte";
  import PlayActivity from "./components/PlayActivity.svelte";
  import { applySteamHistory, type ActivitySource } from "./lib/play-activity";
  import ReviewRatings from "./components/ReviewRatings.svelte";
  import MetadataCredits from "./components/MetadataCredits.svelte";
  import { version as appVersion } from "../package.json";
  import { onMount, tick, untrack } from "svelte";
  import {
    Palette as PaletteIcon,
    KeyRound as KeyIcon,
    Library,
    House,
    Clock3,
    Heart,
    EyeOff,
    Folder,
    Plus,
    PenLine,
    Search,
    SlidersHorizontal,
    Sparkles,
    ChevronDown,
    ArrowLeft,
    ArrowUpRight,
    Play,
    Download,
    Settings as Cog,
    Settings2,
    ChartColumn,
    Tv,
    RefreshCw,
    Check,
    CheckCircle2,
    X,
    Gamepad2,
    Link2,
    HardDrive,
    ScrollText,
    Image,
    Info,
    LoaderCircle,
    ExternalLink,
    Monitor,
    ChevronLeft,
    ChevronRight,
    FolderOpen,
    CheckCheck,
    Unplug,
    FlaskConical,
    Store,
  } from "@lucide/svelte";
  import Cover from "./components/Cover.svelte";
  import HomeScreen from "./components/HomeScreen.svelte";
  import StoragePanel from "./components/StoragePanel.svelte";
  import LoadError from "./components/LoadError.svelte";
  import EditDetails from "./components/EditDetails.svelte";
  import { detailPatch, keepEdits, type DetailDraft } from "./lib/edit-details";
  import { matchesProgress, validateFilter } from "./lib/saved-filter";
  import { playMinutesAcross } from "./lib/play-time";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import LaunchSplash from "./components/LaunchSplash.svelte";
  import QuickLauncher from "./components/QuickLauncher.svelte";
  import Shortcuts from "./components/Shortcuts.svelte";
  import WhatsNew from "./components/WhatsNew.svelte";
  import HoverCard from "./components/HoverCard.svelte";
  import {
    consoleCounts,
    consoleOf,
    inConsoleView,
    recentlyPlayed,
    romKindNames,
    type RomKind,
  } from "./lib/console-view";
  import { preferProfile } from "./lib/system-profile";
  import { emulatedOnly, romFile, shownTitle } from "./lib/names";
  import { groupsVersions, romBase } from "./lib/rom-versions";
  import RecentlyPlayed from "./components/RecentlyPlayed.svelte";
  import PlayWithForm from "./components/PlayWith.svelte";
  import CatalogScores from "./components/CatalogScores.svelte";
  import { lacksScores, usesCatalogScores } from "./lib/catalog-scores";
  import { romInfo, screenLooks } from "./lib/rom-info";
  import EmulationDetails from "./components/EmulationDetails.svelte";
  import SystemHeader from "./components/SystemHeader.svelte";
  import DesktopSettings from "./components/DesktopSettings.svelte";
  import { GIB, installedBytes } from "./lib/game-facts";
  import { createViewHistory, type View } from "./lib/view-history";
  import { downloadRows, stateLabel } from "./lib/downloads";
  import { playStates, setPlayState } from "./lib/play-state";
  import { pickRandom } from "./lib/quick";
  import { moveFocus } from "./lib/focus-nav";
  import { watchGamepads, type PadAction } from "./lib/gamepad";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import {
    createHomeShelfBuilder,
    homeCollectionMembers,
    orderHomeShelves,
  } from "./lib/home";
  import VirtualGrid from "./components/VirtualGrid.svelte";
  import SmartCollectionEditor from "./components/SmartCollectionEditor.svelte";
  import { groupGames, groupOptions, validateGroups } from "./lib/grouping";
  import type { GroupMode, SmartGroup, Copy } from "./lib/types";
  import GameLinks from "./components/GameLinks.svelte";
  import GameNews from "./components/GameNews.svelte";
  import NewsReader from "./components/NewsReader.svelte";
  import type { NewsItem } from "./lib/news-article";
  import StatsPage from "./components/StatsPage.svelte";
  import DownloadsPage from "./components/DownloadsPage.svelte";
  import {
    mergeDownloads,
    inFlight,
    publishDownloads,
    type DownloadRequest,
    type ObservedDownload,
    type DownloadRow,
  } from "./lib/downloads";
  import type { PlayPatch } from "./lib/play-time";
  import { needsRetroMatch, retroMatchDue, retroMatchId } from "./lib/retro-match";
  import StorePage from "./components/StorePage.svelte";
  import {
    ownedMatcher,
    recentlyPlayedIds,
    type Genre,
    type StoreFilter,
  } from "./lib/store-feed";
  import BigPicture from "./components/bigpicture/BigPicture.svelte";
  import StarRating from "./components/StarRating.svelte";
  import LaunchOptionsForm from "./components/LaunchOptionsForm.svelte";
  import { moveQueued, queuePosition, queuedGames, toggleQueued } from "./lib/play-queue";
  import WebPageBar from "./components/WebPageBar.svelte";
  import {
    createVersionResolver,
    gameContextIdentity,
    versionKey,
    versionOptions,
  } from "./lib/versions";
  import { reconcileStoreTitles } from "./lib/store-titles";
  import {
    changeDuplicateFlag,
    changeDuplicateFlags,
    reconcileDuplicateFlags,
  } from "./lib/duplicate-flags";
  import { InstallationWatch } from "./lib/installation-watch";
  import { folderIdentity } from "./lib/folders";
  import { launchAction } from "./lib/launch-action";
  import { draggedGameId, endGameDrag, GAME_DRAG_TYPE } from "./lib/game-drag";
  import BanishedGames from "./components/BanishedGames.svelte";
  import {
    allowedGames,
    groupedBanished,
    type BanishedGame,
  } from "./lib/banishment";
  import GameMenu from "./components/GameMenu.svelte";
  import ArtworkPicker from "./components/ArtworkPicker.svelte";
  import ScreenshotImage from "./components/ScreenshotImage.svelte";
  import { artworkCatalogState } from "./lib/backend";
  import EnrichmentStatus from "./components/EnrichmentStatus.svelte";
  import { GameUpdateBuffer } from "./lib/update-buffer";
  import Achievements from "./components/Achievements.svelte";
  import {
    createGapPolicy,
    gapProviderOrder,
    missingFields,
    isLibraryResource,
    libraryResourceEnabled,
  } from "./lib/gaps";
  import { artworkIdentity, selectedArtwork } from "./lib/artwork";
  import AppLogo from "./components/AppLogo.svelte";
  import ThemePicker from "./components/ThemePicker.svelte";
  import UpdateNotice from "./components/UpdateNotice.svelte";
  import EmulatedGameForm from "./components/EmulatedGameForm.svelte";
  import CollectionEditor from "./components/CollectionEditor.svelte";
  import GameCollections from "./components/GameCollections.svelte";
  import {
    isCollectionFilter,
    saveCollection,
    setMembership,
    addCollectionGame,
    addCollectionGames,
    withoutGame,
    collectionCounts,
    resolveCollections,
  } from "./lib/collections";
  import {
    consoleName,
    type ConsoleId,
    type EmulatorProfile,
    type EmulatedGameInput,
  } from "./lib/emulation";
  import { applyTheme, resolveTheme, type ThemeId } from "./lib/themes";
  import { showLook } from "./lib/saved-look";
  import GameTags from "./components/GameTags.svelte";
  import OptionPicker from "./components/OptionPicker.svelte";
  import { libraryTags, tagKey, tagOptions } from "./lib/tags";
  import CompletionTimes from "./components/CompletionTimes.svelte";
  import SetupWizard from "./components/SetupWizard.svelte";
  import ProviderSettings from "./components/ProviderSettings.svelte";
  import SourceConnections from "./components/SourceConnections.svelte";
  import { AccountManager, initialAccounts } from "./lib/accounts";
  import {
    EnrichmentQueue,
    presentGame,
    createGamePresenter,
    identity,
    currentResult,
    type EnrichmentProgress,
  } from "./lib/enrichment";
  import {
    type Game,
    type GameCollection,
    type Source,
    type Settings,
    type AccountSource,
    sourceNames,
    sources,
    defaultSettings,
    type ProviderStatus,
    type ProviderId,
    type ArtworkAsset,
    type ArtworkChoice,
  } from "./lib/types";
  import {
    libraryCopyMatcher,
    matchGames,
    sortGames,
    sortOptions,
    mergeDiscovered,
    mergeOwnedLibrary,
    preferredCopy,
    type Filter,
  } from "./lib/library";
  import { narrowGameSearch, searchIndex, searchText, searchWords } from "./lib/search-index";
  import { demoGames } from "./lib/demo";
  import * as api from "./lib/backend";
  import { sourceIcons } from "./lib/source-icons";
  import { countGamesBySource } from "./lib/source-counts";

  let { showLaunchSplash = false }: { showLaunchSplash?: boolean } = $props();
  let launching = $state(untrack(() => showLaunchSplash));
  let settingsLoaded = $state(false);
  let homeLibraryWidth = $state(900);
  let games = $state.raw<Game[]>([]),
    settings = $state<Settings>({ ...defaultSettings }),
    demoMode = $state(false),
    ready = $state(false);
  let sidebarDragWidth = $state<number | null>(null);
  let sidebarPointer = $state<number | null>(null);
  const sidebarMinWidth = 168,
    sidebarMaxWidth = 320;
  function clampSidebarWidth(value: number) {
    return Math.round(
      Math.max(sidebarMinWidth, Math.min(sidebarMaxWidth, value)),
    );
  }
  let sidebarWidth = $derived(
    sidebarDragWidth ??
      (Number.isFinite(settings.sidebarWidth)
        ? clampSidebarWidth(settings.sidebarWidth!)
        : null),
  );
  function beginSidebarResize(event: PointerEvent) {
    if (event.button !== 0 || !ready) return;
    const handle = event.currentTarget as HTMLElement;
    sidebarPointer = event.pointerId;
    sidebarDragWidth = Math.round(
      handle.parentElement!.getBoundingClientRect().width,
    );
    handle.setPointerCapture(event.pointerId);
    event.preventDefault();
  }
  function moveSidebarResize(event: PointerEvent) {
    if (event.pointerId !== sidebarPointer) return;
    const handle = event.currentTarget as HTMLElement;
    sidebarDragWidth = clampSidebarWidth(
      Math.min(
        event.clientX - handle.parentElement!.getBoundingClientRect().left,
        window.innerWidth - 400,
      ),
    );
  }
  function endSidebarResize(event: PointerEvent, commit: boolean) {
    if (event.pointerId !== sidebarPointer) return;
    sidebarPointer = null;
    if (commit && sidebarDragWidth !== null) {
      settings.sidebarWidth = sidebarDragWidth;
      persistSettings();
    }
    sidebarDragWidth = null;
  }
  function keySidebarResize(event: KeyboardEvent) {
    if (
      !ready ||
      !["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)
    )
      return;
    event.preventDefault();
    const current = (
      event.currentTarget as HTMLElement
    ).parentElement!.getBoundingClientRect().width;
    const width =
      event.key === "Home"
        ? sidebarMinWidth
        : event.key === "End"
          ? sidebarMaxWidth
          : current + (event.key === "ArrowLeft" ? -8 : 8);
    settings.sidebarWidth = clampSidebarWidth(
      Math.min(width, window.innerWidth - 400),
    );
    persistSettings();
  }
  let filter = $state<Filter>("all"),
    query = $state(""),
    installedOnly = $state(false),
    tagFilter = $state(""),
    sourceFilter = $state(""),
    saveStateRevision = $state(0),
    // Narrow the Emulated section only.
    systemFilter = $state(""),
    kindFilter = $state<RomKind | "">(""),
    activitySource = $state<ActivitySource>("all"),
    statusFilter = $state(""),
    ratingFilter = $state(0),
    homeShelfFilter = $state<string | null>(null),
    sort = $state("title"),
    scopedSort = $state("home-activity"),
    showFilters = $state(false);
  type SettingsTab =
    | "appearance"
    | "library"
    | "sources"
    | "desktop"
    | "storage"
    | "accounts"
    | "emulation"
    | "activity";
  const settingsTabs = [
    { id: "appearance", label: "Appearance", icon: PaletteIcon },
    { id: "library", label: "Library", icon: Library },
    { id: "sources", label: "Manage sources", icon: Link2 },
    { id: "desktop", label: "Desktop & data", icon: Monitor },
    { id: "storage", label: "Storage", icon: HardDrive },
    { id: "accounts", label: "Accounts & keys", icon: KeyIcon },
    { id: "emulation", label: "Emulation", icon: Gamepad2 },
    { id: "activity", label: "Activity log", icon: ScrollText },
  ] as const;
  let settingsTab = $state<SettingsTab>("appearance");
  const textScales = [0.9, 1, 1.1, 1.25, 1.4];
  let page = $state<"home" | "library" | "settings" | "setup" | "stats" | "store" | "downloads">(
      "home",
    ),
    selectedId = $state<string | null>(null),
    busy = $state(""),
    toast = $state(""),
    toastError = $state(false),
    scanMessages = $state<string[]>([]),
    scanSummary = $state<{ text: string; error?: boolean }>();
  let modal = $state<
      | "add"
      | "metadata"
      | "edit"
      | "screenshot"
      | "remove"
      | "uninstall"
      | "banish"
      | "banished"
      | "emulation"
      | "collection"
      | "artwork"
      | "grouping"
      | "jump-group"
      | "launch"
      | "playwith"
      | "tags"
      | null
    >(null),
    dialog: HTMLDialogElement;
  let searchInput = $state<HTMLInputElement>();
  let libraryTitle = $state<HTMLHeadingElement>();
  let detailsTitle = $state<HTMLHeadingElement>();
  let dialogCloseButton = $state<HTMLButtonElement>();
  let screenshotGrid = $state<HTMLDivElement>();
  let filtersToggle = $state<HTMLButtonElement>();
  let addMode = $state<"pc" | "emulated">("pc");
  let addTitle = $state(""),
    addPath = $state(""),
    addSteamId = $state(""),
    metadataId = $state(""),
    formError = $state("");
  let screenshotIndex = $state(0);
  let viewedScreenshot = $state("");
  let screenshotOpener: { index: number; image: string } | undefined;
  let toastTimer: ReturnType<typeof setTimeout>;
  let toastUndo = $state.raw<(() => void) | undefined>();
  let overlay = $state<"quick" | "shortcuts" | "whats-new" | null>(null);
  type ProviderMatchKey = Exclude<keyof NonNullable<Game["providerIds"]>, "pcgwTitle">;
  let providerMatchErrors = $state<Partial<Record<ProviderMatchKey, string>>>({});
  let metadataQuery = $state(""),
    metadataMatchIdentity = $state<string>(),
    metadataSearch = $state.raw<{
      scope: string;
      outcome?:
        | { matches: Awaited<ReturnType<typeof api.searchMetadata>> }
        | { error: string };
    }>();
  let persistence = Promise.resolve();
  let libraryEpoch = 0,
    metadataRequest = 0;
  let loadError = $state("");
  let collectionDraft = $state<GameCollection>({
    id: "",
    name: "",
    gameIds: [],
  });
  let smartCollectionDraft = $state<GameCollection | undefined>();
  let gameCollections = $state<ReturnType<typeof GameCollections>>();
  let collections = $derived(demoMode ? [] : (settings.collections ?? []));
  let activeCollection = $derived(
    isCollectionFilter(filter)
      ? collections.find((c) => c.id === filter.slice(11))
      : undefined,
  );
  let browsableGames = $derived(
    settings.showHiddenGames ? games : games.filter((g) => !g.hidden),
  );
  let sourceCounts = $derived(countGamesBySource(browsableGames));
  let gameIndex = $derived(new Map(games.map((g) => [g.id, g])));
  let metadataGameIdentity = $derived.by(() => {
    const game = selectedId && gameIndex.get(selectedId);
    return game && !game.metadataLocked ? discoveryIdentity(game) : undefined;
  });
  let metadataSearchScope = $derived(
    metadataGameIdentity
      ? JSON.stringify([metadataGameIdentity, metadataQuery.trim()])
      : "",
  );
  let metadataSearchOutcome = $derived(
    metadataSearch?.scope === metadataSearchScope
      ? metadataSearch?.outcome
      : undefined,
  );
  let artworkRequests = $state<string[]>([]);
  let artworkGame = $derived(selectedId ? gameIndex.get(selectedId) : undefined);
  let providers = $state<ProviderStatus>({
    revision: 0,
    steamGridDbConfigured: false,
    igdbConfigured: false,
  });
  let enrichmentSaveTimer: ReturnType<typeof setTimeout> | undefined;
  let notesSaveTimer: ReturnType<typeof setTimeout> | undefined;
  let enrichmentProgress = $state<EnrichmentProgress>({
    completed: 0,
    queued: 0,
    running: 0,
    total: 0,
    active: [],
  });
  const resolveVersions = createVersionResolver();
  const presentCached = createGamePresenter();
  const gapEnabled = createGapPolicy(presentCached);
  const dirtyEnrichment = new Set<string>();
  const dirtyMetadataAttempts = new Set<string>();
  let lastEnrichmentSave = 0;
  let restoringIds = $state.raw(new Set<string>());
  const manualMetadata = new ManualMetadataScan();
  let manualMetadataRevision = $state(0);
  const explicitMetadata = (g: Game, p: ProviderId) =>
    (modal === "metadata" && selectedId === g.id) ||
    (p === "steamgriddb" &&
      modal === "artwork" &&
      selectedId === g.id &&
      artworkRequests.includes(artworkIdentity(g))) ||
    // An open game page asks for its review scores.
    ((p === "igdb" || p === "wikipedia") && selectedId === g.id) ||
    (p.startsWith("reviews-") &&
      ratingDetailIds.has(g.id) &&
      !usesCatalogScores(g));
  // Scraper results reach the screen together, a few seconds apart at most.
  const scraped = new GameUpdateBuffer({
    interval: 2000,
    get: (id) => gameIndex.get(id),
    publish: (changed) => {
      games = games.map((g) => {
        const next = changed.get(g.id);
        if (!next) return g;
        // Results save the whole record; a recorded attempt saves a small patch.
        if (next.enrichment !== g.enrichment) dirtyEnrichment.add(g.id);
        else dirtyMetadataAttempts.add(g.id);
        return next;
      });
      if (!enrichmentSaveTimer)
        enrichmentSaveTimer = setTimeout(
          flushEnrichment,
          Math.max(100, 1000 - (Date.now() - lastEnrichmentSave)),
        );
    },
  });
  const enrichmentQueue = new EnrichmentQueue({
    onIdle: () => {
      scraped.flush();
      manualMetadata.clear();
    },
    refreshCached: (g, p) =>
      (p === "igdb" &&
        selectedId === g.id &&
        lacksScores(g, providers.revision)) ||
      (manualMetadata.allows(g, p) &&
        ["steam", "stores", "igdb", "screenscraper", "libretro"].includes(p) &&
        exactReleaseDate(presentCached(g, providers.revision).releasedAt) ===
          undefined),
    shouldFetch: (g, p) =>
      p === "achievements" ||
      (p === "retroachievements" &&
        (selectedId === g.id || retroMatchDue(g))) ||
      p === "news" ||
      explicitMetadata(g, p) ||
      manualMetadata.allows(g, p) ||
      needsDiscovery(g, p),
    started: (g, p) => {
      if (
        p === "achievements" ||
        (p === "retroachievements" && !needsRetroMatch(g)) ||
        p === "news" ||
        p === "wikipedia"
      )
        return;
      manualMetadata.started(g, p);
      const current = scraped.get(g.id);
      if (!current) return;
      const searched = discoveryIdentity(current);
      scraped.stage(g.id, (game) =>
        discoveryIdentity(game) === searched
          ? recordMetadataAttempt(game, p)
          : game,
      );
    },
    concurrency: 12,
    perProviderConcurrency: 2,
    getGame: (id) => scraped.get(id),
    policy: (game) => enrichmentPolicy(game.id),
    revisionFor: (provider) =>
      provider === "achievements"
        ? (steamAchievementAccount?.revision ?? 0)
        : providers.revision,
    order: (provider) => gapProviderOrder[provider],
    onProgress: (progress) => (enrichmentProgress = progress),
    getGames: () => games,
    fetch: async (game, provider) => {
      const finish = scrapeLog.start(game, provider);
      try {
        const result = await api.enrichProvider(
          $state.snapshot(game),
          provider,
          provider === "achievements"
            ? steamAchievementAccount?.revision
            : provider === "retroachievements"
              ? providers.revision
              : undefined,
        );
        finish(result);
        return result;
      } catch (e) {
        finish({ status: "unavailable", message: "Provider temporarily unavailable." });
        throw e;
      }
    },
    enabled: (provider, game) => {
      if (isLibraryResource(provider))
        return (
          (settings.autoFillGaps !== false ||
            restoringIds.has(game.id) ||
            manualMetadata.contains(game) ||
            explicitMetadata(game, provider)) &&
          libraryResourceEnabled(game, provider)
        );
      if (provider === "wikipedia") return selectedId === game.id;
      if (provider === "igdb" && selectedId === game.id)
        return providers.igdbConfigured;
      if (provider === "news")
        return selectedId === game.id && game.copies.some((c) => c.source === "steam");
      if (provider === "retroachievements")
        return (
          !!providers.retroAchievementsConfigured &&
          preferredCopy(game)?.source === "emulated" &&
          (selectedId === game.id ||
            (needsRetroMatch(game) &&
              (settings.autoFillGaps !== false ||
                manualMetadata.contains(game))))
        );
      if (provider === "achievements")
        return (
          selectedId === game.id &&
          !!steamAchievementAccount?.connected &&
          !steamAchievementAccount.reconnectRequired &&
          preferredCopy(game)?.source === "steam"
        );
      if (
        provider === "steamgriddb" &&
        modal === "artwork" &&
        selectedId === game.id &&
        artworkRequests.includes(artworkIdentity(game))
      )
        return providers.steamGridDbConfigured;
      if (modal === "metadata" && selectedId === game.id) {
        if (provider === "igdb") return providers.igdbConfigured;
        if (provider === "screenscraper")
          return !!providers.screenScraperConfigured;
      }
      return (
        (settings.autoFillGaps !== false ||
          restoringIds.has(game.id) ||
          manualMetadata.contains(game)) &&
        gapEnabled(game, provider, providers)
      );
    },
    apply: (id, provider, result) => {
      const revision =
        provider === "achievements"
          ? (steamAchievementAccount?.revision ?? 0)
          : providers.revision;
      let matched: number | undefined;
      scraped.stage(id, (game) => {
        if (identity(game, provider, revision) !== result.fingerprint)
          return game;
        if (provider === "retroachievements") matched = retroMatchId(result.data);
        return { ...game, enrichment: { ...game.enrichment, [provider]: result } };
      });
      if (matched) {
        scraped.flush();
        saveRetroMatch(id, matched);
      }
      // The open game page updates at once.
      if (id === selectedId || ratingDetailIds.has(id)) scraped.flush();
    },
  });
  let accountStates = $state(initialAccounts());
  let steamAchievementAccount = $derived(
    accountStates.find((a) => a.source === "steam"),
  );
  let steamHistoryConnection: "connected" | "disconnected" | "reconnect" = $derived(
    demoMode
      ? "disconnected"
      : steamAchievementAccount?.reconnectRequired
        ? "reconnect"
        : steamAchievementAccount?.connected
          ? "connected"
          : "disconnected",
  );
  let artworkDownloads = $state(0);
  const accountManager = new AccountManager(api, {
    syncHours: () => settings.librarySyncHours,
    changed: (states) => (accountStates = states),
    enabled: () => api.desktop && ready && !demoMode,
    copyIds: () => new Set(games.flatMap((g) => g.copies.map((c) => c.id))),
    imported: (result, automatic) => {
      if (!ready || libraryMutation) return;
      result = { ...result, games: allowedGames(result.games, banishedGames) };
      const before = games.length;
      const previousGames = games,
        previousSteamId = settings.steamId;
      games = mergeOwnedLibrary(games, result.games, result.source);
      if (result.source === "steam")
        settings.steamId = result.account.accountId ?? settings.steamId;
      if (games !== previousGames || settings.steamId !== previousSteamId)
        persist();
      const added = games.length - before;
      if (!automatic || added)
        notify(
          `${sourceNames[result.source]} synced · ${result.games.length} owned${added ? ` · ${added} added` : ""}.`,
        );
      if (result.messages.length) scanMessages = result.messages;
      if (result.source === "steam")
        void refreshSteamHistory(!automatic, false);
    },
  });
  let libraryScroll = $state(0),
    libraryScrollReset = $state(0),
    savedLibraryScroll = 0,
    saveStatus = $state<"saved" | "saving" | "error">("saved");
  let basePresentedGames = $derived(
    games.map((g) => presentCached(g, providers.revision)),
  );
  $effect(() => {
    api.setLibraryArtwork(ready && !demoMode ? presentedGames : []);
  });
  let versionsIndex = $derived(
    resolveVersions(basePresentedGames, settings, true, providers.revision),
  );
  let ratingDetailIds = $derived(
    new Set(
      selectedId ? versionsIndex.members(selectedId).map((g) => g.id) : [],
    ),
  );
  let presentedGames = $derived(
    basePresentedGames.map(versionsIndex.withPresentation),
  );
  $effect(() => scoreRevision.set(providers.revision));
  setScoreReleases((game) => versionsIndex.members(game.id));
  let platformView = $derived<PlatformView>(settings.extras?.platformView ?? "both");
  let libraryPlatform = $derived<PlatformView>(
    hasPlatformSwitch(filter) ? platformView : "both",
  );
  // Installed and platform must be true of the same copy.
  let scopedCopyMatcher = $derived.by(() => {
    const base = libraryCopyMatcher(filter, installedOnly, sourceFilter);
    const platform = platformCopyMatcher(libraryPlatform);
    if (!platform) return base;
    return base ? (copy: Game["copies"][number]) => base(copy) && platform(copy) : platform;
  });
  let detailsCopyScopeId = $state<string | null>(null);
  let selectedVersions = $derived(
    selectedId ? versionsIndex.versions(selectedId) : [],
  );
  let selectedVersionOptions = $derived(versionOptions(selectedVersions));
  let contextMenu = $state.raw<{
    gameId: string;
    copyId?: string;
    identity: string;
    anchor: { x: number; y: number; target?: HTMLElement };
    slot?: "cover" | "hero";
  } | null>(null);
  let artworkSlot = $state<"cover" | "hero">("cover");
  let uninstallPreview = $state.raw<(() => boolean) | null>(null);
  type UninstallRequest = {
    gameId: string;
    copyId: string;
    epoch: number;
    identity: string;
    plan: api.UninstallPlan;
  };
  let uninstallRequest = $state.raw<UninstallRequest | null>(null);
  let contextGame = $derived.by(() => {
    const state = contextMenu;
    if (!state) return undefined;
    const game = gameIndex.get(state.gameId);
    if (
      !game ||
      gameContextIdentity(
        game,
        game.copies.find((c) => c.id === state.copyId),
      ) !== state.identity
    )
      return undefined;
    return {
      ...versionsIndex.withPresentation(
        presentCached(game, providers.revision),
      ),
      preferredCopy: state.copyId,
    };
  });
  let browsablePresented = $derived(
    settings.showHiddenGames
      ? presentedGames
      : presentedGames.filter((g) => !g.hidden),
  );
  let collapsedBrowsable = $derived(versionsIndex.collapse(browsablePresented));
  let libraryCounts = $derived(
    versionsIndex.counts(basePresentedGames, !!settings.showHiddenGames),
  );
  let hiddenCount = $derived(libraryCounts.hidden);
  let favoriteCount = $derived(libraryCounts.favorites);
  let selected = $derived.by(() => {
    const game = selectedId ? gameIndex.get(selectedId) : undefined;
    if (!game) return undefined;
    const presented = versionsIndex.withPresentation(
      presentCached(game, providers.revision),
    );
    const matchesCopy = detailsCopyScopeId === game.id ? scopedCopyMatcher : undefined;
    return groupsVersions(settings) || matchesCopy
      ? versionsIndex.choose([presented], matchesCopy)
      : presented;
  });
  let clockTick = $state(Date.now());
  let clockTime = $derived.by(() => {
    // A game can be added or played between periodic clock updates.
    void games;
    void clockTick;
    return Date.now();
  });
  let achievementProvider = $derived(
    selected && preferredCopy(selected)?.source === "emulated"
      ? ("retroachievements" as const)
      : ("achievements" as const),
  );
  let achievementRevision = $derived(
    achievementProvider === "retroachievements"
      ? providers.revision
      : (steamAchievementAccount?.revision ?? 0),
  );
  async function matchRetroFile() {
    const game = selected;
    const copy = game && preferredCopy(game);
    const emulation = copy?.source === "emulated" ? copy.emulation : undefined;
    if (!game || !copy || !emulation) throw new Error("Select an emulated game.");
    const expected = identity(game, "retroachievements", achievementRevision);
    const found = await api.matchRetroAchievements(
      emulation.gamePath,
      emulation.platform,
      achievementRevision,
    );
    // The game may have been removed or rematched while the lookup ran.
    if (
      !selected ||
      selected.id !== game.id ||
      identity(selected, "retroachievements", achievementRevision) !== expected
    )
      return "";
    linkRetroAchievements(game.id, copy.id, found.gameId);
    return `Linked to ${found.title}.`;
  }
  // Hundreds of games can match in one scan, so each link is saved by itself.
  function saveRetroMatch(gameId: string, set: number) {
    const game = gameIndex.get(gameId);
    const copy = game && preferredCopy(game);
    const emulation = copy?.emulation;
    if (!game || !copy || !emulation || !needsRetroMatch(game)) return;
    const copies = game.copies.map((c) =>
      c === copy
        ? { ...copy, emulation: { ...emulation, retroAchievementsGameId: set } }
        : c,
    );
    games = games.map((g) => (g.id === gameId ? { ...g, copies } : g));
    if (demoMode || !api.desktop) return;
    persistence = persistence
      .catch(() => {})
      .then(() =>
        invoke<void>("link_retroachievements", {
          gameId,
          copyId: copy.id,
          gamePath: emulation.gamePath,
          set,
        }),
      )
      .catch((e) => notify(`Could not save an achievement link: ${e}`, true));
  }
  function linkRetroAchievements(
    gameId: string,
    copyId: string,
    id: number | undefined,
  ) {
    const game = gameIndex.get(gameId);
    const copy = game?.copies.find((copy) => copy.id === copyId);
    if (
      !game ||
      copy?.source !== "emulated" ||
      !copy.emulation ||
      copy.emulation.retroAchievementsGameId === id
    )
      return;
    const updated = {
      ...copy,
      emulation: { ...copy.emulation, retroAchievementsGameId: id },
    };
    const summary = document.getElementById("retro-achievement-match-summary");
    const active = document.activeElement;
    const restoreFocus = active && summary?.parentElement?.contains(active);
    updateGame(gameId, {
      copies: game.copies.map((c) => (c === copy ? updated : c)),
    });
    if (restoreFocus && selected) {
      const expected = identity(selected, "retroachievements", achievementRevision);
      // The link change remounts the keyed achievements panel.
      void tick().then(() => {
        if (
          !active.isConnected &&
          document.activeElement === document.body &&
          selected &&
          identity(selected, "retroachievements", achievementRevision) === expected
        )
          document.getElementById("retro-achievement-match-summary")?.focus();
      });
    }
  }
  let resolvedCollections = $derived(
    resolveCollections(collections, presentedGames, clockTime),
  );
  let folderCounts = $derived.by(() => {
    const index = gameIndex;
    const showHidden = settings.showHiddenGames;
    if (!groupsVersions(settings))
      return collectionCounts(resolvedCollections, (id) => {
        if (showHidden) return index.has(id);
        const game = index.get(id);
        return !!game && !game.hidden;
      });
    return new Map(
      resolvedCollections.map((c) => [
        c.id,
        versionsIndex.count(
          [...new Set(c.gameIds)]
            .map((id) => index.get(id))
            .filter((g): g is Game => !!g && (!!showHidden || !g.hidden)),
        ),
      ]),
    );
  });
  let activeCollectionHasGames = $derived(
    resolvedCollections
      .find((c) => c.id === activeCollection?.id)
      ?.gameIds.some((id) => gameIndex.has(id)) ?? false,
  );
  let browsingActivity = $derived(homeShelfFilter === "activity");
  let browsingOrderedShelf = $derived(
    browsingActivity || homeShelfFilter === "added" || homeShelfFilter === "queue",
  );
  const homeShelfSorts: Record<string, string> = {
    activity: "home-activity",
    queue: "queue",
    added: "added",
    released: "year",
    short: "hltb-asc",
    long: "hltb-desc",
  };
  let emulatedSystems = $derived(
    filter === "emulated"
      ? consoleCounts(
          presentedGames.filter((g) => !g.hidden || settings.showHiddenGames),
        )
      : [],
  );
  // A system whose last game was removed no longer has a chip to clear it with.
  $effect(() => {
    if (
      filter === "emulated" &&
      systemFilter &&
      !emulatedSystems.some((s) => s.id === systemFilter)
    )
      systemFilter = "";
  });
  let emulatedRecent = $derived(
    filter === "emulated"
      ? recentlyPlayed(
          presentedGames.filter((g) => !g.hidden || settings.showHiddenGames),
          systemFilter,
          kindFilter,
          (g) =>
            groupsVersions(settings) ? `${consoleOf(g)}:${romBase(g) || g.id}` : g.id,
        )
      : [],
  );
  let usesScopedSort = $derived(homeShelfFilter !== null || filter === "recent");
  let librarySort = $derived(usesScopedSort ? scopedSort : sort);
  let queryWords = $derived(searchWords(query));
  let searchActive = $derived(queryWords.length > 0);
  let matchShelfVersions = $derived(
    homeShelfFilter !== null &&
      groupsVersions(settings) &&
      (installedOnly || !!sourceFilter || !!tagFilter || searchActive),
  );
  // Keep the shelf's rank when a matching version has different release or
  // playtime metadata. Recently Played still sorts by the active play source.
  let preservesShelfOrder = $derived(
    homeShelfFilter !== null &&
      (browsingOrderedShelf || matchShelfVersions) &&
      librarySort === homeShelfSorts[homeShelfFilter],
  );
  let collapseLibraryVersions = $derived(
    groupsVersions(settings) && (!browsingOrderedShelf || matchShelfVersions),
  );
  let scopedGames = $derived.by(() => {
    const shelf = homeShelfFilter
      ? homeShelves.find((row) => row.id === homeShelfFilter)
      : undefined;
    let scope = presentedGames;
    if (browsingOrderedShelf || matchShelfVersions) {
      const ranked = shelf?.games ?? [];
      // Match all versions within each shelf group. In the ordered shelves,
      // carry the group's addition date into the matching versions.
      scope = matchShelfVersions
        ? ranked.flatMap((game) => {
            const members = versionsIndex.members(game.id);
            if (members.length < 2) return game;
            return members.map((member) => {
              if (browsingOrderedShelf && member.id === game.id) return game;
              const candidate = versionsIndex.withPresentation(member);
              return !browsingOrderedShelf || candidate.addedAt === game.addedAt
                ? candidate
                : { ...candidate, addedAt: game.addedAt };
            });
          })
        : ranked;
    } else if (homeShelfFilter) {
      const members = new Set(shelf?.games.map((g) => g.id));
      scope = presentedGames.filter((g) => members.has(g.id));
    }
    if (filter === "emulated" && (systemFilter || kindFilter))
      scope = scope.filter((g) => inConsoleView(g, systemFilter, kindFilter));
    if (statusFilter)
      scope = scope.filter((g) => matchesProgress(g.status, minutesOf(g), statusFilter));
    if (libraryPlatform !== "both")
      scope = scope.filter((g) => onPlatform(g, libraryPlatform));
    if (ratingFilter)
      scope = scope.filter((g) =>
        ratingFilter < 0 ? !g.userRating : (g.userRating ?? 0) >= ratingFilter,
      );
    return matchGames(
      scope,
      filter,
      "",
      installedOnly,
      tagFilter,
      isCollectionFilter(filter) ? resolvedCollections : undefined,
      !!settings.showHiddenGames,
      sourceFilter,
      activitySource,
    );
  });
  // Filtering a stable sort preserves order. Duplicate groups still need to
  // choose their representative from the matching entries before sorting.
  let orderedScope = $derived(
    collapseLibraryVersions || preservesShelfOrder
      ? scopedGames
      : sortGames(scopedGames, librarySort, activitySource),
  );
  // A scope or indexed game edit replaces the search and its previous results.
  let searchScope = $derived(
    narrowGameSearch(
      orderedScope.map((game) => ({ game, text: searchIndex(game).text })),
    ),
  );
  let matchingGames = $derived(
    queryWords.length ? searchScope(queryWords) : orderedScope,
  );
  let filtered = $derived.by(() => {
    const matchesCopy = scopedCopyMatcher;
    if (!collapseLibraryVersions) {
      if (!matchesCopy) return matchingGames;
      return matchingGames.map((game) =>
        game.copies.length > 1 ? versionsIndex.choose([game], matchesCopy) : game,
      );
    }
    const collapsed = versionsIndex.collapse(matchingGames, matchesCopy);
    return preservesShelfOrder
      ? collapsed
      : sortGames(collapsed, librarySort, activitySource);
  });
  const homeScrolls = new Map<string, number>();
  const buildHomeShelves = createHomeShelfBuilder();
  let detailsOrigin = $state<"home" | "library">("home");
  let detailsFromSearch = false;
  let homeGames = $derived.by(() => {
    if (!groupsVersions(settings)) return collapsedBrowsable;
    return collapsedBrowsable.map((g) => {
      const members = versionsIndex.members(g.id);
      const addedAt = members.reduce(
        (oldest, member) => Math.min(oldest, member.addedAt),
        g.addedAt,
      );
      return addedAt === g.addedAt ? g : { ...g, addedAt };
    });
  });
  let homeCollectionGames = $derived.by(() => {
    const lists = homeCollectionMembers(browsablePresented, resolvedCollections);
    if (groupsVersions(settings)) {
      for (const [id, members] of lists)
        lists.set(id, versionsIndex.collapse(members));
    }
    return lists;
  });
  // Version groups stay on Home when any of their copies is on the chosen side.
  let onHomePlatform = $derived((game: Game) =>
    groupsVersions(settings)
      ? versionsIndex.members(game.id).some((m) => onPlatform(m, platformView)) ||
        onPlatform(game, platformView)
      : onPlatform(game, platformView),
  );
  let shownHomeGames = $derived(
    platformView === "both" ? homeGames : homeGames.filter(onHomePlatform),
  );
  let shownHomeCollectionGames = $derived(
    platformView === "both"
      ? homeCollectionGames
      : new Map(
          [...homeCollectionGames].map(([id, members]) => [id, members.filter(onHomePlatform)]),
        ),
  );
  let defaultHomeShelves = $derived(
    buildHomeShelves(
      shownHomeGames,
      resolvedCollections,
      clockTime,
      shownHomeCollectionGames,
    ),
  );
  let queue = $derived(settings.extras?.queue ?? []);
  let queueShelf = $derived(queuedGames(queue, shownHomeGames, (id) => versionsIndex.members(id)));
  let homeShelves = $derived(
    orderHomeShelves(
      queueShelf.length
        ? [
            { id: "queue", title: "Play Next", description: "Your lined-up games, in order", games: queueShelf },
            ...defaultHomeShelves,
          ]
        : defaultHomeShelves,
      settings.homeRowOrder,
    ),
  );
  let homeOrderChanged = $derived(
    homeShelves
      .filter((shelf) => shelf.id !== "queue")
      .some((shelf, index) => shelf !== defaultHomeShelves[index]),
  );
  function showStats() {
    closeModal();
    selectedId = null;
    page = "stats";
    window.history.replaceState({}, "");
  }
  // The chosen genre stays put while moving between pages.
  let storeGenres = $state<Genre[]>(["all"]);
  let storeFilter = $state<StoreFilter>({ mode: "all", price: "all" });
  let storeQuery = $state("");
  let ownedInStore = $derived(ownedMatcher(page === "store" ? games : []));
  // A string, so unrelated library updates do not ask for recommendations again.
  let playedForStore = $derived(
    page === "store" ? recentlyPlayedIds(games).join(",") : "",
  );
  // Installs and updates run in the store's own client; this watches them.
  let observedDownloads = $state.raw<ObservedDownload[]>([]);
  let downloadRequests = $state.raw<DownloadRequest[]>([]);
  let downloadClock = $state(Date.now());
  let downloadRowsNow = $derived(
    mergeDownloads(observedDownloads, downloadRequests, games, downloadClock),
  );
  let downloadsInFlight = $derived(inFlight(downloadRowsNow).length);
  $effect(() => publishDownloads(demoMode ? [] : downloadRowsNow));
  $effect(() => {
    if (!ready || demoMode || !api.desktop) return;
    const busyNow = downloadsInFlight > 0 || page === "downloads";
    let stopped = false;
    const folders = $state.snapshot(settings.libraryFolders ?? {});
    const poll = async () => {
      try {
        const found = await api.scanDownloads(folders);
        if (!stopped) observedDownloads = found;
      } catch {
        // A failed read must never disturb the library; keep the last picture.
      }
      downloadClock = Date.now();
    };
    void poll();
    const timer = setInterval(() => void poll(), busyNow ? 2_000 : 15_000);
    return () => {
      stopped = true;
      clearInterval(timer);
    };
  });
  function showDownloads() {
    closeModal();
    selectedId = null;
    webPage = null;
    page = "downloads";
    window.history.replaceState({}, "");
  }
  function startDownload(row: DownloadRow) {
    if (row.source !== "steam") return;
    api
      .steamDownloadAction(row.sourceId, "start")
      .then(() => notify(`Asked Steam to ${row.state === "paused" ? "resume" : "update"} ${row.title}.`))
      .catch((e) => notify(String(e), true));
  }
  function showSteamDownloads() {
    api.steamDownloadAction("0", "show").catch((e) => notify(String(e), true));
  }
  function showStore() {
    closeModal();
    selectedId = null;
    webPage = null;
    page = "store";
    window.history.replaceState({}, "");
  }
  let bigPicture = $state(false);
  let bigPictureView = $state<ReturnType<typeof BigPicture>>();
  let bigPictureShelves = $derived.by(() => {
    if (!bigPicture) return [];
    const shelves =
      platformView === "both"
        ? homeShelves
        : [
            {
              id: "queue",
              title: "Play Next",
              description: "Your lined-up games, in order",
              games: queuedGames(queue, homeGames, (id) => versionsIndex.members(id)),
            },
            ...createHomeShelfBuilder()(homeGames, resolvedCollections, clockTime, homeCollectionGames),
          ].filter((s) => s.id !== "queue" || s.games.length);
    const pick = (id: string) => shelves.find((s) => s.id === id);
    const all = [...homeGames].sort((a, b) => shownTitle(a).localeCompare(shownTitle(b)));
    return [
      pick("queue"),
      pick("playing"),
      { id: "recent", title: "Recent", games: (pick("activity")?.games ?? []).slice(0, 40) },
      { id: "favorites", title: "Favorites", games: all.filter((g) => g.favorite) },
      { id: "installed", title: "Installed", games: all.filter((g) => preferredCopy(g)?.installed) },
      { id: "all", title: "All games", games: all },
    ].filter((s): s is NonNullable<typeof s> => !!s);
  });
  function setBigPicture(on: boolean) {
    if (on === bigPicture || (on && !ready)) return;
    if (on) {
      closeModal();
      overlay = null;
      contextMenu = null;
    }
    // Game pages inside big picture borrow the selection.
    selectedId = null;
    detailsCopyScopeId = null;
    detailsFromSearch = false;
    webPage = null;
    bigPicture = on;
    if (api.desktop)
      void invoke("set_fullscreen", { on }).catch((e) =>
        notify(`Full screen could not change: ${e}`, true),
      );
  }
  let bigPictureGames = $derived(
    bigPicture ? versionsIndex.collapse(presentedGames) : [],
  );
  const bigPictureActions = {
    open: (id: string | null) => {
      selectedId = id;
      detailsCopyScopeId = null;
      detailsFromSearch = false;
    },
    play: (game: Game) => void launch(game),
    favorite: (game: Game) => favorite(game),
    hide: (game: Game) => hideGame(game),
    queue: (game: Game) => toggleQueue(game),
    rate: (id: string, value: number | undefined) => rateGame(id, value),
    status: (id: string, status: Game["status"]) => updateGame(id, { status }),
    collect: (collectionId: string, game: Game, add: boolean) =>
      add
        ? addToCollection(game.id, collectionId)
        : removeFromCollection(collectionId, versionIds(game.id)),
    link: (url: string) => void openResource(url),
    scan: () => void scan(),
    extras: (patch: NonNullable<typeof settings.extras>) => setExtras(patch),
    theme: (id: ThemeId) => setTheme(id),
    desktop: (view: "details" | "sources" | "settings" | "add" | "library", game?: Game) => {
      setBigPicture(false);
      if (view === "sources") showSources();
      else if (view === "settings") showSettings();
      else if (view === "add") openModal("add");
      else {
        page = "library";
        if (view === "details" && game) openGame(game);
      }
    },
    exit: () => setBigPicture(false),
  };
  $effect(() => {
    document.documentElement.classList.toggle("motion", settings.extras?.animations !== false);
  });
  let bootedBigPicture = false;
  $effect(() => {
    if (!ready || bootedBigPicture) return;
    bootedBigPicture = true;
    untrack(() => {
      if (settings.extras?.bigPicture?.onLaunch) setBigPicture(true);
    });
  });
  function showHome() {
    selectedId = null;
    page = "home";
    selectionMode = false;
    clearSelection();
    query = "";
    homeShelfFilter = null;
    window.history.replaceState({}, "");
  }
  function saveHomeOrder(order: string[]) {
    settings.homeRowOrder = order;
    if (!demoMode) persistSettings();
  }
  function browseHomeShelf(id: string) {
    const collection = isCollectionFilter(id);
    navigate(collection ? id : id === "played" ? "recent" : "all");
    installedOnly = false;
    void tick().then(() => libraryTitle?.focus({ preventScroll: true }));
    if (collection) return;
    homeShelfFilter = id;
    scopedSort = homeShelfSorts[id] ?? "recent";
  }
  function browseUnavailable(game: Game) {
    const copy = preferredCopy(game);
    return !copy?.installed
      ? "Install this copy to browse its files."
      : copy.available === false
        ? "This installation is unavailable. Reconnect its drive and refresh installed games."
        : !copy.installPath && !copy.executable
          ? "No installation folder is known. Refresh installed games or add its executable."
          : demoMode || !api.desktop
            ? "Browse game files in the desktop app."
            : "";
  }
  function steamUnavailable(game: Game) {
    const copy = preferredCopy(game);
    return !copy
      ? "No copy of this game is available."
      : copy.source === "steam"
        ? "This game is already in your Steam library."
        : !copy.installed
          ? "Install this copy first. Steam can only start installed games."
          : copy.available === false
            ? "This installation is unavailable. Reconnect its drive and refresh installed games."
            : "";
  }
  const steamSends = new Set<string>();
  async function sendToSteam(game: Game) {
    const original = gameIndex.get(game.id) ?? game;
    const copy = preferredCopy(original);
    if (!copy || demoMode || !api.desktop || steamSends.has(original.id)) return;
    const reason = steamUnavailable(original);
    if (reason) return notify(reason, true);
    steamSends.add(original.id);
    const identity = artworkIdentity(original);
    try {
      await persistence;
      const message = await api.sendToSteam(
        original.id,
        copy.id,
        selectedArtwork(original, "cover")?.url ?? original.cover,
        selectedArtwork(original, "hero")?.url ?? original.hero,
      );
      const latest = gameIndex.get(original.id);
      notify(
        latest && artworkIdentity(latest) === identity
          ? message
          : `${message} The game changed while it was being sent, so send it again to update Steam.`,
      );
    } catch (error) {
      notify(String(error).replace(/^Error: /, ""), true);
    } finally {
      steamSends.delete(original.id);
    }
  }
  function uninstallUnavailable(game: Game) {
    const copy = preferredCopy(game);
    return demoMode || !api.desktop
      ? "Uninstall from your desktop library."
      : !copy?.installed
        ? "This version is not installed."
        : copy.available === false
          ? "This installation is unavailable."
          : copy.emulation || copy.source === "emulated"
            ? "ROM files are managed with Browse Game Files; the shared emulator is kept."
            : "";
  }
  function showGameContext(
    event: MouseEvent,
    game: Game,
    slot?: "cover" | "hero",
  ) {
    if (slot && (event.target as Element).closest("button,a,select,input"))
      return;
    event.preventDefault();
    event.stopPropagation();
    const target = event.currentTarget as HTMLElement,
      rect = target.getBoundingClientRect();
    contextMenu = {
      gameId: game.id,
      copyId: preferredCopy(game)?.id,
      identity: gameContextIdentity(game, preferredCopy(game)),
      anchor: {
        x: event.clientX || rect.left + 12,
        y: event.clientY || rect.top + 12,
        target,
      },
      slot,
    };
  }
  function editGameDetails(game: Game) {
    if (selectedId !== game.id) openGame(game);
    openModal("edit");
  }
  function saveDetails(before: DetailDraft, after: DetailDraft) {
    const stored = selectedId ? gameIndex.get(selectedId) : undefined;
    if (stored) {
      const patch = detailPatch(stored, before, after);
      if (Object.keys(patch).length) {
        updateGame(stored.id, patch);
        notify("Game details saved.");
      }
    }
    closeModal();
  }
  function minutesOf(game: Game) {
    const all = versionsIndex.members(game.id);
    return playMinutesAcross(all.length ? all : [game]);
  }
  // Search can only say what it is not showing if it looks at hidden games too.
  let hiddenMatches = $derived(
    queryWords.length && filter !== "hidden" && !settings.showHiddenGames
      ? matchGames(presentedGames.filter((g) => g.hidden), "all", query, false, "", [], true).length
      : 0,
  );
  function showHiddenMatches() {
    const current = query;
    navigate("hidden");
    query = current;
    void tick().then(() => searchInput?.focus());
  }
  let canSaveFilter = $derived(
    !demoMode &&
      !homeShelfFilter &&
      (filter === "all" || (sources as readonly string[]).includes(filter)) &&
      !!(queryWords.length || tagFilter || sourceFilter || statusFilter || ratingFilter),
  );
  function saveFilterAsCollection() {
    const source = sourceFilter || (filter === "all" ? "" : filter);
    const name = [
      query.trim(),
      tagFilter ? activeTagLabel : "",
      source ? sourceNames[source as Source] : "",
      statusFilter ? progressNames[statusFilter] : "",
      ratingFilter ? (ratingFilter < 0 ? "Not rated" : `${ratingFilter}+ stars`) : "",
    ]
      .filter(Boolean)
      .join(" · ")
      .slice(0, 80);
    collectionDraft = {
      id: crypto.randomUUID(),
      name,
      gameIds: [],
      rule: {
        mode: "filter",
        groupId: "filter",
        groups: [],
        filter: validateFilter({
          query,
          tag: tagFilter,
          source,
          status: statusFilter,
          rating: ratingFilter,
          installed: installedOnly,
          platform: libraryPlatform === "both" ? undefined : libraryPlatform,
        }),
      },
    };
    openModal("collection");
  }
  const progressNames: Record<string, string> = {
    unplayed: "Not started",
    played: "Played, no status",
    playing: "Playing",
    "on-hold": "On hold",
    completed: "Completed",
  };
  async function restoreFromFailure() {
    if (busy || demoMode || !api.desktop) return;
    busy = "backup";
    try {
      // The library never opened, so there is nothing to save over the backup.
      const count = await invoke<number | null>("restore_backup");
      if (count === null) return;
      enrichmentQueue.clear();
      scraped.clear();
      await loadLibrary();
      if (!loadError) notify(`Restored ${count} games from your backup.`);
    } catch (e) {
      notify(String(e), true);
    } finally {
      busy = "";
    }
  }
  // Text size is the webview's own zoom, so menus and dialogs stay aligned.
  // Big picture has its own size setting.
  let textScale = $derived(
    textScales.includes(settings.extras?.textScale ?? 1) ? (settings.extras?.textScale ?? 1) : 1,
  );
  $effect(() => {
    const scale = bigPicture ? 1 : textScale;
    if (!api.desktop) return;
    void getCurrentWebview()
      .setZoom(scale)
      .catch(() => {});
  });
  function editArtwork(game: Game, slot: "cover" | "hero" = "cover") {
    if (selectedId !== game.id) openGame(game);
    artworkSlot = slot;
    openModal("artwork");
  }
  function fixMatch(game: Game) {
    if (selectedId !== game.id) openGame(game);
    metadataId = String(game.metadataId ?? "");
    openModal("metadata");
  }
  type InstallationCheck = {
    confirmedCopies: Set<string>;
    laterScan?: Promise<void>;
    laterSteamRefresh?: Promise<void>;
  };
  const installWatch = new InstallationWatch((id) => gameIndex.get(id));
  let checkingInstalls = $state(false);
  let lastInstallCheck = 0;
  let lastSteamInstallCheck = 0;
  let activeDiscoveryCheck: InstallationCheck | undefined;
  let hasSteamCopy = $derived(
    games.some((game) => game.copies.some((copy) => copy.source === "steam")),
  );
  async function refreshInstalls() {
    const now = Date.now();
    if (
      checkingInstalls ||
      busy ||
      demoMode ||
      !api.desktop ||
      !ready
    )
      return;
    const folderPaths = settings.libraryFolders ?? {};
    const folders = JSON.stringify(folderPaths);
    // A successful check saves the library, including its settings.
    if (folders !== JSON.stringify(savedLibraryFolders)) return;
    const requested =
      now - lastInstallCheck >= 30_000 ? installWatch.pending(now) : [];
    // Steam installs can start in Steam itself, without a launcher watch.
    const checkSteam = now - lastSteamInstallCheck >= 60_000 && hasSteamCopy;
    if (!requested.length && !checkSteam) return;
    const sources = new Set(requested.map(({ watch }) => watch.source));
    if (checkSteam) {
      sources.add("steam");
      lastSteamInstallCheck = now;
    }
    const before = games;
    const epoch = libraryEpoch;
    const check: InstallationCheck = { confirmedCopies: new Set() };
    activeDiscoveryCheck = check;
    checkingInstalls = true;
    if (requested.length) lastInstallCheck = now;
    const olderMissingCheck = checkSteam ? activeInstallationCheck : undefined;
    let finishSteamRefresh: (() => void) | undefined;
    if (olderMissingCheck) {
      olderMissingCheck.laterSteamRefresh = new Promise<void>((resolve) => {
        finishSteamRefresh = resolve;
      });
    }
    try {
      const report = await api.scanInstalled(folderPaths, [...sources]);
      // Give the newer manual scan the first chance to apply its evidence.
      if (report.games.length && check.laterScan) await check.laterScan;
      if (
        epoch !== libraryEpoch ||
        demoMode ||
        folders !== JSON.stringify(settings.libraryFolders ?? {}) ||
        folders !== JSON.stringify(savedLibraryFolders)
      )
        return;
      const discoveries = check.confirmedCopies.size
        ? report.games.map((game) => {
            const copies = game.copies.filter((copy) => !check.confirmedCopies.has(copy.id));
            return copies.length === game.copies.length ? game : { ...game, copies };
          })
        : report.games;
      const watched = requested.length
        ? installWatch.apply(games, discoveries, requested)
        : games;
      const steam = checkSteam
        ? currentDiscoveries(before, discoveries.filter((game) =>
            game.copies.length > 0 && game.copies.every((copy) =>
              copy.source === "steam" && copy.installed && copy.available !== false,
            ),
          ))
        : [];
      if (olderMissingCheck && olderMissingCheck === activeInstallationCheck) {
        // An unchanged Steam result still confirms that the copy is present.
        for (const game of steam)
          for (const copy of game.copies)
            olderMissingCheck.confirmedCopies.add(copy.id);
      }
      const updated = mergeDiscovered(watched, steam, {
        addNewGames: false,
        updateArtwork: false,
      });
      if (updated !== games) {
        const foundWatchedInstall = watched !== games;
        games = updated;
        persist();
        if (foundWatchedInstall)
          notify("Installation detected. Your library is ready to play.");
      }
    } catch {
      /* Keep the last known state and retry on the next bounded check. */
    } finally {
      activeDiscoveryCheck = undefined;
      checkingInstalls = false;
      finishSteamRefresh?.();
    }
  }
  const pendingUninstalls = new Map<
    string,
    { gameId: string; copyId: string; startedAt: number }
  >();
  let checkingInstallations = false;
  let queuedInstallationCheckEpoch: number | undefined;
  let activeInstallationCheck: InstallationCheck | undefined;
  async function refreshUninstalls(all = false) {
    if (demoMode || !api.desktop || !ready) return;
    if (checkingInstallations) {
      if (all) queuedInstallationCheckEpoch = libraryEpoch;
      return;
    }
    for (const [key, job] of pendingUninstalls) {
      if (
        Date.now() - job.startedAt >= 30 * 60_000 ||
        !gameIndex
          .get(job.gameId)
          ?.copies.some((c) => c.id === job.copyId && c.installed)
      )
        pendingUninstalls.delete(key);
    }
    if (!all && !pendingUninstalls.size) return;
    const epoch = libraryEpoch;
    checkingInstallations = true;
    try {
      // The native probe reads SQLite, including games just added by a scan.
      let write: typeof persistence;
      do {
        write = persistence;
        await write;
      } while (epoch === libraryEpoch && write !== persistence);
      if (epoch !== libraryEpoch || demoMode || failedWrites.has("library")) return;
      const copies = all
        ? games.flatMap((g) =>
            g.copies
              .filter((c) => c.installed && !c.emulation)
              .map((c) => ({ gameId: g.id, copyId: c.id })),
          )
        : [...pendingUninstalls.values()].filter(
            (v) => Date.now() - v.startedAt < 30 * 60_000,
          );
      if (!copies.length) return;
      const gamesAtCheck = gameIndex;
      const check: InstallationCheck = {
        confirmedCopies: new Set(),
      };
      activeInstallationCheck = check;
      const statuses = await api.checkInstallations(copies);
      // A newer Steam refresh can confirm an installation even without a write.
      if (check.laterSteamRefresh && statuses.some(({ copy }) => copy.source === "steam"))
        await check.laterSteamRefresh;
      // Give a newer manual scan the same chance to confirm its installations.
      if (statuses.length && check.laterScan) await check.laterScan;
      if (epoch !== libraryEpoch || demoMode || !statuses.length) return;
      // Applying these results saves a full snapshot. A failed folder edit
      // should still require an explicit retry.
      if (JSON.stringify(settings.libraryFolders ?? {}) !== JSON.stringify(savedLibraryFolders))
        return;
      const currentGames = gameIndex;
      const missing = new Map<string, Set<string>>();
      for (const { gameId, copy: reported } of statuses) {
        if (check.confirmedCopies.has(reported.id)) continue;
        const original = gamesAtCheck.get(gameId);
        const current = currentGames.get(gameId);
        const originalCopy = original?.copies.find((c) => c.id === reported.id);
        const currentCopy = current?.copies.find((c) => c.id === reported.id);
        if (
          !original || !current || !originalCopy || !currentCopy?.installed ||
          // A scan can refresh the installation size without moving the game.
          originalCopy.installSizeBytes !== currentCopy.installSizeBytes ||
          gameContextIdentity(original, originalCopy) !== gameContextIdentity(current, currentCopy) ||
          currentCopy.source !== reported.source ||
          currentCopy.sourceId !== reported.sourceId ||
          currentCopy.installPath !== reported.installPath ||
          currentCopy.executable !== reported.executable
        )
          continue;
        let copyIds = missing.get(gameId);
        if (!copyIds) missing.set(gameId, (copyIds = new Set()));
        copyIds.add(currentCopy.id);
        pendingUninstalls.delete(versionKey(gameId, currentCopy.id));
      }
      if (!missing.size) return;
      games = games.map((game) => {
        const copyIds = missing.get(game.id);
        if (!copyIds) return game;
        const copies = game.copies.map((copy) =>
          copyIds.has(copy.id)
            ? { ...copy, installed: false, installSizeBytes: undefined }
            : copy,
        );
        return { ...game, copies };
      });
      persist();
    } catch {
      /* A failed source probe keeps the known installation evidence. */
    } finally {
      activeInstallationCheck = undefined;
      checkingInstallations = false;
      const queuedEpoch = queuedInstallationCheckEpoch;
      queuedInstallationCheckEpoch = undefined;
      if (queuedEpoch === libraryEpoch) void refreshUninstalls(true);
    }
  }
  function clearUninstallPreview() {
    uninstallPreview = null;
    busy = "";
  }
  $effect(() => {
    if (uninstallPreview && !uninstallPreview()) clearUninstallPreview();
  });
  async function prepareUninstall(game: Game) {
    const copy = preferredCopy(game);
    const original = gameIndex.get(game.id);
    if (busy || modal || !copy || !original || uninstallUnavailable(game))
      return;
    const scope = { page, filter, selectedId, epoch: libraryEpoch };
    const originalCopy = original.copies.find((candidate) => candidate.id === copy.id);
    if (!originalCopy) return;
    const identity = gameContextIdentity(original, originalCopy);
    const current = () => {
      if (
        uninstallPreview !== current ||
        scope.epoch !== libraryEpoch ||
        demoMode ||
        scope.page !== page ||
        scope.filter !== filter ||
        scope.selectedId !== selectedId ||
        modal
      )
        return false;
      if (
        scope.selectedId &&
        (selected?.id !== game.id || preferredCopy(selected)?.id !== copy.id)
      )
        return false;
      const latest = gameIndex.get(game.id);
      return (
        !!latest &&
        identity === gameContextIdentity(
          latest,
          latest.copies.find((candidate) => candidate.id === copy.id),
        )
      );
    };
    uninstallPreview = current;
    busy = `uninstall-plan:${game.id}`;
    try {
      await persistence;
      if (!current()) return;
      if (failedWrites.has("library"))
        throw new Error("Retry saving your library before preparing to uninstall.");
      const plan = await api.planUninstall(game.id, copy.id);
      if (!current()) return;
      uninstallRequest = {
        gameId: game.id,
        copyId: copy.id,
        epoch: scope.epoch,
        identity,
        plan,
      };
      openModal("uninstall");
    } catch (e) {
      if (current()) notify(String(e), true);
    } finally {
      if (uninstallPreview === current) clearUninstallPreview();
    }
  }
  function uninstallIdentityCurrent(request: UninstallRequest) {
    if (demoMode || libraryEpoch !== request.epoch) return false;
    const game = gameIndex.get(request.gameId);
    const copy = game?.copies.find((candidate) => candidate.id === request.copyId);
    return !!game && !!copy &&
      gameContextIdentity(game, copy) === request.identity;
  }
  $effect(() => {
    if (modal === "uninstall" && uninstallRequest &&
        !uninstallIdentityCurrent(uninstallRequest)) closeModal();
  });
  async function confirmUninstall() {
    const request = uninstallRequest;
    if (!request || busy || modal !== "uninstall") return;
    const dialogIsCurrent = () =>
      modal === "uninstall" && uninstallRequest === request;
    busy = `uninstall:${request.gameId}`;
    formError = "";
    try {
      await persistence;
      if (!dialogIsCurrent() || !uninstallIdentityCurrent(request)) return;
      if (failedWrites.has("library"))
        throw new Error("Close this dialog and retry saving your library before opening the uninstaller.");
      const message = await api.uninstallGame(
        request.gameId,
        request.copyId,
        request.plan.token,
      );
      if (!uninstallIdentityCurrent(request)) return;
      pendingUninstalls.set(versionKey(request.gameId, request.copyId), {
        gameId: request.gameId,
        copyId: request.copyId,
        startedAt: Date.now(),
      });
      if (dialogIsCurrent()) {
        closeModal();
        notify(message);
      }
    } catch (e) {
      if (dialogIsCurrent() && uninstallIdentityCurrent(request))
        formError = String(e);
    } finally {
      busy = "";
    }
  }
  function chooseVersion(key: string) {
    const version = selectedVersionOptions.find((v) => v.key === key);
    if (!version || !selectedId) return;
    const copyId = version.copy.id;
    const choice = { gameId: version.game.id, copyId, selectedAt: Date.now() };
    const preferences = { ...settings.versionPreferences };
    for (const member of versionsIndex.members(selectedId))
      preferences[member.id] = choice;
    settings.versionPreferences = preferences;
    games = games.map((g) =>
      g.id === version.game.id ? { ...g, preferredCopy: copyId } : g,
    );
    detailsCopyScopeId = null;
    selectedId = version.game.id;
    window.history.replaceState(
      { slopGame: selectedId, slopSearch: detailsFromSearch },
      "",
    );
    persist();
  }
  let groupingMode = $derived(
    settings.libraryGrouping !== "smart" &&
      groupOptions.some(([id]) => id === settings.libraryGrouping)
      ? settings.libraryGrouping!
      : ("none" as GroupMode),
  );
  let grouped = $derived(
    groupingMode === "none"
      ? []
      : groupGames(
          filtered,
          groupingMode,
          settings.smartGroups ?? [],
          clockTime,
        ),
  );
  let gridOrder = $derived(
    grouped.length ? grouped.flatMap((group) => group.games) : filtered,
  );
  function groupSearchText(value: string) {
    return searchText(value).trim().replace(/\s+/g, " ");
  }
  let groupOptionsForJump = $derived(
    grouped.map((group) => ({
      key: group.id,
      label: group.name,
      searchKey: groupSearchText(group.name),
      count: group.games.length,
    })),
  );
  let libraryGrid = $state<ReturnType<typeof VirtualGrid>>();
  async function jumpToLibraryGroup(id: string) {
    closeModal();
    await tick();
    await libraryGrid?.jumpToGroup(id);
  }
  let enrichmentPolicy = $derived.by(() => {
    const background = JSON.stringify([
      steamAchievementAccount?.revision,
      steamAchievementAccount?.connected,
      steamAchievementAccount?.reconnectRequired,
      providers.revision,
      providers.igdbConfigured,
      providers.steamGridDbConfigured,
      providers.screenScraperConfigured,
      providers.launchboxInstalled,
      providers.retroAchievementsConfigured,
      settings.autoFillGaps,
      manualMetadataRevision,
    ]);
    const restoring = restoringIds;
    const group = ratingDetailIds;
    const active = selectedId;
    const reviews = background + ":reviews";
    const details = JSON.stringify([
      background, group.has(active ?? ""), modal === "metadata",
      modal === "artwork" ? artworkRequests : null,
    ]);
    // Opening details changes achievement and review eligibility only for the
    // selected copy and its editions. Keep other games' cached decisions.
    return (id: string) => {
      const policy = id === active ? details : group.has(id) ? reviews : background;
      return restoring.has(id) ? policy + ":restoring" : policy;
    };
  });
  function newSmartCollection() {
    smartCollectionDraft = undefined;
    openModal("grouping");
  }
  let tags = $derived(tagOptions(libraryTags(browsablePresented)));
  let activeTag = $derived(
    tagFilter ? tags.find((tag) => tag.key === tagFilter) : undefined,
  );
  let activeTagLabel = $derived(activeTag?.label ?? tagFilter);
  let failedCovers = $derived.by(() => {
    void $artworkCatalogState;
    return api.failedArtwork();
  });
  let title = $derived(
    homeShelfFilter
      ? (homeShelves.find((s) => s.id === homeShelfFilter)?.title ?? "Library")
      : isCollectionFilter(filter)
        ? (activeCollection?.name ?? "Collection")
        : filter === "all"
          ? "Library"
          : filter === "recent"
            ? "Recently played"
            : filter === "favorites"
              ? "Favorites"
              : filter === "hidden"
                ? "Hidden Games"
                : sourceNames[filter],
  );
  async function openResource(url: string) {
    try {
      await api.openResource(url);
    } catch (e) {
      notify(`Could not open link: ${e}`, true);
    }
  }
  function notify(message: string, error = false, undo?: () => void) {
    toast = message;
    toastError = error;
    toastUndo = undo;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = ""), 6500);
  }
  const failedWrites = new Set<string>();
  function saved(scopes: string[] = [], full = false) {
    if (full) failedWrites.clear();
    else for (const scope of scopes) failedWrites.delete(scope);
    saveStatus = failedWrites.size ? "error" : "saved";
  }
  function failed(scopes: string[]) {
    for (const scope of scopes) failedWrites.add(scope);
    saveStatus = "error";
  }
  // All writes join `persistence`: metadata, flags and full snapshots must
  // reach SQLite in UI order so an older snapshot cannot undo a newer edit.
  function flushEnrichment() {
    clearTimeout(enrichmentSaveTimer);
    enrichmentSaveTimer = undefined;
    lastEnrichmentSave = Date.now();
    if (demoMode || !ready) {
      dirtyEnrichment.clear();
      dirtyMetadataAttempts.clear();
      return;
    }
    const full = new Set(dirtyEnrichment);
    const ids = [...new Set([...dirtyEnrichment, ...dirtyMetadataAttempts])];
    dirtyEnrichment.clear();
    dirtyMetadataAttempts.clear();
    if (!ids.length) return;
    const updates = $state.snapshot(
      ids
        .map((id) => {
          const game = gameIndex.get(id);
          return game && (full.has(id) ? game : metadataAttemptPatch(game));
        })
        .filter((g): g is Game => !!g),
    );
    saveStatus = "saving";
    persistence = persistence
      .catch(() => {})
      .then(() => api.saveEnrichment(updates))
      .then(() => {
        saved(ids.map((id) => `metadata:${id}`));
      })
      .catch((e) => {
        for (const id of ids) dirtyEnrichment.add(id);
        failed(ids.map((id) => `metadata:${id}`));
        notify(`Could not save metadata: ${e}`, true);
      });
  }
  function persist() {
    scraped.flush();
    clearTimeout(notesSaveTimer);
    notesSaveTimer = undefined;
    if (demoMode || !ready) return;
    dirtyEnrichment.clear();
    dirtyMetadataAttempts.clear();
    clearTimeout(enrichmentSaveTimer);
    enrichmentSaveTimer = undefined;
    saveStatus = "saving";
    // Svelte's snapshot already detaches reactive state. A second deep clone
    // doubles allocation for every edit/import in a large library.
    const snapshot = $state.snapshot({ games, settings });
    const epoch = libraryEpoch;
    persistence = persistence
      .catch(() => {})
      .then(() => api.saveLibrary(snapshot))
      .then(() => {
        saved([], true);
        recordSavedFolders(snapshot.settings.libraryFolders, epoch);
      })
      .catch((e) => {
        failed(["library"]);
        notify(`Could not save your library: ${e}`, true);
      });
  }
  /** Saves a removal by id. A full save copies every game and stalls a large library. */
  function persistRemoval(ids: string[]) {
    if (demoMode || !ready) return;
    scraped.flush();
    for (const id of ids) {
      dirtyEnrichment.delete(id);
      dirtyMetadataAttempts.delete(id);
    }
    saveStatus = "saving";
    persistence = persistence
      .catch(() => {})
      .then(() => api.removeGames(ids))
      .then(() => saved())
      .catch((e) => {
        failed(["library"]);
        notify(`Could not save your library: ${e}`, true);
      });
    // Collections may have lost the game.
    persistSettings();
  }
  function persistSettings() {
    if (demoMode || !ready) return;
    saveStatus = "saving";
    const snapshot = $state.snapshot(settings);
    const epoch = libraryEpoch;
    persistence = persistence
      .catch(() => {})
      .then(() => api.saveSettings(snapshot))
      .then(() => {
        saved(["settings", "theme"]);
        recordSavedFolders(snapshot.libraryFolders, epoch);
      })
      .catch((e) => {
        failed(["settings"]);
        notify(`Could not save settings: ${e}`, true);
      });
  }
  function retryPendingSave() {
    if (toastError && toast.startsWith("Could not save ")) toast = "";
    if (demoMode || (failedWrites.size === 1 && failedWrites.has("theme")))
      setTheme(settings.theme);
    else if (
      failedWrites.has("settings") &&
      [...failedWrites].every((scope) => scope === "settings" || scope === "theme")
    )
      persistSettings();
    else persist();
  }
  function updateGame(id: string, changes: Partial<Game>) {
    games = games.map((g) => (g.id === id ? { ...g, ...changes } : g));
    persist();
  }
  function updateNotes(id: string, value: string) {
    games = games.map((g) => (g.id === id ? { ...g, notes: value } : g));
    if (demoMode || !ready) return;
    saveStatus = "saving";
    clearTimeout(notesSaveTimer);
    notesSaveTimer = setTimeout(persist, 250);
  }
  function setTheme(theme: ThemeId) {
    settings.theme = theme;
    saveStatus = "saving";
    // Appearance is global, including while viewing the separate sample collection.
    persistence = persistence
      .catch(() => {})
      .then(() => api.saveTheme(theme))
      .then(() => {
        saved(["theme"]);
      })
      .catch((error) => {
        failed(["theme"]);
        notify(`Could not save your theme: ${error}`, true);
      });
  }
  function setProviderMatch(provider: ProviderMatchKey, input: HTMLInputElement) {
    const text = input.value.trim();
    switch (provider) {
      case "metacriticSlug":
        if (text && !/^[a-zA-Z0-9_-]{1,200}$/.test(text)) {
          providerMatchErrors[provider] = "Enter the slug from the Metacritic game URL.";
          return;
        }
        saveProviderMatch(input, provider, text || undefined);
        return;
      case "opencriticPath":
        if (text && !/^[1-9]\d*\/[a-zA-Z0-9_-]{1,200}$/.test(text)) {
          providerMatchErrors[provider] = "Enter the number and slug after /game/ in the OpenCritic URL.";
          return;
        }
        saveProviderMatch(input, provider, text || undefined);
        return;
      case "nexus": {
        const domain = text.toLowerCase() || undefined;
        if (domain && !/^[a-z0-9][a-z0-9-]{0,99}$/.test(domain)) {
          providerMatchErrors[provider] = "Enter the game name from its Nexus URL, or leave it blank.";
          return;
        }
        saveProviderMatch(input, provider, domain);
        return;
      }
      default: {
        const id = text ? Number(text) : undefined;
        if (id !== undefined && (!Number.isSafeInteger(id) || id <= 0)) {
          providerMatchErrors[provider] = "Enter a positive numeric game ID, or leave it blank.";
          return;
        }
        saveProviderMatch(input, provider, id);
      }
    }
  }
  function saveProviderMatch<Key extends ProviderMatchKey>(
    input: HTMLInputElement,
    provider: Key,
    value: NonNullable<Game["providerIds"]>[Key],
  ) {
    const game = selected;
    if (!game) return;
    delete providerMatchErrors[provider];
    input.value = value?.toString() ?? "";
    if (game.providerIds?.[provider] === value) return;
    updateGame(game.id, {
      providerIds: { ...game.providerIds, [provider]: value },
    });
  }
  async function finishGameDetails() {
    const section = dialog.querySelector<HTMLDetailsElement>("[data-provider-matches]");
    const active = document.activeElement;
    if (active instanceof HTMLInputElement && section?.contains(active)) {
      active.blur();
      await tick();
      if (modal !== "metadata") return;
    }
    const invalid = section?.querySelector<HTMLInputElement>('input[aria-invalid="true"]');
    if (section && invalid) {
      section.open = true;
      invalid.focus({ preventScroll: true });
      invalid.closest("label")?.scrollIntoView({ block: "center" });
      return;
    }
    closeModal();
  }
  /** Removes imported emulated games from the library only, with undo. Game files stay on disk. */
  function removeEmulatedGames(ids: string[]) {
    if (demoMode) return;
    const drop = new Set(
      ids.filter((id) =>
        gameIndex.get(id)?.copies.every((c) => c.source === "emulated"),
      ),
    );
    if (!drop.size) return;
    const removed = games.filter((g) => drop.has(g.id));
    const collectionsBefore = settings.collections;
    if (settings.collections)
      for (const id of drop)
        settings.collections = withoutGame(settings.collections, id);
    games = games.filter((g) => !drop.has(g.id));
    if (selectedId && drop.has(selectedId)) {
      selectedId = null;
      window.history.replaceState({}, "");
    }
    persistRemoval([...drop]);
    notify(
      `${removed.length} ${removed.length === 1 ? "game" : "games"} removed from the library. Game files were kept.`,
      false,
      () => {
        const present = new Set(games.map((g) => g.id));
        games = [...games, ...removed.filter((g) => !present.has(g.id))];
        if (collectionsBefore) settings.collections = collectionsBefore;
        persist();
      },
    );
  }
  /** Switches the listed games between their file name and their title. */
  function toggleFileName(ids: string[], on: boolean) {
    const chosen = new Set(ids);
    games = games.map((g) =>
      chosen.has(g.id) && romFile(g)
        ? { ...g, preferFileName: on || undefined }
        : g,
    );
    persist();
  }
  function removeManualGame() {
    if (
      !selected ||
      !selected.copies.every(
        (c) => c.source === "manual" || c.source === "emulated",
      )
    )
      return;
    const { id, title } = selected;
    if (settings.collections)
      settings.collections = withoutGame(settings.collections, id);
    games = games.filter((g) => g.id !== id);
    selectedId = null;
    window.history.replaceState({}, "");
    persistRemoval([id]);
    closeModal();
    notify(`${title} removed from the library. Game files were kept.`);
  }
  function setFlag(
    id: string,
    field: "favorite" | "hidden",
    value: boolean,
  ) {
    const result = changeDuplicateFlag(games, versionsIndex, id, field, value);
    games = result.games;
    persistFlags(result.updates);
  }
  function favorite(g: Game) {
    const value = !g.favorite;
    setFlag(g.id, "favorite", value);
    if (!value)
      notify(`${g.title} removed from favorites.`, false, () =>
        setFlag(g.id, "favorite", true),
      );
  }
  function hideGame(g: Game) {
    const value = !g.hidden;
    setFlag(g.id, "hidden", value);
    notify(
      value ? `${g.title} hidden.` : `${g.title} is visible again.`,
      false,
      () => setFlag(g.id, "hidden", !value),
    );
  }
  const versionIds = (id: string) => versionsIndex.members(id).map((g) => g.id);
  function rateGame(id: string, userRating: number | undefined) {
    const ids = new Set(versionIds(id));
    games = games.map((g) => (ids.has(g.id) ? { ...g, userRating } : g));
    persist();
  }
  function toggleQueue(game: Game) {
    const ids = versionIds(game.id);
    const adding = queuePosition(queue, ids) < 0;
    const before = [...queue];
    setExtras({ queue: toggleQueued(queue, ids, game.id) });
    notify(
      adding ? `${game.title} added to Play Next.` : `${game.title} removed from Play Next.`,
      false,
      () => setExtras({ queue: before }),
    );
  }
  function queueActions(game: Game) {
    const ids = versionIds(game.id);
    const queued = queuePosition(queue, ids) >= 0;
    const exists = (id: string) => gameIndex.has(id);
    const move = (delta: -1 | 1) => () => setExtras({ queue: moveQueued(queue, ids, delta, exists) });
    return [
      { id: "queue", label: queued ? "Remove from Play Next" : "Add to Play Next", run: () => toggleQueue(game) },
      ...(queued
        ? [
            { id: "queue-up", label: "Play sooner", run: move(-1) },
            { id: "queue-down", label: "Play later", run: move(1) },
          ]
        : []),
    ];
  }
  // The newest save state of the game whose menu is open or whose page is shown.
  let latestSave = $state.raw<{ key: string; slot: number }>();
  $effect(() => {
    const game = contextGame ?? selected;
    const copy = game && preferredCopy(game);
    void saveStateRevision;
    if (!game || !copy?.emulation || demoMode || !api.desktop) return;
    const key = versionKey(game.id, copy.id);
    let current = true;
    api
      .emulationStatus(game.id, copy.id)
      .then((status) => {
        if (current && status.saves.length)
          latestSave = { key, slot: status.saves[0].slot };
        else if (current) latestSave = undefined;
      })
      .catch(() => {});
    return () => (current = false);
  });
  function playWith(game: Game, choice: api.PlayWith, remember: boolean) {
    closeModal();
    const copy = preferredCopy(game);
    if (!remember) return void launch(game, undefined, choice);
    updateGame(game.id, {
      copies: game.copies.map((c) =>
        c.id === copy?.id && c.emulation
          ? { ...c, emulation: { ...c.emulation, profileId: choice.profileId, core: choice.core } }
          : c,
      ),
    });
    void tick().then(() => {
      const current = gameIndex.get(game.id);
      if (current) void launch(current);
    });
  }
  function setGameLook(gameId: string, copyId: string, look: string) {
    const game = gameIndex.get(gameId);
    if (!game) return;
    updateGame(gameId, {
      copies: game.copies.map((c) =>
        c.id === copyId && c.emulation
          ? { ...c, emulation: { ...c.emulation, look: look || undefined } }
          : c,
      ),
    });
  }
  function setSystemLook(system: string, look: string) {
    const looks = { ...settings.extras?.systemLooks };
    if (look) looks[system] = look;
    else delete looks[system];
    settings.extras = { ...settings.extras, systemLooks: looks };
    persistSettings();
  }
  function menuActions(game: Game) {
    const copy = preferredCopy(game);
    const emulated = !!copy?.emulation && !demoMode && api.desktop;
    return [
      ...(emulated && latestSave?.key === versionKey(game.id, copy!.id)
        ? [
            {
              id: "continue",
              label: "Continue",
              run: () => void launch(game, latestSave!.slot),
            },
          ]
        : []),
      ...(emulated
        ? [
            {
              id: "play-with",
              label: "Play with…",
              run: () => {
                if (selectedId !== game.id) openGame(game);
                openModal("playwith");
              },
            },
          ]
        : []),
      ...queueActions(game),
      ...(copy?.source === "manual" && !demoMode
        ? [
            {
              id: "launch-options",
              label: "Launch options…",
              run: () => {
                if (selectedId !== game.id) openGame(game);
                openModal("launch");
              },
            },
          ]
        : []),
    ];
  }
  async function saveLaunchOptions(gameId: string, copyId: string, executable: string, args: string) {
    const [path, folder] = await invoke<[string, string | null]>("check_manual_launch", {
      executable,
      arguments: args,
    });
    const game = gameIndex.get(gameId);
    if (!game?.copies.some((c) => c.id === copyId && c.source === "manual")) return;
    updateGame(gameId, {
      copies: game.copies.map((c) =>
        c.id === copyId
          ? { ...c, executable: path, installPath: folder ?? undefined, arguments: args.trim() || undefined, installed: true, available: true }
          : c,
      ),
    });
    closeModal();
    notify("Launch options saved.");
  }
  async function backupLibrary(restore: boolean) {
    if (busy || !ready || demoMode) return;
    busy = "backup";
    try {
      clearTimeout(notesSaveTimer);
      persist();
      await persistence;
      // Nothing may save the old library over a restored one.
      if (restore) ready = false;
      const count = await invoke<number | null>(restore ? "restore_backup" : "export_backup");
      if (count === null) return;
      if (restore) {
        enrichmentQueue.clear();
        scraped.clear();
        await loadLibrary();
      }
      notify(
        restore
          ? `Restored ${count} games from your backup.`
          : `Backup saved with ${count} games.`,
      );
    } catch (e) {
      notify(String(e), true);
    } finally {
      busy = "";
      if (restore && !loadError) ready = true;
    }
  }
  function persistFlags(updates: api.GameFlagsUpdate[]) {
    if (demoMode || !ready) return;
    saveStatus = "saving";
    // Keep ordering with imports/full saves, without cloning metadata or touching
    // pending notes/enrichment. Only these personal flags cross the IPC boundary.
    persistence = persistence
      .catch(() => {})
      .then(() => api.saveGameFlags(updates))
      .then(() => {
        saved(
          updates.flatMap((u) =>
            Object.keys(u)
              .filter((key) => key !== "id")
              .map((key) => `flag:${u.id}:${key}`),
          ),
        );
      })
      .catch((e) => {
        failed(
          updates.flatMap((u) =>
            Object.keys(u)
              .filter((key) => key !== "id")
              .map((key) => `flag:${u.id}:${key}`),
          ),
        );
        notify(`Could not save your game preference: ${e}`, true);
      });
  }
  function collectionFromGroup(
    id: string,
    rules = settings.smartGroups ?? [],
    mode = groupingMode,
    snapshotIds?: string[],
  ) {
    if (demoMode || mode === "none") return;
    const groups =
      mode === "smart" ? validateGroups($state.snapshot(rules)) : [];
    const match = groupGames(presentedGames, mode, groups, clockTime).find(
      (g) => g.id === id,
    );
    const rule = { mode, groupId: id, groups };
    collectionDraft = {
      id: crypto.randomUUID(),
      name:
        match?.name ??
        groups.find((g) => `smart:${g.id}` === id)?.name ??
        "New collection",
      gameIds: snapshotIds ?? match?.games.map((g) => g.id) ?? [],
      rule,
    };
    openModal("collection");
  }
  function editCollection(collection?: GameCollection, gameId?: string) {
    if (demoMode) return;
    collectionDraft = collection
      ? structuredClone($state.snapshot(collection))
      : { id: crypto.randomUUID(), name: "", gameIds: gameId ? [gameId] : [] };
    if (
      collection?.rule?.mode === "smart" &&
      collection.rule.groupId !== "other"
    ) {
      smartCollectionDraft = structuredClone($state.snapshot(collection));
      openModal("grouping");
    } else openModal("collection");
  }
  function commitCollection(value: GameCollection) {
    if (demoMode) return;
    const existing = collections.some((c) => c.id === value.id);
    const updated = saveCollection(collections, value, games);
    const changed = updated !== collections;
    if (changed) settings.collections = updated;
    if (changed || failedWrites.has("settings")) persistSettings();
    smartCollectionDraft = undefined;
    closeModal();
    if (!existing) {
      if (!selectedId) navigate(`collection:${value.id}`);
      else if (value.gameIds.includes(selectedId))
        void gameCollections?.revealCollection(value.id);
    }
    notify(existing ? "Collection saved." : "Collection created.");
  }
  function deleteCollection() {
    const id = collectionDraft.id;
    settings.collections = collections.filter((c) => c.id !== id);
    persistSettings();
    closeModal();
    if (filter === `collection:${id}`) navigate("all");
    notify("Collection deleted. Your games were kept.");
  }
  let banishedGames = $state.raw<BanishedGame[]>([]);
  let banishedGroups = $derived(groupedBanished(banishedGames));
  let libraryMutation = $state(false);
  let selectionMode = $state(false);
  let onlySearchResult = $derived(
    ready &&
      !loadError &&
      !libraryMutation &&
      !selectionMode &&
      queryWords.length &&
      filtered.length === 1
      ? filtered[0]
      : undefined,
  );
  let bulkGameAction = $state<HTMLSelectElement>();
  let selectionIds = $state.raw(new Set<string>());
  let selectionAnchor = "";
  function clearSelection() {
    selectionIds = new Set();
    selectionAnchor = "";
  }
  function finishSelecting() {
    selectionMode = false;
    clearSelection();
  }
  function selectAllShown() {
    if (!filtered.length) return;
    selectionIds = new Set(filtered.map((g) => g.id));
    selectionAnchor = "";
  }
  let outOfViewSelectionCount = $derived.by(() => {
    let count = selectionIds.size;
    if (!count) return 0;
    for (const game of filtered)
      if (selectionIds.has(game.id) && --count === 0) return 0;
    return count;
  });
  let selectionHadGames = false;
  // Deselecting the final game returns to normal browsing.
  $effect(() => {
    if (!selectionMode) {
      selectionHadGames = false;
      return;
    }
    if (selectionIds.size) selectionHadGames = true;
    else if (selectionHadGames) {
      selectionMode = false;
      selectionHadGames = false;
      selectionAnchor = "";
    }
  });
  let banishTargets = $state.raw<string[]>([]);
  let contextActionIds = $derived(
    contextGame && selectionIds.has(contextGame.id) && selectionIds.size > 1
      ? [...selectionIds]
      : contextGame
        ? [contextGame.id]
        : [],
  );
  function selectGame(game: Game, event: MouseEvent) {
    selectionMode = true;
    const next = new Set(selectionIds);
    if (event.shiftKey && selectionAnchor) {
      const index = gridOrder.findIndex((g) => g.id === game.id);
      const anchor = gridOrder.findIndex((g) => g.id === selectionAnchor);
      if (anchor >= 0 && index >= 0) {
        const end = Math.max(anchor, index);
        for (let i = Math.min(anchor, index); i <= end; i++)
          next.add(gridOrder[i].id);
        selectionIds = next;
        return;
      }
    }
    next.has(game.id) ? next.delete(game.id) : next.add(game.id);
    selectionAnchor = game.id;
    selectionIds = next;
  }
  function keepShownSelection() {
    const shown = new Set<string>();
    for (const game of filtered)
      if (selectionIds.has(game.id)) shown.add(game.id);
    if (!shown.has(selectionAnchor)) selectionAnchor = "";
    selectionIds = shown;
    bulkGameAction?.focus();
  }
  function bulkFlag(
    ids: string[],
    field: "favorite" | "hidden",
    value: boolean,
  ) {
    const result = changeDuplicateFlags(
      games,
      versionsIndex,
      ids,
      field,
      value,
    );
    if (!result.updates.length) return;
    games = result.games;
    persistFlags(result.updates);
    const changed = result.updates.map((u) => u.id);
    notify(
      `Updated ${changed.length} ${changed.length === 1 ? "game" : "games"}.`,
      false,
      () => {
        const back = changeDuplicateFlags(games, versionsIndex, changed, field, !value);
        games = back.games;
        persistFlags(back.updates);
      },
    );
  }
  function bulkAdd(ids: string[], collectionId: string) {
    try {
      const result = addCollectionGames(collections, collectionId, ids, (id) =>
        gameIndex.has(id),
      );
      const added = result.addedCount;
      if (!added) {
        if (failedWrites.has("settings")) {
          persistSettings();
          notify("Retrying collection save…");
        } else {
          notify("Selected games are already in this collection.");
        }
        return;
      }
      const before = collections.find((c) => c.id === collectionId)?.gameIds ?? [];
      const addedIds = ids.filter((id) => !before.includes(id));
      settings.collections = result.collections;
      persistSettings();
      notify(`Added ${added} ${added === 1 ? "game" : "games"} to collection.`, false, () =>
        removeFromCollection(collectionId, addedIds),
      );
    } catch (error) {
      notify(error instanceof Error ? error.message : String(error), true);
    }
  }
  function newBulkCollection(ids: string[]) {
    collectionDraft = {
      id: crypto.randomUUID(),
      name: "",
      gameIds: ids.filter((id) => gameIndex.has(id)),
    };
    openModal("collection");
  }
  function requestBanish(ids: string[]) {
    banishTargets = [
      ...new Set(
        ids.flatMap((id) => versionsIndex.members(id).map((g) => g.id)),
      ),
    ].filter((id) => gameIndex.has(id));
    if (banishTargets.length) openModal("banish");
  }
  async function mutateBlacklist(restore: boolean, ids: string[]) {
    if (libraryMutation || demoMode) return;
    formError = "";
    // Both commands replace the in-memory library with the saved database state.
    if (notesSaveTimer) persist();
    else if (failedWrites.size) retryPendingSave();
    scraped.flush();
    flushEnrichment();
    manualMetadata.clear();
    libraryEpoch++;
    libraryMutation = true;
    // Stop background producers before waiting for the ordered persistence tail.
    ready = false;
    enrichmentQueue.clear();
    api.setLibraryArtwork([]);
    endGameDrag();
    try {
      await persistence;
      if (failedWrites.size) {
        formError = "Your changes could not be saved. Try again.";
        return;
      }
      const result = restore
        ? await api.unbanishGames(ids)
        : await api.banishGames(ids);
      const previous = new Set(games.map((g) => g.id));
      banishedGames = result.banished;
      games = result.library.games;
      settings = { ...defaultSettings, ...result.library.settings };
      savedLibraryFolders = result.library.settings.libraryFolders ?? {};
      if (restore)
        restoringIds = new Set([
          ...restoringIds,
          ...games.filter((g) => !previous.has(g.id)).map((g) => g.id),
        ]);
      api.forgetArtworkMemory();
      dirtyEnrichment.clear();
      dirtyMetadataAttempts.clear();
      clearSelection();
      selectionMode = false;
      contextMenu = null;
      selectedId = null;
      if (!restore) closeModal();
      notify(
        restore
          ? "Games restored. Artwork and metadata checks are queued."
          : "Games banished. Cached artwork and metadata removed.",
      );
    } catch (error) {
      formError = `Could not ${restore ? "restore" : "banish"} games: ${error}`;
      return;
    } finally {
      ready = true;
      libraryMutation = false;
    }
    if (restore) void refreshSteamHistory(true, false);
  }
  $effect(() => {
    if (!selectionIds.size) return;
    const live = gameIndex;
    if ([...selectionIds].some((id) => !live.has(id)))
      selectionIds = new Set([...selectionIds].filter((id) => live.has(id)));
  });
  let dropCollection = $state<string | null>(null);
  let draggedGame = $derived(
    $draggedGameId ? gameIndex.get($draggedGameId) : undefined,
  );
  function addToCollection(gameId: string, collectionId: string) {
    if (demoMode) return;
    try {
      const next = addCollectionGame(collections, collectionId, gameId, games);
      if (next === collections) {
        notify("Already in this collection.");
        return;
      }
      const before = collections.find((c) => c.id === collectionId)?.gameIds ?? [];
      const addedIds =
        next.find((c) => c.id === collectionId)?.gameIds.filter((id) => !before.includes(id)) ?? [];
      settings.collections = next;
      persistSettings();
      notify(
        `Added to ${collections.find((c) => c.id === collectionId)?.name ?? "collection"}.`,
        false,
        () => removeFromCollection(collectionId, addedIds),
      );
    } catch (error) {
      notify(String(error instanceof Error ? error.message : error), true);
    }
  }
  function removeFromCollection(collectionId: string, ids: string[]) {
    settings.collections = collections.map((c) =>
      c.id === collectionId
        ? { ...c, gameIds: c.gameIds.filter((id) => !ids.includes(id)) }
        : c,
    );
    persistSettings();
  }
  function dropMessage(collection: GameCollection) {
    return collection.rule
      ? "Automatic rules"
      : collection.gameIds.includes($draggedGameId ?? "")
        ? "Already added"
        : "Drop to add";
  }
  function collectionDragOver(event: DragEvent, collection?: GameCollection) {
    if (
      !draggedGame ||
      demoMode ||
      !event.dataTransfer?.types.includes(GAME_DRAG_TYPE)
    )
      return;
    event.preventDefault();
    const allowed =
      !collection?.rule && !collection?.gameIds.includes(draggedGame.id);
    event.dataTransfer.dropEffect = allowed ? "copy" : "none";
    dropCollection = collection?.id ?? "new";
  }
  function collectionDrop(event: DragEvent, collectionId?: string) {
    event.preventDefault();
    const gameId = $draggedGameId;
    const valid =
      gameId &&
      event.dataTransfer?.getData(GAME_DRAG_TYPE) === gameId &&
      gameIndex.has(gameId);
    endGameDrag();
    dropCollection = null;
    if (!valid || demoMode) return;
    if (collectionId) addToCollection(gameId, collectionId);
    else editCollection(undefined, gameId);
  }
  $effect(() => {
    if (!$draggedGameId) dropCollection = null;
  });
  function changeMembership(collectionId: string, included: boolean) {
    if (demoMode || !selectedId || !gameIndex.has(selectedId))
      return;
    settings.collections = setMembership(
      collections,
      collectionId,
      selectedId,
      included,
    );
    persistSettings();
  }
  function navigate(value: Filter) {
    homeShelfFilter = null;
    clearSelection();
    selectionMode = false;
    page = "library";
    selectedId = null;
    filter = value;
    if (value === "recent") scopedSort = "recent";
    if (value === "hidden") installedOnly = false;
    query = "";
    tagFilter = "";
    sourceFilter = "";
    systemFilter = "";
    kindFilter = "";
    activitySource = "all";
    statusFilter = "";
    ratingFilter = 0;
    window.history.replaceState({}, "");
  }
  /** Every game and ROM folder of one system moves to the chosen emulator. */
  function setSystemProfile(system: string, profileId: string) {
    games = games.map((game) =>
      game.copies.some(
        (c) => c.emulation?.platform === system && c.emulation.profileId !== profileId,
      )
        ? {
            ...game,
            copies: game.copies.map((c) =>
              c.emulation?.platform === system
                ? { ...c, emulation: { ...c.emulation, profileId } }
                : c,
            ),
          }
        : game,
    );
    persist();
    settings.emulators = preferProfile(settings.emulators ?? [], system, profileId);
    settings.romFolders = settings.romFolders?.map((folder) =>
      folder.platform === system ? { ...folder, profileId } : folder,
    );
    persistSettings();
    notify(`${consoleName(system)} games now use this emulator.`);
  }
  // A grouped tile stands for several files; only the shown one is removed.
  const removeLabel = (id: string) =>
    groupsVersions(settings) && versionsIndex.members(id).length > 1
      ? "Remove This Version"
      : "Remove from Library";
  function searchFullLibrary() {
    const currentQuery = query;
    navigate("all");
    installedOnly = false;
    query = currentQuery;
    void tick().then(() => searchInput?.focus());
  }
  function clearLibraryFilters() {
    tagFilter = "";
    sourceFilter = "";
    activitySource = "all";
    statusFilter = "";
    ratingFilter = 0;
    installedOnly = false;
    searchInput?.focus();
  }
  function clearLibrarySearch() {
    query = "";
    searchInput?.focus();
  }
  async function browseSource(source: AccountSource) {
    navigate(source);
    installedOnly = false;
    await tick();
    libraryTitle?.focus({ preventScroll: true });
  }
  async function browseTag(tag: string) {
    navigate("all");
    installedOnly = false;
    tagFilter = tagKey(tag);
    showFilters = true;
    await tick();
    libraryTitle?.focus({ preventScroll: true });
  }
  function closeDetails() {
    if (window.history.state?.slopGame) window.history.back();
    else selectedId = null;
  }
  function showSetup() {
    closeModal();
    selectedId = null;
    page = "setup";
    window.history.replaceState({}, "");
  }
  function showSettings() {
    closeModal();
    selectedId = null;
    page = "settings";
    window.history.replaceState({}, "");
  }
  $effect(() => {
    // Back from setting up an emulator: offer the dropped games again.
    if (page !== "settings" && retryDrop.length) {
      const again = retryDrop;
      retryDrop = [];
      if (page === "library") void offerDropped(again);
    }
  });
  function showSources() {
    settingsTab = "sources";
    showSettings();
  }
  // A resource page belongs to the details view it was opened from. It closes
  // when that game goes away or is renamed, not when background metadata lands.
  // A storefront page has no game and belongs to the Store.
  let webPage = $state.raw<{
    url: string;
    gameId: string | null;
    title: string;
  } | null>(null);
  $effect(() => {
    if (!webPage) return;
    const gone =
      webPage.gameId === null
        ? page !== "store" || !!selected
        : selected?.id !== webPage.gameId || selected.title !== webPage.title;
    if (gone) webPage = null;
  });
  // The announcement reader belongs to one game and one item of its current
  // news. A removed, rematched or refreshed game closes it rather than showing
  // an article that no longer belongs there.
  let newsOpen = $state.raw<{ gameId: string; item: NewsItem } | null>(null);
  $effect(() => {
    if (!newsOpen) return;
    const listed = selected
      ? (currentResult(selected, "news", providers.revision)?.data?.news ?? [])
      : [];
    if (
      selected?.id !== newsOpen.gameId ||
      !listed.some((entry) => entry.id === newsOpen!.item.id)
    )
      newsOpen = null;
  });
  function openStorefront(url: string) {
    if (api.desktop) webPage = { url, gameId: null, title: "" };
    else window.open(url, "_blank", "noopener,noreferrer");
  }
  function popstate() {
    const returnToSearch = selectedId !== null && detailsFromSearch;
    const id = window.history.state?.slopGame;
    const nextId = typeof id === "string" && gameIndex.has(id) ? id : null;
    if (modal && !libraryMutation && nextId !== selectedId) closeModal();
    selectedId = nextId;
    detailsCopyScopeId = window.history.state?.slopFilteredCopy === true ? nextId : null;
    detailsFromSearch =
      selectedId !== null && window.history.state?.slopSearch === true;
    if (selectedId) page = detailsOrigin;
    if (detailsFromSearch || (returnToSearch && !selectedId))
      focusSearchNavigation(selectedId);
  }
  function focusSearchNavigation(id: string | null) {
    void tick().then(() => {
      if (selectedId !== id || modal) return;
      if (id) detailsTitle?.focus({ preventScroll: true });
      else if (page === "library") searchInput?.focus({ preventScroll: true });
    });
  }
  // Fix match: rename the game to the matched title when the person opts in.
  let renameToMatch = $state(false);
  let matchingId = $state<number>();
  let matchNote = $state("");
  function openModal(value: typeof modal) {
    if (modal === "metadata") closeModal();
    formError = "";
    if (value === "metadata") {
      metadataId = String(selected?.metadataId ?? "");
      metadataQuery = selected?.title ?? "";
      metadataSearch = undefined;
      renameToMatch = false;
      matchingId = undefined;
      matchNote = "";
    }
    modal = value;
    if (value === "artwork" && artworkGame)
      artworkRequests = [artworkIdentity(artworkGame)];
  }
  function chooseArtwork(
    game: Game,
    slot: "cover" | "hero",
    asset: (ArtworkAsset & { source: ArtworkChoice["source"] }) | null,
  ) {
    const current = gameIndex.get(game.id);
    if (!current || artworkIdentity(current) !== artworkIdentity(game)) return;
    const artwork = { ...current.artwork };
    if (asset)
      artwork[slot] = {
        ...asset,
        identity: artworkIdentity(current),
        selectedAt: Date.now(),
      };
    else delete artwork[slot];
    updateGame(current.id, { artwork });
  }
  function discardMetadataSearch() {
    metadataSearch = undefined;
    if (busy === "search-metadata") {
      metadataRequest++;
      busy = "";
    }
  }
  function changeMetadataQuery(value: string) {
    if (value.trim() !== metadataQuery.trim()) discardMetadataSearch();
    metadataQuery = value;
  }
  $effect.pre(() => {
    if (metadataSearch && metadataSearch.scope !== metadataSearchScope)
      discardMetadataSearch();
    if (metadataMatchIdentity && metadataMatchIdentity !== metadataGameIdentity) {
      metadataMatchIdentity = undefined;
      metadataRequest++;
      if (busy === "metadata") busy = "";
    }
  });
  // The selected game when every copy runs in an emulator on one console.
  const consoleGame = $derived.by(() => {
    const copy = selected && preferredCopy(selected);
    return copy?.source === "emulated" && copy.emulation
      ? { platform: copy.emulation.platform }
      : undefined;
  });
  function pickConsoleMatch(id: number | undefined, matchedTitle?: string) {
    const game = selected;
    if (!game || game.metadataLocked || demoMode) return;
    const next = { ...game.providerIds };
    if (id === undefined) delete next.igdb;
    else next.igdb = id;
    const rename = renameToMatch && id !== undefined && matchedTitle?.trim() && matchedTitle.trim() !== game.title;
    updateGame(game.id, {
      providerIds: next,
      ...(rename ? { title: matchedTitle!.trim(), titleOverride: true } : {}),
    });
    notify(
      id === undefined
        ? "Back to automatic matching."
        : rename
          ? `Match saved and renamed to ${matchedTitle!.trim()}. Details will refresh.`
          : "Match saved. Details will refresh.",
    );
    closeModal();
  }
  async function searchMetadata() {
    const query = metadataQuery.trim();
    if (
      busy ||
      !api.desktop ||
      demoMode ||
      selected?.metadataLocked ||
      !metadataSearchScope ||
      !query
    )
      return;
    const request = ++metadataRequest,
      epoch = libraryEpoch,
      scope = metadataSearchScope;
    const current = () =>
      request === metadataRequest &&
      epoch === libraryEpoch &&
      modal === "metadata" &&
      scope === metadataSearchScope;
    busy = "search-metadata";
    formError = "";
    metadataSearch = { scope };
    try {
      const matches = await api.searchMetadata(query);
      if (current()) metadataSearch = { scope, outcome: { matches } };
    } catch (e) {
      if (current()) metadataSearch = { scope, outcome: { error: String(e) } };
    } finally {
      if (request === metadataRequest) busy = "";
    }
  }
  const maxSteamAppId = 0xffffffff;
  const steamAppIdError = "Enter a Steam app ID from 1 to 4,294,967,295.";
  let steamAppIdInvalid = $derived(formError === steamAppIdError);
  let canApplyMetadataId = $derived(!busy && !demoMode && api.desktop && !!metadataId);
  function validSteamAppId(id: number) {
    return Number.isInteger(id) && id > 0 && id <= maxSteamAppId;
  }
  async function applyMatch(id: number, matchedTitle?: string) {
    const matchIdentity = metadataGameIdentity;
    if (!selected || !matchIdentity || busy) return;
    if (!validSteamAppId(id)) {
      formError = steamAppIdError;
      return;
    }
    const request = ++metadataRequest,
      game = selected;
    const current = () =>
      request === metadataRequest &&
      modal === "metadata" &&
      matchIdentity === metadataGameIdentity;
    metadataMatchIdentity = matchIdentity;
    busy = "metadata";
    matchingId = id;
    formError = "";
    try {
      await enrich(game, id, current, () => {
        const name = matchedTitle?.trim();
        if (renameToMatch && name && name !== game.title)
          updateGame(game.id, { title: name, titleOverride: true });
        notify(
          renameToMatch && name && name !== game.title
            ? `Match fixed and renamed to ${name}.`
            : "Match fixed. Game details updated.",
        );
        closeModal();
      });
    } catch (e) {
      if (current()) formError = String(e);
    } finally {
      if (request === metadataRequest) {
        metadataMatchIdentity = undefined;
        matchingId = undefined;
        busy = "";
      }
    }
  }
  function closeModal() {
    if (modal === "grouping") smartCollectionDraft = undefined;
    if (modal === "uninstall") uninstallRequest = null;
    if (modal === "screenshot") {
      const gameId = selectedId;
      const opener = screenshotOpener;
      screenshotOpener = undefined;
      void tick().then(() => {
        if (!gameId || selectedId !== gameId || modal) return;
        const active = document.activeElement;
        if (active !== document.body && !screenshotGrid?.contains(active))
          return;
        // Gallery updates can move the opening image to a different button.
        const openerIndex = opener && (screenshotList[opener.index] === opener.image
          ? opener.index
          : screenshotList.indexOf(opener.image));
        const index = openerIndex !== undefined && openerIndex >= 0 ? openerIndex : screenshotIndex;
        const thumbnail = screenshotGrid?.children.item(index);
        if (thumbnail instanceof HTMLButtonElement) {
          if (thumbnail !== active) thumbnail.focus();
        } else detailsTitle?.focus();
      });
    }
    if (modal === "metadata") {
      metadataRequest++;
      metadataMatchIdentity = undefined;
      providerMatchErrors = {};
      if (busy === "search-metadata" || busy === "metadata") busy = "";
    }
    modal = null;
  }
  $effect(() => {
    if (!ready || demoMode) return;
    const titles = reconcileStoreTitles(games, providers.revision);
    if (titles !== games) {
      untrack(() => {
        games = titles;
        persist();
      });
      return;
    }
    const result = reconcileDuplicateFlags(games, versionsIndex);
    if (result.updates.length)
      untrack(() => {
        games = result.games;
        persistFlags(result.updates);
      });
  });
  $effect(() => {
    if (
      modal === "artwork" &&
      (!artworkGame || !artworkRequests.includes(artworkIdentity(artworkGame)))
    )
      closeModal();
  });
  $effect(() => {
    const state = contextMenu;
    if (!state) return;
    if (!contextGame) {
      contextMenu = null;
      return;
    }
    void filtered;
    void page;
    void selectedId;
    const target = state.anchor.target;
    void tick().then(() => {
      if (contextMenu === state && target && !target.isConnected)
        contextMenu = null;
    });
  });
  $effect(() => {
    if (modal && dialog && !dialog.open) dialog.showModal();
    if (!modal && dialog?.open) dialog.close();
  });
  $effect(() => {
    // Until the library is read, keep the look restored at startup.
    if (!settingsLoaded) return;
    const own = settings.extras?.bigPicture?.theme;
    // Big picture may wear its own theme; that look is never remembered for the next start.
    if (bigPicture && own) applyTheme(document.documentElement, own, settings.extras?.accent);
    else showLook(document.documentElement, settings.theme, settings.extras?.accent);
  });
  $effect(() => {
    void filter;
    void query;
    void installedOnly;
    void tagFilter;
    void sourceFilter;
    void systemFilter;
    void kindFilter;
    void activitySource;
    void homeShelfFilter;
    void librarySort;
    void settings.libraryGrouping;
    void settings.smartGroups;
    savedLibraryScroll = 0;
    libraryScroll = 0;
    libraryScrollReset = untrack(() => libraryScrollReset) + 1;
  });
  $effect(() => {
    void enrichmentPolicy;
    if (api.desktop && ready && !demoMode)
      enrichmentQueue.scheduleReconcile(games, providers.revision, selectedId);
    else enrichmentQueue.clear();
  });
  function scanMissingMetadata() {
    if (
      !ready ||
      demoMode ||
      libraryMutation ||
      enrichmentProgress.running + enrichmentProgress.queued > 0
    )
      return;
    const targets = games.filter(
      (g) =>
        missingFields(presentCached(g, providers.revision)).length > 0 ||
        (!!providers.retroAchievementsConfigured && needsRetroMatch(g)),
    );
    manualMetadata.start(targets);
    manualMetadataRevision++;
    reconcileEnrichment();
    notify(
      targets.length
        ? `Checking missing metadata for ${targets.length} games.`
        : "No missing artwork or metadata found.",
    );
  }
  function reconcileEnrichment() {
    if (api.desktop && ready && !demoMode)
      enrichmentQueue.scheduleReconcile(games, providers.revision, selectedId);
  }
  let screenshotList = $derived(selected?.screenshots ?? []);
  $effect.pre(() => {
    if (modal !== "screenshot") return;
    if (!screenshotList.length) {
      closeModal();
      return;
    }
    // Move focus before Svelte removes the navigation buttons.
    if (screenshotList.length === 1 && document.activeElement?.matches(".screenshot-nav")) {
      dialogCloseButton?.focus({ preventScroll: true });
    }
    if (screenshotList[screenshotIndex] === viewedScreenshot) return;
    const currentIndex = screenshotList.indexOf(viewedScreenshot);
    selectScreenshot(
      currentIndex >= 0 ? currentIndex : Math.min(screenshotIndex, screenshotList.length - 1),
    );
  });
  function selectScreenshot(index: number) {
    const image = screenshotList[index];
    screenshotIndex = index;
    viewedScreenshot = image;
  }
  function openScreenshot(index: number) {
    selectScreenshot(index);
    screenshotOpener = { index, image: viewedScreenshot };
    openModal("screenshot");
  }
  function stepScreenshot(delta: number) {
    const count = screenshotList.length;
    if (count < 2) return;
    selectScreenshot((screenshotIndex + delta + count) % count);
  }
  function focusLibrarySearch() {
    if (modal) return;
    if (page !== "library") {
      navigate("all");
      installedOnly = false;
    } else {
      page = "library";
      selectedId = null;
      window.history.replaceState({}, "");
    }
    tick().then(() => {
      searchInput?.focus();
      searchInput?.select();
    });
  }
  // Typing in the top bar on any other page moves to the library, keeping the text.
  function searchFromAnywhere() {
    if (page === "library" && !selectedId) return;
    const text = query;
    navigate("all");
    installedOnly = false;
    query = text;
    void tick().then(() => searchInput?.focus());
  }
  function keyboard(e: KeyboardEvent) {
    if (e.defaultPrevented || libraryMutation || launching || bigPicture) return;
    if (e.key === "F11") {
      e.preventDefault();
      setBigPicture(true);
      return;
    }
    if (modal === "screenshot") {
      if (e.key === "ArrowLeft") {
        e.preventDefault();
        stepScreenshot(-1);
        return;
      }
      if (e.key === "ArrowRight") {
        e.preventDefault();
        stepScreenshot(1);
        return;
      }
    }
    if (document.querySelector("dialog[open]")) return;
    const typing =
      e.target instanceof Element &&
      !!e.target.closest("input, textarea, select, [contenteditable='true']");
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      if (ready) overlay = "quick";
      return;
    }
    if (!typing && e.key === "?") {
      e.preventDefault();
      overlay = "shortcuts";
      return;
    }
    if (!typing && e.altKey && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      e.preventDefault();
      travel(e.key === "ArrowLeft" ? -1 : 1);
      return;
    }
    if (
      !typing &&
      !e.altKey &&
      !e.ctrlKey &&
      !e.metaKey &&
      !selectedId &&
      (page === "home" || page === "library") &&
      e.key.startsWith("Arrow") &&
      e.target instanceof Element &&
      (e.target === document.body || e.target.matches(coverSelector))
    ) {
      const direction = e.key.slice(5).toLowerCase() as "up" | "down" | "left" | "right";
      if (moveFocus(direction, coverSelector)) e.preventDefault();
      return;
    }
    if (webPage && e.key === "Escape") {
      e.preventDefault();
      webPage = null;
      return;
    }
    if (
      e.key === "Enter" &&
      page === "library" &&
      !selectedId &&
      e.target === searchInput &&
      onlySearchResult &&
      !e.isComposing &&
      !e.repeat &&
      !e.ctrlKey &&
      !e.metaKey &&
      !e.altKey &&
      !e.shiftKey
    ) {
      e.preventDefault();
      openGame(onlySearchResult, true);
      return;
    }
    const editing =
      e.target instanceof Element &&
      !!e.target.closest("input, textarea, select, [contenteditable='true']");
    if (e.key === "Escape" && e.target === searchInput) {
      if (e.isComposing) return;
      e.preventDefault();
      if (query) clearLibrarySearch();
      else searchInput?.blur();
      return;
    }
    if (
      !editing &&
      selectionMode &&
      (e.ctrlKey || e.metaKey) &&
      e.key.toLowerCase() === "a"
    ) {
      e.preventDefault();
      selectAllShown();
      return;
    }
    if (!editing && selectionMode && e.key === "Escape") {
      e.preventDefault();
      finishSelecting();
      return;
    }
    if (
      !editing &&
      !e.ctrlKey &&
      !e.metaKey &&
      !e.altKey &&
      e.key === "/"
    ) {
      e.preventDefault();
      focusLibrarySearch();
      return;
    }
    if (
      e.key === "Escape" &&
      !editing &&
      selectedId &&
      !modal &&
      !document.querySelector("[data-game-menu]:popover-open")
    )
      closeDetails();
  }

  const browseRequests = new Map<string, symbol>();
  async function browseGameFiles(game: Game) {
    const copyId = preferredCopy(game)?.id;
    const original = gameIndex.get(game.id);
    const copy = original?.copies.find((candidate) => candidate.id === copyId);
    if (!original || !copy || demoMode) return;
    const key = versionKey(game.id, copy.id);
    const request = Symbol();
    browseRequests.set(key, request);
    const epoch = libraryEpoch;
    const identity = gameContextIdentity(original, copy);
    const current = () => {
      if (epoch !== libraryEpoch || demoMode) return false;
      const latest = gameIndex.get(game.id);
      const latestCopy = latest?.copies.find((candidate) => candidate.id === copy.id);
      return !!latest && !!latestCopy &&
        gameContextIdentity(latest, latestCopy) === identity;
    };
    try {
      await persistence;
      if (!current()) return;
      if (failedWrites.has("library"))
        throw new Error("Retry saving your library before browsing game files.");
      await api.browseGameFiles(game.id, copy.id);
    } catch (error) {
      if (browseRequests.get(key) === request && current())
        notify(String(error), true);
    } finally {
      if (browseRequests.get(key) === request) browseRequests.delete(key);
    }
  }

  let savedLibraryFolders: NonNullable<Settings["libraryFolders"]> = {};
  let folderScanRequest = $state<{ epoch: number; folders: string }>();
  function recordSavedFolders(folders: Settings["libraryFolders"], epoch: number) {
    if (epoch !== libraryEpoch) return;
    const next = folders ?? {};
    const configuration = JSON.stringify(next);
    if (configuration === JSON.stringify(savedLibraryFolders)) return;
    // A full-library retry can commit a folder that an earlier settings write missed.
    const added = Object.entries(next).some(([source, paths]) => {
      const previous = new Set(
        (savedLibraryFolders[source as AccountSource] ?? []).map(folderIdentity),
      );
      return paths.some((path) => !previous.has(folderIdentity(path)));
    });
    savedLibraryFolders = next;
    if (added || folderScanRequest?.epoch === epoch)
      folderScanRequest = { epoch, folders: configuration };
  }
  $effect(() => {
    const request = folderScanRequest;
    if (!request) return;
    if (request.epoch !== libraryEpoch) {
      folderScanRequest = undefined;
      return;
    }
    if (
      !ready ||
      demoMode ||
      busy ||
      request.folders !== JSON.stringify(settings.libraryFolders ?? {})
    )
      return;
    untrack(() => void scan());
  });

  function currentDiscoveries(before: Game[], incoming: Game[]) {
    const discoveries = allowedGames(incoming, banishedGames);
    if (!discoveries.length || before === games) return discoveries;
    const copyOwners = (library: Game[]) => {
      const owners = new Map<string, Game>();
      for (const game of library)
        for (const copy of game.copies) owners.set(copy.id, game);
      return owners;
    };
    const previousOwners = copyOwners(before);
    const currentOwners = copyOwners(games);
    return discoveries.filter((game) =>
      game.copies.every(({ id }) => {
        const previous = previousOwners.get(id);
        const current = currentOwners.get(id);
        if (previous === current) return true;
        const currentCopy = current?.copies.find((copy) => copy.id === id);
        if (!previous) {
          // Accept a late ownership import, but keep installation evidence
          // recorded by a newer operation while the scan was in flight.
          return (
            !currentCopy ||
            (!currentCopy.installed &&
              currentCopy.available == null &&
              !currentCopy.installPath &&
              currentCopy.installSizeBytes === undefined)
          );
        }
        if (!current || previous.addedAt !== current.addedAt) return false;
        // Another installation check can update this copy mid-scan.
        const previousCopy = previous.copies.find((copy) => copy.id === id);
        return (
          previousCopy?.launchUrl === currentCopy?.launchUrl &&
          previousCopy?.installSizeBytes === currentCopy?.installSizeBytes &&
          gameContextIdentity(previous, previousCopy) ===
            gameContextIdentity(current, currentCopy) &&
          identity(previous, "steam") === identity(current, "steam")
        );
      }),
    );
  }

  async function scan() {
    if (busy || !ready) return;
    const epoch = libraryEpoch;
    if (demoMode) {
      notify("Leave the sample library to scan your installed games.");
      return;
    }
    busy = "scan";
    const folders = JSON.stringify(settings.libraryFolders ?? {});
    let request: typeof folderScanRequest;
    let finishInstallationScan: (() => void) | undefined;
    const current = () =>
      epoch === libraryEpoch &&
      !demoMode &&
      folders === JSON.stringify(settings.libraryFolders ?? {});
    try {
      if (folders !== JSON.stringify(savedLibraryFolders)) {
        await persistence;
        if (!current()) return;
        if (folders !== JSON.stringify(savedLibraryFolders)) {
          throw new Error(
            "Save your source folders before scanning. Use Retry save in Settings.",
          );
        }
      }
      request = folderScanRequest;
      const before = games;
      const overlappingCheck = activeInstallationCheck;
      const overlappingDiscoveryCheck = activeDiscoveryCheck;
      if (overlappingCheck || overlappingDiscoveryCheck) {
        const laterScan = new Promise<void>((resolve) => {
          finishInstallationScan = resolve;
        });
        if (overlappingCheck) overlappingCheck.laterScan = laterScan;
        if (overlappingDiscoveryCheck) overlappingDiscoveryCheck.laterScan = laterScan;
      }
      const report = await api.scanInstalled(settings.libraryFolders ?? {});
      if (!current()) return;
      const discoveries = currentDiscoveries(before, report.games);
      // A later scan can confirm an installation without changing its saved
      // fields. Keep that evidence for any checks that are still running.
      const confirmed = overlappingCheck === activeInstallationCheck
        ? overlappingCheck?.confirmedCopies : undefined;
      const discovered = overlappingDiscoveryCheck === activeDiscoveryCheck
        ? overlappingDiscoveryCheck?.confirmedCopies : undefined;
      if (confirmed || discovered) {
        for (const game of discoveries)
          for (const copy of game.copies) {
            // An explicit incomplete record also supersedes an older discovery.
            discovered?.add(copy.id);
            if (copy.installed && copy.available !== false)
              confirmed?.add(copy.id);
          }
      }
      const merged = mergeDiscovered(games, discoveries);
      const added = merged.length - games.length;
      if (merged !== games) {
        games = merged;
        persist();
      }
      scanMessages = report.messages;
      const found = report.games.length;
      const summary = `${found} installation record${found === 1 ? "" : "s"} found · ${
        added
          ? `${added} new game${added === 1 ? "" : "s"} added`
          : "No new games added"
      }`;
      scanSummary = { text: summary };
      if (!(page === "settings" && settingsTab === "sources")) notify(summary);
      void refreshUninstalls(true);
      void refreshSteamHistory();
    } catch (e) {
      if (!current()) return;
      const text = e instanceof Error ? e.message : String(e);
      scanSummary = { text: `Scan failed. ${text}`, error: true };
      if (!(page === "settings" && settingsTab === "sources")) notify(scanSummary.text, true);
    } finally {
      if (epoch === libraryEpoch && !demoMode && !current()) {
        // Keep the interrupted scan queued. If the folder write is still
        // pending, recordSavedFolders will move the request to its saved list.
        folderScanRequest = {
          epoch,
          folders: JSON.stringify(savedLibraryFolders),
        };
      } else if (
        request?.folders === folders &&
        request === folderScanRequest &&
        current()
      )
        folderScanRequest = undefined;
      busy = "";
      finishInstallationScan?.();
    }
  }
  async function changeFolders(source: AccountSource, paths: string[]) {
    if (!ready || demoMode)
      throw new Error("Open your own library before changing source folders.");
    const epoch = libraryEpoch;
    const previous = settings.libraryFolders?.[source] ?? [];
    settings = {
      ...settings,
      libraryFolders: { ...settings.libraryFolders, [source]: paths },
    };
    persistSettings();
    await persistence;
    if (epoch !== libraryEpoch) return;
    if (failedWrites.has("settings"))
      throw new Error("The folder list could not be saved. Use Retry save in Settings.");
    if (paths.length < previous.length)
      notify("Folder removed from your list. Your games and files were kept.");
  }
  function openGame(g: Game, fromSearch = false) {
    if (page === "library") libraryScroll = savedLibraryScroll;
    detailsOrigin = page === "home" ? "home" : "library";
    // The Store has no details of its own; a library game opened there leaves it.
    if (page === "store") page = "library";
    detailsFromSearch = fromSearch;
    const slopFilteredCopy = page === "library" && !!scopedCopyMatcher;
    detailsCopyScopeId = slopFilteredCopy ? g.id : null;
    window.history.pushState({ slopGame: g.id, slopSearch: fromSearch, slopFilteredCopy }, "");
    selectedId = g.id;
    if (fromSearch) focusSearchNavigation(g.id);
  }
  async function enrich(
    g: Game,
    id: number,
    isCurrent = () => true,
    onApplied?: () => void,
  ) {
    const initialIdentity = identity(g, "pcgw");
    const epoch = libraryEpoch;
    const currentGame = () => {
      if (!isCurrent() || epoch !== libraryEpoch || demoMode) return;
      const latest = gameIndex.get(g.id);
      if (latest && !latest.metadataLocked && identity(latest, "pcgw") === initialIdentity)
        return latest;
    };
    if (g.metadataLocked) return;
    let m: Awaited<ReturnType<typeof api.steamMetadata>>;
    try {
      m = await api.steamMetadata(id);
    } catch (e) {
      if (currentGame()) throw e;
      return;
    }
    const latest = currentGame();
    if (!latest) return;
    const steamCopy = latest.copies.some((c) => c.source === "steam");
    const patch: Partial<Game> = {
      metadataId: id,
      cover: steamCopy || !latest.cover ? m.cover : latest.cover,
      hero: steamCopy || !latest.hero ? m.hero : latest.hero,
      description: m.description,
      developer: m.developer,
      publisher: m.publisher,
      genres: m.genres,
      year: m.year,
      releasedAt:
        latest.metadataId === id
          ? (m.releasedAt ?? latest.releasedAt)
          : m.releasedAt,
      screenshots: m.screenshots,
    };
    updateGame(g.id, keepEdits(latest, patch));
    onApplied?.();
  }
  let historyRefreshing = $state(false),
    historyNext = 0;
  let historyProfile = 0;
  let historyMessage = $state("");
  async function refreshSteamHistory(force = false, announce = force) {
    const account = steamAchievementAccount;
    if (account?.revision !== historyProfile) {
      historyNext = 0;
      historyProfile = account?.revision ?? 0;
    }
    if (
      !api.desktop ||
      !ready ||
      demoMode ||
      libraryMutation ||
      historyRefreshing ||
      !account?.connected ||
      account.reconnectRequired ||
      (!force && (settings.librarySyncHours === 0 || Date.now() < historyNext))
    )
      return;
    historyRefreshing = true;
    const epoch = libraryEpoch;
    const current = () =>
      epoch === libraryEpoch &&
      !demoMode &&
      !libraryMutation &&
      steamAchievementAccount?.connected &&
      !steamAchievementAccount.reconnectRequired &&
      steamAchievementAccount.revision === account.revision;
    try {
      await persistence;
      if (!current()) return;
      const result = await api.syncSteamHistory(force);
      if (!current() || account.revision !== result.revision) return;
      historyNext = result.nextCheckAt;
      games = applySteamHistory(games, result.updates);
      historyMessage = result.warning ?? "Steam play history is up to date.";
      if (announce) notify(historyMessage, !!result.warning);
    } catch (error) {
      if (!current()) return;
      historyNext = Date.now() + 300000;
      historyMessage = String(error);
      if (announce) notify(historyMessage, true);
    } finally {
      historyRefreshing = false;
      if (
        (epoch !== libraryEpoch ||
          account.revision !== steamAchievementAccount?.revision) &&
        ready &&
        !libraryMutation &&
        !demoMode
      )
        void refreshSteamHistory(true, false);
    }
  }
  async function launch(g: Game, saveSlot?: number, playWith?: api.PlayWith) {
    if (busy) return;
    if (demoMode) {
      notify("Sample game — switch to your library to launch installed games.");
      return;
    }
    const action = launchAction(g);
    if (action.unavailable) {
      notify(action.unavailable, true);
      return;
    }
    if (action.storeUrl) {
      await openResource(action.storeUrl);
      return;
    }
    const copyId = preferredCopy(g)?.id;
    const original = gameIndex.get(g.id);
    const copy = original?.copies.find((candidate) => candidate.id === copyId);
    if (!original || !copy) return;
    const epoch = libraryEpoch;
    const launchIdentity = (game: Game, copy: Copy) =>
      JSON.stringify([
        game.addedAt,
        gameContextIdentity(game, copy),
        copy.launchUrl,
        copy.emulation?.profileId,
        copy.emulation?.gamePath,
      ]);
    const identity = launchIdentity(original, copy);
    const currentGame = () => {
      if (epoch !== libraryEpoch || demoMode) return;
      const game = gameIndex.get(g.id);
      const latestCopy = game?.copies.find((candidate) => candidate.id === copy.id);
      if (game && latestCopy && launchIdentity(game, latestCopy) === identity)
        return game;
    };
    busy = `launch:${g.id}`;
    let sent = false;
    if (copy.installed) setPlayState(g.id, "launching");
    try {
      await persistence;
      if (!currentGame()) return;
      if (failedWrites.has("library"))
        throw new Error(
          "Retry saving your library before launching a game.",
        );
      if (copy.source === "emulated" && failedWrites.has("settings"))
        throw new Error("Retry saving your emulator settings before launching this game.");
      const result = await api.launchGame(g.id, copy.id, saveSlot, playWith);
      // A new session may write a new save state.
      if (copy.emulation) saveStateRevision++;
      sent = true;
      if (copy.installed && settings.extras?.minimizeOnLaunch)
        void invoke("minimize_window").catch(() => {});
      const current = currentGame();
      if (!current) return;
      installWatch.start(current, copy);
      if (!copy.installed && copy.source !== "emulated" && copy.source !== "manual")
        downloadRequests = [
          ...downloadRequests.filter((r) => r.copyId !== copy.id),
          { copyId: copy.id, gameId: g.id, requestedAt: Date.now() },
        ];
      if (result.launcherActivity)
        games = games.map((game) =>
          game.id === g.id
            ? { ...game, launcherActivity: result.launcherActivity }
            : game,
        );
      notify(result.historyWarning ?? result.message, !!result.historyWarning);
    } catch (e) {
      if (currentGame()) notify(String(e), true);
    } finally {
      busy = "";
      // Leave "Launching…" up while the game's own window appears.
      if (!sent) setPlayState(g.id);
      else
        setTimeout(() => {
          if ($playStates.get(g.id) === "launching") setPlayState(g.id);
        }, 12_000);
    }
  }
  let lastRandom = "";
  function pickForMe() {
    const game = pickRandom(filtered, (g) => !!preferredCopy(g)?.installed, lastRandom);
    if (!game) {
      notify("No unfinished installed games in this view.");
      return;
    }
    lastRandom = game.id;
    openGame(game);
  }

  // Back and forward across every page, not only game details.
  const viewHistory = createViewHistory();
  $effect(() => {
    const view: View = { page, filter, shelf: homeShelfFilter, gameId: selectedId };
    if (ready) untrack(() => viewHistory.record(view));
  });
  function travel(delta: 1 | -1) {
    if (modal || overlay || libraryMutation || launching) return;
    if (webPage) {
      webPage = null;
      return;
    }
    const view = viewHistory.step(
      delta,
      (v) =>
        (!v.gameId || gameIndex.has(v.gameId)) &&
        (!isCollectionFilter(v.filter as Filter) ||
          collections.some((c) => `collection:${c.id}` === v.filter)),
    );
    if (!view) return;
    if (view.page === "library" && view.filter !== filter) navigate(view.filter as Filter);
    window.history.replaceState({}, "");
    clearSelection();
    selectionMode = false;
    page = view.page;
    filter = view.filter as Filter;
    homeShelfFilter = view.shelf;
    if (view.shelf) scopedSort = homeShelfSorts[view.shelf] ?? "recent";
    detailsOrigin = view.page === "home" ? "home" : "library";
    detailsFromSearch = false;
    detailsCopyScopeId = null;
    selectedId = view.gameId;
  }
  function sideButton(event: MouseEvent) {
    if (event.button !== 3 && event.button !== 4) return;
    event.preventDefault();
    if (event.type === "mouseup") travel(event.button === 3 ? -1 : 1);
  }
  function wheelResize(event: WheelEvent) {
    if (!event.ctrlKey) return;
    event.preventDefault();
    if (modal || overlay || (page !== "library" && page !== "home") || selectedId) return;
    const size = Math.min(250, Math.max(140, settings.coverSize + (event.deltaY < 0 ? 10 : -10)));
    if (size === settings.coverSize) return;
    settings.coverSize = size;
    persistSettings();
  }
  $effect(() => {
    window.addEventListener("wheel", wheelResize, { passive: false });
    return () => window.removeEventListener("wheel", wheelResize);
  });

  const coverSelector = ".cover-button";
  function padAction(action: PadAction) {
    if (launching || libraryMutation) return;
    if (bigPicture) {
      bigPictureView?.pad(action);
      return;
    }
    const focused = document.activeElement as HTMLElement | null;
    const open = document.querySelector<HTMLDialogElement>("dialog[open]");
    if (action === "back") {
      if (overlay) overlay = null;
      else if (modal) closeModal();
      else if (selectedId) closeDetails();
      else travel(-1);
    } else if (action === "search") overlay = overlay === "quick" ? null : "quick";
    else if (action === "menu") overlay = overlay === "shortcuts" ? null : "shortcuts";
    else if (open) {
      // Reuse the dialog's own keyboard handling.
      const key = { up: "ArrowUp", down: "ArrowDown", accept: "Enter" }[action as "up"];
      if (key) focused?.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
    } else if (action === "accept") focused?.click();
    else if (action === "play") {
      const id = selectedId ?? focused?.getAttribute("data-game-id");
      const game = id ? (selected?.id === id ? selected : gameIndex.get(id)) : undefined;
      if (game) void launch(game);
    } else if (action === "previous" || action === "next") {
      const tabs = [
        showHome,
        () => navigate("all"),
        () => navigate("recent"),
        () => navigate("favorites"),
      ];
      const at = page === "home" ? 0 : filter === "recent" ? 2 : filter === "favorites" ? 3 : 1;
      tabs[(at + (action === "next" ? 1 : tabs.length - 1)) % tabs.length]();
    } else if (action === "up" || action === "down" || action === "left" || action === "right")
      moveFocus(
        action,
        selectedId
          ? ".details-page button, .details-page a"
          : page === "store"
            ? ".store-page button"
            : `${coverSelector}, .shelf-title`,
      );
  }
  $effect(() => {
    if (settings.extras?.controller === false) return;
    return untrack(() => watchGamepads(padAction));
  });

  function setExtras(patch: NonNullable<typeof settings.extras>) {
    settings.extras = { ...settings.extras, ...patch };
    persistSettings();
  }
  let trayRecent = $derived(
    settings.extras?.tray
      ? JSON.stringify(
          (homeShelves.find((s) => s.id === "played")?.games ?? [])
            .filter((g) => preferredCopy(g)?.installed)
            .slice(0, 8)
            .map((g) => ({ id: g.id, title: g.title })),
        )
      : "",
  );
  $effect(() => {
    if (!api.desktop || !ready) return;
    const recent = trayRecent;
    void invoke("set_tray", { enabled: !!recent, recent: recent ? JSON.parse(recent) : [] }).catch(
      (e) => untrack(() => notify(`The tray icon could not be updated: ${e}`, true)),
    );
  });
  // Read what launchers, RetroArch and RetroAchievements have recorded.
  let playSyncing = false;
  async function syncPlayTime() {
    if (!api.desktop || !ready || demoMode || playSyncing) return;
    playSyncing = true;
    try {
      const patches = await invoke<PlayPatch[]>("sync_play_time");
      if (patches.length) {
        const found = new Map(patches.map((p) => [p.gameId, p.records]));
        games = games.map((g) => {
          const sourcePlay = found.get(g.id);
          return sourcePlay ? { ...g, sourcePlay } : g;
        });
      }
    } catch (e) {
      console.warn("Play time sync failed", e);
    } finally {
      playSyncing = false;
    }
  }
  $effect(() => {
    if (!api.desktop || !ready || demoMode) return;
    untrack(() => void syncPlayTime());
    const timer = setInterval(() => void syncPlayTime(), 30 * 60_000);
    return () => clearInterval(timer);
  });
  $effect(() => {
    if (!api.desktop) return;
    const stops = [
      listen<{ gameId: string; running: boolean; trackedPlay?: Game["trackedPlay"] }>(
        "play-session",
        ({ payload }) => {
          setPlayState(payload.gameId, payload.running ? "running" : undefined);
          // The emulator or launcher writes its own total as the game closes.
          if (!payload.running) setTimeout(() => void syncPlayTime(), 5000);
          if (payload.trackedPlay)
            games = games.map((g) =>
              g.id === payload.gameId ? { ...g, trackedPlay: payload.trackedPlay } : g,
            );
        },
      ),
      listen<string[]>("files-dropped", ({ payload }) => {
        if (filter === "emulated" && page === "library") void offerDropped(payload);
      }),
      listen<string>("tray-play", ({ payload }) => {
        const game = gameIndex.get(payload);
        if (!game) return;
        // Show the window so a failed launch is visible.
        void invoke("show_window").then(() => launch(game));
      }),
    ];
    return () => stops.forEach((stop) => void stop.then((off) => off()).catch(() => {}));
  });
  $effect(() => {
    if (!ready || demoMode || settings.extras?.startPage !== "last") return;
    if (page !== "home" && page !== "library") return;
    const view = { page, filter: page === "library" ? filter : "all" };
    untrack(() => {
      const old = settings.extras?.lastView;
      if (old?.page !== view.page || old.filter !== view.filter) setExtras({ lastView: view });
    });
  });
  function quickCommands() {
    const go = (id: string, label: string, run: () => void, keywords = "") => ({ id, label, run, keywords });
    return [
      go("home", "Go to Home", showHome),
      go("library", "Open Library", () => navigate("all"), "games all"),
      go("recent", "Recently played", () => navigate("recent")),
      go("favorites", "Favorites", () => navigate("favorites")),
      go("hidden", "Hidden games", () => navigate("hidden")),
      go("stats", "Stats", showStats, "playtime hours year review backlog"),
      go("downloads", "Downloads", showDownloads, "installs updates progress queue"),
      go("store", "Store", showStore, "shop buy new releases upcoming steam epic gog itch gg deals"),
      go("big", "Big picture mode", () => setBigPicture(true), "full screen controller tv couch"),
      go("sources", "Manage sources", showSources, "accounts stores connect sync"),
      go("settings", "Settings", showSettings, "options preferences theme"),
      go("scan", "Scan for games", () => void scan(), "refresh installed"),
      go("add", "Add game", () => openModal("add"), "manual emulated"),
      go("random", "Pick something to play", () => { navigate("all"); void tick().then(pickForMe); }, "random surprise"),
      go("shortcuts", "Keyboard shortcuts", () => void tick().then(() => (overlay = "shortcuts")), "help keys"),
      ...resolvedCollections.map((c) =>
        go(`collection:${c.id}`, `Collection: ${c.name}`, () => navigate(`collection:${c.id}`)),
      ),
    ];
  }
  let openedStartPage = false;
  function openStartPage() {
    if (openedStartPage) return;
    openedStartPage = true;
    const choice = settings.extras?.startPage;
    const last = settings.extras?.lastView;
    if (choice === "library") navigate("all");
    else if (choice === "last" && last?.page === "library") {
      // A removed collection or store falls back to the whole library.
      const known =
        ["all", "recent", "favorites", "hidden"].includes(last.filter) ||
        (isCollectionFilter(last.filter)
          ? collections.some((c) => `collection:${c.id}` === last.filter)
          : games.some((g) => g.copies.some((c) => c.source === last.filter)));
      navigate(known ? (last.filter as Filter) : "all");
    } else return;
    installedOnly = settings.startInstalled && filter !== "hidden";
  }
  let announcedVersion = false;
  $effect(() => {
    if (!ready || launching || demoMode || !api.desktop || !appVersion || announcedVersion) return;
    announcedVersion = true;
    untrack(() => {
      if (settings.extras?.seenVersion === appVersion) return;
      // A brand new library has nothing to compare against.
      if (games.length) overlay = "whats-new";
      setExtras({ seenVersion: appVersion });
    });
  });
  let executablePickerRequest = 0;
  function invalidateExecutablePicker() {
    executablePickerRequest++;
  }
  async function browse(event: MouseEvent) {
    if (busy === "add") return;
    const form = (event.currentTarget as HTMLButtonElement).form;
    const epoch = libraryEpoch;
    const request = ++executablePickerRequest;
    const current = () =>
      form?.isConnected &&
      request === executablePickerRequest &&
      epoch === libraryEpoch &&
      modal === "add" &&
      addMode === "pc";
    try {
      const path = await api.chooseExecutable();
      if (!current()) return;
      if (path) {
        addPath = path;
        if (!addTitle)
          addTitle =
            path
              .split(/[\\/]/)
              .at(-1)
              ?.replace(/\.exe$/i, "") ?? "";
      } else if (!api.desktop)
        formError = "Choose an executable from the desktop app.";
    } catch (e) {
      if (current()) formError = String(e);
    }
  }
  const banishedAddError = "This game is banished. Restore it from Settings first.";
  async function addGame(e: SubmitEvent) {
    e.preventDefault();
    if (busy || !ready) return;
    invalidateExecutablePicker();
    const form = e.currentTarget as HTMLFormElement;
    const currentForm = () =>
      form.isConnected && modal === "add" && addMode === "pc";
    const title = addTitle;
    const path = addPath;
    const steamId = addSteamId;
    const sameDraft = () =>
      addTitle === title && addPath === path && addSteamId === steamId;
    const epoch = libraryEpoch;
    busy = "add";
    formError = "";
    try {
      if (demoMode)
        throw new Error("Switch to your own library before adding a game.");
      const id = steamId.trim() ? Number(steamId) : undefined;
      if (id !== undefined && !validSteamAppId(id)) {
        formError = steamAppIdError;
        return;
      }
      const game = await api.manualGame(title, path, id);
      if (epoch !== libraryEpoch || demoMode) return;
      if (!allowedGames([game], banishedGames).length) {
        if (currentForm() && sameDraft()) formError = banishedAddError;
        return;
      }
      games = [...games, game];
      persist();
      if ((currentForm() || modal !== "add") && sameDraft()) {
        addTitle = "";
        addPath = "";
        addSteamId = "";
        if (currentForm()) {
          closeModal();
          selectedId = game.id;
        }
      }
      notify(`${game.title} added to your library.`);
      if (id) void enrich(game, id).catch(() => {});
    } catch (e) {
      if (epoch === libraryEpoch && currentForm() && sameDraft())
        formError = String(e);
    } finally {
      busy = "";
    }
  }
  async function saveEmulatorProfiles(profiles: EmulatorProfile[]) {
    if (demoMode)
      throw new Error(
        "Return to your library before changing emulator profiles.",
      );
    settings = { ...settings, emulators: profiles };
    persistSettings();
    await persistence;
    if (failedWrites.has("settings"))
      throw new Error("Emulator profiles could not be saved. Try again.");
  }
  async function saveRomFolders(folders: RomFolder[]) {
    if (demoMode)
      throw new Error("Return to your library before changing ROM folders.");
    settings = { ...settings, romFolders: folders };
    persistSettings();
    await persistence;
    if (failedWrites.has("settings"))
      throw new Error("ROM folders could not be saved. Try again.");
  }
  let droppedRoms = $state<api.DroppedRom[]>([]);
  let retryDrop: string[] = [];
  function fileDrag(event: DragEvent) {
    return (
      filter === "emulated" &&
      page === "library" &&
      !modal &&
      !demoMode &&
      !event.dataTransfer?.types.includes(GAME_DRAG_TYPE) &&
      !!event.dataTransfer?.types.includes("Files")
    );
  }
  function romDragOver(event: DragEvent) {
    if (!fileDrag(event)) return;
    event.preventDefault();
    event.dataTransfer!.dropEffect = "copy";
  }
  function romDrop(event: DragEvent) {
    if (!fileDrag(event)) return;
    event.preventDefault();
    const files = [...(event.dataTransfer?.files ?? [])];
    if (files.length && !api.sendDroppedFiles(files))
      notify("Dropping files needs the desktop app.", true);
  }
  async function offerDropped(paths: string[]) {
    if (demoMode || !paths.length) return;
    try {
      const found = await api.inspectDropped(paths);
      if (!found.length) {
        notify("Those files are not games an emulator can open.", true);
        return;
      }
      page = "library";
      droppedRoms = found;
    } catch (e) {
      notify(String(e), true);
    }
  }
  function setupForDrop() {
    retryDrop = droppedRoms.map((r) => r.path);
    droppedRoms = [];
    settingsTab = "emulation";
    showSettings();
  }
  async function prepareEmulation() {
    if (demoMode)
      throw new Error("Return to your library before scanning ROM folders.");
    await persistence;
    requireSavedEmulationData();
  }
  async function importRomBatch(
    picks: { title: string; path: string; discs?: string[] }[],
    profileId: string,
    platform: ConsoleId,
  ) {
    const epoch = libraryEpoch;
    await prepareEmulation();
    const result = await api.addEmulatedBatch(picks, profileId, platform);
    if (epoch !== libraryEpoch || demoMode) return undefined;
    const allowed = allowedGames(result.games, banishedGames);
    if (allowed.length) {
      games = [...games, ...allowed];
      persist();
    }
    return {
      added: allowed.length,
      failed: result.failed.length,
      blocked: result.games.length - allowed.length,
    };
  }
  function requireSavedEmulationData() {
    // Native emulation commands read games and emulator profiles from SQLite.
    if (failedWrites.has("library") || failedWrites.has("settings"))
      throw new Error("Retry saving your library before changing emulated games.");
  }
  async function addEmulatedGame(
    input: EmulatedGameInput,
    isCurrentDraft: () => boolean,
  ) {
    const epoch = libraryEpoch;
    if (demoMode)
      throw new Error("Return to your library before adding emulated games.");
    await persistence;
    requireSavedEmulationData();
    const game = await api.addEmulated(input);
    if (epoch !== libraryEpoch || demoMode) return;
    if (!allowedGames([game], banishedGames).length)
      throw new Error(banishedAddError);
    games = [...games, game];
    persist();
    if (modal === "add" && addMode === "emulated" && isCurrentDraft()) {
      closeModal();
      selectedId = game.id;
    }
    notify(`${game.title} added to your library.`);
  }
  const emulatedSaves = new Map<string, symbol>();
  async function saveEmulatedGame(
    input: EmulatedGameInput,
    isCurrentDraft: () => boolean,
  ) {
    if (!selected || demoMode) return;
    const gameId = selected.id;
    const copy = preferredCopy(selected);
    const original = gameIndex.get(gameId);
    if (!copy?.emulation || !original) return;
    const emulation = copy.emulation;
    const epoch = libraryEpoch;
    const identity = discoveryIdentity(original);
    const key = versionKey(gameId, copy.id);
    const request = Symbol();
    emulatedSaves.set(key, request);
    const currentGame = () => {
      if (
        epoch !== libraryEpoch ||
        demoMode ||
        emulatedSaves.get(key) !== request
      )
        return;
      const game = gameIndex.get(gameId);
      const currentEmulation = game?.copies.find(
        (candidate) => candidate.id === copy.id,
      )?.emulation;
      if (
        game &&
        discoveryIdentity(game) === identity &&
        currentEmulation?.profileId === emulation.profileId &&
        currentEmulation.platform === emulation.platform &&
        currentEmulation.gamePath === emulation.gamePath &&
        currentEmulation.retroAchievementsGameId === emulation.retroAchievementsGameId
      )
        return game;
    };
    try {
      await persistence;
      if (!currentGame()) return;
      requireSavedEmulationData();
      const updated = await api.updateEmulated(
        gameId,
        copy.id,
        input.profileId,
        input.gamePath,
        input.platform,
      );
      const current = currentGame();
      if (!current) return;
      updateGame(gameId, {
        title: input.title,
        copies: current.copies.map((c) => (c.id === copy.id ? updated : c)),
      });
      if (modal === "emulation" && selectedId === gameId && isCurrentDraft())
        closeModal();
      notify("Emulator launch settings saved.");
    } catch (e) {
      if (currentGame()) throw e;
    } finally {
      if (emulatedSaves.get(key) === request) emulatedSaves.delete(key);
    }
  }
  // An update restarts the app, so every pending edit must reach SQLite first.
  async function flushWrites() {
    scraped.flush();
    if (!demoMode) flushEnrichment();
    let pending: typeof persistence;
    do {
      if (notesSaveTimer) persist();
      pending = persistence;
      await pending;
    } while (pending !== persistence || notesSaveTimer);
    return !failedWrites.size;
  }
  let switchingLibrary = $state(false);
  async function toggleDemo() {
    if (!ready || libraryMutation || switchingLibrary) return;
    const epoch = libraryEpoch;
    const saveError = demoMode
      ? "Could not return to your library. Use Retry save in Settings, then try again."
      : "Could not open Preview. Use Retry save in Settings, then try again.";
    switchingLibrary = true;
    try {
      if (!demoMode) {
        if (notesSaveTimer) persist();
        scraped.flush();
        flushEnrichment();
      }
      // Reloading either library can replace unsaved state, including the
      // global theme edited in Preview.
      let pending: typeof persistence;
      do {
        if (!ready || epoch !== libraryEpoch) return;
        if (notesSaveTimer) persist();
        pending = persistence;
        await pending;
      } while (pending !== persistence || notesSaveTimer);
      if (!ready || epoch !== libraryEpoch) return;
      if (failedWrites.size) {
        notify(saveError, true);
        return;
      }
      if (toast === saveError) toast = "";
    } finally {
      switchingLibrary = false;
    }
    manualMetadata.clear();
    libraryEpoch++;
    scanSummary = undefined;
    installWatch.clear();
    pendingUninstalls.clear();
    closeModal();
    selectedId = null;
    query = "";
    filter = "all";
    activitySource = "all";
    page = "home";
    window.history.replaceState({}, "");
    if (demoMode) {
      demoMode = false;
      void loadLibrary();
    } else {
      demoMode = true;
      games = demoGames();
    }
    selectedId = null;
    query = "";
    filter = "all";
    page = "home";
  }
  async function loadLibrary() {
    const epoch = ++libraryEpoch;
    installWatch.clear();
    pendingUninstalls.clear();
    ready = false;
    loadError = "";
    try {
      await persistence;
      if (epoch !== libraryEpoch) return;
      const coverCatalog = api.desktop ? api.readPreparedCoverCatalog() : undefined;
      const [library, blocked] = await Promise.all([
        api.loadLibrary(),
        api.listBanished(),
      ]);
      if (epoch !== libraryEpoch) return;
      banishedGames = blocked;
      settings = {
        ...defaultSettings,
        ...library.settings,
        theme: resolveTheme(library.settings.theme).id,
      };
      settingsLoaded = true;
      savedLibraryFolders = library.settings.libraryFolders ?? {};
      installedOnly = settings.startInstalled;
      sort = sortOptions.some(([id]) => id === settings.librarySort)
        ? settings.librarySort!
        : "title";
      const existing = allowedGames(library.games, banishedGames);
      games = existing.map(baselineMetadata);
      for (let i = 0; i < games.length; i++)
        if (games[i] !== existing[i]) dirtyMetadataAttempts.add(games[i].id);
      if (!api.desktop && !games.length && !banishedGames.length) {
        demoMode = true;
        games = demoGames();
      }
      if (coverCatalog) {
        await tick();
        if (epoch !== libraryEpoch) return;
        const firstCovers = homeShelves
          .slice(0, 3)
          .flatMap((s) =>
            s.games.slice(
              0,
              Math.ceil(
                Math.max(600, window.innerWidth - 280) /
                  Math.max(120, settings.coverSize * 0.75),
              ) + 2,
            ),
          );
        await api.prepareLibraryStart(
          presentedGames,
          firstCovers,
          coverCatalog,
          () => epoch === libraryEpoch,
        );
        if (epoch !== libraryEpoch) return;
      }
      ready = true;
      openStartPage();
      if (dirtyEnrichment.size || dirtyMetadataAttempts.size)
        enrichmentSaveTimer = setTimeout(flushEnrichment, 1000);
      if (api.desktop) {
        void accountManager
          .load()
          .then(async () => {
            await accountManager.syncAll(true);
            void refreshSteamHistory();
          })
          .catch((e) => notify(`Connections could not load: ${e}`, true));
        if (!games.length) void scan();
        else void refreshInstalls();
      }
    } catch (e) {
      if (epoch !== libraryEpoch) return;
      loadError = String(e);
      notify("Your library could not open.", true);
    }
  }
  onMount(() => {
    if (api.desktop)
      api
        .providerStatus()
        .then((status) => (providers = status))
        .catch((e) => notify(String(e), true));
    const retryTimer = setInterval(() => {
      clockTick = Date.now();
      void refreshUninstalls();
      void refreshInstalls();
      reconcileEnrichment();
      void accountManager.syncAll(true);
      void refreshSteamHistory();
    }, 60_000);
    let disposed = false;
    let stopArtwork: (() => void) | undefined;
    void api
      .listenArtworkDownloads((delta) => {
        artworkDownloads = Math.max(0, artworkDownloads + delta);
      })
      .then((stop) => {
        if (disposed) stop();
        else stopArtwork = stop;
      })
      .catch(() => {});
    void loadLibrary();
    return () => {
      disposed = true;
      libraryEpoch++;
      stopArtwork?.();
      api.setLibraryArtwork([]);
      clearTimeout(toastTimer);
      clearTimeout(enrichmentSaveTimer);
      clearTimeout(notesSaveTimer);
      clearInterval(retryTimer);
      enrichmentQueue.clear();
      accountManager.dispose();
    };
  });
</script>

{#snippet emulatedExtras(
  cardWidth: number = Math.round(
    settings.coverSize * (settings.comfortableLibrary ? 1 : 0.75),
  ),
  gap: number = settings.comfortableLibrary ? 24 : 16,
)}
  {#if systemFilter}<SystemHeader
      system={systemFilter}
      games={presentedGames}
      profiles={settings.emulators ?? []}
      onprofile={setSystemProfile}
      look={settings.extras?.systemLooks?.[systemFilter]}
      onlook={setSystemLook}
    />{/if}
  {#if emulatedSystems.length && !searchActive}<RecentlyPlayed
      games={emulatedRecent}
      {cardWidth}
      {gap}
      busy={!!busy}
      onopen={openGame}
      onplay={(game) => launch(game)}
      oncontext={showGameContext}
    />{/if}
{/snippet}


{#if droppedRoms.length}
  <RomDropDialog
    items={droppedRoms}
    profiles={settings.emulators ?? []}
    onimport={importRomBatch}
    onsetup={setupForDrop}
    onclose={() => (droppedRoms = [])}
  />
{/if}

<svelte:window
  onmousedown={sideButton}
  ondragover={romDragOver}
  ondrop={romDrop}
  onmouseup={sideButton}
  ondragend={endGameDrag}
  onkeydown={keyboard}
  onpopstate={popstate}
  onfocus={() => {
    clockTick = Date.now();
    void refreshUninstalls();
    void refreshInstalls();
    reconcileEnrichment();
    void accountManager.syncAll(true);
    void refreshSteamHistory();
  }}
  ononline={() => {
    reconcileEnrichment();
    void accountManager.syncAll(true);
    void refreshSteamHistory();
  }}
/>
{#if launching}<LaunchSplash
    {ready}
    failed={!!loadError}
    oncomplete={() => (launching = false)}
  />{/if}
<div
  class="app-shell"
  class:dim-uninstalled={settings.extras?.dimUninstalled !== false}
  inert={libraryMutation || launching}
  style:--sidebar-width={sidebarWidth === null
    ? undefined
    : `${sidebarWidth}px`}
>
  <aside class="sidebar">
    <div class="brand-row">
      <button class="brand" onclick={showHome} aria-label="SlopLauncher Home"
        ><span class="brand-mark"><AppLogo /></span><span
          >slop<span class="brand-light">launcher</span></span
        ></button
      >
      <button
        class="brand-settings"
        class:nav-active={page === "settings"}
        aria-label="Settings"
        title="Settings"
        disabled={!ready}
        onclick={showSettings}><Cog size={18} /></button
      >
    </div>
    <nav class="primary-nav" aria-label="Main navigation">
      <button class:nav-active={page === "home"} onclick={showHome}
        ><House size={19} /><span>Home</span></button
      >
      <button
        class:nav-active={page === "library" && filter === "all"}
        onclick={() => navigate("all")}
        ><Library size={19} /><span>Library</span><span class="nav-count"
          >{libraryCounts.library}</span
        ></button
      >
      <button
        class:nav-active={page === "library" && filter === "recent"}
        onclick={() => navigate("recent")}
        ><Clock3 size={18} /><span>Recently played</span></button
      >
      <button
        class:nav-active={page === "library" && filter === "favorites"}
        onclick={() => navigate("favorites")}
        ><Heart size={18} /><span>Favorites</span><span class="nav-count"
          >{favoriteCount || ""}</span
        ></button
      >
      <button class:nav-active={page === "store"} onclick={showStore}
        ><Store size={18} /><span>Store</span></button
      >
      <button class:nav-active={page === "downloads"} disabled={!ready} onclick={showDownloads}
        ><Download size={18} /><span>Downloads</span>{#if downloadsInFlight}<span
            class="nav-count"
            aria-label={`${downloadsInFlight} in progress`}>{downloadsInFlight}</span
          >{/if}</button
      >
      <button
        class:nav-active={page === "library" && filter === "hidden"}
        aria-label="Hidden Games"
        title="Hidden Games"
        onclick={() => navigate("hidden")}
        ><EyeOff size={18} /><span>Hidden Games</span><span
          class="nav-count"
          aria-hidden="true">{hiddenCount}</span
        ></button
      >
    </nav>
    <div class="sidebar-library-nav">
      <div class="nav-heading">
        COLLECTIONS <button
          aria-label="New collection"
          class:collection-drop-over={dropCollection === "new"}
          ondragover={(event) => collectionDragOver(event)}
          ondragleave={() => (dropCollection = null)}
          ondrop={(event) => collectionDrop(event)}
          title={demoMode
            ? "Use your own library to create collections"
            : "Create a collection"}
          disabled={demoMode || !ready}
          onclick={() => editCollection()}><Plus size={14} /></button
        >
      </div>
      {#if collections.some((c) => !c.rule && !folderCounts.get(c.id))}
        <p class="collection-drag-instruction" role="status">
          {draggedGame ? "Drop into a collection" : "Drag games here to collect"}
        </p>
      {/if}
      <nav
        class="collection-nav"
        class:collection-drag-active={!!draggedGame}
        aria-label="Collections"
      >
        {#each collections as collection (collection.id)}<button
            class:collection-drop-ready={!!draggedGame && !collection.rule}
            class:collection-drop-over={dropCollection === collection.id}
            class:collection-drop-blocked={!!draggedGame && !!collection.rule}
            ondragover={(event) => collectionDragOver(event, collection)}
            ondragleave={(event) => {
              if (
                !(event.relatedTarget instanceof Node) ||
                !event.currentTarget.contains(event.relatedTarget)
              )
                dropCollection = null;
            }}
            ondrop={(event) => collectionDrop(event, collection.id)}
            class:nav-active={page === "library" &&
              filter === `collection:${collection.id}`}
            onclick={() => navigate(`collection:${collection.id}`)}
            title={draggedGame
              ? `${collection.name} · ${dropMessage(collection)}`
              : collection.name}
            ><Folder size={17} /><span class="collection-nav-name"
              >{collection.name}</span
            ><span class="nav-count" class:collection-drop-label={!!draggedGame}
              >{draggedGame
                ? dropMessage(collection)
                : (folderCounts.get(collection.id) ?? 0)}</span
            ></button
          >
        {:else}<span class="collection-nav-empty"
            >{demoMode
              ? "Your library, your collections"
              : "No collections yet"}</span
          >{/each}
      </nav>
      <div class="nav-heading">
        YOUR SOURCES <button aria-label="Add or connect a source" title="Add or connect a source" onclick={showSources}
          ><Plus size={14} /></button
        >
      </div>
      <nav class="source-nav" aria-label="Game sources">
        {#each sources as source}<button
            class:nav-active={page === "library" && filter === source}
            onclick={() => navigate(source)}
            ><span class="store-icon" data-source={source} aria-hidden="true"
              >{#if sourceIcons[source]}<img
                  src={sourceIcons[source]}
                  alt=""
                />{:else}<PenLine size={13} />{/if}</span
            ><span>{sourceNames[source]}</span><span class="nav-count"
              >{sourceCounts.get(source) ?? 0}</span
            ></button
          >{/each}
      </nav>
    </div>
    <div class="sidebar-bottom">
      {#if demoMode}<button
          class="sample-indicator"
          disabled={switchingLibrary || !ready}
          onclick={toggleDemo}
          ><FlaskConical size={15} /><span>Sample library</span><ArrowUpRight
            size={14}
          /></button
        >{/if}
      <button class:nav-active={page === "stats"} disabled={!ready} onclick={showStats}
        ><ChartColumn size={17} />Stats</button
      >
      <UpdateNotice version={appVersion} beforeinstall={flushWrites} />
    </div>
    <!-- A focusable separator is the standard keyboard-accessible splitter control. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="sidebar-resize"
      class:resizing={sidebarPointer !== null}
      role="separator"
      aria-label="Resize sidebar"
      aria-orientation="vertical"
      aria-valuemin={sidebarMinWidth}
      aria-valuemax={sidebarMaxWidth}
      aria-valuenow={sidebarWidth ?? 188}
      tabindex="0"
      onpointerdown={beginSidebarResize}
      onpointermove={moveSidebarResize}
      onpointerup={(event) => endSidebarResize(event, true)}
      onpointercancel={(event) => endSidebarResize(event, false)}
      onlostpointercapture={(event) => endSidebarResize(event, false)}
      onkeydown={keySidebarResize}
    ></div>
  </aside>

  <div class="workspace">
    <header class="topbar" class:browsing={!!webPage}>
      <div class="breadcrumbs">
        {#if selected}
          <button
            class="library-back-button"
            onclick={closeDetails}
            title={detailsOrigin === "home"
              ? "Return to Home"
              : "Return to your library"}
            ><ArrowLeft size={15} />{detailsOrigin === "home"
              ? "Home"
              : "Library"}</button
          >
          <ChevronRight size={13} /><span>{selected.title}</span>
        {/if}
      </div>
      {#if webPage}
        {#key webPage}<WebPageBar
            url={webPage.url}
            area={webPage.gameId === null
              ? ".workspace > .store-page"
              : ".workspace > .details-page"}
            back={webPage.gameId === null ? "Back to Store" : "Back to Game Details"}
            onclose={() => (webPage = null)}
            onerror={(message) => notify(message, true)}
          />{/key}
      {/if}
      <div class="topbar-actions">
        <div class="library-search global-search" title="Search your games (/). Ctrl K opens the quick launcher.">
            <Search size={17} /><input
              bind:this={searchInput!}
              bind:value={query}
              oninput={searchFromAnywhere}
              placeholder="Search your games"
              aria-label="Search your games"
              aria-describedby={onlySearchResult ? "search-open-hint" : undefined}
            />{#if onlySearchResult && page === "library" && !selectedId}<kbd
                id="search-open-hint"
                aria-label="Press Enter to open the only result"
                title="Open the only result"
                >Enter</kbd
              >{/if}{#if query}<button
                aria-label="Clear search"
                title="Clear search (Esc)"
                onclick={clearLibrarySearch}><X size={14} /></button
              >{:else}<kbd>/</kbd>{/if}
          </div>
        <button
          class="icon-button"
          aria-label="Big picture mode"
          title="Big picture mode (F11)"
          disabled={!ready}
          onclick={() => setBigPicture(true)}><Tv size={17} /></button
        >
        <button
          class="icon-button"
          aria-label="Refresh installed games"
          disabled={!!busy || demoMode || !api.desktop || !ready}
          onclick={scan}
          ><RefreshCw size={17} class={busy === "scan" ? "spin" : ""} /></button
        >
        <div class="topbar-divider"></div>
        <button
          class="add-game-button"
          disabled={!ready || demoMode}
          onclick={() => openModal("add")}><Plus size={16} />Add game</button
        >
      </div>
    </header>

    {#if page === "setup"}
      <SetupWizard
        {games}
        {settings}
        {providers}
        accounts={accountStates}
        manager={accountManager}
        disabled={demoMode || !ready}
        onproviders={(status) => (providers = status)}
        onfolders={changeFolders}
        onemulators={saveEmulatorProfiles}
        onclose={showSources}
      />
    {:else if page === "downloads"}
      <DownloadsPage
        rows={downloadRowsNow}
        {games}
        onopen={(game) => {
          page = "library";
          openGame(game);
        }}
        onstart={startDownload}
        onshow={showSteamDownloads}
      />
    {:else if page === "stats"}
      <StatsPage
        games={[...collapsedBrowsable, ...presentedGames.filter((g) => g.hidden)]}
        showHidden={!!settings.showHiddenGames}
        members={(id) => versionsIndex.members(id)}
        demo={demoMode}
        onopen={(game) => {
          page = "library";
          openGame(game);
        }}
      />
    {:else if page === "store" && !selected}
      <StorePage
        bind:genres={storeGenres}
        bind:query={storeQuery}
        bind:filter={storeFilter}
        played={playedForStore}
        owned={ownedInStore}
        showOwned={!!settings.extras?.storeShowOwned}
        onshowowned={(storeShowOwned) => setExtras({ storeShowOwned })}
        preferred={settings.preferredSource}
        onopen={openStorefront}
      />
    {:else if page === "settings"}
      <main class="settings-page" aria-labelledby="settings-page-title">
        <div class="settings-page-heading">
          <div>
            <h1 id="settings-page-title">Settings</h1>
          </div>
          <div class="settings-heading-actions">
          <span class="settings-save-state"
            >{saveStatus === "error"
              ? "Could not save changes"
              : "Changes save automatically"}{#if saveStatus === "error"}<button
                class="text-button"
                onclick={retryPendingSave}
                >Retry save</button
              >{/if}</span
          >
          <button class="secondary-button" onclick={showSetup}
            title="Connect games, artwork or achievements"
            >Setup wizard</button
          >
          </div>
        </div>
        <div class="settings-layout">
          <nav class="settings-nav" aria-label="Settings sections">
            {#each settingsTabs as tab}
              <button
                class:active={settingsTab === tab.id}
                aria-current={settingsTab === tab.id ? "page" : undefined}
                onclick={() => (settingsTab = tab.id)}
              ><tab.icon size={16} /><span>{tab.label}</span></button>
            {/each}
            <div class="settings-nav-about">
              <span class="brand-mark"><AppLogo /></span>
              <div><strong>SlopLauncher {appVersion}</strong><small>Stored on your PC</small></div>
            </div>
          </nav>
          <div
            class="settings-content"
            class:no-rail={settingsTab === "sources" || settingsTab === "emulation" || settingsTab === "storage" || settingsTab === "activity"}
          >
           <div class="settings-main">
            {#if settingsTab === "appearance"}
              <section class="settings-panel" aria-label="Appearance">
                <header class="settings-panel-head"><h2>Appearance</h2><p>Make the launcher look and feel the way you like.</p></header>
                <div class="settings-group"><div class="settings-group-head"><h3>Theme</h3><p>Pick a look. Your accent color works with any theme.</p></div><div class="settings-group-body">
<ThemePicker value={settings.theme} onchange={setTheme} />
              <div class="setting-row">
                <div>
                  <strong>Text size</strong>
                  <p>Scales everything outside big picture, which has its own setting.</p>
                </div>
                <select
                  aria-label="Text size"
                  value={textScale}
                  onchange={(event) => setExtras({ textScale: Number(event.currentTarget.value) })}
                  >{#each textScales as scale}<option value={scale}
                      >{Math.round(scale * 100)}%</option
                    >{/each}</select
                >
              </div>
              <div class="setting-row">
                <div>
                  <strong>Accent color</strong>
                  <p>Use your own highlight color with any theme.</p>
                </div>
                <div class="accent-control">
                  {#if settings.extras?.accent}<button
                      class="text-button"
                      onclick={() => setExtras({ accent: undefined })}>Reset</button
                    >{/if}
                  <input
                    type="color"
                    aria-label="Accent color"
                    value={settings.extras?.accent ?? resolveTheme(settings.theme).colors[8]}
                    onchange={(event) => setExtras({ accent: event.currentTarget.value })}
                  />
                </div>
              </div>
</div></div>
                <div class="settings-group"><div class="settings-group-head"><h3>Library view</h3><p>How games are laid out.</p></div><div class="settings-group-body">
              <div class="setting-row">
                <div>
                  <strong>Dim games that are not installed</strong>
                  <p>Fade their box art. Hovering a cover shows it in full.</p>
                </div>
                <input
                  type="checkbox"
                  aria-label="Dim games that are not installed"
                  checked={settings.extras?.dimUninstalled !== false}
                  onchange={(event) => setExtras({ dimUninstalled: event.currentTarget.checked })}
                />
              </div>
              <div class="setting-row">
                <div>
                  <strong>Compact library</strong>
                  <p>Smaller covers and tighter spacing to show more rows.</p>
                </div>
                <input
                  aria-label="Compact library"
                  type="checkbox"
                  checked={!settings.comfortableLibrary}
                  onchange={(event) => {
                    settings.comfortableLibrary = !event.currentTarget.checked;
                    persistSettings();
                  }}
                />
              </div>
              <div class="setting-row">
                <div>
                  <strong>Cover size</strong>
                  <p>
                    {Math.round(
                      settings.coverSize *
                        (settings.comfortableLibrary ? 1 : 0.75),
                    )}px minimum width
                  </p>
                </div>
                <input
                  aria-label="Settings cover size"
                  type="range"
                  min="140"
                  max="250"
                  step="10"
                  bind:value={settings.coverSize}
                  onchange={persistSettings}
                />
              </div>
</div></div>
                <div class="settings-group"><div class="settings-group-head"><h3>Startup</h3><p>What you see when the app opens.</p></div><div class="settings-group-body">
              <div class="setting-row">
                <div>
                  <strong>Open the app on</strong>
                  <p>Choose the page you see first.</p>
                </div>
                <select
                  aria-label="Open the app on"
                  value={settings.extras?.startPage ?? "home"}
                  onchange={(event) =>
                    setExtras({
                      startPage: event.currentTarget.value as "home" | "library" | "last",
                    })}
                >
                  <option value="home">Home</option>
                  <option value="library">Library</option>
                  <option value="last">Where I left off</option>
                </select>
              </div>
              <div class="setting-row">
                <div>
                  <strong>Start with installed games</strong>
                  <p>Show games ready to play when opening the app.</p>
                </div>
                <input
                  aria-label="Start with installed games"
                  type="checkbox"
                  bind:checked={settings.startInstalled}
                  onchange={persistSettings}
                />
              </div>
</div></div>
              </section>
            {:else if settingsTab === "library"}
              <section class="settings-panel" aria-label="Library">
                <header class="settings-panel-head"><h2>Library</h2><p>How your games are found, grouped and kept up to date.</p></header>
                <div class="settings-group"><div class="settings-group-head"><h3>Keeping up to date</h3><p>Automatic checks for new games and missing artwork.</p></div><div class="settings-group-body">
              <div class="setting-row">
                <div>
                  <strong>Automatic library sync</strong>
                  <p>
                    Check connected stores for newly owned games. The schedule
                    survives restarts. Failed syncs wait at least one hour; Sync
                    in Manage sources is always available.
                  </p>
                </div>
                <select
                  aria-label="Automatic library sync"
                  value={settings.librarySyncHours ?? 6}
                  onchange={(event) => {
                    settings.librarySyncHours = Number(
                      event.currentTarget.value,
                    );
                    persistSettings();
                  }}
                >
                  <option value={0}>Manual only</option>
                  <option value={1}>Every hour</option>
                  <option value={6}>Every 6 hours</option>
                  <option value={12}>Every 12 hours</option>
                  <option value={24}>Daily</option>
                </select>
              </div>
              <div class="setting-row">
                <div>
                  <strong>Automatically fill missing artwork & metadata</strong>
                  <p>
                    One automatic pass for newly discovered or rematched games.
                    Use Scan metadata in Metadata & cover status below to retry
                    gaps.
                  </p>
                </div>
                <input
                  aria-label="Automatically fill missing artwork and metadata"
                  type="checkbox"
                  checked={settings.autoFillGaps !== false}
                  onchange={(event) => {
                    settings.autoFillGaps = event.currentTarget.checked;
                    persistSettings();
                    reconcileEnrichment();
                  }}
                />
              </div>

</div></div>
                <div class="settings-group"><div class="settings-group-head"><h3>Duplicates & visibility</h3><p>Control which copies and games show up.</p></div><div class="settings-group-body">
              <div class="setting-row">
                <div>
                  <strong>Hide duplicate games</strong>
                  <p>
                    Show one version of matching games. All copies and personal
                    data are kept; switch versions in game details. Favorites
                    and hidden status always apply to all matching copies, even
                    when this option is off.
                  </p>
                </div>
                <input
                  type="checkbox"
                  aria-label="Hide duplicate games"
                  checked={!!settings.hideDuplicateGames}
                  onchange={(e) => {
                    settings.hideDuplicateGames = e.currentTarget.checked;
                    persistSettings();
                  }}
                />
              </div>
              <div class="setting-row">
                <div>
                  <strong>Group ROM versions</strong>
                  <p>
                    One tile for the regions, translations and hacks of an
                    emulated game, with a version picker on its page.
                  </p>
                </div>
                <input
                  type="checkbox"
                  aria-label="Group ROM versions"
                  checked={!settings.extras?.separateRomVersions}
                  onchange={(e) => {
                    settings.extras = {
                      ...settings.extras,
                      separateRomVersions: !e.currentTarget.checked,
                    };
                    persistSettings();
                  }}
                />
              </div>
              <div class="setting-row">
                <div>
                  <strong>Preferred platform</strong>
                  <p>
                    Default version for duplicates. A manually selected version
                    takes priority.
                  </p>
                </div>
                <select
                  aria-label="Preferred platform"
                  value={settings.preferredSource ?? "steam"}
                  onchange={(e) => {
                    settings.preferredSource = e.currentTarget.value as Source;
                    persistSettings();
                  }}
                  >{#each sources as source}<option value={source}
                      >{sourceNames[source]}</option
                    >{/each}</select
                >
              </div>
              <div class="setting-row">
                <div>
                  <strong>Show hidden games</strong>
                  <p>
                    Include hidden games in your library, favorites, and
                    collections. Use the eye on a cover to unhide a game.
                  </p>
                </div>
                <input
                  aria-label="Show hidden games"
                  type="checkbox"
                  checked={!!settings.showHiddenGames}
                  onchange={(event) => {
                    settings.showHiddenGames = event.currentTarget.checked;
                    persistSettings();
                  }}
                />
              </div>
</div></div>
                <div class="settings-group"><div class="settings-group-head"><h3>Metadata & blocked games</h3><p>Check for gaps and manage what imports skip.</p></div><div class="settings-maintenance">
        <MetadataStatus
          games={presentedGames}
          failures={failedCovers}
          onrefresh={scanMissingMetadata}
          onopen={(game) => {
            page = "library";
            openGame(game);
          }}
          busy={enrichmentProgress.running + enrichmentProgress.queued > 0 ||
            demoMode ||
            !ready}
        />
        <button
          class="banished-settings-card"
          onclick={() => openModal("banished")}
          disabled={demoMode}
          ><span
            ><strong>Banished games</strong><small
              >Manage games blocked from imports and scans</small
            ></span
          ><b>{banishedGroups.length}</b><ChevronDown size={16} /></button
        >
                </div></div>
              </section>
            {:else if settingsTab === "desktop"}
              <section class="settings-panel" aria-label="Desktop and data">
                <header class="settings-panel-head"><h2>Desktop & data</h2><p>Windows behavior, controllers, backups and the sample library.</p></header>
                <div class="settings-group"><div class="settings-group-head"><h3>Windows & controller</h3><p>How SlopLauncher behaves on your PC.</p></div><div class="settings-group-body">
              <DesktopSettings
                extras={settings.extras ?? {}}
                onchange={setExtras}
                onerror={(message) => notify(message, true)}
              />
</div></div>
                <div class="settings-group"><div class="settings-group-head"><h3>Backup & samples</h3><p>Protect your data or try the app with sample games.</p></div><div class="settings-group-body">
              <div class="setting-row">
                <div>
                  <strong>Backup</strong>
                  <p>
                    Save games, notes, ratings, collections and play history to a
                    file. Accounts and keys are not included.
                  </p>
                </div>
                <div class="accent-control">
                  <button
                    class="secondary-button"
                    disabled={!api.desktop || demoMode || !!busy}
                    onclick={() => void backupLibrary(false)}>Back up</button
                  >
                  <button
                    class="secondary-button"
                    disabled={!api.desktop || demoMode || !!busy}
                    onclick={() => void backupLibrary(true)}>Restore</button
                  >
                </div>
              </div>
              <div class="setting-row">
                <div>
                  <strong
                    >{demoMode
                      ? "Return to your library"
                      : "Explore the sample library"}</strong
                  >
                  <p>Sample games stay separate from your collection.</p>
                </div>
                <button
                  class="secondary-button"
                  disabled={switchingLibrary || !ready}
                  onclick={toggleDemo}>{demoMode ? "My library" : "Preview"}</button
                >
              </div>
</div></div>
              </section>
            {:else if settingsTab === "sources"}
              <section class="sources-page" aria-label="Manage sources">
                <header class="settings-panel-head"><h2>Manage sources</h2><p>Connect your accounts to bring your games together. Add library folders to find games installed on other drives.</p></header>
                {#if demoMode}<div class="inline-notice">
                    <FlaskConical size={17} /><span>You’re viewing sample games.</span
                    ><button onclick={toggleDemo}
                      >Use my library <ArrowUpRight size={14} /></button
                    >
                  </div>{/if}
                <SourceConnections
                  {games}
                  accounts={accountStates}
                  manager={accountManager}
                  browsableSourceCounts={sourceCounts}
                  onbrowse={browseSource}
                  onSteamHistory={steamHistoryConnection === "connected"
                    ? () => void refreshSteamHistory(true)
                    : undefined}
                  steamHistoryBusy={historyRefreshing}
                  steamHistoryMessage={historyMessage}
                  disabled={demoMode || !!busy || !ready}
                  steamId={settings.steamId}
                  folders={settings.libraryFolders ?? {}}
                  onFoldersChange={changeFolders}
                >
                  <section class="discovery-panel">
                    <HardDrive size={22} />
                    <div>
                      <h2>Already installed?</h2>
                      <p>
                        Read local Steam, Epic, Amazon, GOG, and itch.io records
                        without changing your game files.
                      </p>
                      <div role="status">
                        {#if busy === "scan"}
                          <p class="scan-summary">Scanning for installed games…</p>
                        {:else if scanSummary}
                          <p class="scan-summary" class:error={scanSummary.error}>
                            {scanSummary.text}
                          </p>
                        {/if}
                      </div>
                    </div>
                    <button
                      class="secondary-button"
                      disabled={!!busy || demoMode || !api.desktop || !ready}
                      onclick={scan}
                      >{#if busy === "scan"}<LoaderCircle
                          size={15}
                          class="spin"
                        />{:else}<RefreshCw size={15} />{/if}Scan installed games</button
                    >
                  </section>
                </SourceConnections>
                {#if scanMessages.length}<details class="scan-details">
                    <summary>Last import details</summary
                    >{#each scanMessages as message}<p>{message}</p>{/each}
                  </details>{/if}
              </section>
            {:else if settingsTab === "accounts"}
              <section class="settings-panel" aria-label="Accounts and keys">
                <header class="settings-panel-head"><h2>Accounts & keys</h2><p>Optional connections that add artwork, ratings and achievements. Keys are stored securely on this PC.</p></header>
            <ProviderSettings
              status={providers}
              onchange={(status) => (providers = status)}
            />
              </section>
            {:else if settingsTab === "storage"}
              <section class="settings-panel" aria-label="Storage">
                <header class="settings-panel-head"><h2>Storage</h2><p>What your installed games take up on each drive.</p></header>
                <StoragePanel
                  {games}
                  desktop={api.desktop && !demoMode}
                  onopen={(game) => {
                    page = "library";
                    openGame(game);
                  }}
                />
              </section>
            {:else if settingsTab === "activity"}
              <section class="settings-panel" aria-label="Activity log">
                <header class="settings-panel-head"><h2>Activity log</h2><p>Each lookup SlopLauncher sends to a metadata service, as it happens.</p></header>
                <ScrapeLog
                  queued={enrichmentProgress.queued}
                  onscan={scanMissingMetadata}
                  disabled={demoMode || !ready || enrichmentProgress.running + enrichmentProgress.queued > 0}
                />
              </section>
            {:else}
              <section class="settings-panel" aria-label="Emulation">
                <header class="settings-panel-head"><h2>Emulation</h2><p>Profiles that tell SlopLauncher which emulator opens each console's games.</p></header>
              <EmulationHub
                disabled={demoMode || !ready}
                profiles={settings.emulators ?? []}
                folders={settings.romFolders ?? []}
                {games}
                onprofiles={saveEmulatorProfiles}
                onfolders={saveRomFolders}
                prepare={prepareEmulation}
                onimport={importRomBatch}
                onremove={removeEmulatedGames}
              />
              </section>
            {/if}
           </div>
           {#if settingsTab === "appearance" || settingsTab === "library" || settingsTab === "desktop" || settingsTab === "accounts"}<aside class="settings-rail" aria-label="Details">
              <SettingsRail
                tab={settingsTab}
                games={presentedGames}
                {providers}
                theme={settings.theme}
                coverSize={settings.coverSize}
                compact={!settings.comfortableLibrary}
                syncHours={settings.librarySyncHours ?? 6}
                banished={banishedGroups.length}
                profiles={(settings.emulators ?? []).length}
              />
            </aside>{/if}
          </div>
        </div>
      </main>
    {:else if selected}
      {@const copy = preferredCopy(selected)}
      {@const action = launchAction(selected)}
      {@const selectedVersionKey = copy
        ? versionKey(selected.id, copy.id)
        : undefined}
      <main class="details-page">
        <div
          class="detail-hero"
          role="group"
          aria-label="Game background artwork"
          oncontextmenu={(event) => showGameContext(event, selected!, "hero")}
        >
          <Cover game={selected} hero />
          <div class="hero-shade"></div>
          <div class="hero-source">
            {#each [...new Set(selected.copies.map((c) => c.source))] as source}<span
                >{sourceNames[source] ?? source}</span
              >{/each}
          </div>
        </div>
        <div class="details-content">
          <div class="details-heading">
            <div
              class="detail-poster"
              role="group"
              aria-label="Game box artwork"
              oncontextmenu={(event) =>
                showGameContext(event, selected!, "cover")}
            >
              <Cover game={selected} />
            </div>
            <div class="detail-identity">
              <div class="detail-tags">
                {#each selected.genres.slice(0, 3) as genre, i}{#if i > 0}<span
                      aria-hidden="true">·</span
                    >{/if}<button
                    class="detail-genre-link"
                    onclick={() => browseTag(genre)}>{genre}</button
                  >{/each}{#if selected.year || selected.releasedAt !== undefined}{#if selected.genres.length}<span
                      aria-hidden="true">/</span
                    >{/if}<span>{releaseLabel(selected)}</span>{/if}
              </div>
              <h1 bind:this={detailsTitle!} tabindex="-1">{shownTitle(selected)}</h1>
              {#if romFile(selected)}<p
                  class="detail-file"
                  title={copy?.emulation?.gamePath}
                >
                  {selected.preferFileName
                    ? `${selected.title} · ${romFile(selected)}`
                    : romFile(selected)}
                </p>{/if}
              <p>
                {selected.developer ??
                  (copy?.emulation
                    ? consoleName(copy.emulation.platform)
                    : "Game details")}
              </p>
              <div class="detail-actions">
                <button
                  class="primary-button play-button"
                  disabled={!!busy || !!action.unavailable}
                  title={action.unavailable ||
                    (action.storeUrl
                      ? "Open the store to manage this owned game"
                      : undefined)}
                  onclick={() => launch(selected!)}
                  >{#if busy === `launch:${selected.id}`}<LoaderCircle
                      size={17}
                      class="spin"
                    />{:else if copy?.installed}<Play
                      size={17}
                      fill="currentColor"
                    />{:else if action.storeUrl}<ExternalLink
                      size={17}
                    />{:else}<Download size={17} />{/if}{$playStates.get(selected.id) === "running"
                    ? "Running"
                    : $playStates.get(selected.id) === "launching"
                      ? "Launching…"
                      : action.label}</button
                >{#if $downloadRows.get(selected.id)}{@const row = $downloadRows.get(selected.id)!}<button
                    class="secondary-button"
                    onclick={row.source === "steam" && (row.state === "pending" || row.state === "paused")
                      ? () => startDownload(row)
                      : showDownloads}
                    ><Download size={17} />{row.state === "pending"
                      ? "Update"
                      : row.state === "paused"
                        ? "Resume"
                        : `${stateLabel[row.state]}${row.progress === null ? "" : ` ${Math.round(row.progress * 100)}%`}`}</button
                  >{/if}<button
                    class="secondary-button favorite-detail"
                    class:active={selected.favorite}
                    aria-pressed={selected.favorite}
                    onclick={() => favorite(selected!)}
                    ><Heart
                      size={17}
                      fill={selected.favorite ? "currentColor" : "none"}
                    />{selected.favorite ? "Favorited" : "Favorite"}</button
                  >{#if selectedVersionOptions.length > 1}
                  <label class="version-control">
                    <span>Version</span>
                    <select
                      value={selectedVersionKey}
                      title={selectedVersionOptions.find(
                        (option) => option.key === selectedVersionKey,
                      )?.detail}
                      onchange={(e) => chooseVersion(e.currentTarget.value)}
                    >
                      {#each selectedVersionOptions as option (option.key)}
                        <option value={option.key}>{option.label}</option>
                      {/each}
                    </select>
                  </label>
                {:else}<span class="launch-via"
                    >{copy?.installed ? "via" : "Source"}
                    {copy?.emulation
                      ? (settings.emulators?.find(
                          (p) => p.id === copy.emulation?.profileId,
                        )?.name ?? "Emulator")
                      : sourceNames[copy?.source]}</span
                  >{/if}
                <div class="detail-resource-actions">
                  <GameLinks
                    game={selected}
                    revision={providers.revision}
                    onerror={(message) => notify(message, true)}
                    onopen={api.desktop
                      ? (url) =>
                          (webPage = {
                            url,
                            gameId: selected!.id,
                            title: selected!.title,
                          })
                      : undefined}
                  />
                </div>
                <GameMenu
                  onremove={!demoMode && emulatedOnly(selected)
                    ? () => removeEmulatedGames([selected!.id])
                    : undefined}
                  removeLabel={removeLabel(selected.id)}
                  onfilename={romFile(selected)
                    ? () => toggleFileName([selected!.id], !selected!.preferFileName)
                    : undefined}
                  filenameLabel={selected.preferFileName ? "Use Game Title" : "Use File Name"}
                  onuninstall={() => void prepareUninstall(selected!)}
                  uninstallUnavailable={uninstallUnavailable(selected)}
                  gameId={selected.id}
                  actions={menuActions(selected)}
                  onbanish={demoMode
                    ? undefined
                    : () => requestBanish([selected!.id])}
                  collections={resolvedCollections}
                  onaddtocollection={demoMode
                    ? undefined
                    : (id) => addToCollection(selected!.id, id)}
                  onnewcollection={demoMode
                    ? undefined
                    : () => editCollection(undefined, selected!.id)}
                  copyId={copy?.id}
                  browseUnavailable={browseUnavailable(selected)}
                  ondetails={() => openModal("edit")}
                  onbrowse={() => void browseGameFiles(selected!)}
                  browseLabel={preferredCopy(selected)?.emulation ? "Show ROM in Folder" : undefined}
                  banishLabel={emulatedOnly(selected) ? "Never Add This File Again…" : undefined}
                  onartwork={() => editArtwork(selected!)}
                  onfixmatch={selected.metadataLocked || demoMode ? undefined : () => openModal("metadata")}
                  onemulation={copy?.emulation
                    ? () => openModal("emulation")
                    : undefined}
                  onsteam={api.desktop && !demoMode
                    ? () => void sendToSteam(selected!)
                    : undefined}
                  steamUnavailable={steamUnavailable(selected)}
                />
              </div>
            </div>
          </div>
          <div class="details-columns">
            <div class="details-main">
              {#if api.desktop && !demoMode && copy?.emulation}<EmulationDetails
                  gameId={selected.id}
                  {copy}
                  revision={saveStateRevision}
                  profile={settings.emulators?.find(
                    (p) => p.id === copy?.emulation?.profileId,
                  )}
                  busy={!!busy}
                  onplay={(slot) => launch(selected!, slot)}
                />{/if}
              <section class="about-section">
                <div class="about-heading">
                  <h2>About the game</h2>
                  <button
                    class="text-button"
                    onclick={() => openModal("edit")}>Edit details <ArrowUpRight size={13} /></button
                  >
                </div>
                <p>
                  {selected.description ??
                    "Find this game in the catalog to add a description, artwork, and screenshots."}
                </p>
                {#if !selected.description}<button
                    class="text-button"
                    onclick={() => {
                      metadataId = String(selected?.metadataId ?? "");
                      openModal("metadata");
                    }}>Find game details <ArrowUpRight size={14} /></button
                  >{/if}
              </section>
              {#if selected.screenshots.length}<section
                  class="screenshots-section"
                >
                  <h2>
                    Screenshots <span>{selected.screenshots.length}</span>
                  </h2>
                  <div class="screenshot-grid" bind:this={screenshotGrid}>
                    {#each selected.screenshots as image, i}<button
                        aria-label={`Open screenshot ${i + 1}`}
                        aria-describedby={`screenshot-thumbnail-error-${i}`}
                        onclick={() => openScreenshot(i)}
                        >{#key image}
                          <ScreenshotImage
                            src={image}
                            thumbnailErrorId={`screenshot-thumbnail-error-${i}`}
                          />
                        {/key}</button
                      >{/each}
                  </div>
                </section>{/if}
              <CatalogScores
                reviewPages={!usesCatalogScores(selected)}
                game={selected}
                versions={versionsIndex.members(selected.id)}
                revision={providers.revision}
                heading={usesCatalogScores(selected) ? "Review scores" : "More review scores"}
                onmatch={() => {
                  metadataId = String(selected?.metadataId ?? "");
                  openModal("metadata");
                }}
              />
              <PlayActivity
                game={selected}
                refreshing={historyRefreshing}
                steamConnection={steamHistoryConnection}
                onrefresh={steamHistoryConnection === "connected"
                  ? () => void refreshSteamHistory(true)
                  : undefined}
              />
              {#if selected.copies.some((c) => c.source === "steam")}<GameNews
                  game={selected}
                  busy={enrichmentProgress.active.some(
                    (j) => j.provider === "news" && j.title === selected?.title,
                  )}
                  onread={(item) => (newsOpen = { gameId: selected!.id, item })}
                />{/if}
              {#if newsOpen && newsOpen.gameId === selected.id}<NewsReader
                  game={selected}
                  item={newsOpen.item}
                  onclose={() => (newsOpen = null)}
                  onexternal={(url) => void openResource(url)}
                />{/if}
              {#key identity(selected, achievementProvider, achievementRevision)}
                <Achievements
                  game={selected}
                  provider={achievementProvider}
                  revision={achievementRevision}
                  connected={achievementProvider === "retroachievements"
                    ? !!providers.retroAchievementsConfigured
                    : !!steamAchievementAccount?.connected &&
                      !steamAchievementAccount.reconnectRequired}
                  enabled={api.desktop && !demoMode}
                  onconnect={achievementProvider === "retroachievements"
                    ? showSettings
                    : showSources}
                  onmatch={(id) => {
                    const copy = preferredCopy(selected!);
                    if (copy) linkRetroAchievements(selected!.id, copy.id, id);
                  }}
                  onrom={achievementProvider === "retroachievements"
                    ? matchRetroFile
                    : undefined}
                  busy={enrichmentProgress.active.some(
                    (j) =>
                      j.provider === achievementProvider &&
                      j.title === selected?.title,
                  )}
                />
              {/key}
              {#key selected.id}
                <GameTags
                  tags={selected.tags ?? []}
                  customTags={(selectedId ? gameIndex.get(selectedId)?.tags : undefined) ?? []}
                  suggestions={tags}
                  onchange={(values) =>
                    updateGame(selected!.id, { tags: values })}
                  onfilter={browseTag}
                />
              {/key}
              <GameCollections
                bind:this={gameCollections}
                gameId={selected.id}
                collections={resolvedCollections}
                disabled={demoMode}
                onchange={changeMembership}
                oncreate={() => editCollection(undefined, selected!.id)}
              />
              <section class="notes-section">
                <h2>Your notes</h2>
                <textarea
                  aria-label="Your notes"
                  placeholder="A build to try, a quest to finish, something to remember…"
                  value={selected.notes}
                  oninput={(e) =>
                    updateNotes(selected!.id, e.currentTarget.value)}
                  onchange={() => {
                    if (notesSaveTimer) persist();
                  }}></textarea><span class="field-hint"
                  >{demoMode
                    ? "Preview changes are temporary"
                    : saveStatus === "error"
                      ? "Changes have not been saved"
                      : "Changes save automatically on this PC"}</span
                >
                {#if !demoMode && saveStatus === "error"}<button
                    class="text-button"
                    onclick={retryPendingSave}>Retry saving</button
                  >{/if}
              </section>
            </div>
            <aside class="game-facts">
              <h2>In your library</h2>
              <label class="fact status-fact"
                ><span>Your progress</span><select
                  aria-label="Your progress"
                  value={selected.status}
                  onchange={(e) =>
                    updateGame(selected!.id, {
                      status: e.currentTarget.value as Game["status"],
                    })}
                  ><option value="unplayed"
                    >{minutesOf(selected) ? "Played (no status)" : "Not started"}</option
                  ><option
                    value="playing">Playing</option
                  ><option value="completed">Completed</option><option
                    value="on-hold">On hold</option
                  ></select
                ></label
              >
              <ReviewRatings game={selected} revision={providers.revision} />
              <div class="fact">
                <span>Your rating</span><StarRating
                  value={selected.userRating}
                  onchange={(value) => rateGame(selected!.id, value)}
                />
              </div>
              <div class="fact">
                <span>Availability</span><strong
                  >{copy?.installed ? "Installed" : "Not installed"}</strong
                >
              </div>
              <div class="fact">
                <span>Developer</span><strong
                  >{selected.developer ?? "Not available"}</strong
                >
              </div>
              <div class="fact">
                <span>Publisher</span><strong
                  >{selected.publisher ?? "Not available"}</strong
                >
              </div>
              <div class="fact">
                <span>Release date</span><strong
                  title={selected.releasedAt === undefined
                    ? "Only the release year is known."
                    : "Release date reported by the current metadata source."}
                  >{releaseLabel(selected)}</strong
                >
              </div>
              {#if copy?.emulation}<div class="fact rom-facts">
                  <span>This file</span>
                  <dl>
                    {#each romInfo(selected) as [label, value]}<div>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                      </div>{/each}
                  </dl>
                </div>
                {#if settings.emulators?.find((p) => p.id === copy?.emulation?.profileId)?.kind === "retroarch"}<label
                    class="fact look-fact"
                    ><span>Screen look</span><select
                      value={copy.emulation.look ?? ""}
                      onchange={(e) =>
                        setGameLook(selected!.id, copy!.id, e.currentTarget.value)}
                      ><option value="">Same as system</option
                      >{#each screenLooks as [value, label]}<option {value}>{label}</option
                        >{/each}</select
                    ></label
                  >{/if}{/if}
              {#if copy?.installPath && !copy.emulation}<div class="fact install-fact">
                  <span>Install location</span><code>{copy.installPath}</code>
                </div>{/if}
              <CompletionTimes game={selected} />
              <div class="local-note">
                <Monitor size={14} />Your library stays on your PC.
              </div>
              <MetadataCredits game={selected} revision={providers.revision} />
            </aside>
          </div>
        </div>
      </main>
    {:else if page === "home"}
      <div
        class:compact-library={!settings.comfortableLibrary}
        class="library-page home-grid-measure"
        aria-hidden="true"
      >
        <div class="library-viewport" bind:clientWidth={homeLibraryWidth}></div>
      </div>
      <HomeScreen
        platform={platformView}
        onplatform={(platformView) => setExtras({ platformView })}
        onretry={() => void loadLibrary()}
        shelves={homeShelves}
        orderChanged={homeOrderChanged}
        cardWidth={(() => {
          const gap = settings.comfortableLibrary ? 24 : 16;
          const minimum = Math.round(
            settings.coverSize * (settings.comfortableLibrary ? 1 : 0.75),
          );
          const columns = Math.max(
            1,
            Math.floor((homeLibraryWidth + gap) / (minimum + gap)),
          );
          return (homeLibraryWidth - 4 - gap * (columns - 1)) / columns;
        })()}
        {ready}
        error={loadError}
        onrestore={api.desktop && !demoMode ? () => void restoreFromFailure() : undefined}
        draggable={!demoMode}
        onorder={saveHomeOrder}
        onbrowse={browseHomeShelf}
        onopen={openGame}
        onfavorite={favorite}
        onhide={hideGame}
        onlaunch={launch}
        oncontext={showGameContext}
        versionCount={(game) =>
          groupsVersions(settings)
            ? versionsIndex.versions(game.id).length
            : game.copies.length}
        onsources={showSources}
        initialTop={homeScrolls.get("__home__") ?? 0}
        scrolls={homeScrolls}
        onscroll={(top) => homeScrolls.set("__home__", top)}
      />
    {:else}
      <main
        class="library-page"
        class:compact-library={!settings.comfortableLibrary}
      >
        <div class="library-heading">
          <div>
            <h1 bind:this={libraryTitle!} tabindex="-1">
              <span class="heading-title" {title}>{title}</span><span
                class="heading-count">{filtered.length}</span
              >
            </h1>
            <div class="library-subline">
            <p class="library-subtitle">
              {homeShelfFilter
                ? homeShelves.find((s) => s.id === homeShelfFilter)?.description
                : isCollectionFilter(filter)
                  ? "A collection from across your library."
                  : filter === "all"
                    ? `${libraryCounts.installed} installed · ${sources.filter((s) => sourceCounts.has(s)).length} sources`
                    : filter === "favorites"
                      ? "The ones you keep coming back to."
                      : filter === "recent"
                        ? "Games with confirmed play history."
                        : filter === "hidden"
                          ? "Use the eye on a cover to return a game to your library."
                          : `Your ${sourceNames[filter]} collection`}
            </p>
            {#if homeShelfFilter}<button
                class="text-button collection-edit-button"
                onclick={searchFullLibrary}
                ><X size={13} />Show full library</button
              >{/if}
            {#if hiddenMatches && filtered.length}<button
                class="text-button collection-edit-button"
                onclick={showHiddenMatches}
                >{hiddenMatches} hidden {hiddenMatches === 1 ? "game matches" : "games match"}: show</button
              >{/if}
            {#if activeCollection}<button
                class="text-button collection-edit-button"
                onclick={() => editCollection(activeCollection)}
                ><Settings2 size={14} />Edit collection</button
              >{/if}
            </div>
          </div>
        </div>
        <div class="library-controls">
        <div class="library-toolbar">
          <div class="filter-pills" class:recent-filter-pills={filter === "recent"}>
            {#if hasPlatformSwitch(filter)}<PlatformSwitch
                value={platformView}
                onchange={(platformView) => setExtras({ platformView })}
              />{/if}
            <button
              class:chosen={!installedOnly}
              aria-pressed={!installedOnly}
              onclick={() => (installedOnly = false)}>All games</button
            ><button
              class:chosen={installedOnly}
              aria-pressed={installedOnly}
              onclick={() => (installedOnly = true)}
              ><span class="tiny-dot"></span>Installed</button
            ><button
              class="filter-toggle"
              bind:this={filtersToggle}
              class:chosen={showFilters}
              aria-expanded={showFilters}
              onclick={() => (showFilters = !showFilters)}
              ><SlidersHorizontal
                size={14}
              />Filters</button
            ><button
              class="smart-collections-link"
              onclick={newSmartCollection}
              disabled={demoMode || !ready}
              title="Create a collection that updates automatically"
              ><Sparkles size={14} />Smart Collections</button
            >
            {#if filter === "recent"}
              <label class="sort-control activity-history-control">
                <span>Activity history</span><select bind:value={activitySource}
                  ><option value="all">Steam + SlopLauncher</option><option
                    value="steam">Steam only</option
                  ><option value="launcher">SlopLauncher only</option></select
                ><ChevronDown size={12} />
              </label>
            {/if}
          </div>
          <div class="library-layout-controls">

            <label class="sort-control"
              ><span>Group by</span><select
                aria-label="Group library"
                value={groupingMode}
                onchange={(event) => {
                  settings.libraryGrouping = event.currentTarget
                    .value as GroupMode;
                  persistSettings();
                }}
                >{#each groupOptions.filter(([id]) => id !== "smart") as [value, label]}<option
                    {value}>{label}</option
                  >{/each}</select
              ><ChevronDown size={12} /></label
            >
            {#if grouped.length > 1}
              <button
                type="button"
                class="text-button jump-group-button"
                aria-haspopup="dialog"
                onclick={() => openModal("jump-group")}
              >Jump to group<ChevronDown size={12} /></button>
            {/if}
            <div class="sort-control">
              <span>Sort by</span><select
                aria-label="Sort library"
                value={librarySort}
                onchange={(event) => {
                  const value = event.currentTarget.value;
                   if (usesScopedSort) {
                     scopedSort = value;
                    return;
                  }
                  sort = settings.librarySort = value;
                  persistSettings();
                }}
                >{#if browsingActivity}<option value="home-activity">Recent Activity order</option>{/if}{#if homeShelfFilter === "queue"}<option value="queue">Play Next order</option>{/if}{#each sortOptions as [value, label]}<option {value}
                    >{label}</option
                  >{/each}</select
              ><ChevronDown size={12} />
            </div>
            {#if filter === "emulated" && emulatedSystems.length}
              <!-- Narrow windows swap the system chips for two dropdowns. -->
              <label class="sort-control narrow-system"
                ><span>System</span><select aria-label="Filter by system" bind:value={systemFilter}
                  ><option value="">All systems</option
                  >{#each emulatedSystems as system (system.id)}<option value={system.id}
                      >{system.name} ({system.count})</option
                    >{/each}</select
                ><ChevronDown size={12} /></label
              ><label class="sort-control narrow-system"
                ><span>Version</span><select aria-label="Filter by version" bind:value={kindFilter}
                  ><option value="">All versions</option
                  >{#each Object.entries(romKindNames) as [value, label]}<option {value}
                      >{label}</option
                    >{/each}</select
                ><ChevronDown size={12} /></label
              >
            {/if}
          </div>
        </div>
        {#if filter === "emulated" && emulatedSystems.length}<div
            class="system-bar"
          >
            <div class="system-chips" role="group" aria-label="Filter by system">
              <button
                class:chosen={!systemFilter}
                aria-pressed={!systemFilter}
                onclick={() => (systemFilter = "")}>All systems</button
              >{#each emulatedSystems as system (system.id)}<button
                  class:chosen={systemFilter === system.id}
                  aria-pressed={systemFilter === system.id}
                  onclick={() => (systemFilter = system.id)}
                  >{system.name}<span>{system.count}</span></button
                >{/each}
            </div>
            <select aria-label="Filter by version" bind:value={kindFilter}
              ><option value="">All versions</option
              >{#each Object.entries(romKindNames) as [value, label]}<option
                  {value}>{label}</option
                >{/each}</select
            >
          </div>{/if}
        </div>
        {#if showFilters}<div class="expanded-filters">
            <label
              >Source<select
                aria-label="Filter by source"
                bind:value={sourceFilter}
                ><option value="">All sources</option
                >{#each sources as source}<option value={source}
                    >{sourceNames[source]}</option
                  >{/each}</select
              ></label
            >
            <label
              >Progress<select aria-label="Filter by progress" bind:value={statusFilter}
                ><option value="">Any progress</option><option value="playing">Playing</option
                ><option value="on-hold">On hold</option><option value="unplayed">Not started</option
                ><option value="played">Played, no status</option
                ><option value="completed">Completed</option></select
              ></label
            >
            <label
              >Your rating<select aria-label="Filter by your rating" bind:value={ratingFilter}
                ><option value={0}>Any</option><option value={10}>10 stars</option><option
                  value={8}>8 stars and up</option
                ><option value={6}>6 stars and up</option><option value={-1}>Not rated</option
                ></select
              ></label
            >
            <div class="tag-filter-control">
              <span>Tag</span>
              <button
                type="button"
                aria-label={`Tag: ${activeTagLabel || "All tags"}`}
                aria-haspopup="dialog"
                title={activeTagLabel || undefined}
                onclick={() => openModal("tags")}
              ><span>{activeTagLabel || "All tags"}</span><ChevronDown size={12} /></button>
            </div>
            <label class="size-control"
              >Cover size<input
                aria-label="Cover size"
                type="range"
                min="140"
                max="250"
                step="10"
                bind:value={settings.coverSize}
                onchange={persistSettings}
              /><span class="size-readout"
                >{Math.round(
                  settings.coverSize *
                    (settings.comfortableLibrary ? 1 : 0.75),
                )}px</span
              ></label
            >
          </div>
        {/if}
        {#if sourceFilter || tagFilter || statusFilter || ratingFilter || activitySource !== "all" || canSaveFilter}
          {#snippet activeFilter(label: string, value: string, clear: () => void)}
            <button
              aria-label={`Remove ${label.toLowerCase()} filter: ${value}`}
              onclick={() => {
                clear();
                filtersToggle?.focus();
              }}
            >
              <span><span class="active-filter-label">{label}</span> {value}</span>
              <X size={13} />
            </button>
          {/snippet}
          <div class="active-filters" role="group" aria-label="Active filters">
            {#if sourceFilter}
              {@render activeFilter("Source", sourceNames[sourceFilter as Source] ?? sourceFilter, () => (sourceFilter = ""))}
            {/if}
            {#if ratingFilter}
              {@render activeFilter("Your rating", ratingFilter < 0 ? "Not rated" : `${ratingFilter}+ stars`, () => (ratingFilter = 0))}
            {/if}
            {#if statusFilter}
              {@render activeFilter("Progress", progressNames[statusFilter], () => (statusFilter = ""))}
            {/if}
            {#if tagFilter}
              {@render activeFilter("Tag", activeTagLabel, () => (tagFilter = ""))}
            {/if}
            {#if activitySource !== "all"}
              {@render activeFilter("History", activitySource === "steam" ? "Steam only" : "SlopLauncher only", () => (activitySource = "all"))}
            {/if}
            {#if sourceFilter || tagFilter || statusFilter || ratingFilter || activitySource !== "all"}
              <button class="plain-chip" aria-label="Clear filters" onclick={clearLibraryFilters}>Clear all</button>
            {/if}
            {#if canSaveFilter}
              <button class="plain-chip" onclick={saveFilterAsCollection}><Sparkles size={13} />Save as smart collection</button>
            {/if}
          </div>
        {/if}
        {#if selectionMode}<div
            class="bulk-actions"
            role="group"
            aria-label="Selected game actions"
          >
            <div class="bulk-selection-controls">
              <div class="bulk-selection-status" role="status">
                <strong>{selectionIds.size} selected</strong>
                {#if outOfViewSelectionCount}<span class="bulk-selection-outside"
                    >{outOfViewSelectionCount} outside current view</span
                  >{/if}
              </div>
              {#if outOfViewSelectionCount && outOfViewSelectionCount < selectionIds.size}
                <button
                  class="text-button"
                  onclick={keepShownSelection}>Keep shown</button
                >
              {/if}
              <button
                class="text-button"
                disabled={!filtered.length}
                onclick={selectAllShown}
                >Select all shown</button
              >
              <button
                class="text-button"
                disabled={!selectionIds.size}
                onclick={finishSelecting}>Clear selection</button
              >
            </div>
            <div class="bulk-action-controls">
              <select
                bind:this={bulkGameAction}
                aria-label="Bulk game action"
                disabled={!selectionIds.size}
                onchange={(event) => {
                  const action = event.currentTarget.value;
                  event.currentTarget.value = "";
                  if (action === "banish") requestBanish([...selectionIds]);
                  else if (action === "favorite")
                    bulkFlag([...selectionIds], "favorite", true);
                  else if (action === "unfavorite")
                    bulkFlag([...selectionIds], "favorite", false);
                  else if (action === "hide")
                    bulkFlag([...selectionIds], "hidden", true);
                  else if (action === "unhide")
                    bulkFlag([...selectionIds], "hidden", false);
                }}
                ><option value="">Choose action…</option><option value="favorite"
                  >Add to Favorites</option
                ><option value="unfavorite">Remove from Favorites</option><option
                  value="hide">Hide</option
                ><option value="unhide">Unhide</option><option value="banish"
                  >Banish…</option
                ></select
              >
              <select
                aria-label="Add selected games to collection"
                disabled={!selectionIds.size}
                onchange={(event) => {
                  const id = event.currentTarget.value;
                  event.currentTarget.value = "";
                  id === "new"
                    ? newBulkCollection([...selectionIds])
                    : bulkAdd([...selectionIds], id);
                }}
                ><option value="">Add to Collection…</option
                >{#each collections.filter((c) => !c.rule) as c}<option
                    value={c.id}>{c.name}</option
                  >{/each}<option value="new">New Collection…</option></select
              >
            </div>
          </div>{/if}
        {#if loadError}<LoadError
            detail={loadError}
            onretry={() => void loadLibrary()}
            onrestore={api.desktop && !demoMode ? () => void restoreFromFailure() : undefined}
          />
        {:else if !ready}<div class="empty-state">
            <LoaderCircle size={28} class="spin" />
            <h2>Opening your library</h2>
          </div>{:else if !filtered.length}
            {@const hasViewFilters = !!(tagFilter || sourceFilter || statusFilter || ratingFilter || installedOnly || activitySource !== "all")}
            {@const canSearchFull = !!(
              games.length && queryWords.length &&
              (filter !== "all" || homeShelfFilter)
            )}
            {#if filter === "emulated"}{@render emulatedExtras()}{/if}
            <div class="empty-state">
            <span class="empty-icon"
              ><Gamepad2 size={31} strokeWidth={1.3} /></span
            >
            <h2>
              {filter === "hidden"
                ? hiddenCount
                  ? "No matching hidden games"
                  : "No hidden games"
                : activeCollection &&
                    !activeCollectionHasGames
                  ? "Your collection is ready"
                  : filter === "favorites" && !favoriteCount
                    ? "No favorites yet"
                  : games.length
                    ? "No matching games"
                    : "Your library is ready"}
            </h2>
            {#if hiddenMatches}<p>
                {hiddenMatches} hidden {hiddenMatches === 1 ? "game matches" : "games match"} this search.
              </p>
              <button class="primary-button" onclick={showHiddenMatches}>Show hidden matches</button>{/if}
            <p>
              {filter === "hidden"
                ? hiddenCount
                  ? "Try another search or adjust your filters."
                  : "Games you hide will appear here. Your other games remain in the library."
                : activeCollection &&
                    !activeCollectionHasGames
                  ? activeCollection.rule
                    ? "New matching games will appear here automatically. Edit this collection to save its current matches as a snapshot."
                    : "Choose games from your library to add to this collection."
                  : filter === "favorites" && !favoriteCount
                    ? "Select the heart on a game in your library to find it here."
                  : games.length && !query && !hasViewFilters && filter !== "all"
                    ? "Browse the full library to find another game."
                  : games.length
                    ? query && hasViewFilters
                        ? "Try another search or clear the filters for this view."
                        : query
                          ? "Try a different title, tag, or genre."
                          : "Adjust your filters to see more games."
                    : "Find installed games, connect your accounts, or add a game of your own."}
            </p>
            <div>
              {#if canSearchFull}<button
                  class="primary-button"
                  onclick={searchFullLibrary}
                  ><Search size={15} />Search full library</button
                >{/if}
              {#if filter === "hidden" && !hiddenCount && !canSearchFull}<button
                  class="secondary-button"
                  onclick={() => navigate("all")}>Back to library</button
                >
              {:else if activeCollection && !activeCollectionHasGames}<button
                  class="primary-button"
                  onclick={() => editCollection(activeCollection)}
                  ><Plus size={15} />{activeCollection.rule
                    ? "Edit matching collection"
                    : "Add games to collection"}</button
                >
              {:else if games.length && !canSearchFull && !hasViewFilters && (filter !== "all" || homeShelfFilter)}<button
                  class="secondary-button"
                  onclick={() => {
                    installedOnly = false;
                    navigate("all");
                  }}>Browse full library</button
                >{:else if !games.length}<button
                  class="primary-button"
                  onclick={scan}
                  disabled={!!busy || !api.desktop}
                  ><RefreshCw
                    size={15}
                    class={busy === "scan" ? "spin" : ""}
                  />Find installed games</button
                ><button
                  class="secondary-button"
                  onclick={() => openModal("add")}
                  ><Plus size={15} />Add game</button
                >{/if}
              {#if (sources as readonly string[]).includes(filter) && !(sourceCounts as { has(key: string): boolean }).has(filter) && !["manual", "emulated"].includes(filter)}<button
                  class="primary-button"
                  onclick={showSources}>Connect in Manage sources</button
                >{/if}
              {#if games.length && hasViewFilters}<button
                  class="secondary-button"
                  onclick={clearLibraryFilters}>Clear view filters</button
                >{/if}
              {#if games.length && query}<button
                  class="secondary-button"
                  onclick={clearLibrarySearch}>Clear search</button
                >{/if}
              {#if filter !== "hidden" && hiddenCount && !settings.showHiddenGames && !hiddenMatches}<button
                  class="text-button"
                  onclick={showSettings}>Show hidden games in Settings</button
                >{/if}
            </div>
            {#if !games.length}<button
                class="text-button"
                disabled={switchingLibrary || !ready}
                onclick={toggleDemo}
                >Explore a sample library<ArrowUpRight size={13} /></button
              >{/if}
          </div>{:else}{#key filter}<VirtualGrid
              bind:this={libraryGrid}
              header={filter === "emulated" ? emulatedExtras : undefined}
              games={filtered}
              groups={grouped}
              onsavegroup={demoMode
                ? undefined
                : (id) =>
                    collectionFromGroup(
                      id,
                      undefined,
                      undefined,
                      grouped.find((g) => g.id === id)?.games.map((g) => g.id),
                    )}
              coverSize={settings.coverSize}
              compact={!settings.comfortableLibrary}
              onopen={openGame}
              onfavorite={favorite}
              onhide={hideGame}
              onlaunch={launch}
              oncontext={showGameContext}
              draggable={!demoMode}
              {selectionMode}
              selectedIds={selectionIds}
              onselect={demoMode ? undefined : selectGame}
              versionCount={(game) =>
                groupsVersions(settings)
                  ? versionsIndex.versions(game.id).length
                  : game.copies.length}
              initialScroll={libraryScroll}
              scrollReset={libraryScrollReset}
              onscroll={(value) => {
                if (!selectedId && page === "library")
                  savedLibraryScroll = value;
              }}
            />{/key}{/if}
        <footer class="library-footer">
          {#if librarySort === "size-desc"}<span
              >{(filtered.reduce((sum, g) => sum + (installedBytes(g) ?? 0), 0) / GIB).toFixed(1)} GiB installed in this view</span
            >{/if}
          <span class="library-save-state">
            <span
              >{demoMode
                ? "Sample games · artwork from Steam"
                : saveStatus === "error"
                  ? "Changes could not be saved"
                  : busy === "scan"
                    ? "Reading local game records…"
                    : "Changes save automatically on this PC"}</span
            >
            {#if !demoMode && saveStatus === "error"}
              <button class="text-button" onclick={retryPendingSave}
                >Retry saving</button
              >
            {/if}
          </span><span
            >{filtered.length}
            {filtered.length === 1 ? "game" : "games"}</span
          >
        </footer>
      </main>
    {/if}
    {#if ready && !demoMode && api.desktop}
      <EnrichmentStatus
        progress={enrichmentProgress}
        syncing={accountStates
          .filter((a) => a.phase === "syncing")
          .map((a) => a.source)}
        downloads={artworkDownloads}
        catalog={$artworkCatalogState}
      />
    {/if}
  </div>
</div>

{#if contextMenu && contextGame}
  <GameMenu
    gameId={contextGame.id}
    batchCount={contextActionIds.length}
    actions={contextMenu.slot
      ? []
      : [
          ...menuActions(contextGame),
          ...(page === "library" && !selectedId && !demoMode
            ? [
                {
                  id: "select",
                  label: selectionIds.has(contextGame.id) ? "Deselect" : "Select",
                  run: () => selectGame(contextGame!, new MouseEvent("click")),
                },
              ]
            : []),
        ]}
    onbanish={demoMode ? undefined : () => requestBanish(contextActionIds)}
    onfavorite={contextActionIds.length > 1
      ? () => bulkFlag(contextActionIds, "favorite", true)
      : () => favorite(contextGame!)}
    onhide={contextActionIds.length > 1
      ? () => bulkFlag(contextActionIds, "hidden", true)
      : () => hideGame(contextGame!)}
    favoriteLabel={contextActionIds.length <= 1 && contextGame.favorite
      ? "Remove from Favorites"
      : "Add to Favorites"}
    hideLabel={contextActionIds.length > 1
      ? "Hide games"
      : contextGame.hidden
        ? "Unhide game"
        : "Hide game"}
    collections={resolvedCollections}
    onaddtocollection={demoMode
      ? undefined
      : (id) => bulkAdd(contextActionIds, id)}
    onnewcollection={demoMode
      ? undefined
      : () => newBulkCollection(contextActionIds)}
    copyId={preferredCopy(contextGame)?.id}
    anchor={contextMenu.anchor}
    artworkOnly={contextMenu.slot}
    browseUnavailable={browseUnavailable(contextGame)}
    uninstallUnavailable={uninstallUnavailable(contextGame)}
    ondetails={() => editGameDetails(contextGame!)}
    onplay={contextMenu.slot ? undefined : () => void launch(contextGame!)}
    playLabel={launchAction(contextGame).label}
    playUnavailable={launchAction(contextGame).unavailable}
    onbrowse={() => void browseGameFiles(contextGame!)}
    browseLabel={preferredCopy(contextGame)?.emulation ? "Show ROM in Folder" : undefined}
    banishLabel={emulatedOnly(contextGame) ? "Never Add This File Again…" : undefined}
    onartwork={() => editArtwork(contextGame!, contextMenu?.slot ?? "cover")}
    onfixmatch={contextGame?.metadataLocked || demoMode
      ? undefined
      : () => {
          fixMatch(contextGame!);
        }}
    onresetartwork={() =>
      chooseArtwork(contextGame!, contextMenu?.slot ?? "cover", null)}
    onemulation={preferredCopy(contextGame)?.emulation
      ? () => {
          openGame(contextGame!);
          openModal("emulation");
        }
      : undefined}
    onsteam={api.desktop && !demoMode && !contextMenu.slot
      ? () => void sendToSteam(contextGame!)
      : undefined}
    steamUnavailable={steamUnavailable(contextGame)}
    onuninstall={() => void prepareUninstall(contextGame!)}
    onremove={!demoMode &&
    !contextMenu.slot &&
    contextActionIds.every((id) => {
      const game = gameIndex.get(id);
      return !!game && emulatedOnly(game);
    })
      ? () => removeEmulatedGames([...contextActionIds])
      : undefined}
    removeLabel={contextActionIds.length > 1
      ? `Remove ${contextActionIds.length} games`
      : removeLabel(contextGame.id)}
    onfilename={!contextMenu.slot && romFile(contextGame)
      ? () => {
          toggleFileName([...contextActionIds], !contextGame!.preferFileName);
          // Closed here, or the refreshed game would reopen the menu.
          contextMenu = null;
        }
      : undefined}
    filenameLabel={contextGame.preferFileName ? "Use Game Title" : "Use File Name"}
    onclose={() => (contextMenu = null)}
  />
{/if}

<dialog
  bind:this={dialog!}
  oncancel={(event) => {
    if (libraryMutation) event.preventDefault();
    else closeModal();
  }}
  onclose={() => {
    modal = null;
  }}
  class:media-dialog={modal === "screenshot"}
  class:artwork-dialog={modal === "artwork"}
  class:grouping-dialog={modal === "grouping"}
  class:banished-dialog={modal === "banished"}
  class:option-picker-dialog={modal === "tags" || modal === "jump-group"}
  aria-labelledby="dialog-title"
>
  {#if modal}
    <div class="dialog-header">
      <h2 id="dialog-title">
        {#if modal === "tags"}
          Filter by tag
        {:else if modal === "jump-group"}
          Jump to group
        {:else}
          {modal === "playwith"
          ? "Play with…"
          : modal === "launch"
          ? (selected?.title ?? "Launch options")
          : modal === "banished"
          ? "Banished games"
          : modal === "banish"
            ? "Banish games"
            : modal === "add"
              ? "Add a game"
              : modal === "edit"
                ? "Edit details"
                : modal === "metadata"
                ? "Fix match"
                : modal === "uninstall"
                  ? "Uninstall game"
                  : modal === "remove"
                    ? "Remove game"
                    : modal === "emulation"
                      ? "Emulator setup"
                      : modal === "collection"
                        ? collections.some((c) => c.id === collectionDraft.id)
                          ? "Edit collection"
                          : "New collection"
                        : modal === "artwork"
                          ? "Change Artwork"
                          : modal === "grouping"
                            ? smartCollectionDraft
                              ? "Edit Smart Collection"
                              : "New Smart Collection"
                            : screenshotList.length > 1
                              ? `Screenshot ${screenshotIndex + 1} of ${screenshotList.length}`
                              : "Screenshot"}
        {/if}
      </h2>
      <button
        class="icon-button"
        aria-label="Close dialog"
        bind:this={dialogCloseButton}
        disabled={libraryMutation}
        onclick={closeModal}><X size={19} /></button
      >
    </div>
    {#if modal === "tags"}
      <OptionPicker
        options={tags}
        noun="tag"
        normalize={tagKey}
        selected={tagFilter}
        clearLabel="All tags"
        onselect={(key) => {
          tagFilter = key;
          closeModal();
        }}
      />
    {:else if modal === "jump-group"}
      <OptionPicker
        options={groupOptionsForJump}
        noun="group"
        normalize={groupSearchText}
        onselect={jumpToLibraryGroup}
      />
    {:else if modal === "playwith" && selected && preferredCopy(selected)?.emulation}
      {@const copy = preferredCopy(selected)!}
      {#key versionKey(selected.id, copy.id)}
        <PlayWithForm
          emulation={copy.emulation!}
          profiles={settings.emulators ?? []}
          onplay={(choice, remember) => playWith(selected!, choice, remember)}
          oncancel={closeModal}
        />
      {/key}
    {:else if modal === "banished"}<BanishedGames
        entries={banishedGroups}
        busy={libraryMutation}
        onrestore={(ids) => mutateBlacklist(true, ids)}
      />
      {#if formError}<p class="form-error" role="alert">{formError}</p>{/if}
    {:else if modal === "banish"}<div class="banish-confirm">
        <p>
          Banish {banishTargets.length}
          {banishTargets.length === 1 ? "game" : "games"} and all linked store copies?
        </p>
        <p class="field-hint">
          Downloaded artwork and metadata will be deleted and future imports
          blocked. Your installed game files are kept. Recovery is available
          only in Settings → Banished games.
        </p>
        <div class="banish-confirm-list">
          {#each banishTargets as id}<div>
              {gameIndex.get(id)?.title}
            </div>{/each}
        </div>
        {#if formError}<p class="form-error" role="alert">{formError}</p>{/if}
        <div class="dialog-actions">
          <button class="secondary-button" disabled={libraryMutation} onclick={closeModal}>Cancel</button
          ><button
            class="primary-button danger-button"
            disabled={libraryMutation}
            onclick={() => void mutateBlacklist(false, banishTargets)}
            >Banish games</button
          >
        </div>
      </div>
    {:else if modal === "artwork" && artworkGame}
      {#key artworkIdentity(artworkGame)}
        <ArtworkPicker
          game={artworkGame}
          revision={providers.revision}
          gridConfigured={providers.steamGridDbConfigured}
          initialSlot={artworkSlot}
          onselect={(slot, asset) => chooseArtwork(artworkGame!, slot, asset)}
        />
      {/key}
    {:else if modal === "grouping"}
      <SmartCollectionEditor
        initial={smartCollectionDraft}
        games={presentedGames}
        now={clockTime}
        legacy={settings.smartGroups ?? []}
        onsave={commitCollection}
        ondelete={smartCollectionDraft ? deleteCollection : undefined}
        oncancel={closeModal}
      />
    {:else if modal === "collection"}
      <CollectionEditor
        initial={collectionDraft}
        games={presentedGames}
        {gameIndex}
        now={clockTime}
        existing={collections.some((c) => c.id === collectionDraft.id)}
        onsave={commitCollection}
        ondelete={deleteCollection}
        oncancel={closeModal}
      />
    {:else if modal === "add"}
      <div class="add-game-modes" role="group" aria-label="Game type">
        <button
          class:chosen={addMode === "pc"}
          aria-pressed={addMode === "pc"}
          onclick={() => (addMode = "pc")}>PC game</button
        ><button
          class:chosen={addMode === "emulated"}
          aria-pressed={addMode === "emulated"}
          onclick={() => (addMode = "emulated")}>Emulated game</button
        >
      </div>
      {#if addMode === "emulated"}<EmulatedGameForm
          profiles={settings.emulators ?? []}
          onsubmit={addEmulatedGame}
          oncancel={closeModal}
          onsetup={() => showSettings()}
        />{:else}<form onsubmit={addGame}>
          <p class="dialog-description">
            Give a game installed anywhere on your PC a home in your library.
          </p>
          <label
            >Game title<input
              bind:value={addTitle}
              required
              maxlength="300"
              placeholder="Game name"
            /></label
          ><label
            >Game executable
            <div class="input-with-button">
              <input
                bind:value={addPath}
                oninput={invalidateExecutablePicker}
                required
                placeholder="C:\Games\My Game\game.exe"
              /><button type="button" class="secondary-button" disabled={busy === "add"} onclick={browse}
                ><FolderOpen size={16} />Browse</button
              >
            </div></label
          ><label
            >Steam app ID <span class="optional">optional</span><input
              bind:value={addSteamId}
              inputmode="numeric"
              placeholder="e.g. 1245620"
              aria-invalid={steamAppIdInvalid}
              aria-describedby="add-steam-app-id-help"
            /></label
          >
          {#if steamAppIdInvalid}
            <p id="add-steam-app-id-help" class="form-error" role="alert">{formError}</p>
          {:else}
            <p id="add-steam-app-id-help" class="field-hint">
              Use the number in its Steam store URL to fetch artwork and details.
              This doesn’t add Steam ownership.
            </p>
          {/if}
          <div class="dialog-footer">
            {#if formError && !steamAppIdInvalid}
              <p class="form-error" role="alert">{formError}</p>
            {/if}
            <button type="button" class="secondary-button" onclick={closeModal}
              >Cancel</button
            ><button class="primary-button" disabled={!!busy || !api.desktop}
              >{#if busy === "add"}<LoaderCircle
                  size={15}
                  class="spin"
                />{/if}Add to library</button
            >
          </div>
        </form>
      {/if}
    {:else if modal === "launch" && selected && preferredCopy(selected)?.source === "manual"}
      {@const copy = preferredCopy(selected)!}
      {#key versionKey(selected.id, copy.id)}
        <LaunchOptionsForm
          {copy}
          onbrowse={api.chooseExecutable}
          onsave={(executable, args) => saveLaunchOptions(selected!.id, copy.id, executable, args)}
          oncancel={closeModal}
        />
      {/key}
    {:else if modal === "emulation" && selected && preferredCopy(selected)?.emulation}
      {@const copy = preferredCopy(selected)!}
      {@const emu = copy.emulation!}
      {#key versionKey(selected.id, copy.id)}
        <EmulatedGameForm
          profiles={settings.emulators ?? []}
          initial={{
            title: selected.title,
            profileId: emu.profileId,
            gamePath: emu.gamePath,
          }}
          onsubmit={saveEmulatedGame}
          oncancel={closeModal}
          onsetup={() => showSettings()}
        />
      {/key}
    {:else if modal === "edit" && selected}{#key selected.id}<EditDetails
          game={selected}
          onsave={saveDetails}
          onartwork={(slot) => {
            const game = selected;
            closeModal();
            if (game) editArtwork(game, slot);
          }}
          onmatch={() => openModal("metadata")}
          oncancel={closeModal}
        />{/key}
    {:else if modal === "metadata"}<form
        onsubmit={(event) => {
          event.preventDefault();
          searchMetadata();
        }}
      >
        {#if selected?.metadataLocked}
          <p class="dialog-description">
            Steam matching is unavailable while this game's metadata is locked.
          </p>
        {:else}
          <p class="dialog-description">
            Currently matched to <strong
              >{#if selected && steamId(selected)}Steam app {steamId(selected)}{:else if selected?.providerIds?.igdb}IGDB game {selected.providerIds.igdb}{:else}nothing yet{/if}</strong
            >{#if selected?.metadataId && selected.copies.every((c) => c.source !== "steam" || c.sourceId !== String(selected?.metadataId))} (chosen by you){/if}.
            Your play time, favorites, notes and launch settings are kept.
          </p>
          <label class="check-row"
            ><input type="checkbox" bind:checked={renameToMatch} disabled={!!busy} />
            Also rename this game to the match I pick</label
          >
          {#if consoleGame}
            {#key selected?.id}<ConsoleMatch
                title={selected?.title ?? ""}
                file={selected ? romFile(selected) : undefined}
                platform={consoleGame.platform}
                currentId={selected?.providerIds?.igdb}
                configured={providers.igdbConfigured}
                disabled={demoMode || !api.desktop}
                onpick={(id, matchedTitle) => pickConsoleMatch(id, matchedTitle)}
                onedit={() => openModal("emulation")}
              />{/key}
          {/if}
          {#if !consoleGame}
          <p class="dialog-description">
            Search for the right game and pick it to reload its artwork,
            description and screenshots. Your store copy stays the same.
          </p>
          <label
            >Find a game
            <div class="input-with-button">
              <input
                aria-label="Find a game"
                value={metadataQuery}
                oninput={(event) => changeMetadataQuery(event.currentTarget.value)}
                onkeydown={(event) => {
                  if (event.key !== "Enter" || event.isComposing) return;
                  event.preventDefault();
                  void searchMetadata();
                }}
                placeholder="Search by game title"
              /><button
                type="button"
                class="secondary-button"
                onclick={searchMetadata}
                disabled={!!busy ||
                  demoMode ||
                  !api.desktop ||
                  !metadataQuery.trim() ||
                  !selected}
                >{#if busy === "search-metadata"}<LoaderCircle
                    size={15}
                    class="spin"
                  />{:else}<Search size={15} />{/if}Search</button
              >
            </div></label
          >
          {#if metadataSearchOutcome && "error" in metadataSearchOutcome}
            <p class="form-error" role="alert">{metadataSearchOutcome.error}</p>
          {:else if metadataSearchOutcome?.matches.length}<div class="metadata-results">
              {#each metadataSearchOutcome.matches as match}<button
                  type="button"
                  disabled={!!busy}
                  onclick={() => applyMatch(match.appId, match.title)}
                  ><span>{match.title}</span>{#if matchingId === match.appId}<span class="match-pending"><LoaderCircle size={14} class="spin" />Applying…</span>{:else}<span class="match-use">Use this match <ArrowUpRight size={14} /></span>{/if}</button
                >{/each}
            </div>{:else if metadataSearchOutcome}<p class="field-hint" role="status">
              No matching games found. Try a shorter title or a different
              spelling.
            </p>{/if}
          {/if}
          <details class="advanced-metadata" hidden={!!consoleGame}>
            <summary>Link by Steam app ID</summary>
            <label
              >Steam app ID<input
                bind:value={metadataId}
                inputmode="numeric"
                placeholder="Number from the game’s Steam URL"
                aria-invalid={steamAppIdInvalid}
                aria-describedby={steamAppIdInvalid ? "match-steam-app-id-error" : undefined}
                onkeydown={(event) => {
                  if (event.key !== "Enter" || event.isComposing) return;
                  event.preventDefault();
                  if (!event.repeat && canApplyMetadataId)
                    void applyMatch(Number(metadataId));
                }}
              /></label
            >
            <button
              type="button"
              class="secondary-button"
              disabled={!canApplyMetadataId}
              onclick={() => applyMatch(Number(metadataId))}>Apply app ID</button
            >
            {#if steamAppIdInvalid}
              <p id="match-steam-app-id-error" class="form-error" role="alert">{formError}</p>
            {/if}
          </details>
        {/if}
        {#if selected}<details class="advanced-metadata" data-provider-matches>
            <summary>Provider matches</summary>
            {#snippet providerField(
              provider: ProviderMatchKey,
              label: string,
              options?: { inputmode?: "numeric"; placeholder?: string },
            )}
              {@const error = providerMatchErrors[provider]}
              {@const errorId = `provider-match-${provider}-error`}
              <label>
                {label}<input
                  aria-label={label}
                  aria-invalid={!!error}
                  aria-describedby={error ? errorId : undefined}
                  inputmode={options?.inputmode}
                  placeholder={options?.placeholder}
                  value={selected?.providerIds?.[provider] ?? ""}
                  onchange={(e) => setProviderMatch(provider, e.currentTarget)}
                />
              </label>
              {#if error}<p id={errorId} class="form-error" role="alert">{error}</p>{/if}
            {/snippet}
            <p class="field-hint">
              Set a specific listing when a title is ambiguous. Clear an ID to
              return to automatic matching.
            </p>
            {@render providerField("igdb", "IGDB game ID", { inputmode: "numeric" })}
            {@render providerField("steamgriddb", "SteamGridDB game ID", { inputmode: "numeric" })}
            {@render providerField("hltb", "HowLongToBeat game ID", { inputmode: "numeric" })}
            {@render providerField("metacriticSlug", "Metacritic game slug", { placeholder: "e.g. portal-2" })}
            {@render providerField("opencriticPath", "OpenCritic game path", { placeholder: "e.g. 10181/hades" })}
            {@render providerField("gogReviews", "GOG review product ID", { inputmode: "numeric" })}
            <p class="field-hint">
              Review matches fill automatically when available. Override only if
              a source matched the wrong edition. Metacritic uses the game slug
              from its URL; OpenCritic uses the number and slug after /game/.
              Clear an override to restore automatic matching.
            </p>
            {#if selected.copies.some((c) => c.emulation)}
              {#if currentResult(selected, "screenscraper", providers.revision)?.message}<p
                  class="field-hint"
                >
                  ScreenScraper: {currentResult(
                    selected,
                    "screenscraper",
                    providers.revision,
                  )!.message}
                </p>{/if}
              {@render providerField("screenscraper", "ScreenScraper game ID", { inputmode: "numeric" })}
              {@render providerField("screenScraperSystem", "ScreenScraper system ID override", {
                inputmode: "numeric",
                placeholder: "Automatic for supported consoles",
              })}
              <p class="field-hint">
                Use a game ID when several versions share a title. Other
                consoles also need a system ID from ScreenScraper.
              </p>
            {/if}
            {@render providerField("nexus", "Nexus Mods game domain", { placeholder: "Game name from its Nexus URL" })}
            <p class="field-hint">
              The Nexus button appears only when its catalog confirms published
              mods.
            </p>
          </details>{/if}
        {#if selected}<label
            >Display title<input
              value={selected.title}
              onchange={(e) => {
                const game = selected;
                if (!game) return;
                const input = e.currentTarget;
                const title = input.value.trim() || game.title;
                input.value = title;
                if (title !== game.title)
                  updateGame(game.id, { title, titleOverride: true });
              }}
            /></label
          >{/if}{#if formError && !steamAppIdInvalid}<p class="form-error" role="alert">
            {formError}
          </p>{/if}
        <div class="dialog-footer">
          <button
            type="button"
            class="secondary-button"
            onmousedown={(event) => {
              // Validation on blur can move the button before the click lands.
              if (event.button === 0 && document.activeElement?.matches("[data-provider-matches] input"))
                event.preventDefault();
            }}
            onclick={finishGameDetails}
            >Done</button
          >
        </div>
      </form>
      {#if selected?.copies.every((c) => c.source === "manual" || c.source === "emulated")}
        <div class="remove-entry">
          <button class="text-button" onclick={() => openModal("remove")}
            >Remove from library</button
          ><span class="field-hint">Your game files stay on disk.</span>
        </div>
      {/if}
    {:else if modal === "uninstall" && uninstallRequest}
      <p>Uninstall <strong>{uninstallRequest.plan.title}</strong>?</p>
      <p class="muted">{uninstallRequest.plan.message}</p>
      {#if uninstallRequest.plan.source}<p class="field-hint">
          Version: {sourceNames[uninstallRequest.plan.source as Source] ??
            uninstallRequest.plan.source}
        </p>{/if}
      {#if uninstallRequest.plan.installPath}<code class="uninstall-path"
          >{uninstallRequest.plan.installPath}</code
        >{/if}
      <p class="field-hint">
        Your library entry, notes, favorites, collections, and other versions
        will be kept.
      </p>
      {#if formError}<p class="form-error" role="alert">{formError}</p>{/if}
      <div class="dialog-actions">
        <button class="secondary-button" onclick={closeModal}>Cancel</button
        ><button
          class="danger-button"
          disabled={!!busy}
          onclick={() => void confirmUninstall()}
          >Open {uninstallRequest.plan.destination}</button
        >
      </div>
    {:else if modal === "remove"}
      <p class="dialog-description">
        Remove {selected?.title} and its notes from this library? The installed game
        files stay on disk.
      </p>
      <div class="dialog-footer">
        <button class="secondary-button" onclick={closeModal}>Cancel</button
        ><button class="primary-button" onclick={removeManualGame}
          >Remove entry</button
        >
      </div>
    {:else if modal === "screenshot"}<div class="screenshot-viewer">
        {#if screenshotList.length > 1}<button
            class="screenshot-nav prev"
            aria-label="Previous screenshot"
            onclick={() => stepScreenshot(-1)}><ChevronLeft size={20} /></button
          >{/if}
        {#key viewedScreenshot}
          <ScreenshotImage
            src={viewedScreenshot}
            alt={selected
              ? `${selected.title} screenshot ${screenshotIndex + 1}`
              : "Game screenshot"}
          />
        {/key}
        {#if screenshotList.length > 1}<button
            class="screenshot-nav next"
            aria-label="Next screenshot"
            onclick={() => stepScreenshot(1)}><ChevronRight size={20} /></button
          >{/if}
      </div>{/if}
  {/if}
</dialog>
{#if bigPicture}<BigPicture
    bind:this={bigPictureView}
    shelves={bigPictureShelves}
    games={bigPictureGames}
    collections={resolvedCollections}
    detail={selected}
    members={(id) => versionsIndex.members(id)}
    {queue}
    {settings}
    revision={providers.revision}
    {achievementRevision}
    message={toast}
    busy={!!busy}
    demo={demoMode}
    actions={bigPictureActions}
  />{/if}
{#if overlay === "quick"}<QuickLauncher
    games={collapsedBrowsable}
    commands={quickCommands()}
    onplay={launch}
    onopen={(game) => {
      if (page !== "home" && page !== "library") page = "library";
      openGame(game);
    }}
    onclose={() => (overlay = null)}
  />{:else if overlay === "shortcuts"}<Shortcuts
    onclose={() => (overlay = null)}
  />{:else if overlay === "whats-new"}<WhatsNew
    version={appVersion}
    onclose={() => (overlay = null)}
  />{/if}
<HoverCard lookup={(id) => gameIndex.get(id)} />
{#if toast}<div
    class:error={toastError}
    class:above-library-footer={page === "library" && !selectedId && !demoMode && saveStatus === "error"}
    class="toast"
    role="status"
  >
    {#if toastError}<Info size={18} />{:else}<CheckCircle2
        size={18}
      />{/if}<span>{toast}</span>{#if toastUndo}<button
        class="toast-undo"
        onclick={() => {
          const undo = toastUndo;
          toast = "";
          toastUndo = undefined;
          undo?.();
        }}>Undo</button
      >{/if}<button
      aria-label="Dismiss notification"
      onclick={() => (toast = "")}><X size={16} /></button
    >
  </div>{/if}

{#if libraryMutation}<div class="library-operation" role="status">
    <LoaderCircle size={22} class="spin" />Updating blacklist and cleaning
    cached data…
  </div>{/if}
