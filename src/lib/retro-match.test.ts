import { describe, expect, it } from "vitest";
import { needsRetroMatch, retroMatchDue, retroMatchId } from "./retro-match";
import { baselineMetadata, recordMetadataAttempt } from "./metadata-scan";
import type { Game } from "./types";

const game = (emulation: object = {}) =>
  ({
    id: "g",
    title: "Late arrival",
    addedAt: 1,
    copies: [{ id: "c", source: "emulated", sourceId: "s", installed: true, emulation: { platform: "nes", gamePath: "a.zip", ...emulation } }],
  }) as Game;

describe("automatic RetroAchievements matching", () => {
  it("tries new and already scanned games once, but not linked or unsupported ones", () => {
    expect(retroMatchDue(game())).toBe(true);
    expect(retroMatchDue(baselineMetadata(game()))).toBe(true);
    const tried = recordMetadataAttempt(game(), "retroachievements");
    expect(retroMatchDue(tried)).toBe(false);
    expect(retroMatchDue({ ...tried, title: "Renamed" })).toBe(true);
    expect(retroMatchDue({ ...tried, enrichment: { retroachievements: { status: "unavailable" } } } as unknown as Game)).toBe(true);
    expect(needsRetroMatch(game({ retroAchievementsGameId: 4 }))).toBe(false);
    expect(needsRetroMatch(game({ platform: "ps3" }))).toBe(false);
  });
  it("reads only a real match", () => {
    expect(retroMatchId({ retroMatch: { gameId: 12 } })).toBe(12);
    expect(retroMatchId({ achievements: {} })).toBeUndefined();
  });
});
