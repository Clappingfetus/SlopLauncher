import type { Game } from "./types";
import { recentSortAt } from "./play-activity";
import { shownTitle } from "./names";

/** Ranks titles for the quick launcher: prefix, word start, substring, then initials. */
export function quickMatches(games: Game[], query: string, limit = 8): Game[] {
  const q = query.trim().toLocaleLowerCase();
  const ranked: { game: Game; score: number; played: number }[] = [];
  for (const game of games) {
    const title = shownTitle(game).toLocaleLowerCase();
    const words = title.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
    const score = !q
      ? 0
      : title.startsWith(q)
        ? 0
        : words.some((word) => word.startsWith(q))
          ? 1
          : title.includes(q)
            ? 2
            : words.map((word) => word[0]).join("").startsWith(q)
              ? 3
              : -1;
    if (score < 0) continue;
    ranked.push({ game, score, played: recentSortAt(game) ?? 0 });
  }
  return ranked
    .sort((a, b) => a.score - b.score || b.played - a.played || shownTitle(a.game).localeCompare(shownTitle(b.game)))
    .slice(0, limit)
    .map(({ game }) => game);
}

/** A random installed game, with unstarted ones three times as likely. */
export function pickRandom(games: Game[], installed: (game: Game) => boolean, last?: string, random = Math.random) {
  let pool = games.filter((game) => installed(game) && game.status !== "completed");
  if (pool.length > 1) pool = pool.filter((game) => game.id !== last);
  const weight = (game: Game) => (game.status === "unplayed" ? 3 : 1);
  let roll = random() * pool.reduce((sum, game) => sum + weight(game), 0);
  return pool.find((game) => (roll -= weight(game)) < 0) ?? pool[pool.length - 1];
}

export interface Command {
  id: string;
  label: string;
  keywords?: string;
  run: () => void;
}
/** Commands appear once you type; every typed word must start a word in one. */
export function commandMatches(commands: Command[], query: string, limit = 5): Command[] {
  const typed = query.trim().toLocaleLowerCase().split(/\s+/).filter(Boolean);
  if (!typed.length) return [];
  return commands
    .filter((command) => {
      const words = `${command.label} ${command.keywords ?? ""}`.toLocaleLowerCase().split(/[^\p{L}\p{N}]+/u);
      return typed.every((part) => words.some((word) => word.startsWith(part)));
    })
    .slice(0, limit);
}
