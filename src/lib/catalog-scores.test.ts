import { describe, expect, it, vi } from "vitest";
import { catalogScores, usesCatalogScores } from "./catalog-scores";
import type { Game } from "./types";

vi.mock("./enrichment-identity", () => ({
  currentResult: (game: any, provider: string) => game[provider] && { data: game[provider] },
}));
const rom = (platform: string, file = "a.rom", igdb?: object, wikipedia?: object) =>
  ({
    igdb,
    wikipedia,
    copies: [{ id: file, source: "emulated", emulation: { platform, gamePath: file } }],
  }) as unknown as Game;
const scores = { scores: { critics: 90.4, criticCount: 3, players: 80, playerCount: 0 } };

describe("scores for older consoles", () => {
  it("covers systems before the Xbox 360 generation only", () => {
    expect(usesCatalogScores(rom("nes"))).toBe(true);
    expect(usesCatalogScores(rom("ps2"))).toBe(true);
    expect(usesCatalogScores(rom("xbox360"))).toBe(false);
    expect(usesCatalogScores(rom("switch"))).toBe(false);
  });
  it("shows rated sources and borrows from another release, but never for a hack", () => {
    const wiki = { url: "w", reviews: [{ source: "Famitsu", score: "34/40" }] };
    const usa = rom("nes", "Game (USA).nes", scores, wiki);
    const jp = rom("nes", "Game (Japan).nes");
    const hack = rom("nes", "Game Plus (Game modification).nes");
    expect(catalogScores(jp, [jp, usa], 0).map((s) => `${s.label} ${s.value}`)).toEqual([
      "IGDB critics 90/100",
      "Famitsu 34/40",
    ]);
    expect(catalogScores(hack, [hack, usa], 0)).toEqual([]);
    expect(catalogScores(jp, [jp, rom("nes", "C:/[ROM Hacks]/x.nes", scores)], 0)).toEqual([]);
  });
});
