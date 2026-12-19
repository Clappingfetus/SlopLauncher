import {
  recentSortAt,
  mergeSteamActivity,
  type ActivitySource,
} from "./play-activity";
import { gameScore } from "./card-score";
import type { AccountSource, Copy, Game, GameCollection, Source } from "./types";
import { isCollectionFilter, type CollectionFilter } from "./collections";
import { tagKey } from "./tags";
import { matchesSearch, searchIndex, searchWords } from "./search-index";
import { playMinutes } from "./play-time";
import { installedBytes, mainExtraHours, releaseSpan } from "./game-facts";
import { artworkIdentity } from "./artwork";
import { shownTitle } from "./names";
export const sortOptions = [
  ["title", "Title A–Z"],
  ["recent", "Recently played"],
  ["added", "Recently added"],
  ["mine-desc", "Your rating · highest first"],
  ["playtime-desc", "Time played · most first"],
  ["year", "Release date"],
  ["size-desc", "Installed size · largest first"],
  ["hltb-asc", "Main + Extras · shortest first"],
  ["hltb-desc", "Main + Extras · longest first"],
  ["rating-desc", "Consensus rating · highest first"],
  ["rating-asc", "Consensus rating · lowest first"],
] as const;
export type Filter =
  "all" | "recent" | "favorites" | "hidden" | Source | CollectionFilter;
function libraryViewSource(filter: Filter) {
  return isCollectionFilter(filter) || filter === "all" || filter === "hidden" ||
    filter === "recent" || filter === "favorites"
    ? ""
    : filter;
}
export function libraryCopyMatcher(filter: Filter, installed: boolean, source: string) {
  const copySource = source || libraryViewSource(filter);
  if (!copySource && !installed) return undefined;
  return (copy: Copy) =>
    (!copySource || copy.source === copySource) && (!installed || copy.installed);
}
export function matchGames(
  games: Game[],
  filter: Filter,
  query: string,
  installed: boolean,
  tag: string,
  collections: GameCollection[] = [],
  showHiddenGames = false,
  source = "",
  activitySource: ActivitySource = "all",
): Game[] {
  const collectionFilter = isCollectionFilter(filter);
  const members = collectionFilter
    ? new Set(collections.find((c) => c.id === filter.slice(11))?.gameIds ?? [])
    : null;
  const viewSource = libraryViewSource(filter);
  // An explicit source narrows the copies checked for installation. The
  // sidebar source still limits which games belong to the current view.
  const matchesCopy = libraryCopyMatcher(filter, installed, source);
  const words = searchWords(query);
  const selectedTag = tagKey(tag);
  return games.filter((g) => {
    if (filter === "hidden" ? !g.hidden : g.hidden && !showHiddenGames)
      return false;
    if (members && !members.has(g.id)) return false;
    if (filter === "recent" && !recentSortAt(g, activitySource)) return false;
    if (filter === "favorites" && !g.favorite) return false;
    if (viewSource && source && viewSource !== source && !g.copies.some((c) => c.source === viewSource))
      return false;
    if (matchesCopy && !g.copies.some(matchesCopy)) return false;
    if (selectedTag && !searchIndex(g).tags.has(selectedTag)) return false;
    return !words.length || matchesSearch(searchIndex(g).text, words);
  });
}
export function sortGames(
  games: Game[],
  sort: string,
  activitySource: ActivitySource = "all",
): Game[] {
  // Resolve ranks once, including the sort direction, so comparisons only read numbers.
  const rank = sort.startsWith("hltb-")
    ? mainExtraHours
    : sort.startsWith("rating-")
      ? (g: Game) => gameScore(g)
      : sort === "year"
        ? (g: Game) => releaseSpan(g)?.[0]
        : sort === "recent"
          ? (g: Game) => recentSortAt(g, activitySource)
          : sort === "size-desc"
            ? installedBytes
            : sort === "playtime-desc"
              ? playMinutes
              : sort === "mine-desc"
                ? (g: Game) => g.userRating
                : undefined;
  if (rank) {
    const direction =
      sort === "year" || sort === "recent" || sort.endsWith("-desc") ? -1 : 1;
    return games
      .map((game) => {
        const value = rank(game);
        return { game, key: value === undefined ? Infinity : direction * value };
      })
      .sort((a, b) =>
        a.key === b.key
          ? shownTitle(a.game).localeCompare(shownTitle(b.game))
          : a.key - b.key,
      )
      .map(({ game }) => game);
  }
  return [...games].sort(
    sort === "added"
      ? (a, b) => b.addedAt - a.addedAt
      : (a, b) => shownTitle(a).localeCompare(shownTitle(b)),
  );
}
export function filterGames(
  games: Game[],
  filter: Filter,
  query: string,
  installed: boolean,
  tag: string,
  sort: string,
  collections: GameCollection[] = [],
  showHiddenGames = false,
  source = "",
  activitySource: ActivitySource = "all",
): Game[] {
  return sortGames(
    matchGames(
      games,
      filter,
      query,
      installed,
      tag,
      collections,
      showHiddenGames,
      source,
      activitySource,
    ),
    sort,
    activitySource,
  );
}
export function mergeDiscovered(
  existing: Game[],
  incoming: Game[],
  { addNewGames = true, updateArtwork = true } = {},
): Game[] {
  if (!incoming.length) return existing;
  const result = existing.slice();
  const byCopy = new Map<string, number>();
  for (const [index, game] of existing.entries()) {
    for (const copy of game.copies) byCopy.set(copy.id, index);
  }
  const changedSlots = new Set<number>();
  for (const game of incoming) {
    // A scan may contain multiple copies, including copies already owned by
    // separate records. Update each owner without merging personal game data.
    const known = game.copies.find((c) => byCopy.has(c.id));
    if (!known) {
      if (!addNewGames || !game.copies.length) continue;
      const added = { ...game, copies: game.copies.map((c) => ({ ...c })) };
      for (const c of added.copies) byCopy.set(c.id, result.length);
      result.push(added);
      continue;
    }
    const fallback = byCopy.get(known.id)!;
    for (const copy of game.copies) {
      const index = byCopy.get(copy.id) ?? fallback;
      let found = result[index];
      const copyIndex = found.copies.findIndex((c) => c.id === copy.id);
      const old = found.copies[copyIndex];
      const updated = old
        ? {
            ...old,
            ...copy,
            executable: copy.executable ?? old.executable,
            launchUrl: copy.launchUrl ?? old.launchUrl,
            ownership: copy.ownership ?? old.ownership,
            installSizeBytes:
              copy.installSizeBytes ??
              (copy.installed && copy.installPath === old.installPath
                ? old.installSizeBytes
                : undefined),
            storePage:
              copy.storePage ??
              (copy.source === old.source && copy.sourceId === old.sourceId
                ? old.storePage
                : undefined),
          }
        : { ...copy };
      // The merged copy starts with every saved field. Compare only this copy
      // before cloning its game, and avoid serializing identical field values.
      const repeatedCopy =
        copyIndex >= 0 &&
        copyIndex < found.copies.length - 1 &&
        found.copies.some((candidate, i) => i > copyIndex && candidate.id === copy.id);
      const copyChanged =
        !old ||
        repeatedCopy ||
        (Object.keys(updated) as (keyof Copy)[]).some(
          (key) =>
            old[key] !== updated[key] &&
            JSON.stringify(old[key]) !== JSON.stringify(updated[key]),
        );
      const useArtwork = updateArtwork && !found.metadataLocked;
      const cover = (useArtwork && game.cover) || found.cover;
      const hero = (useArtwork && game.hero) || found.hero;
      if (copyChanged || cover !== found.cover || hero !== found.hero) {
        if (index < existing.length && !changedSlots.has(index)) {
          found = result[index] = { ...found, copies: [...found.copies] };
          changedSlots.add(index);
        }
        if (copyChanged) {
          if (repeatedCopy)
            found.copies = found.copies.map((c) => c.id === copy.id ? updated : c);
          else if (old) found.copies[copyIndex] = updated;
          else found.copies.push(updated);
        }
        if (cover) found.cover = cover;
        if (hero) found.hero = hero;
      }
      byCopy.set(copy.id, index);
    }
  }
  let changed = result.length !== existing.length;
  for (const index of changedSlots) {
    result[index] = retainUnchangedGame(existing[index], result[index]);
    if (result[index] !== existing[index]) changed = true;
  }
  return changed ? result : existing;
}
export function preferredCopy(game: Game) {
  return (
    game.copies.find((c) => c.id === game.preferredCopy) ??
    game.copies.find((c) => c.installed && c.available !== false) ??
    game.copies[0]
  );
}

