import type { HistorySync, LaunchResult } from "./play-activity";
import {
  allowedGames,
  blacklistKeys,
  recoveryGame,
  expandBlacklistTargets,
  type BanishedGame,
  type BanishResult,
} from "./banishment";
import { writable } from "svelte/store";
import {
  ArtworkCatalog,
  libraryCoverTargets,
  type ArtworkCatalogRecord,
} from "./artwork-catalog";
import { listen } from "@tauri-apps/api/event";
import type { StoreFeed, StoreFilter, StoreGame } from "./store-feed";
import { currentResult } from "./enrichment-identity";
import {
  Channel,
  invoke,
  isTauri,
  convertFileSrc,
} from "@tauri-apps/api/core";
import {
  ArtworkLoader,
  decodeArtwork,
  type ArtworkRequest,
} from "./artwork-loader";
import type { ThemeId } from "./themes";
import type {
  EmulatorProfile,
  EmulatedGameInput,
  ConsoleId,
} from "./emulation";
import type { Copy, ArtworkSearch,
} from "./types";
import {
  defaultSettings,
  type Library,
  type Settings,
  type ScanReport,
  type Game,
  type StoreMetadata,
  type ProviderId,
  type ProviderResult,
  type ProviderStatus,
  type ProviderConfigInput,
  type AccountStatus,
  type AccountSource,
  type AccountSync,
  type LoginTicket,
  type LibraryFolders,
} from "./types";
export const desktop = isTauri();
export async function validateEmulatorProfile(
  profile: EmulatorProfile,
): Promise<void> {
  if (!desktop) throw new Error("Configure emulators in the desktop app.");
  await invoke("validate_emulator_profile", { profile });
}
export async function chooseEmulatedFile(
  platform: ConsoleId,
  extensions?: string[],
): Promise<string | null> {
  return desktop ? invoke("choose_emulated_file", { platform, extensions }) : null;
}
export interface RomFile {
  /** Region or revision of an arcade set. */
  variant?: string;
  path: string;
  title: string;
  size?: number;
  inLibrary: boolean;
  /** Every disc of a multi-disc game, in order. */
  discs?: string[];
}
export interface RomScan {
  items: RomFile[];
  truncated: boolean;
}
export interface DroppedRom {
  path: string;
  title: string;
  platforms: ConsoleId[];
  /** Proper title if this zip is an arcade set and an arcade system is chosen. */
  arcadeTitle?: string;
  inLibrary: boolean;
}
export async function arcadeTitle(path: string, platform: ConsoleId): Promise<string | null> {
  return desktop ? invoke("arcade_title", { path, platform }) : null;
}
export async function inspectDropped(paths: string[]): Promise<DroppedRom[]> {
  if (!desktop) throw new Error("Drop ROMs in the desktop app.");
  return invoke("inspect_dropped", { paths });
}
/** Hand dropped files to the desktop shell, which replies with their real paths. */
export function sendDroppedFiles(files: File[]): boolean {
  const webview = (window as unknown as {
    chrome?: { webview?: { postMessageWithAdditionalObjects?: (m: string, o: unknown) => void } };
  }).chrome?.webview;
  if (!desktop || !webview?.postMessageWithAdditionalObjects) return false;
  webview.postMessageWithAdditionalObjects("sloplauncher:file-drop", files);
  return true;
}
export async function matchRetroAchievements(
  path: string,
  platform: ConsoleId,
  revision: number,
): Promise<{ gameId: number; title: string }> {
  if (!desktop) throw new Error("Match games in the desktop app.");
  return invoke("match_retroachievements", { path, platform, revision });
}
export async function enableEmulatorAchievements(profileId: string): Promise<string> {
  if (!desktop) throw new Error("Change emulator settings in the desktop app.");
  return invoke("enable_emulator_achievements", { profileId });
}
export async function detectEmulators(): Promise<{ kind: string; executable: string }[]> {
  return desktop ? invoke("detect_emulators") : [];
}
export async function detectRetroArch(): Promise<string[]> {
  return desktop ? invoke("detect_retroarch") : [];
}
export async function scanRetroArchCores(
  executable: string,
): Promise<{ dir: string; cores: string[] }> {
  if (!desktop) throw new Error("Scan cores in the desktop app.");
  return invoke("scan_retroarch_cores", { executable });
}
export async function searchIgdbGames(
  query: string,
  platform: ConsoleId,
): Promise<{ id: number; title: string; year?: number; platforms: string[] }[]> {
  if (!desktop) throw new Error("Search for matches in the desktop app.");
  return invoke("search_igdb_games", { query, platform });
}
export async function openEmulatorSite(kind: string): Promise<void> {
  if (!desktop) throw new Error("Open emulator sites in the desktop app.");
  await invoke("open_emulator_site", { kind });
}
export async function listSubfolders(path: string): Promise<string[]> {
  if (!desktop) throw new Error("Choose ROM folders in the desktop app.");
  return invoke("list_subfolders", { path });
}
export async function scanRomFolder(
  path: string,
  platform: ConsoleId,
  profileId: string,
): Promise<RomScan> {
  if (!desktop) throw new Error("Scan ROM folders in the desktop app.");
  return invoke("scan_rom_folder", { path, platform, profileId });
}
export async function addEmulatedBatch(
  picks: { title: string; path: string; discs?: string[] }[],
  profileId: string,
  platform: ConsoleId,
): Promise<{ games: Game[]; failed: string[] }> {
  if (!desktop) throw new Error("Import ROMs in the desktop app.");
  return invoke("add_emulated_batch", { picks, profileId, platform });
}
export async function chooseEmulatorCore(): Promise<string | null> {
  return desktop ? invoke("choose_emulator_core") : null;
}
export async function addEmulated(input: EmulatedGameInput): Promise<Game> {
  if (!desktop) throw new Error("Add emulated games in the desktop app.");
  return invoke("add_emulated", { input });
}
export async function updateEmulated(
  gameId: string,
  copyId: string,
  profileId: string,
  gamePath: string,
  platform?: ConsoleId,
): Promise<Copy> {
  return invoke("update_emulated", { gameId, copyId, profileId, gamePath, platform });
}
export async function accountStatus(): Promise<AccountStatus[]> {
  return desktop ? invoke("account_status") : [];
}
export async function beginAccountLogin(
  source: AccountSource,
): Promise<LoginTicket> {
  if (!desktop) throw new Error("Connect accounts in the desktop app.");
  return invoke("begin_account_login", { source });
}
export async function reopenAccountLogin(
  source: AccountSource,
  id: string,
): Promise<void> {
  return invoke("reopen_account_login", { source, id });
}
export async function cancelAccountLogin(
  source: AccountSource,
  id: string,
): Promise<void> {
  if (desktop) return invoke("cancel_account_login", { source, id });
}
export async function finishAccountLogin(
  source: AccountSource,
  id: string,
  input: string,
): Promise<AccountStatus> {
  return invoke("finish_account_login", { source, id, input });
}
export async function connectSteamAccount(
  steamId: string,
  apiKey: string,
): Promise<AccountSync> {
  return invoke("connect_steam_account", { steamId, apiKey });
}
export async function connectItchAccount(apiKey: string): Promise<AccountSync> {
  if (!desktop) throw new Error("Connect accounts in the desktop app.");
  return invoke("connect_itch_account", { apiKey });
}
export async function disconnectAccount(
  source: AccountSource,
): Promise<AccountStatus> {
  return invoke("disconnect_account", { source });
}
export async function syncAccount(
  source: AccountSource,
  revision: number,
): Promise<AccountSync> {
  return invoke("sync_account", { source, revision });
}
const storageKey = "sloplauncher.preview.v1";
export async function loadLibrary(): Promise<Library> {
  if (desktop) return invoke("load_library");
  const saved = localStorage.getItem(storageKey);
  if (saved) {
    try {
      return JSON.parse(saved);
    } catch {
      /* recover to empty preview */
    }
  }
  return { games: [], settings: { ...defaultSettings } };
}
export async function providerStatus(): Promise<ProviderStatus> {
  return desktop
    ? invoke("provider_status")
    : { revision: 0, steamGridDbConfigured: false, igdbConfigured: false };
}
export interface LaunchboxStatus {
  installed: boolean;
  games: number;
  updatedAt: number;
}
export async function launchboxStatus(): Promise<LaunchboxStatus> {
  return desktop
    ? invoke("launchbox_status")
    : { installed: false, games: 0, updatedAt: 0 };
}
export async function downloadLaunchbox(): Promise<LaunchboxStatus> {
  if (!desktop) throw new Error("Download the database in the desktop app.");
  return invoke("download_launchbox");
}
export async function removeLaunchbox(): Promise<LaunchboxStatus> {
  if (!desktop) throw new Error("Remove the database in the desktop app.");
  return invoke("remove_launchbox");
}
export async function saveProviderConfig(
  input: ProviderConfigInput,
): Promise<ProviderStatus> {
  if (!desktop) throw new Error("Configure providers in the desktop app.");
  return invoke("save_provider_config", { input });
}
export async function enrichProvider(
  game: Game,
  provider: ProviderId,
  accountRevision?: number,
): Promise<ProviderResult> {
  if (provider.startsWith("reviews-") && !currentResult(game, "pcgw")) {
    game = { ...game, enrichment: { ...game.enrichment, pcgw: undefined } };
  }
  return invoke("enrich_provider", { game, provider, accountRevision });
}
export const searchArtwork = (
  query: string,
  platform: string,
  slot: "cover" | "hero",
) =>
  desktop
    ? invoke<ArtworkSearch>("search_artwork", { query, platform, slot })
    : Promise.reject(new Error("Search for art in the desktop app."));
