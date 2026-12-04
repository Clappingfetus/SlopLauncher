import { describe, it, expect } from "vitest";
import {
  filterGames,
  mergeDiscovered,
  mergeOwnedLibrary,
  preferredCopy,
} from "./library";
import { demoGames } from "./demo";
describe("library queries", () => {
  it("combines source, installation and every search word", () => {
    const games = demoGames();
    expect(
      filterGames(games, "steam", "ASTER vale", true, "", "title").map(
        (g) => g.title,
      ),
    ).toEqual(["Aster Vale"]);
    expect(filterGames(games, "gog", "ASTER", true, "", "title")).toEqual([]);
  });
  it("checks installation on the selected source copy after a late discovery", () => {
    const game = demoGames()[0];
    const steam = { ...game.copies[0], installed: true };
    const gog = { ...steam, id: "gog:123", source: "gog" as const, installed: false };
    game.copies = [steam, gog];
    const find = (filter: "all" | "steam" | "gog", source = "", installed = true) =>
      filterGames([game], filter, "", installed, "", "title", [], false, source);

    expect(find("all")).toEqual([game]);
    expect(find("gog", "", false)).toEqual([game]);
    expect(find("steam")).toEqual([game]);
    expect(find("gog")).toEqual([]);
    expect(find("all", "gog")).toEqual([]);
    expect(find("steam", "gog")).toEqual([]);

    game.copies.push({ ...gog, id: "gog:456", sourceId: "456", installed: true });
    expect(find("gog")).toEqual([game]);
    expect(find("all", "gog")).toEqual([game]);
    expect(find("steam", "gog")).toEqual([game]);
    game.copies = game.copies.filter((copy) => copy.source !== "steam");
    expect(find("steam", "gog")).toEqual([]);
  });
  it("favorites and recent have distinct semantics", () => {
    const games = demoGames();
    expect(
      filterGames(games, "favorites", "", false, "", "title"),
    ).toHaveLength(3);
    expect(filterGames(games, "recent", "", false, "", "recent")).toHaveLength(
      5,
    );
  });
  it("puts unknown release dates after known dates", () => {
    const games = demoGames();
    games[0].year = undefined;
    expect(filterGames(games, "all", "", false, "", "year").at(-1)?.id).toBe(
      games[0].id,
    );
  });
});
describe("non-destructive discovery", () => {
  it("does not inspect an unrelated copy when a scan confirms unchanged evidence", () => {
    const game = demoGames()[0];
    const incoming = structuredClone(game);
    let unrelatedReads = 0;
    const other = {
      ...game.copies[0],
      id: "gog:other",
      source: "gog" as const,
      get installPath() {
        unrelatedReads++;
        return "D:\\Games\\Other copy";
      },
    };
    game.copies.push(other);

    const library = [game];
    expect(mergeDiscovered(library, [incoming])).toBe(library);
    expect(unrelatedReads).toBe(0);
  });
  it("retains unchanged rows and accepts late discoveries in large repeated scans", () => {
    const base = demoGames()[0];
    const games = Array.from({ length: 10000 }, (_, i) => ({
      ...base,
      id: `scan-${i}`,
      copies: [{ ...base.copies[0], id: `steam:${i}`, sourceId: String(i) }],
    }));
    expect(mergeDiscovered(games, structuredClone(games))).toBe(games);
    const late = {
      ...base,
      id: "late-game",
      copies: [{ ...base.copies[0], id: "late-copy" }],
    };
    const result = mergeDiscovered(games, [late, late]);
    expect(result).toHaveLength(10001);
    expect(result[0]).toBe(games[0]);
    expect(result.at(-1)).toEqual(late);
  });
  it("keeps locked blank metadata and untouched rows during owned-library sync", () => {
    const game = {
      ...demoGames()[0],
      description: undefined,
      metadataLocked: true,
    };
    const source = game.copies[0].source as "steam";
    game.copies = [
      { ...game.copies[0], ownership: { accountId: "owner", verifiedAt: 1 } },
    ];
    const incoming = {
      ...structuredClone(game),
      description: "Unwanted store description",
      notes: "discard",
    };
    const games = [game];
    expect(mergeOwnedLibrary(games, [incoming], source)).toBe(games);
    const updated = structuredClone(incoming);
    updated.copies[0].ownership!.verifiedAt = 2;
    const merged = mergeOwnedLibrary(games, [updated], source);
    expect(merged[0].description).toBeUndefined();
    expect(merged[0].notes).toBe(game.notes);
    expect(merged[0].copies[0].ownership!.verifiedAt).toBe(2);
    expect(game.copies[0].ownership!.verifiedAt).toBe(1);
  });
  it("does not read untouched copy details while refreshing store ownership", () => {
    const [current, unrelated] = demoGames();
    current.title = "My renamed Steam game";
    current.titleOverride = true;
    current.copies[0].ownership = { accountId: "owner", verifiedAt: 1 };
    let unrelatedReads = 0;
    Object.defineProperty(unrelated.copies[0], "installPath", {
      enumerable: true,
      get() {
        unrelatedReads++;
        return "D:\\Other Game";
      },
    });
    const incoming = structuredClone(current);
    incoming.title = "Updated store title";
    incoming.copies[0].ownership!.verifiedAt = 2;
    incoming.copies[0].installed = false;
    const late = {
      ...incoming,
      id: "late-store-game",
      copies: [{ ...incoming.copies[0], id: "steam:999", sourceId: "999" }],
    };
    const merged = mergeOwnedLibrary([current, unrelated], [incoming, late], "steam");

    expect(merged[0].title).toBe(current.title);
    expect(merged[0].copies[0].installed).toBe(current.copies[0].installed);
    expect(merged[0].copies[0].ownership!.verifiedAt).toBe(2);
    expect(current.copies[0].ownership!.verifiedAt).toBe(1);
    expect(merged[1]).toBe(unrelated);
    expect(merged[2].id).toBe(late.id);
    expect(unrelatedReads).toBe(0);
  });
  it("merges late folder discoveries without duplicate games or lost launch settings and ownership", () => {
    const current = demoGames()[0];
    current.notes = "Keep my notes";
    current.copies[0].executable = "D:\\Games\\custom.exe";
    current.copies[0].ownership = { accountId: "owner", verifiedAt: 1 };
    const scan = structuredClone(current);
    scan.copies[0].executable = undefined;
    scan.copies[0].ownership = undefined;
    const late = {
      ...structuredClone(current),
      id: "late",
      title: "Added in a second folder",
      copies: [{ ...current.copies[0], id: "steam:999", sourceId: "999" }],
    };
    const merged = mergeDiscovered([current], [scan, scan, late]);
    expect(merged).toHaveLength(2);
    expect(merged[0].notes).toBe("Keep my notes");
    expect(merged[0].copies[0].executable).toBe("D:\\Games\\custom.exe");
    expect(merged[0].copies[0].ownership?.accountId).toBe("owner");
  });
  it("preserves edited metadata, notes and favorite on repeated imports", () => {
    const g = demoGames()[0];
    const old = {
      ...g,
      title: "My edited title",
      notes: "Remember this",
      favorite: true,
    };
    const incoming = {
      ...g,
      title: "Store title",
      notes: "",
      favorite: false,
      copies: [{ ...g.copies[0], installed: false }],
    };
    const result = mergeDiscovered([old], [incoming]);
    expect(result).toHaveLength(1);
    expect(result[0]).toMatchObject({
      title: "My edited title",
      notes: "Remember this",
      favorite: true,
    });
    expect(result[0].copies[0].installed).toBe(false);
    expect(old.copies[0].installed).toBe(true);
  });
  it("does not merge unrelated editions with similar names", () => {
    const a = demoGames()[0];
    const b = {
      ...a,
      id: "other",
      copies: [{ ...a.copies[0], id: "other-copy" }],
    };
    expect(mergeDiscovered([a], [b])).toHaveLength(2);
  });
  it("never deletes games missing from a failed or empty scan", () => {
    expect(mergeDiscovered(demoGames(), [])).toHaveLength(12);
  });
  it("uses explicit preferred copy before automatic installed selection", () => {
    const game = demoGames()[0];
    game.copies.push({ ...game.copies[0], id: "gog:123", source: "gog" });
    game.preferredCopy = "gog:123";
    expect(preferredCopy(game).source).toBe("gog");
  });
});
it("keeps the Hidden Games view independent of global visibility and supports late changes", () => {
  const games = demoGames();
  games[0].hidden = true;
  for (const show of [false, true]) {
    expect(
      filterGames(games, "hidden", "", false, "", "title", [], show).map(
        (g) => g.id,
      ),
    ).toEqual([games[0].id]);
  }
  const late = { ...games[1], id: "late-hidden", hidden: true };
  expect(
    filterGames([...games, late], "hidden", "", false, "", "title"),
  ).toHaveLength(2);
  games[0].hidden = false;
  expect(filterGames(games, "hidden", "", false, "", "title")).toEqual([]);
  expect(
    filterGames([late], "hidden", "not-a-match", false, "", "title"),
  ).toEqual([]);
});

