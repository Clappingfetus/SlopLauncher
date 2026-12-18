import type { Game } from "./types";
import { tagKey } from "./tags";
import { romFile } from "./names";

export function searchText(text: string) {
  return text
    .normalize("NFKD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/[’']/g, "")
    .replace(/[‐‑–—:_-]/g, " ");
}

export function searchWords(query: string) {
  return searchText(query).trim().split(/\s+/).filter(Boolean);
}

export function matchesSearch(text: string, words: string[]) {
  for (const word of words) {
    if (!text.includes(word)) return false;
  }
  return true;
}

export function narrowGameSearch(entries: { game: Game; text: string }[]) {
  let previousWords: string[] = [];
  let previousMatches = entries;
  let previousGames: Game[] | undefined;

  return (words: string[]) => {
    // Narrow only if the new query still implies every previous requirement.
    const narrowing = previousWords.every((word) =>
      words.some((next) => next.includes(word)),
    );
    const candidates = narrowing ? previousMatches : entries;
    const required =
      narrowing && previousWords.length
        ? words.filter((word) => !previousWords.some((old) => old.includes(word)))
        : words;
    previousWords = words;

    // Keep the existing result array if all candidates still match. This also
    // avoids touching the library for edits that leave the requirements equal.
    let matches = candidates;
    if (required.length) {
      const firstMiss = candidates.findIndex(
        ({ text }) => !matchesSearch(text, required),
      );
      if (firstMiss !== -1) {
        matches = candidates.slice(0, firstMiss);
        for (let i = firstMiss + 1; i < candidates.length; i++) {
          const entry = candidates[i];
          if (matchesSearch(entry.text, required)) matches.push(entry);
        }
      }
    }
    if (!previousGames || matches !== previousMatches) {
      previousMatches = matches;
      previousGames = matches.map(({ game }) => game);
    }
    return previousGames;
  };
}

class GameSearchIndex {
  readonly title: string;
  readonly sourceTags: string[];
  readonly genres: string[];
  private normalizedText?: string;
  private exactTags?: Set<string>;
  readonly file: string;

  constructor(game: Game) {
    this.title = game.title;
    this.sourceTags = [...(game.tags ?? [])];
    this.genres = [...game.genres];
    this.file = romFile(game) ?? "";
  }

  // Free-text search and exact-tag filters use different normalization rules.
  // Build each representation only when the current view actually reads it.
  get text() {
    return this.normalizedText ??= searchText([this.title, this.file, ...this.sourceTags, ...this.genres].filter(Boolean).join(" "));
  }

  get tags() {
    return this.exactTags ??= new Set([...this.sourceTags, ...this.genres].map(tagKey));
  }
}

const cache = new WeakMap<Game, GameSearchIndex>();
const same = (a: string[], b: string[]) =>
  a.length === b.length && a.every((value, i) => value === b[i]);
export function searchIndex(game: Game) {
  const sourceTags = game.tags ?? [];
  const old = cache.get(game);
  // Compare values without allocating a signature; snapshots catch in-place edits too.
  if (
    old &&
    old.title === game.title &&
    old.file === (romFile(game) ?? "") &&
    same(old.sourceTags, sourceTags) &&
    same(old.genres, game.genres)
  )
    return old;
  const next = new GameSearchIndex(game);
  cache.set(game, next);
  return next;
}
