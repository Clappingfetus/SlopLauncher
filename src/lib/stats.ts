import type { Game } from "./types";
import { playMinutesAcross } from "./play-time";
import { mainExtraHours } from "./game-facts";
import { matchesProgress } from "./saved-filter";

export interface PlayDay {
  gameId: string;
  day: string;
  seconds: number;
}

/** Totals for the stats page. `members` returns every version of a game, so
 * duplicates count once and their time adds up. Hidden games count when they
 * have play time; unplayed ones only when hidden games are shown. */
export function libraryStats(
  games: Game[],
  members: (id: string) => Game[],
  log: PlayDay[],
  now = new Date(),
  showHidden = false,
) {
  const owner = new Map<string, Game>();
  const rows = games.flatMap((game) => {
    if (owner.has(game.id)) return [];
    const all = members(game.id);
    const versions = all.length ? all : [game];
    for (const v of [game, ...versions]) owner.set(v.id, game);
    const minutes = playMinutesAcross(versions) ?? 0;
    const shown = showHidden || minutes > 0 || versions.some((v) => !v.hidden);
    return shown ? [{ game, minutes }] : [];
  });
  const played = rows.filter((r) => r.minutes > 0).sort((a, b) => b.minutes - a.minutes || a.game.title.localeCompare(b.game.title));
  const backlog = rows.filter((r) => r.game.status === "unplayed" && r.minutes === 0);

  const months = Array.from({ length: 12 }, (_, i) => {
    const date = new Date(now.getFullYear(), now.getMonth() - 11 + i, 1);
    return { key: `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`, date, hours: 0 };
  });
  const byMonth = new Map(months.map((m) => [m.key, m]));
  const year = String(now.getFullYear());
  const yearly = new Map<Game, number>();
  const days = new Set<string>();
  for (const entry of log) {
    const month = byMonth.get(entry.day.slice(0, 7));
    if (month) month.hours += entry.seconds / 3600;
    const game = owner.get(entry.gameId);
    if (!game || !entry.day.startsWith(year)) continue;
    days.add(entry.day);
    yearly.set(game, (yearly.get(game) ?? 0) + entry.seconds / 60);
  }
  const tally = (values: string[]) => {
    const counts = new Map<string, number>();
    for (const value of values) counts.set(value, (counts.get(value) ?? 0) + 1);
    return [...counts].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([name, count]) => ({ name, count }));
  };
  return {
    total: rows.length,
    // A played game with no status set is not "Not started".
    statuses: (["completed", "playing", "on-hold", "played", "unplayed"] as const).map((status) => ({
      status,
      count: rows.filter((r) => matchesProgress(r.game.status, r.minutes, status)).length,
    })),
    sources: tally(rows.flatMap((r) => [...new Set((members(r.game.id).length ? members(r.game.id) : [r.game]).flatMap((g) => g.copies.map((c) => c.source)))])),
    genres: tally(rows.flatMap((r) => r.game.genres)).slice(0, 6),
    ratings: [10, 9, 8, 7, 6, 5, 4, 3, 2, 1].map((stars) => ({ stars, count: rows.filter((r) => r.game.userRating === stars).length })),
    totalMinutes: played.reduce((sum, r) => sum + r.minutes, 0),
    playedCount: played.length,
    completed: rows.filter((r) => r.game.status === "completed").length,
    mostPlayed: played.slice(0, 10),
    backlog: backlog.length,
    backlogHours: backlog.reduce((sum, r) => sum + (mainExtraHours(r.game) ?? 0), 0),
    backlogTimed: backlog.filter((r) => mainExtraHours(r.game) !== undefined).length,
    months,
    year: {
      label: year,
      minutes: [...yearly.values()].reduce((a, b) => a + b, 0),
      days: days.size,
      games: yearly.size,
      added: rows.filter((r) => new Date(r.game.addedAt).getFullYear() === now.getFullYear()).length,
      top: [...yearly].sort((a, b) => b[1] - a[1]).slice(0, 5).map(([game, minutes]) => ({ game, minutes })),
    },
  };
}
