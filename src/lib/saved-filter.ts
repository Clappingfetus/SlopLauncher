import type { Game, SavedFilter } from "./types";
import { matchGames } from "./library";
import { onPlatform } from "./platform-view";
import { playMinutes } from "./play-time";

/** "Not started" and "Played" both mean no status was set; play time tells them apart. */
export function matchesProgress(
  status: Game["status"],
  minutes: number | undefined,
  wanted: string,
) {
  if (wanted === "unplayed") return status === "unplayed" && !minutes;
  if (wanted === "played") return status === "unplayed" && !!minutes;
  return status === wanted;
}
export function matchesRating(rating: number | undefined, wanted: number) {
  return !wanted || (wanted < 0 ? !rating : (rating ?? 0) >= wanted);
}
/** The games a saved library filter selects right now, hidden games excluded. */
export function filterMembers(games: Game[], filter: SavedFilter) {
  return matchGames(
    games,
    "all",
    filter.query ?? "",
    !!filter.installed,
    filter.tag ?? "",
    [],
    false,
    filter.source ?? "",
  )
    .filter(
      (game) =>
        (!filter.status ||
          matchesProgress(game.status, playMinutes(game), filter.status)) &&
        matchesRating(game.userRating, filter.rating ?? 0) &&
        (!filter.platform || onPlatform(game, filter.platform)),
    )
    .map((game) => game.id);
}
export function validateFilter(filter: SavedFilter): SavedFilter {
  const clean: SavedFilter = {};
  for (const key of ["query", "tag", "source", "status"] as const) {
    const value = filter[key]?.trim();
    if (value) clean[key] = value.slice(0, 200);
  }
  if (filter.rating) clean.rating = filter.rating;
  if (filter.installed) clean.installed = true;
  if (filter.platform) clean.platform = filter.platform;
  if (!Object.keys(clean).length) throw Error("Pick a filter or search first.");
  return clean;
}
