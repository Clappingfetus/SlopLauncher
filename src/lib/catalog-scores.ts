import { consoleOf, romKind } from "./console-view";
import { currentResult } from "./enrichment-identity";
import { emulatedOnly } from "./names";
import type { Game } from "./types";

// From the Xbox 360's generation on, games often reached PC, so the PC store and
// critic ratings apply to them. Everything earlier uses IGDB's scores.
const modern = new Set(["xbox360", "ps3", "wii", "wiiu", "n3ds", "ps4", "switch"]);

export function usesCatalogScores(game: Game) {
  const system = consoleOf(game);
  return !!system && emulatedOnly(game) && !modern.has(system);
}

export interface Score {
  label: string;
  value: string;
  note?: string;
  url?: string;
}
interface Data {
  url?: string;
  score?: number;
  scoreCount?: number;
  reviews?: { source: string; score: string }[];
  scores?: { critics?: number; criticCount?: number; players?: number; playerCount?: number };
}
type Provider = "igdb" | "launchbox" | "screenscraper" | "wikipedia";
const read = (game: Game, provider: Provider, revision: number) =>
  currentResult(game, provider, provider === "wikipedia" ? 0 : revision)?.data as
    | Data
    | undefined;

/** A saved answer from before scores were collected, which is worth asking again. */
export function lacksScores(game: Game, revision: number) {
  const data = read(game, "igdb", revision);
  return !!data && !data.scores;
}

function fromProvider(provider: Provider, data: Data): Score[] {
  const url = data.url;
  if (provider === "wikipedia")
    return (data.reviews ?? []).map((r) => ({ label: r.source, value: r.score, url }));
  if (provider === "launchbox")
    return typeof data.score === "number" && data.score > 0
      ? [
          {
            label: "LaunchBox",
            value: `${Math.round(data.score * 10) / 10}/5`,
            note: data.scoreCount
              ? `${data.scoreCount.toLocaleString()} ratings`
              : "community",
            url,
          },
        ]
      : [];
  if (provider === "screenscraper")
    return typeof data.score === "number"
      ? [{ label: "ScreenScraper", value: `${data.score}/20`, note: "community", url }]
      : [];
  const s = data.scores;
  const rows: Score[] = [];
  const add = (label: string, value?: number, count?: number) => {
    if (typeof value === "number" && value >= 0 && value <= 100 && count)
      rows.push({
        label,
        value: `${Math.round(value)}/100`,
        note: `${count.toLocaleString()} ${count === 1 ? "rating" : "ratings"}`,
        url,
      });
  };
  add("IGDB critics", s?.critics, s?.criticCount);
  add("IGDB players", s?.players, s?.playerCount);
  return rows;
}

/**
 * Each source's scores for this file, else for another release of the same game.
 * A hack is a different game, so it never borrows the original's scores, nor
 * lends its own.
 */
export function catalogScores(game: Game, versions: Game[], revision: number): Score[] {
  const others = romKind(game) === "hack" ? [] : versions.filter((v) => romKind(v) !== "hack");
  return (["igdb", "launchbox", "screenscraper", "wikipedia"] as const).flatMap((provider) => {
    for (const candidate of [game, ...others]) {
      const data = read(candidate, provider, revision);
      const rows = data ? fromProvider(provider, data) : [];
      if (rows.length) return rows;
    }
    return [];
  });
}
