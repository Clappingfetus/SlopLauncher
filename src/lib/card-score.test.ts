import { describe, expect, it } from "vitest";
import { identity } from "./enrichment-identity";
import type { Game } from "./types";
import { averageScore, gameScore, outOfTen, scoreLabel, scoreTier } from "./card-score";

describe("card score", () => {
  it("reads the scales the sources use", () => {
    expect(["8/10", "85%", "4/5", "15/20", "90/100"].map(outOfTen)).toEqual([8, 8.5, 8, 7.5, 9]);
    expect(outOfTen("B+")).toBeCloseTo(8.4);
    expect(outOfTen("great")).toBeUndefined();
  });
  it("averages only what it can read", () => {
    const score = (value: string) => ({ label: "x", value });
    expect(averageScore([score("8/10"), score("60%"), score("?")])).toBe(7);
    expect(averageScore([])).toBeUndefined();
  });
  it("climbs from red to gold, with light grey for no rating", () => {
    expect([undefined, 3, 5, 6.5, 7, 8.9, 8.96].map(scoreTier)).toEqual([
      "none", "red", "yellow", "blue", "green", "silver", "gold",
    ]);
    expect(scoreLabel(undefined)).toBe("--");
    expect(scoreLabel(8.46)).toBe("8.5");
  });
  it("uses published scores when a game has no store or critic ratings", () => {
    const game = {
      id: "g",
      title: "Game",
      copies: [{ id: "c", source: "steam", sourceId: "1", installed: true }],
      enrichment: { wikipedia: { fingerprint: "", data: { reviews: [{ source: "IGN", score: "8/10" }] } } },
    } as unknown as Game;
    expect(gameScore(game)).toBeUndefined();
    game.enrichment!.wikipedia!.fingerprint = identity(game, "wikipedia");
    expect(gameScore(game)).toBe(8);
  });
});
