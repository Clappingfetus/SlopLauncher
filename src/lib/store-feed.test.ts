import { expect, test } from "vitest";
import {
  dedupeStores,
  genres,
  ownedMatcher,
  storeKey,
  storePage,
  recentlyPlayedIds,
  recentlyReleased,
  stillUpcoming,
  takePartial,
} from "./store-feed";
import type { Game } from "./types";

const game = (released: string) => ({
  appId: 1,
  title: released,
  released,
  price: null,
  image: "",
  cover: null,
});
const now = Date.parse("Dec 15, 2026");
const list = [
  "Dec 11, 2026",
  "Mar 25, 2013",
  "Jan 14, 2027",
  "Q1 2027",
  "Coming soon",
].map(game);

test("recently released keeps only dated games from the last few months", () => {
  expect(recentlyReleased(list, now).map((g) => g.released)).toEqual([
    "Dec 11, 2026",
  ]);
});

test("owned games match by Steam ID or by title from any store", () => {
  const owned = ownedMatcher([
    {
      title: "Old name",
      copies: [{ source: "steam", sourceId: "620" }],
    },
    { title: "Hades II", copies: [{ source: "epic", sourceId: "x" }] },
  ] as Game[]);
  expect(owned({ ...game(""), appId: 620, title: "Portal 2" })).toBe(true);
  expect(owned({ ...game(""), appId: 9, title: "HADES II™" })).toBe(true);
  expect(owned({ ...game(""), appId: 9, title: "Hades" })).toBe(false);
});

test("recommendations wait for 15 played games and use the latest", () => {
  const played = (count: number) =>
    Array.from({ length: count }, (_, i) => ({
      id: String(i),
      title: `Game ${i}`,
      lastPlayed: i + 1,
      copies: [{ source: "steam", sourceId: String(100 + i) }],
    })) as unknown as Game[];
  expect(recentlyPlayedIds(played(14))).toEqual([]);
  const ids = recentlyPlayedIds(played(20));
  expect(ids).toHaveLength(15);
  expect(ids[0]).toBe(119);
  expect(ids).not.toContain(104);
});

test("coming soon drops games that have already shipped", () => {
  expect(stillUpcoming(list, now).map((g) => g.released)).toEqual([
    "Jan 14, 2027",
    "Q1 2027",
    "Coming soon",
  ]);
});

test("another store's numbering never counts as a Steam copy", () => {
  const owned = ownedMatcher([
    { title: "Old name", copies: [{ source: "steam", sourceId: "620" }] },
  ] as Game[]);
  expect(owned({ ...game(""), appId: 620, title: "Other", source: "gog" })).toBe(
    false,
  );
  expect(storeKey({ ...game(""), source: "gog" })).toBe("gog:1");
  expect(storeKey(game(""))).toBe("steam:1");
});

test("games open on their own store's page", () => {
  expect(storePage({ ...game(""), appId: 620 })).toBe(
    "https://store.steampowered.com/app/620/",
  );
  expect(
    storePage({ ...game(""), source: "gog", url: "https://www.gog.com/en/game/x" }),
  ).toBe("https://www.gog.com/en/game/x");
});

test("a game in two stores is listed once, from the preferred store", () => {
  const named = (title: string, source: "steam" | "gog" | "epic", appId: number) => ({
    ...game(""),
    title,
    source,
    appId,
  });
  const games = [
    named("Hades II", "steam", 1),
    named("Cult of the Lamb™", "steam", 2),
    named("HADES II", "gog", 3),
    named("Cult of the Lamb", "epic", 4),
    named("Only here", "gog", 5),
  ];
  const ids = (list: { appId: number }[]) => list.map((g) => g.appId);
  expect(ids(dedupeStores(games, "gog"))).toEqual([3, 2, 5]);
  expect(ids(dedupeStores(games, "epic"))).toEqual([1, 4, 5]);
  // With no store preferred, Steam is, and a store with no copy keeps the first.
  expect(ids(dedupeStores(games))).toEqual([1, 2, 5]);
  expect(ids(dedupeStores(games, "itch"))).toEqual([1, 2, 5]);
});

test("genres are alphabetical after All, and none repeat", () => {
  const labels = genres.slice(1).map(([, label]) => label);
  expect(genres[0][0]).toBe("all");
  expect(labels).toEqual(
    [...labels].sort((a, b) => a.localeCompare(b, "en", { sensitivity: "base" })),
  );
  expect(new Set(genres.map(([id]) => id)).size).toBe(genres.length);
});

test("a free offer is kept over the preferred store's paid listing", () => {
  const listing = (source: "steam" | "epic", released: string) => ({
    ...game(released),
    title: "Given away",
    source,
  });
  const games = [
    listing("steam", "Jan 2, 2024"),
    listing("epic", "Free until Dec 17"),
  ];
  expect(dedupeStores(games, "steam")).toEqual([games[1]]);
  expect(dedupeStores([games[1], games[0]])).toEqual([games[1]]);
});

test("an early copy fills the page but never replaces a complete list", () => {
  const feed = (fetchedAt: number, loading: boolean) => ({
    fetchedAt,
    trending: [],
    released: [],
    rated: [],
    upcoming: [],
    stale: false,
    loading,
  });
  expect(takePartial(null, feed(1, true)).fetchedAt).toBe(1);
  expect(takePartial(feed(1, true), feed(2, true)).fetchedAt).toBe(2);
  expect(takePartial(feed(1, false), feed(2, true)).fetchedAt).toBe(1);
});
