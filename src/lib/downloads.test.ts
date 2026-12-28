import { describe, expect, it } from "vitest";
import { mergeDownloads, REQUEST_TTL, type ObservedDownload } from "./downloads";
import type { Game } from "./types";

const game = (id: string, copyId: string, installed = false, source = "steam"): Game =>
  ({
    id,
    title: id,
    copies: [{ id: copyId, source, sourceId: copyId.split(":")[1], installed }],
  }) as unknown as Game;
const seen = (copyId: string, state: ObservedDownload["state"] = "active"): ObservedDownload => ({
  copyId,
  source: "steam",
  sourceId: copyId.split(":")[1],
  title: "x",
  kind: "install",
  state,
  bytesDone: 50,
  bytesTotal: 200,
});

describe("download rows", () => {
  it("tracks games added after startup and ignores ones that are gone", () => {
    const late = mergeDownloads([seen("steam:2"), seen("steam:3")], [], [game("a", "steam:2")]);
    expect(late.map((r) => r.gameId)).toEqual(["a"]);
    expect(late[0].progress).toBe(0.25);
  });
  it("shows a request as waiting until the store reports it, then hands over", () => {
    const requests = [{ copyId: "epic:x", gameId: "e", requestedAt: 0 }];
    const library = [game("e", "epic:x", false, "epic")];
    expect(mergeDownloads([], requests, library, 1000)[0].state).toBe("waiting");
    expect(mergeDownloads([], requests, library, REQUEST_TTL + 1)).toEqual([]);
    expect(mergeDownloads([], requests, [game("e", "epic:x", true, "epic")], 1000)).toEqual([]);
  });
  it("orders active before queued before pending and de-duplicates", () => {
    const rows = mergeDownloads(
      [seen("steam:1", "pending"), seen("steam:2", "queued"), seen("steam:3"), seen("steam:3")],
      [],
      [game("a", "steam:1"), game("b", "steam:2"), game("c", "steam:3")],
    );
    expect(rows.map((r) => r.state)).toEqual(["active", "queued", "pending"]);
  });
  it("does not attach to a rematched copy with a different identity", () => {
    expect(mergeDownloads([seen("steam:9")], [], [game("a", "steam:10")])).toEqual([]);
  });
});
