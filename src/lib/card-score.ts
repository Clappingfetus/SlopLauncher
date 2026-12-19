// The one score a cover's caption shows, and the loot-style tier that colours it.
import { get, writable } from "svelte/store";
import { catalogScores, usesCatalogScores, type Score } from "./catalog-scores";
import { consensusScore } from "./ratings";
import type { Game } from "./types";

/** Credential revision the cached IGDB and ScreenScraper answers were made under. */
export const scoreRevision = writable(0);

const grades: Record<string, number> = { A: 9.5, B: 8, C: 6.5, D: 5, F: 2 };

/** "8/10", "85%", "4.2/5" or "B+" out of ten. */
export function outOfTen(value: string): number | undefined {
  const text = value.trim().replace("\u2212", "-");
  const grade = /^([ABCDF])([+-])?$/.exec(text);
  if (grade)
    return Math.min(10, grades[grade[1]] + (grade[2] === "+" ? 0.4 : grade[2] ? -0.4 : 0));
  const match = /^(\d+(?:\.\d+)?)\s*(?:\/\s*(\d+(?:\.\d+)?)|(%))$/.exec(text);
  if (!match) return undefined;
  const scale = match[3] ? 100 : Number(match[2]);
  const score = (Number(match[1]) / scale) * 10;
  return scale > 0 && score <= 10 ? score : undefined;
}

export function averageScore(scores: Score[]): number | undefined {
  const values = scores.flatMap((s) => outOfTen(s.value) ?? []);
  return values.length ? values.reduce((a, b) => a + b, 0) / values.length : undefined;
}

// Set by the app, so a tile can use the scores of the same game's other releases.
let releasesOf: (game: Game) => Game[] = () => [];
export function setScoreReleases(lookup: typeof releasesOf) {
  releasesOf = lookup;
}

/**
 * The one rating used by pills, sorting, grouping, smart collections and the game
 * page. Older console games never borrow PC ratings; a PC game without store or
 * critic ratings falls back to the other published scores.
 */
export function gameScore(game: Game, revision = get(scoreRevision)): number | undefined {
  const catalog = () => averageScore(catalogScores(game, releasesOf(game), revision));
  return usesCatalogScores(game) ? catalog() : (consensusScore(game) ?? catalog());
}

export type ScoreTier = "none" | "red" | "yellow" | "blue" | "green" | "silver" | "gold";

export function scoreTier(score: number | undefined): ScoreTier {
  if (score === undefined) return "none";
  const shown = Math.round(score * 10) / 10;
  if (shown >= 9) return "gold";
  if (shown >= 8) return "silver";
  if (shown >= 7) return "green";
  if (shown >= 6) return "blue";
  if (shown >= 5) return "yellow";
  return "red";
}

export function scoreLabel(score: number | undefined): string {
  return score === undefined ? "--" : `${Math.round(score * 10) / 10}`;
}
