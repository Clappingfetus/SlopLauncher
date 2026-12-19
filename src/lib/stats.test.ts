import { describe, expect, it } from "vitest";
import { libraryStats } from "./stats";
import type { Game } from "./types";

const game = (id: string, extra: Partial<Game> = {}) =>
  ({ id, title: id, copies: [], status: "unplayed", addedAt: Date.parse("2026-03-01"), ...extra }) as Game;
const timed = (seconds: number) => ({ totalSeconds: seconds, sessionCount: 1, lastSessionAt: 1 });

describe("library stats", () => {
  it("combines versions, counts the backlog and buckets months", () => {
    const a = game("a", { trackedPlay: timed(3600) });
    const twin = game("a-gog", { trackedPlay: timed(1800) });
    const stats = libraryStats(
      [a, game("b")],
      (id) => (id === "a" ? [a, twin] : []),
      [
        { gameId: "a-gog", day: "2026-12-01", seconds: 7200 },
        { gameId: "removed", day: "2026-12-02", seconds: 3600 },
      ],
      new Date(2026, 11, 4),
    );
    expect(stats.totalMinutes).toBe(90);
    expect(stats.backlog).toBe(1);
    expect(stats.months).toHaveLength(12);
    expect(stats.months[11].hours).toBe(3);
    expect(stats.year).toMatchObject({ minutes: 120, games: 1, days: 1, added: 2 });
  });
  it("counts hidden games that have play time, once, and skips unplayed ones", () => {
    const played = game("h", { hidden: true, trackedPlay: timed(3600) });
    const unplayed = game("u", { hidden: true });
    const rep = game("v");
    const twin = game("v-gog", { hidden: true, trackedPlay: timed(1800) });
    const members = (id: string) => (id.startsWith("v") ? [rep, twin] : []);
    const list = [rep, played, unplayed, twin];
    const stats = libraryStats(list, members, []);
    expect(stats).toMatchObject({ total: 2, playedCount: 2, totalMinutes: 90, backlog: 0 });
    expect(libraryStats(list, members, [], new Date(), true).total).toBe(3);
  });
});

import { playMinutes, playMinutesAcross, type PlayRecord } from "./play-time";

describe("play time sources", () => {
  const rec = (provider: PlayRecord["provider"], seconds: number, extra: Partial<PlayRecord> = {}) =>
    ({ copyId: "c", ref: "r", provider, seconds, ...extra }) as PlayRecord;
  const of = (source: string, records: PlayRecord[], tracked = 0) =>
    game(source, {
      copies: [{ id: "c", sourceId: "r", source, emulation: source === "emulated" ? {} : undefined }] as Game["copies"],
      sourcePlay: records,
      trackedPlay: tracked ? timed(tracked) : undefined,
    });
  it("prefers the launcher over our timer, and uses ours when it is all there is", () => {
    expect(playMinutes(of("gog", [rec("gog", 600)], 6000))).toBe(10);
    expect(playMinutes(of("gog", [], 6000))).toBe(100);
    expect(playMinutes(of("gog", [rec("gog", 600, { ref: "old" })], 60))).toBe(1);
  });
  it("orders RetroAchievements, then the longer of emulator and our time", () => {
    expect(playMinutes(of("emulated", [rec("retroachievements", 600, { raId: 7 }), rec("retroarch", 9000)], 9000))).toBe(10);
    expect(playMinutes(of("emulated", [rec("retroarch", 1200)], 600))).toBe(20);
    expect(playMinutes(of("emulated", [rec("retroarch", 600)], 1200))).toBe(20);
    const linked = of("emulated", [rec("retroachievements", 600, { raId: 7 })]);
    expect(playMinutesAcross([linked, linked])).toBe(10);
  });
});