export async function chooseArtworkFile(): Promise<string | null> {
  if (!desktop) throw new Error("Choose an image in the desktop app.");
  return invoke("choose_artwork_file");
}
export async function testProvider(provider: string): Promise<string> {
  return invoke("test_provider", { provider });
}
export async function openResource(url: string): Promise<void> {
  if (desktop) await invoke("open_resource", { url });
  else window.open(url, "_blank", "noopener,noreferrer");
}
export async function newsArticle(app: number, id: string): Promise<string> {
  if (!desktop) throw new Error("Full announcements need the desktop app.");
  return (await invoke<{ contents: string }>("news_article", { app, id })).contents;
}
export interface WebPageBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}
// One queue, so a quick close can never overtake the open it belongs to.
let webPageQueue: Promise<unknown> = Promise.resolve();
function webPage(command: string, args: Record<string, unknown>): Promise<void> {
  const next = webPageQueue.then(() => invoke<void>(command, args));
  webPageQueue = next.catch(() => {});
  return next;
}
export const openWebPage = (url: string, bounds: WebPageBounds) =>
  webPage("open_web_page", { url, bounds });
export const placeWebPage = (bounds: WebPageBounds, visible: boolean) =>
  webPage("place_web_page", { bounds, visible });
export const webPageAction = (
  action: "back" | "forward" | "reload" | "external" | "close",
) => webPage("web_page_action", { action });
export const storeFeed = (
  genres: string[],
  filter: StoreFilter,
  /** Bring lists that are due up to date, rather than take any saved copy. */
  refresh: boolean,
  /** Read the stores again whatever is saved. */
  force: boolean,
  /** Given the lists so far while they are still being read. */
  partial: (feed: StoreFeed) => void,
) => {
  const onPartial = new Channel<StoreFeed>();
  let done = false;
  onPartial.onmessage = (feed) => {
    if (!done) partial(feed);
  };
  return invoke<StoreFeed>("store_feed", {
    genres,
    ...filter,
    refresh,
    force,
    onPartial,
  }).finally(() => (done = true));
};
export const storeRecommendations = (
  appIds: number[],
  filter: StoreFilter,
  refresh: boolean,
  force: boolean,
) =>
  invoke<{ games: StoreGame[]; stale: boolean }>("store_recommendations", {
    appIds,
    ...filter,
    refresh,
    force,
  });
