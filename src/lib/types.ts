import type { ThemeId } from "./themes";
import type { EmulatedCopy, EmulatorProfile } from "./emulation";
export const sources = [
  "steam",
  "epic",
  "amazon",
  "gog",
  "itch",
  "emulated",
  "manual",
] as const;
export type Source = (typeof sources)[number];
export const sourceNames: Record<Source, string> = {
  steam: "Steam",
  epic: "Epic Games",
  amazon: "Amazon Games",
  gog: "GOG",
  itch: "itch.io",
  emulated: "Emulated",
  manual: "Manually added",
};
export interface Copy {
  id: string;
  source: Source;
  sourceId: string;
  installed: boolean;
  installSizeBytes?: number;
  executable?: string;
  installPath?: string;
  launchUrl?: string;
  available?: boolean;
  ownership?: { accountId: string; verifiedAt: number };
  storePage?: StorePage;
  emulation?: EmulatedCopy;
  /** Extra command line for a manually added program. */
  arguments?: string;
}
export interface StorePage {
  source: Source;
  sourceId: string;
  url: string;
}
export interface Game {
  /** Show the ROM file name in place of the title. */
  preferFileName?: boolean;
  metadataScan?: { identity: string; attempted: ProviderId[] };
  /** Derived from current duplicate copies; not persisted as personal metadata. */
  reviewSummary?: import("./ratings").RatingRow[];
  id: string;
  title: string;
  titleOverride?: boolean;
  /** Fields typed in by hand, which automatic lookups leave alone. */
  editedFields?: string[];
  storeMetadata?: StoreCatalogRecord[];
  /** Presentation only: ordered alternatives if a remote image fails. */
  artworkFallbacks?: Partial<Record<"cover" | "hero", string[]>>;
  copies: Copy[];
  cover?: string;
  hero?: string;
  description?: string;
  developer?: string;
  publisher?: string;
  genres: string[];
  tags?: string[];
  year?: number;
  releasedAt?: number;
  screenshots: string[];
  favorite: boolean;
  hidden?: boolean;
  favoriteUpdatedAt?: number;
  hiddenUpdatedAt?: number;
  status: "unplayed" | "playing" | "completed" | "on-hold";
  notes: string;
  /** The person's own 1-5 rating. */
  userRating?: number;
  addedAt: number;
  /** Legacy local play activity. Steam snapshots never overwrite this field. */
  lastPlayed?: number;
  steamActivity?: import("./play-activity").SteamActivity[];
  launcherActivity?: import("./play-activity").LauncherActivity;
  /** Sessions timed on this PC; written only by the desktop app. */
  trackedPlay?: import("./play-time").TrackedPlay;
  sourcePlay?: import("./play-time").PlayRecord[];
  /** Duplicate-aware presentation only; native persistence retains raw histories. */
  activitySummary?: import("./play-activity").ActivitySummary;
  preferredCopy?: string;
  metadataId?: number;
  metadataLocked?: boolean;
  artwork?: Partial<Record<"cover" | "hero", ArtworkChoice>>;
  providerIds?: {
    igdb?: number;
    steamgriddb?: number;
    hltb?: number;
    pcgwTitle?: string;
    metacriticSlug?: string;
    opencriticPath?: string;
    gogReviews?: number;
    nexus?: string;
    screenscraper?: number;
    screenScraperSystem?: number;
  };
  enrichment?: Partial<Record<ProviderId, EnrichmentRecord>>;
}
export interface StoreCatalogRecord {
  coverKind?: "portrait";
  source: Source;
  sourceId: string;
  title: string;
  rawTitle?: string;
  cover?: string;
  hero?: string;
  checkedAt: number;
}
export interface ArtworkAsset {
  url: string;
  author?: string;
  page?: string;
}
export interface ArtworkChoice extends ArtworkAsset {
  source: "steamgriddb" | "igdb" | "screenscraper" | "libretro" | "launchbox" | "store" | "file";
  identity: string;
  selectedAt: number;
}
export const providerIds = [
  "retroachievements",
  "achievements",
  "news",
  "steam",
  "pcgw",
  "hltb",
  "igdb",
  "steamgriddb",
  "nexus",
  "stores",
  "screenscraper",
  "libretro",
  "launchbox",
  "wikipedia",
  "reviews-steam",
  "reviews-gog",
  "reviews-metacritic",
  "reviews-opencritic",
  "reviews-itch",
] as const;
export type ProviderId = (typeof providerIds)[number];
export interface ReviewRating {
  source: "steam" | "gog" | "metacritic" | "opencritic" | "itch";
  kind: "users" | "critics";
  value: number;
  scale: number;
  count: number;
  url: string;
  platform?: string;
}
export interface ProviderData {
  news?: { id: string; title: string; url: string; date: number; summary: string }[];
  rating?: ReviewRating;
  reviewLinks?: { metacritic?: string; opencritic?: string };
  achievements?: AchievementData;
  releasedAt?: number;
  covers?: ArtworkAsset[];
  heroes?: ArtworkAsset[];
  storePages?: StorePage[];
  id?: number;
  url?: string;
  title?: string;
  hltbId?: number;
  nexusDomains?: string[];
  nexusDomain?: string;
  modCount?: number;
  cover?: string;
  hero?: string;
  summary?: string;
  developer?: string;
  publisher?: string;
  year?: number;
  genres?: string[];
  tags?: string[];
  screenshots?: string[];
  mainHours?: number;
  extraHours?: number;
  completionistHours?: number;
  sampleCount?: number;
  author?: string;
  artworkPage?: string;
}
export interface AchievementData {
  source: "steam" | "retroachievements";
  title?: string;
  consoleName?: string;
  appId: number;
  accountId: string;
  progressAvailable: boolean;
  items: {
    id: string;
    name: string;
    description: string;
    hidden: boolean;
    unlocked?: boolean;
    unlockedAt?: number;
    hardcoreUnlocked?: boolean;
    hardcoreUnlockedAt?: number;
    points?: number;
  }[];
}
export interface ProviderResult {
  status: "ready" | "not-found" | "needs-match" | "unavailable" | "needs-key";
  checkedAt: number;
  nextCheckAt: number;
  message?: string;
  data?: ProviderData;
}
export interface EnrichmentRecord extends ProviderResult {
  fingerprint: string;
  dataCheckedAt?: number;
}
export interface ProviderStatus {
  retroAchievementsConfigured?: boolean;
  retroAchievementsUsername?: string;
  screenScraperConfigured?: boolean;
  launchboxInstalled?: boolean;
  revision: number;
  steamGridDbConfigured: boolean;
  igdbConfigured: boolean;
  igdbClientId?: string;
  warning?: string;
}
export interface ProviderConfigInput {
  retroAchievements?: { username?: string; apiKey?: string };
  clearRetroAchievements?: boolean;
  screenScraper?: {
    developerId?: string;
    developerPassword?: string;
    username?: string;
    password?: string;
  };
  clearScreenScraper?: boolean;
  steamGridDbKey?: string;
  igdbClientId?: string;
  igdbClientSecret?: string;
  clearSteamGridDb?: boolean;
  clearIgdb?: boolean;
}
export interface VersionPreference {
  gameId: string;
  copyId: string;
  selectedAt: number;
}
export interface InterfaceExtras {
  minimizeOnLaunch?: boolean;
  tray?: boolean;
  controller?: boolean;
  seenVersion?: string;
  /** Shader look per system; unset leaves RetroArch alone. */
  systemLooks?: Record<string, string>;
  /** Show every ROM file as its own tile. */
  separateRomVersions?: boolean;
  /** The Store leaves out games already in the library unless this is on. */
  storeShowOwned?: boolean;
  /** Fade the box art of games that are not installed; on unless turned off. */
  dimUninstalled?: boolean;
  /** Webview zoom outside big picture; 1 when unset. */
  textScale?: number;
  /** Which games the Home, Library, Recently played, Favorites and collection views show. */
  platformView?: "both" | "pc" | "emulated";
  startPage?: "home" | "library" | "last";
  lastView?: { page: "home" | "library"; filter: string };
  accent?: string;
  /** Game ids lined up to play next. */
  queue?: string[];
  bigPictureMusic?: boolean;
  /** Menu sound level, 1 (low) to 3 (high). */
  bigPictureVolume?: number;
  /** The app's own motion switch; on unless turned off. */
  animations?: boolean;
  bigPicture?: BigPicturePrefs;
}
export interface BigPicturePrefs {
  scale?: number;
  cards?: "small" | "medium" | "large";
  backdrop?: "off" | "normal" | "vivid";
  clock?: "auto" | "24" | "off";
  buttons?: "xbox" | "playstation" | "keyboard";
  hints?: boolean;
  sounds?: boolean;
  opening?: boolean;
  hiddenRows?: string[];
  /** The id of a top tab; falls back to the first tab if it is gone. */
  start?: string;
  onLaunch?: boolean;
  /** The top tabs, in order; unset means the defaults. */
  tabs?: { id: string; label?: string }[];
  shape?: "poster" | "square" | "wide";
  titles?: "focus" | "always";
}
export interface Settings {
  extras?: InterfaceExtras;
  sidebarWidth?: number;
  homeRowOrder?: string[];
  hideDuplicateGames?: boolean;
  preferredSource?: Source;
  versionPreferences?: Record<string, VersionPreference>;
  librarySort?: string;
  libraryGrouping?: GroupMode;
  smartGroups?: SmartGroup[];
  collections?: GameCollection[];
  comfortableLibrary?: boolean;
  coverSize: number;
  theme: ThemeId;
  startInstalled: boolean;
  showHiddenGames?: boolean;
  autoFillGaps?: boolean;
  librarySyncHours?: number;
  steamId: string;
  libraryFolders?: LibraryFolders;
  emulators?: EmulatorProfile[];
  romFolders?: import("./rom-folders").RomFolder[];
}
export type GroupMode =
  | "none"
  | "tags"
  | "size"
  | "release"
  | "played"
  | "added"
  | "hltb"
  | "rating"
  | "status"
  | "smart";