it("updates every discovered copy without duplicating owners or mutating scan input", () => {
  const base = demoGames()[0];
  const a = {
    ...base,
    id: "a",
    notes: "Keep A",
    copies: [{ ...base.copies[0], id: "copy-a", installed: false }],
  };
  const b = {
    ...base,
    id: "b",
    notes: "Keep B",
    copies: [{ ...base.copies[0], id: "copy-b", installed: false }],
  };
  const incoming = {
    ...base,
    copies: [
      a.copies[0],
      b.copies[0],
      { ...base.copies[0], id: "late-copy" },
    ].map((c) => ({ ...c, installed: true })),
  };
  const snapshot = structuredClone(incoming);
  const result = mergeDiscovered([a, b], [incoming]);
  expect(result).toHaveLength(2);
  expect(result[0].copies.map((c) => c.id)).toEqual(["copy-a", "late-copy"]);
  expect(result[1].copies.map((c) => c.id)).toEqual(["copy-b"]);
  expect(result.every((g) => g.copies.every((c) => c.installed))).toBe(true);
  expect(result.map((g) => g.notes)).toEqual(["Keep A", "Keep B"]);
  expect(incoming).toEqual(snapshot);
  expect(a.copies[0].installed).toBe(false);
  const newlyAdded = mergeDiscovered(
    [],
    [
      incoming,
      {
        ...incoming,
        copies: incoming.copies.map((c) => ({ ...c, installed: false })),
      },
    ],
  );
  expect(newlyAdded[0].copies.every((c) => !c.installed)).toBe(true);
  expect(incoming).toEqual(snapshot);
  expect(mergeDiscovered(result, [incoming])).toBe(result);
});
