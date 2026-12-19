// What the metadata services are being asked, as it happens. Kept in memory for
// this run only; titles and result messages, never keys or request URLs.
import { writable } from "svelte/store";
import { consoleName } from "./emulation";
import type { Game, ProviderData, ProviderId, ProviderResult } from "./types";

export const scrapeServiceNames: Record<ProviderId, string> = {
  retroachievements: "RetroAchievements",
  achievements: "Steam achievements",
  news: "Steam news",
  steam: "Steam",
  pcgw: "PCGamingWiki",
  hltb: "HowLongToBeat",
  igdb: "IGDB",
  steamgriddb: "SteamGridDB",
  nexus: "Nexus Mods",
  stores: "Store pages",
  screenscraper: "ScreenScraper",
  libretro: "libretro thumbnails",
  launchbox: "LaunchBox",
  wikipedia: "Wikipedia",
  "reviews-steam": "Steam reviews",
  "reviews-gog": "GOG reviews",
  "reviews-metacritic": "Metacritic",
  "reviews-opencritic": "OpenCritic",
  "reviews-itch": "itch.io reviews",
};

export interface ScrapeEntry {
  id: number;
  at: number;
  title: string;
  system?: string;
  emulated: boolean;
  provider: ProviderId;
  status: "searching" | ProviderResult["status"];
  detail: string;
  ms?: number;
}

export const scrapeLogLimit = 500;

/** The fields a service sent back, in plain words. */
export function describeData(data: ProviderData | undefined): string {
  if (!data) return "";
  const count = (n: number, one: string) => `${n} ${one}${n === 1 ? "" : "s"}`;
  const found: string[] = [];
  if (data.cover || data.covers?.length)
    found.push(data.covers?.length ? count(data.covers.length, "cover") : "cover");
  if (data.hero || data.heroes?.length) found.push("background art");
  if (data.screenshots?.length) found.push(count(data.screenshots.length, "screenshot"));
  if (data.summary) found.push("description");
  if (data.developer) found.push("developer");
  if (data.publisher) found.push("publisher");
  if (data.releasedAt || data.year)
    found.push(`release ${data.year ?? new Date(data.releasedAt!).getUTCFullYear()}`);
  if (data.genres?.length) found.push("genres");
  if (data.tags?.length) found.push("tags");
  if (data.rating) found.push("rating");
  if (data.mainHours || data.extraHours || data.completionistHours)
    found.push("completion times");
  if (data.achievements?.items.length)
    found.push(count(data.achievements.items.length, "achievement"));
  if (data.news?.length) found.push(count(data.news.length, "news item"));
  if (data.storePages?.length) found.push(count(data.storePages.length, "store page"));
  if (data.modCount) found.push(count(data.modCount, "mod"));
  if (!found.length && data.url) found.push("page link");
  return found.join(", ");
}

export function createScrapeLog(now: () => number = Date.now) {
  const entries = writable<ScrapeEntry[]>([]);
  let next = 1;
  return {
    subscribe: entries.subscribe,
    clear: () => entries.set([]),
    /** Records a lookup and returns the call that records how it ended. */
    start(game: Game, provider: ProviderId) {
      const emulation = game.copies.find((c) => c.emulation)?.emulation;
      const entry: ScrapeEntry = {
        id: next++,
        at: now(),
        title: game.title,
        system: emulation ? consoleName(emulation.platform) : undefined,
        emulated: game.copies.some((c) => c.source === "emulated" || !!c.emulation),
        provider,
        status: "searching",
        detail: "",
      };
      entries.update((list) => [entry, ...list].slice(0, scrapeLogLimit));
      return (result: Pick<ProviderResult, "status" | "message" | "data">) => {
        const done: ScrapeEntry = {
          ...entry,
          status: result.status,
          detail: [describeData(result.data), result.message].filter(Boolean).join(" · "),
          ms: now() - entry.at,
        };
        entries.update((list) => list.map((e) => (e.id === entry.id ? done : e)));
      };
    },
  };
}

export const scrapeLog = createScrapeLog();