export const storeSearch = (
  term: string,
  genres: string[],
  filter: StoreFilter,
) => invoke<StoreGame[]>("store_search", { term, genres, ...filter });
export async function checkInstallations(
  copies: { gameId: string; copyId: string }[],
): Promise<{ gameId: string; copy: Copy }[]> {
  return invoke("check_installations", { copies });
}
export interface UninstallPlan {
  source?: string;
  installPath?: string;
  title: string;
  destination: string;
  message: string;
  token: string;
}
export async function planUninstall(
  gameId: string,
  copyId: string,
): Promise<UninstallPlan> {
  return invoke("plan_uninstall", { gameId, copyId });
}
export async function uninstallGame(
  gameId: string,
  copyId: string,
  token: string,
): Promise<string> {
  return invoke("uninstall_game", { gameId, copyId, token });
}
export async function browseGameFiles(
  gameId: string,
  copyId: string,
): Promise<void> {
  if (!desktop) throw new Error("Browse game files in the desktop app.");
  await invoke("browse_game_files", { gameId, copyId });
}
export async function sendToSteam(
  gameId: string,
  copyId: string,
  cover?: string,
  hero?: string,
): Promise<string> {
  if (!desktop) throw new Error("Send games to Steam from the desktop app.");
  return invoke("send_to_steam", { gameId, copyId, cover, hero });
}
export async function saveEnrichment(games: Game[]) {
  if (desktop) await invoke("save_enrichment", { games });
}
export interface GameFlagsUpdate {
  id: string;
  favorite?: boolean;
  hidden?: boolean;
  favoriteUpdatedAt?: number;
  hiddenUpdatedAt?: number;
}
export async function saveGameFlags(updates: GameFlagsUpdate[]) {
  if (desktop) await invoke("save_game_flags", { updates });
  else {
    const library = await loadLibrary();
    const byId = new Map(updates.map((update) => [update.id, update]));
    library.games = library.games.map((game) => {
      const update = byId.get(game.id);
      return update ? { ...game, ...update } : game;
    });
    localStorage.setItem(storageKey, JSON.stringify(library));
  }
}
export async function saveSettings(settings: Settings) {
  if (desktop) await invoke("save_settings", { settings });
  else {
    const library = await loadLibrary();
    library.settings = settings;
    localStorage.setItem(storageKey, JSON.stringify(library));
  }
}
export async function saveLibrary(library: Library) {
  if (!desktop)
    library = {
      ...library,
      games: allowedGames(library.games, await listBanished()),
    };
  if (desktop) await invoke("save_library", { library });
  else localStorage.setItem(storageKey, JSON.stringify(library));
}
export async function removeGames(ids: string[]) {
  if (desktop) return invoke<void>("remove_games", { ids });
  const library = await loadLibrary();
  const drop = new Set(ids);
  library.games = library.games.filter((g) => !drop.has(g.id));
  localStorage.setItem(storageKey, JSON.stringify(library));
}
export async function saveTheme(theme: ThemeId) {
  if (desktop) await invoke("save_theme", { theme });
  else {
    const library = await loadLibrary();
    library.settings.theme = theme;
    localStorage.setItem(storageKey, JSON.stringify(library));
  }
}
export async function scanInstalled(
  libraryFolders: LibraryFolders = {},
  sources?: string[],
): Promise<ScanReport> {
  if (!desktop)
    throw new Error("Local game discovery is available in the desktop app.");
  return invoke("scan_installed", { libraryFolders, sources });
}
export async function chooseLibraryFolder(): Promise<string | null> {
  return desktop ? invoke("choose_library_folder") : null;
}
export async function chooseExecutable(): Promise<string | null> {
  return desktop ? invoke("choose_executable") : null;
}
export async function launchGame(
  gameId: string,
  copyId: string,
  saveSlot?: number,
  playWith?: PlayWith,
): Promise<LaunchResult> {
  if (!desktop) throw new Error("Open the desktop app to launch your games.");
  return invoke("launch_game", { gameId, copyId, saveSlot, playWith });
}
export interface SaveState {
  slot: number;
  modifiedMs: number;
  thumbnail?: string | null;
}
/** A one-off emulator choice for a launch. */
export interface PlayWith {
  profileId: string;
  core?: string;
}
export async function emulationStatus(
  gameId: string,
  copyId: string,
): Promise<{ saves: SaveState[]; warnings: string[]; screenshots: string[] }> {
  return invoke("emulation_status", { gameId, copyId });
}
export async function steamMetadata(appId: number): Promise<StoreMetadata> {
  if (!desktop)
    throw new Error("Metadata lookup is available in the desktop app.");
  return invoke("steam_metadata", { appId });
}
export async function searchMetadata(
  query: string,
): Promise<{ appId: number; title: string }[]> {
  if (!desktop)
    throw new Error("Game catalog search is available in the desktop app.");
  return invoke("search_metadata", { query });
}
export async function steamArtwork(
  appIds: number[],
): Promise<{ appId: number; cover: string; hero: string }[]> {
  return desktop ? invoke("steam_artwork", { appIds }) : [];
}
export async function manualGame(
  title: string,
  executable: string,
  steamId?: number,
): Promise<Game> {
  if (desktop) return invoke("add_manual", { title, executable, steamId });
  throw new Error("Add installed games from the desktop app.");
}
// Persist native paths, never WebView-specific asset URLs. Writes are small
// ordered deltas, so a large import does not serialize the whole index repeatedly.
const nativeCoverPaths = new Map<string, string>();
let catalogInitialized = false;
let suppressCatalogWrites = false;
const catalogChanges = new Map<string, ArtworkCatalogRecord>();
let catalogWriteTimer: ReturnType<typeof setTimeout> | undefined;
let catalogWrites = Promise.resolve();
function coverPath(path: string) {
  const display = convertFileSrc(path);
  nativeCoverPaths.set(display, path);
  return display;
}
function persistCover(record: ArtworkCatalogRecord) {
  if (!catalogInitialized || suppressCatalogWrites) return;
  const path = record.path ? nativeCoverPaths.get(record.path) : undefined;
  if (record.path && !path) return;
  catalogChanges.set(record.url, { ...record, path });
  if (!catalogWriteTimer)
    catalogWriteTimer = setTimeout(flushCoverChanges, 500);
}
function flushCoverChanges() {
  clearTimeout(catalogWriteTimer);
  catalogWriteTimer = undefined;
  const entries = [...catalogChanges.values()];
  catalogChanges.clear();
  if (!entries.length) return;
  catalogWrites = catalogWrites
    .catch(() => {})
    .then(() => invoke<void>("save_cover_catalog", { entries }));
  // Optional index failures never prevent browsing the already cached artwork.
  void catalogWrites.catch(() => {});
}

