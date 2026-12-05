import { expect, it } from "vitest";
import { pickRandom, quickMatches } from "./quick";
import type { Game } from "./types";
const game = (title: string, status: Game["status"] = "unplayed") =>
  ({ id: title, title, status, copies: [], genres: [], addedAt: 1 }) as unknown as Game;

it("ranks prefixes ahead of word starts, substrings and initials", () => {
  const games = [game("Sunset Trash"), game("Trash Tycoon"), game("Grandma Fighter")];
  expect(quickMatches(games, "tra").map((g) => g.title)).toEqual(["Trash Tycoon", "Sunset Trash"]);
  expect(quickMatches(games, "gf")[0].title).toBe("Grandma Fighter");
  expect(quickMatches(games, "zzz")).toEqual([]);
});

it("picks only installed, unfinished games and avoids repeating", () => {
  const games = [game("A"), game("B", "completed"), game("C", "playing")];
  expect(pickRandom(games, () => true, "A", () => 0)?.title).toBe("C");
  expect(pickRandom(games, () => false)).toBeUndefined();
});
