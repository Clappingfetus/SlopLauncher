import { describe, expect, it } from "vitest";
import { moveQueued, queuedGames, toggleQueued } from "./play-queue";

describe("play next queue", () => {
  it("adds once and removes every version", () => {
    expect(toggleQueued([], ["a", "a2"], "a")).toEqual(["a"]);
    expect(toggleQueued(["a2", "b"], ["a", "a2"], "a")).toEqual(["b"]);
  });
  it("moves past removed games and stops at the ends", () => {
    const exists = (id: string) => id !== "gone";
    expect(moveQueued(["a", "gone", "b"], ["b"], -1, exists)).toEqual(["b", "gone", "a"]);
    expect(moveQueued(["a", "b"], ["a"], -1, exists)).toEqual(["a", "b"]);
  });
  it("shows late and merged games in saved order", () => {
    const members = (id: string) => (id === "a" ? [{ id: "a" }, { id: "a-gog" }] : [{ id }]);
    const games = [{ id: "a" }, { id: "b" }];
    expect(queuedGames(["b", "gone", "a-gog", "a"], games, members).map((g) => g.id)).toEqual(["b", "a"]);
  });
});