const artworkLoader: ArtworkLoader = new ArtworkLoader({
  resolve: async (url, thumbnail) => {
    const prepared = thumbnail === 256 && artworkCatalog.peek(url);
    if (prepared) return prepared;
    if (!desktop) return url;
    const source = artworkCatalog.source(url);
    const path = coverPath(
      await invoke<string>("cached_artwork", {
        url: source,
        thumbnail: thumbnail || null,
      }),
    );
    // Browsing and background work populate the same persistent thumbnail index.
    if (thumbnail === 256) artworkCatalog.remember(url, path, source);
    return path;
  },
  decode: decodeArtwork,
});
if (typeof window !== "undefined")
  window.addEventListener("online", () => artworkLoader.reconnect());
export const artworkCatalogState = writable({
  total: 0,
  prepared: 0,
  working: false,
  retrying: 0,
  pending: 0,
  nextRetryAt: undefined as number | undefined,
});
const artworkCatalog: ArtworkCatalog = new ArtworkCatalog({
  lookup: async (urls) =>
    (await invoke<[string, string][]>("artwork_catalog", { urls })).map(
      ([url, path]): [string, string] => [url, coverPath(path)],
    ),
  prepare: async (url) =>
    coverPath(await invoke<string>("cached_artwork", { url, thumbnail: 256 })),
  foregroundBusy: () => artworkLoader.busy,
  changed: () => {
    const stats = artworkCatalog.stats();
    artworkCatalogState.set(stats);
    if (!stats.working && stats.pending === 0) flushCoverChanges();
  },
  persist: persistCover,
});
export const setLibraryArtwork = (games: Game[]) => {
  if (!desktop) return;
  const targets = libraryCoverTargets(games);
  // Empty views occur during startup, sample mode, shutdown and banishment.
  // Clearing in-memory consumers must not delete the persisted browsing index.
  suppressCatalogWrites = targets.size === 0;
  artworkCatalog.reconcile([...targets.keys()], targets);
  suppressCatalogWrites = false;
};
export async function readPreparedCoverCatalog(): Promise<ArtworkCatalogRecord[]> {
  try {
    await catalogWrites.catch(() => {});
    return (await invoke<ArtworkCatalogRecord[]>("load_cover_catalog")) ?? [];
  } catch {
    // Older or damaged indexes fall back to local-file discovery.
    return [];
  }
}
// Warm only the initial viewport, and only from already cached local files.
// A bounded deadline keeps damaged files or slow disks from delaying the library.
export async function prepareLibraryStart(
  games: Game[],
  visible: Game[],
  savedCatalog: Promise<ArtworkCatalogRecord[]>,
  isCurrent: () => boolean,
) {
  setLibraryArtwork(games);
  const urls = [
    ...new Set(
      visible.map((g) => g.cover).filter((url): url is string => !!url),
    ),
  ].slice(0, 48);
  let timeout: ReturnType<typeof setTimeout> | undefined;
  const warm = (async () => {
    const records = await savedCatalog;
    if (!isCurrent()) return;
    try {
      artworkCatalog.restore(
        records.map((record) => ({
          ...record,
          path: record.path ? coverPath(record.path) : undefined,
        })),
      );
    } catch {
      // An invalid saved index should never block covers already on disk.
    }
    catalogInitialized = true;
    await artworkCatalog.prime(urls);
    if (!isCurrent()) return;
    const requests = urls
      .filter((url) => artworkCatalog.peek(url))
      .map((url) => acquireArtwork(url, 256, 0));
    try {
      await Promise.allSettled(requests.map((r) => r.promise));
    } finally {
      requests.forEach((r) => r.release());
    }
  })();
  try {
    await Promise.race([
      warm,
      new Promise<void>((resolve) => {
        timeout = setTimeout(resolve, 250);
      }),
    ]);
  } finally {
    clearTimeout(timeout);
    void warm.finally(() => {
      if (isCurrent()) return artworkCatalog.hydrate();
    }).catch(() => {});
  }
}
export const invalidatePreparedArtwork = (url: string) =>
  artworkCatalog.invalidate(url);
