import { describe, expect, it } from "vitest";
import { versionLibrary } from "./versions";
import { romBase } from "./rom-versions";
import type { Game, Settings } from "./types";

const rom = (id: string, title: string, file: string, platform = "nes") =>
  ({
    id,
    title,
    genres: [],
    screenshots: [],
    preferredCopy: id,
    copies: [
      {
        id,
        source: "emulated",
        sourceId: id,
        installed: true,
        emulation: { platform, profileId: "p", gamePath: `E:\\Roms\\${file}` },
      },
    ],
  }) as unknown as Game;
const settings = (extra: Partial<Settings> = {}) => extra as Settings;

describe("ROM version grouping", () => {
  const games = [
    rom("jp", "Metroid", "Metroid (Japan).fds"),
    rom("us", "Metroid", "Metroid (USA).nes"),
    rom("hack", "Metroid Deluxe", "[ROM Hacks]\\Metroid Deluxe (Metroid modification).nes"),
    rom("two", "Metroid II", "Metroid II (USA).nes"),
    rom("gb", "Metroid", "Metroid (World).gb", "gb"),
  ];
  it("shows one tile per game and system, starting on the English original", () => {
    const index = versionLibrary(games, settings());
    const shown = index.collapse(games);
    expect(shown.map((g) => g.id).sort()).toEqual(["gb", "two", "us"]);
    expect(index.count(games)).toBe(3);
    expect(index.versions("hack").map((v) => v.game.id)).toEqual(["jp", "us", "hack"]);
  });
  it("shows the version chosen for a filtered view, and every file when turned off", () => {
    const index = versionLibrary(games, settings());
    expect(index.collapse([games[2]]).map((g) => g.id)).toEqual(["hack"]);
    const off = versionLibrary(games, settings({ extras: { separateRomVersions: true } }));
    expect(off.collapse(games)).toHaveLength(5);
  });
  it("leaves PC duplicates alone unless they are hidden", () => {
    const pc = ["a", "b"].map((id, i) => ({
      id,
      title: "Portal",
      copies: [{ id, source: i ? "gog" : "steam", sourceId: id }],
    })) as unknown as Game[];
    expect(versionLibrary(pc, settings()).collapse(pc)).toHaveLength(2);
  });
  it("reads the base title without region tags or articles", () => {
    expect(romBase(rom("x", "Legend of Zelda, The (USA)", "z.nes"))).toBe("legend of zelda");
  });
});