// An owned-library response says nothing about local installation. Never merge its
// installed:false over discovery, or replace a current game with an old snapshot.
export function mergeOwnedLibrary(
  existing: Game[],
  incoming: Game[],
  source: AccountSource,
): Game[] {
  if (
    incoming.some(
      (g) =>
        !g.copies.length ||
        g.copies.some((c) => c.source !== source || !c.ownership),
    )
  )
    throw new Error(
      "The source returned invalid ownership records. Your library was kept.",
    );
  if (!incoming.length) return existing;
  const result = existing.slice();
  const byCopy = new Map<string, number>();
  for (let index = 0; index < existing.length; index++)
    for (const copy of existing[index].copies) byCopy.set(copy.id, index);
  const refreshedRows = new Set<number>();
  const mergeGame = (incomingGame: Game) => {
    const game = {
      ...incomingGame,
      storeMetadata: incomingGame.copies.map((c) => ({
        ...incomingGame.storeMetadata?.find(
          (m) => m.source === c.source && m.sourceId === c.sourceId,
        ),
        source: c.source,
        sourceId: c.sourceId,
        title: incomingGame.title,
        cover: incomingGame.cover,
        hero: incomingGame.hero,
        checkedAt: c.ownership?.verifiedAt ?? Date.now(),
      })),
    };
    const index = game.copies.map((c) => byCopy.get(c.id)).find((i) => i !== undefined);
    if (index === undefined) {
      const added = { ...game, copies: game.copies.map((c) => ({ ...c })) };
      for (const c of added.copies) byCopy.set(c.id, result.length);
      result.push(added);
      return;
    }
    let found = result[index];
    if (index < existing.length && !refreshedRows.has(index)) {
      found = result[index] = { ...found, copies: found.copies.map((c) => ({ ...c })) };
      refreshedRows.add(index);
    }
    for (const copy of game.copies) {
      const old = found.copies.find((c) => c.id === copy.id);
      if (old) {
        old.ownership = copy.ownership;
        if (old.source === copy.source && old.sourceId === copy.sourceId) {
          old.storePage = copy.storePage ?? old.storePage;
          old.launchUrl = copy.launchUrl ?? old.launchUrl;
        }
      } else {
        found.copies.push({ ...copy });
        byCopy.set(copy.id, index);
      }
    }
    if (source === "steam")
      found.steamActivity = mergeSteamActivity(found, game.steamActivity ?? []);
    const sid = game.copies[0].sourceId;
    const placeholder = `${source === "itch" ? "itch.io" : source === "gog" ? "GOG" : source === "epic" ? "Epic" : source === "amazon" ? "Amazon" : "Steam"} game ${sid}`;
    const prior = found.storeMetadata?.find(
      (m) => m.source === source && m.sourceId === sid,
    );
    const oldIdentity = artworkIdentity(found);
    if (
      !found.metadataLocked &&
      !found.titleOverride &&
      game.title !== placeholder &&
      (found.title === placeholder ||
        found.title === prior?.title ||
        (source === "amazon" && !prior))
    ) {
      found.title = game.title;
      // A store correction retains an explicit artwork choice for the same copy.
      for (const slot of ["cover", "hero"] as const) {
        const choice = found.artwork?.[slot];
        if (choice?.identity === oldIdentity)
          found.artwork = {
            ...found.artwork,
            [slot]: { ...choice, identity: artworkIdentity(found) },
          };
      }
    }
    const refreshed = game.storeMetadata.map((m) => {
      const old = found.storeMetadata?.find(
        (p) => p.source === m.source && p.sourceId === m.sourceId,
      );
      return {
        ...m,
        cover:
          m.cover ||
          (m.source !== "amazon" || old?.coverKind === "portrait"
            ? old?.cover
            : undefined),
        hero: m.hero || old?.hero,
      };
    });
    if (!found.metadataLocked)
      found.storeMetadata = [
        ...(found.storeMetadata ?? []).filter(
          (m) =>
            !refreshed.some(
              (n) => m.source === n.source && m.sourceId === n.sourceId,
            ),
        ),
        ...refreshed,
      ];
    if (!found.metadataLocked && game.cover) found.cover = game.cover;
    if (!found.metadataLocked && game.hero) found.hero = game.hero;
    if (!found.metadataLocked && !found.description && game.description)
      found.description = game.description;
    const dated = found.editedFields?.includes("releasedAt");
    if (!found.metadataLocked && !dated && game.releasedAt !== undefined) {
      found.releasedAt = game.releasedAt;
      found.year = game.year ?? new Date(game.releasedAt).getUTCFullYear();
    } else if (!found.metadataLocked && !dated && !found.year && game.year)
      found.year = game.year;
  };
  for (const game of incoming) {
    if (game.copies.length === 1) {
      mergeGame(game);
      continue;
    }
    // An adapter may group several copies in one record. Keep copies that
    // already belong to separate games with their owners. New copies join
    // the first known owner, just as they do for an ordinary grouped import.
    const firstKnownCopy = game.copies.find((copy) => byCopy.has(copy.id));
    const fallback = firstKnownCopy && byCopy.get(firstKnownCopy.id);
    const byOwner = new Map<number | undefined, Copy[]>();
    for (const copy of game.copies) {
      const owner = byCopy.get(copy.id) ?? fallback;
      const copies = byOwner.get(owner);
      if (copies) copies.push(copy);
      else byOwner.set(owner, [copy]);
    }
    if (byOwner.size === 1) mergeGame(game);
    else for (const copies of byOwner.values()) mergeGame({ ...game, copies });
  }
  let changed = result.length !== existing.length;
  for (const index of refreshedRows) {
    const previous = existing[index];
    result[index] = retainUnchangedGame(previous, result[index]);
    if (previous !== result[index]) changed = true;
  }
  return changed ? result : existing;
}

function retainUnchangedGame(old: Game, next: Game): Game {
  if (JSON.stringify(old.copies) === JSON.stringify(next.copies))
    next.copies = old.copies;
  if (
    old.storeMetadata === next.storeMetadata ||
    JSON.stringify(old.storeMetadata) === JSON.stringify(next.storeMetadata)
  )
    next.storeMetadata = old.storeMetadata;
  return [...new Set([...Object.keys(old), ...Object.keys(next)])].every(
    (key) => old[key as keyof Game] === next[key as keyof Game],
  )
    ? old
    : next;
}