if (desktop)
  setInterval(() => {
    if (catalogInitialized) void artworkCatalog.maintain();
  }, 250);
export const peekArtwork = (url: string, thumbnail = 0) =>
  artworkLoader.peek(url, thumbnail) ??
  (thumbnail > 0 ? artworkCatalog.peek(url) : undefined);
export const acquireArtwork = (url: string, thumbnail = 0, priority = 0) =>
  artworkLoader.acquire({ url, thumbnail, priority });
export const retryArtwork = (url: string, thumbnail = 0) =>
  artworkLoader.retry(url, thumbnail);
export const setArtworkWindow = (owner: unknown, requests: ArtworkRequest[]) =>
  artworkLoader.setWindow(owner, requests);
export const clearArtworkWindow = (owner: unknown) =>
  artworkLoader.clearWindow(owner);
export const artworkStats = () => artworkLoader.stats();
export const failedArtwork = () => artworkCatalog.failed();

/** Progress of the store lists being fetched, for the page's loading bar. */
export async function listenStoreProgress(
  update: (progress: { done: number; total: number; active: boolean }) => void,
) {
  if (!desktop) return () => {};
  return listen<{ done: number; total: number; active: boolean }>(
    "store-progress",
    (event) => update(event.payload),
  );
}

export async function listenArtworkDownloads(update: (delta: number) => void) {
  if (!desktop) return () => {};
  return listen<number>("artwork-download", (event) => {
    if (event.payload === 1 || event.payload === -1) update(event.payload);
  });
}