export type RuleField =
  "tags" | "size" | "release" | "played" | "added" | "hltb" | "rating";
export interface SmartCondition {
  id: string;
  field: RuleField;
  op: string;
  value?: string;
  upper?: string;
}
export interface SmartGroup {
  id: string;
  name: string;
  /** The top tabs, in order; unset means the defaults. */
  tabs?: { id: string; label?: string }[];
  shape?: "poster" | "square" | "wide";
  titles?: "focus" | "always";
  match: "all" | "any";
  conditions: SmartCondition[];
}
export interface LibraryGroup {
  id: string;
  name: string;
  games: Game[];
}
/** A library search and its filters, saved as a live collection. */
export interface SavedFilter {
  query?: string;
  tag?: string;
  source?: string;
  status?: string;
  rating?: number;
  installed?: boolean;
  platform?: "pc" | "emulated";
}
export interface CollectionRule {
  mode: Exclude<GroupMode, "none"> | "filter";
  groupId: string;
  groups: SmartGroup[];
  filter?: SavedFilter;
}
export interface GameCollection {
  rule?: CollectionRule;
  id: string;
  name: string;
  gameIds: string[];
}
export type LibraryFolders = Partial<Record<AccountSource, string[]>>;
export interface Library {
  games: Game[];
  settings: Settings;
}
export interface ScanReport {
  games: Game[];
  messages: string[];
}
export type AccountSource = Exclude<Source, "manual" | "emulated">;
export interface AccountStatus {
  source: AccountSource;
  connected: boolean;
  displayName?: string;
  accountId?: string;
  revision: number;
  lastSync?: number;
  nextRetryAt?: number;
  ownedCount?: number;
  reconnectRequired: boolean;
  error?: string;
}
export interface LoginTicket {
  id: string;
  expiresAt: number;
}
export interface AccountSync extends ScanReport {
  source: AccountSource;
  revision: number;
  account: AccountStatus;
}
export interface StoreMetadata {
  title: string;
  description: string;
  developer: string;
  publisher: string;
  genres: string[];
  year?: number;
  releasedAt?: number;
  cover: string;
  hero: string;
  screenshots: string[];
}
export const defaultSettings: Settings = {
  coverSize: 210,
  theme: "dark",
  startInstalled: false,
  showHiddenGames: false,
  autoFillGaps: true,
  librarySyncHours: 6,
  steamId: "",
  libraryFolders: {},
};
export interface ArtworkSearch {
  results: (ArtworkAsset & { source: ArtworkChoice["source"]; title: string })[];
  errors: string[];
}
