import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { GameUpdateBuffer, type GameChange } from "./update-buffer";
import type { Game } from "./types";

const game = (id: string, title = id) => ({ id, title, notes: "" }) as Game;
const describeAs =
  (description: string, title: string): GameChange =>
  (g) =>
    g.title === title ? { ...g, description } : g;

function setup() {
  let games = [game("a"), game("b")];
  const publish = vi.fn((changed: Map<string, Game>) => {
    games = games.map((g) => changed.get(g.id) ?? g);
  });
  const buffer = new GameUpdateBuffer({
    get: (id) => games.find((g) => g.id === id),
    publish,
    interval: 1000,
  });
  return {
    buffer,
    publish,
    get games() {
      return games;
    },
    set games(next: Game[]) {
      games = next;
    },
  };
}

describe("GameUpdateBuffer", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("publishes many results at once while reads see them immediately", () => {
    const s = setup();
    s.buffer.stage("a", describeAs("one", "a"));
    s.buffer.stage("b", describeAs("two", "b"));
    expect(s.buffer.get("a")?.description).toBe("one");
    expect(s.publish).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1000);
    expect(s.publish).toHaveBeenCalledTimes(1);
    expect(s.games.map((g) => g.description)).toEqual(["one", "two"]);
  });

  it("keeps edits made while a result waits", () => {
    const s = setup();
    s.buffer.stage("a", describeAs("one", "a"));
    s.games = s.games.map((g) => (g.id === "a" ? { ...g, notes: "mine" } : g));
    s.buffer.flush();
    expect(s.games[0]).toMatchObject({ notes: "mine", description: "one" });
  });

  it("drops results for renamed and removed games", () => {
    const s = setup();
    s.buffer.stage("a", describeAs("one", "a"));
    s.buffer.stage("b", describeAs("two", "b"));
    s.games = [game("a", "renamed")];
    s.buffer.flush();
    expect(s.publish).not.toHaveBeenCalled();
    expect(s.games[0].description).toBeUndefined();
    expect(s.buffer.get("b")).toBeUndefined();
  });

  it("forgets waiting results when cleared", () => {
    const s = setup();
    s.buffer.stage("a", describeAs("one", "a"));
    s.buffer.clear();
    vi.advanceTimersByTime(5000);
    expect(s.publish).not.toHaveBeenCalled();
  });
});
