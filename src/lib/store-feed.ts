import { steamId } from "./enrichment-identity";
import { lastPlayedAt } from "./play-activity";
import type { Game, Source } from "./types";

export interface StoreGame {
  appId: number;
  title: string;
  released: string;
  price: string | null;
  image: string;
  cover: string | null;
  /** The store the game is from; Steam when not given. */
  source?: "steam" | "gog" | "epic";
  /** The game's page when it is not Steam's. */
  url?: string;
}
export interface StoreFeed {
  fetchedAt: number;
  trending: StoreGame[];
  released: StoreGame[];
  rated: StoreGame[];
  upcoming: StoreGame[];
  /** A saved copy that is due for a new one. */
  stale: boolean;
  warning?: string;
}

export const storefronts = [
  { id: "steam", name: "Steam", url: "https://store.steampowered.com/" },
  { id: "epic", name: "Epic Games", url: "https://store.epicgames.com/" },
  { id: "gog", name: "GOG", url: "https://www.gog.com/" },
  { id: "itch", name: "itch.io", url: "https://itch.io/games" },
  { id: "ggdeals", name: "gg.deals", url: "https://gg.deals/" },
] as const;

export const genres = [
  ["all", "All"],
  ["action", "Action"],
  ["adventure", "Adventure"],
  ["rpg", "RPG"],
  ["strategy", "Strategy"],
  ["simulation", "Simulation"],
  ["horror", "Horror"],
  ["indie", "Indie"],
  ["puzzle", "Puzzle"],
  ["racing", "Racing"],
  ["sports", "Sports"],
  ["shooter", "Shooter"],
  ["fps", "FPS"],
  ["fighting", "Fighting"],
  ["platformer", "Platformer"],
  ["roguelike", "Roguelike"],
  ["soulslike", "Souls-like"],
  ["metroidvania", "Metroidvania"],
  ["jrpg", "JRPG"],
  ["survival", "Survival"],
  ["openworld", "Open World"],
  ["stealth", "Stealth"],
  ["citybuilder", "City Builder"],
  ["management", "Management"],
  ["cards", "Card Game"],
  ["visualnovel", "Visual Novel"],
  ["cozy", "Cozy"],
  ["casual", "Casual"],
  ["coop", "Co-op"],
  ["vr", "VR"],
  ["hackslash", "Hack & Slash"],
  ["bulletheaven", "Bullet Heaven"],
  ["idler", "Idler"],
  ["actionrpg", "Action RPG"],
  ["datingsim", "Dating Sim"],
  ["towerdefense", "Tower Defense"],
  ["characteraction", "Character Action"],
  ["pointclick", "Point & Click"],
  ["survivalhorror", "Survival Horror"],
  ["arcade", "Arcade"],
] as const;
export type Genre = (typeof genres)[number][0];

const titleKey = (title: string) =>
  title
    .replace(/[™®©]/g, "")
    .normalize("NFKC")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]/gu, "");

// The lists are Steam's, so copies from other stores can only match by title.
export function ownedMatcher(games: Game[]) {
  const ids = new Set<number>();
  const titles = new Set<string>();
  for (const game of games) {
    titles.add(titleKey(game.title));
    for (const copy of game.copies)
      if (copy.source === "steam") ids.add(Number(copy.sourceId));
  }
  titles.delete("");
  return (game: StoreGame) =>
    ((game.source ?? "steam") === "steam" && ids.has(game.appId)) ||
    titles.has(titleKey(game.title));
}

/** One key per listing; the stores number their games separately. */
export const storeKey = (game: StoreGame) =>
  `${game.source ?? "steam"}:${game.appId}`;

/**
 * A game sold in more than one store is listed once, from the store the user
 * prefers, or else from wherever it ranked first.
 */
export function dedupeStores(games: StoreGame[], preferred?: Source) {
  const want = preferred ?? "steam";
  const place = new Map<string, number>();
  const kept: (StoreGame | null)[] = [];
  for (const game of games) {
    const key = titleKey(game.title);
    const at = key ? place.get(key) : undefined;
    if (at === undefined) {
      if (key) place.set(key, kept.length);
      kept.push(game);
    } else if (
      (game.source ?? "steam") === want &&
      (kept[at]?.source ?? "steam") !== want
    ) {
      kept[at] = game;
    }
  }
  return kept.filter((game): game is StoreGame => !!game);
}

const PLAYED = 15;

/** Steam IDs of the 15 games played most recently, once that many have been. */
export function recentlyPlayedIds(games: Game[]) {
  const seen = new Set<string>();
  const recent: Game[] = [];
  const played = games
    .filter((game) => (lastPlayedAt(game) ?? 0) > 0)
    .sort((a, b) => (lastPlayedAt(b) ?? 0) - (lastPlayedAt(a) ?? 0));
  for (const game of played) {
    // The same game from two stores is one game played.
    const key = titleKey(game.title) || game.id;
    if (seen.has(key)) continue;
    seen.add(key);
    recent.push(game);
    if (recent.length === PLAYED) break;
  }
  if (recent.length < PLAYED) return [];
  return [
    ...new Set(recent.map(steamId).filter((id): id is number => !!id)),
  ];
}

export const playerModes = [
  ["all", "Show All"],
  ["single", "Single-player"],
  ["multi", "Multi-player"],
  ["mmo", "MMO"],
] as const;
export const prices = [
  ["all", "Any price"],
  ["free", "Free"],
  ["paid", "Paid"],
] as const;
export interface StoreFilter {
  mode: (typeof playerModes)[number][0];
  price: (typeof prices)[number][0];
}

export const storePage = (game: StoreGame) =>
  game.url ?? `https://store.steampowered.com/app/${game.appId}/`;

/** "Dec 11, 2026" as a time; NaN for "Q1 2027", "Coming soon" and the like. */
export const exactDate = (released: string) =>
  /^[A-Z][a-z]{2} \d{1,2}, \d{4}$/.test(released)
    ? Date.parse(released)
    : NaN;

const DAY = 86_400_000;
const RECENT_DAYS = 180;

// Steam's lists keep its popularity order but include older games that are
// having a moment, and titles that have shipped since they were wishlisted.
export const recentlyReleased = (games: StoreGame[], now: number) =>
  games.filter((game) => {
    const age = now - exactDate(game.released);
    return age >= 0 && age <= RECENT_DAYS * DAY;
  });
export const stillUpcoming = (games: StoreGame[], now: number) =>
  games.filter((game) => !(exactDate(game.released) <= now - DAY));
