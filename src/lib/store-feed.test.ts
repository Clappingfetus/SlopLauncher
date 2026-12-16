import { expect, test } from "vitest";
import { recentlyReleased, stillUpcoming } from "./store-feed";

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

test("coming soon drops games that have already shipped", () => {
  expect(stillUpcoming(list, now).map((g) => g.released)).toEqual([
    "Jan 14, 2027",
    "Q1 2027",
    "Coming soon",
  ]);
});
