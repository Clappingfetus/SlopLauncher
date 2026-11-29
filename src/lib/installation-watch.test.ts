import { expect, it } from "vitest";
import { InstallationWatch } from "./installation-watch";
import { demoGames } from "./demo";
import type { Game } from "./types";
const game = (): Game => ({
  ...demoGames()[0],
  id: "owned",
  copies: [
    { id: "epic:late", source: "epic", sourceId: "late", installed: false },
  ],
  notes: "Keep",
  favorite: true,
});
const evidence = (g: Game): Game => ({
  ...g,
  notes: "",
  copies: g.copies.map((c) => ({
    ...c,
    installed: true,
    installPath: "D:\\Games\\Late",
    executable: "D:\\Games\\Late\\game.exe",
    available: true,
  })),
});
it("detects late installations while retaining personal fields and unrelated games", () => {
  const g = game(),
    other = { ...game(), id: "other", copies: [] };
  let games: Game[] = [other];
  const watch = new InstallationWatch((id) =>
    games.find((item) => item.id === id),
  );
  games = [g, other];
  watch.start(g, g.copies[0], 1);
  const pending = watch.pending(2);
  expect(pending).toHaveLength(1);
  const edited = { ...g, notes: "Edited while checking" };
  games = [edited, other];
  const updated = watch.apply(games, [evidence(g)], pending, 3);
  expect(updated[0].copies[0].installed).toBe(true);
  expect(updated[0].notes).toBe("Edited while checking");
  expect(updated[0].favorite).toBe(true);
  expect(updated[1]).toBe(other);
  games = updated;
  expect(watch.pending(4)).toEqual([]);
});
it("applies multiple watched copies without inspecting unrelated games' copies", () => {
  const first = game();
  const watched: Game["copies"] = [
    first.copies[0],
    { id: "gog:late", source: "gog", sourceId: "late", installed: false },
  ];
  const untouched = { ...first.copies[0], id: "epic:other", sourceId: "other" };
  const late = { ...first, copies: [...watched, untouched] };
  let unrelatedReads = 0;
  const other = {
    ...game(),
    id: "other",
    get copies() {
      unrelatedReads++;
      return first.copies;
    },
  };
  const watch = new InstallationWatch((id) => (id === late.id ? late : undefined));
  for (const copy of watched) watch.start(late, copy, 1);
  const pending = watch.pending(2);
  const updated = watch.apply([other, late], [evidence(late)], pending, 3);
  expect(updated[0]).toBe(other);
  expect(updated[1].copies.map(({ installed }) => installed)).toEqual([
    true,
    true,
    false,
  ]);
  expect(updated[1].copies[2]).toBe(untouched);
  expect(unrelatedReads).toBe(0);
});
it("ignores removed, rematched and replaced install requests", () => {
  for (const change of ["removed", "identity", "path", "replaced"] as const) {
    const g = game();
    let games = [g];
    const watch = new InstallationWatch((id) =>
      games.find((item) => item.id === id),
    );
    watch.start(g, g.copies[0], 1);
    const pending = watch.pending(2);
    games =
      change === "removed"
        ? []
        : [
            {
              ...g,
              copies: [
                {
                  ...g.copies[0],
                  ...(change === "identity"
                    ? { sourceId: "new" }
                    : change === "path"
                      ? { installPath: "E:\\Elsewhere" }
                      : {}),
                },
              ],
            },
          ];
    if (change === "replaced") watch.start(g, g.copies[0], 3);
    expect(watch.apply(games, [evidence(g)], pending, 4)).toBe(games);
  }
});
it("rechecks a renamed or rematched game on the next probe", () => {
  const original = game();
  let games = [original];
  const watch = new InstallationWatch((id) =>
    games.find((item) => item.id === id),
  );
  watch.start(original, original.copies[0], 1);
  const firstProbe = watch.pending(2);
  games = [{ ...original, title: "Renamed game" }];
  expect(watch.apply(games, [evidence(original)], firstProbe, 3)).toBe(games);

  const secondProbe = watch.pending(4);
  games = [{ ...games[0], metadataId: 456 }];
  expect(watch.apply(games, [evidence(original)], secondProbe, 5)).toBe(games);

  const thirdProbe = watch.pending(6);
  const updated = watch.apply(games, [evidence(original)], thirdProbe, 7);
  expect(updated[0].copies[0].installed).toBe(true);
  expect(updated[0]).toMatchObject({
    title: "Renamed game",
    metadataId: 456,
    notes: "Keep",
    favorite: true,
  });
});
it("keeps absent or incomplete evidence usable, expires work and clears session state", () => {
  const g = game(),
    games = [g],
    watch = new InstallationWatch((id) => (id === g.id ? g : undefined));
  watch.start(g, g.copies[0], 1);
  const pending = watch.pending(2);
  expect(watch.apply(games, [], pending, 3)).toBe(games);
  expect(watch.pending(3)).toEqual(pending);
  expect(watch.apply(games, [g], pending, 3)).toBe(games);
  expect(watch.pending(2 * 60 * 60_000 + 1)).toEqual([]);
  watch.start(g, g.copies[0], 1);
  watch.clear();
  expect(watch.apply(games, [evidence(g)], pending, 3)).toBe(games);
});

it("ignores installation evidence for source IDs outside the pending probes", () => {
  const late = game();
  const games = [late];
  const watch = new InstallationWatch((id) =>
    id === late.id ? late : undefined,
  );
  watch.start(late, late.copies[0], 1);
  const current = evidence(late);
  const match = current.copies[0];
  let unrelatedStatusReads = 0;
  const report: Game = {
    ...current,
    copies: [
      {
        ...match,
        source: "gog",
        get installed() {
          unrelatedStatusReads++;
          return true;
        },
      },
      {
        ...match,
        sourceId: "other",
        get installed() {
          unrelatedStatusReads++;
          return true;
        },
      },
      match,
      { ...match, installPath: "D:\\Games\\Latest" },
      { ...match, available: false, installPath: "D:\\Unavailable" },
    ],
  };
  const updated = watch.apply(games, [report], watch.pending(2), 3);
  expect(updated[0].copies[0]).toMatchObject({
    installed: true,
    installPath: "D:\\Games\\Latest",
  });
  expect(unrelatedStatusReads).toBe(0);
});
