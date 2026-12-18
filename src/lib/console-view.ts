import { consoleName } from "./emulation";
import type { Game } from "./types";

export type RomKind = "original" | "translation" | "hack";
export const romKindNames: Record<RomKind, string> = {
  original: "Original releases",
  translation: "Fan translations",
  hack: "ROM hacks",
};
const emulation = (game: Game) =>
  (
    game.copies.find((c) => c.id === game.preferredCopy && c.emulation) ??
    game.copies.find((c) => c.emulation)
  )?.emulation;
export const consoleOf = (game: Game) => emulation(game)?.platform;

/** Read from the usual file and folder naming, so later additions sort themselves. */
export function romKind(game: Game): RomKind | undefined {
  const path = emulation(game)?.gamePath;
  if (!path) return undefined;
  const name = path.split(/[\\/]/).pop()!;
  // A translation patch is named before a hack folder: "[T-En by ...]" or "[T+Eng]".
  if (/\[T[-+][A-Za-z]|\(translat/i.test(name) || /[\\/]\[?translations?\]?[\\/]/i.test(path))
    return "translation";
  if (
    /\[h[\d\]]|\((?:[^)]*\s)?(?:hack|modification)\b/i.test(name) ||
    /[\\/]\[?(?:rom ?)?hacks?\]?[\\/]/i.test(path)
  )
    return "hack";
  return "original";
}

/** The consoles present in the library, largest first. */
export function consoleCounts(games: Game[]) {
  const counts = new Map<string, number>();
  for (const game of games) {
    const id = consoleOf(game);
    if (id) counts.set(id, (counts.get(id) ?? 0) + 1);
  }
  return [...counts]
    .map(([id, count]) => ({ id, count, name: consoleName(id) }))
    .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
}

export function inConsoleView(game: Game, system: string, kind: RomKind | "") {
  return (!system || consoleOf(game) === system) && (!kind || romKind(game) === kind);
}

/**
 * The last games played in a view, newest first. Versions of one game count
 * once, as the file that was played last.
 */
export function recentlyPlayed(
  games: Game[],
  system: string,
  kind: RomKind | "",
  sameGame: (game: Game) => string,
  limit = 8,
) {
  const seen = new Set<string>();
  return games
    .filter((g) => g.launcherActivity && consoleOf(g) && inConsoleView(g, system, kind))
    .sort((a, b) => b.launcherActivity!.lastLaunchedAt - a.launcherActivity!.lastLaunchedAt)
    .filter((g) => {
      const key = sameGame(g);
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    })
    .slice(0, limit);
}
