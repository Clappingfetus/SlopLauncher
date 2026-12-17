import { expect, test } from "vitest";
import {
  ownedMatcher,
  recentlyPlayedIds,
  recentlyReleased,
  stillUpcoming,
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