const banishedKey = "sloplauncher.banished.v1";
export async function listBanished(): Promise<BanishedGame[]> {
  return desktop
    ? invoke("list_banished")
    : JSON.parse(localStorage.getItem(banishedKey) ?? "[]");
}
export async function banishGames(ids: string[]): Promise<BanishResult> {
  if (desktop) return invoke("banish_games", { ids });
  const library = await loadLibrary(),
    targets = expandBlacklistTargets(library.games, ids);
  const banished = [
    ...(await listBanished()),
    ...library.games
      .filter((g) => targets.has(g.id))
      .map((g) => ({
        id: g.id,
        title: g.title,
        banishedAt: Date.now(),
        keys: blacklistKeys(g),
        game: recoveryGame(g),
        artworkHashes: [],
      })),
  ];
  library.games = library.games.filter((g) => !targets.has(g.id));
  library.settings.collections = library.settings.collections?.map((c) => ({
    ...c,
    gameIds: c.gameIds.filter((id) => !targets.has(id)),
  }));
  localStorage.setItem(banishedKey, JSON.stringify(banished));
  localStorage.setItem(storageKey, JSON.stringify(library));
  return { library, banished };
}
export async function unbanishGames(ids: string[]): Promise<BanishResult> {
  if (desktop) return invoke("unbanish_games", { ids });
  const all = await listBanished(),
    library = await loadLibrary();
  const targets = expandBlacklistTargets(
    all.map((b) => ({
      ...b.game,
      metadataId:
        Number(b.keys.find((k) => k.startsWith("match:steam:"))?.slice(12)) ||
        undefined,
    })),
    ids,
  );
  const restored = all.filter((b) => targets.has(b.id)),
    banished = all.filter((b) => !targets.has(b.id));
  library.games.push(...restored.map((b) => b.game));
  localStorage.setItem(banishedKey, JSON.stringify(banished));
  localStorage.setItem(storageKey, JSON.stringify(library));
  return { library, banished };
}
export function forgetArtworkMemory() {
  artworkLoader.clear();
  suppressCatalogWrites = true;
  artworkCatalog.reconcile([]);
  suppressCatalogWrites = false;
}

export async function syncSteamHistory(force = false): Promise<HistorySync> {
  return invoke("sync_steam_history", { force });
}

export async function scanDownloads(
  libraryFolders: LibraryFolders = {},
): Promise<import("./downloads").ObservedDownload[]> {
  if (!desktop) return [];
  return invoke("scan_downloads", { libraryFolders });
}
export async function steamDownloadAction(
  appId: string,
  action: "start" | "show",
): Promise<void> {
  if (!desktop) throw new Error("Open the desktop app to manage downloads.");
  return invoke("steam_download_action", { appId, action });
}
