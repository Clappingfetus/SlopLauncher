import { describe, expect, it } from "vitest";
import type { Game } from "./types";
import { detailDraft, detailPatch, keepEdits } from "./edit-details";
import { filterMembers, matchesProgress, validateFilter } from "./saved-filter";
import { resolveCollections, saveCollection } from "./collections";
import { driveOf, driveUsage } from "./storage";
import { libraryStats } from "./stats";

const game = (id: string, extra: Partial<Game> = {}) =>
  ({
    id,
    title: id,
    copies: [{ id: `manual:${id}`, source: "manual", sourceId: id, installed: true }],
    genres: [],
    screenshots: [],
    favorite: false,
    status: "unplayed",
    notes: "",
    addedAt: 1,
    ...extra,
  }) as Game;

describe("hand-edited details", () => {
  it("writes only changed fields and protects them from lookups", () => {
    const stored = game("a");
    const before = detailDraft({ ...stored, developer: "From a lookup" });
    const patch = detailPatch(stored, before, { ...before, description: " Mine ", released: "2001-02-03" });
    expect(patch).toEqual({
      description: "Mine",
      releasedAt: Date.UTC(2001, 1, 3),
      year: 2001,
      editedFields: ["description", "releasedAt"],
    });
    const edited = { ...stored, ...patch } as Game;
    expect(keepEdits(edited, { description: "Theirs", year: 1999, releasedAt: 0, developer: "D" })).toEqual({
      developer: "D",
    });
  });
  it("hands a cleared field back to lookups", () => {
    const stored = game("a", { description: "Mine", editedFields: ["description"] });
    const before = detailDraft(stored);
    const patch = detailPatch(stored, before, { ...before, description: "" });
    expect(patch.description).toBeUndefined();
    expect(patch.editedFields).toEqual([]);
  });
  it("changes nothing when nothing was typed", () => {
    const stored = game("a");
    expect(detailPatch(stored, detailDraft(stored), detailDraft(stored))).toEqual({});
  });
});

describe("saved filters", () => {
  it("separates played games from ones never started", () => {
    expect(matchesProgress("unplayed", 5, "unplayed")).toBe(false);
    expect(matchesProgress("unplayed", 5, "played")).toBe(true);
    expect(matchesProgress("unplayed", undefined, "unplayed")).toBe(true);
  });
  it("picks up games added after the collection was saved", () => {
    const saved = saveCollection(
      [],
      { id: "c", name: "Rated", gameIds: [], rule: { mode: "filter", groupId: "filter", groups: [], filter: { rating: 8 } } },
      [],
    );
    const later = [game("new", { userRating: 9 }), game("low", { userRating: 2 }), game("hidden", { userRating: 10, hidden: true })];
    expect(resolveCollections(saved, later)[0].gameIds).toEqual(["new"]);
    expect(filterMembers(later, { query: "lo" })).toEqual(["low"]);
  });
  it("refuses an empty filter", () => {
    expect(() => validateFilter({ query: "  " })).toThrow();
  });
});

describe("storage by drive", () => {
  it("groups installed copies and counts a shared folder once", () => {
    const at = (id: string, installPath: string, installSizeBytes?: number) =>
      game(id, { copies: [{ id, source: "manual", sourceId: id, installed: true, installPath, installSizeBytes }] });
    expect(driveOf("d:/Games/x")).toBe("D:");
    expect(driveOf("\\\\nas\\games\\x")).toBe("\\\\nas\\games");
    const drives = driveUsage([at("a", "D:\\A", 10), at("b", "d:\\a", 10), at("c", "C:\\C"), game("none")]);
    expect(drives.map((d) => [d.root, d.bytes, d.unsized, d.items.length])).toEqual([
      ["C:", 0, 1, 1],
      ["D:", 10, 0, 1],
      ["", 0, 1, 1],
    ]);
  });
});

describe("stats progress", () => {
  it("does not call a played game not started", () => {
    const played = game("p", { trackedPlay: { totalSeconds: 600, sessionCount: 1, lastSessionAt: 1 } });
    const stats = libraryStats([played, game("n")], () => [], []);
    const count = (status: string) => stats.statuses.find((s) => s.status === status)?.count;
    expect([count("played"), count("unplayed")]).toEqual([1, 1]);
  });
});
