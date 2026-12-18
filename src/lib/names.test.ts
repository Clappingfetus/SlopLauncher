import { describe, expect, it } from "vitest";
import { emulatedOnly, hoverTitle, romFile, shownTitle, searchName } from "./names";
import { sortGames } from "./library";
import { searchIndex } from "./search-index";
import { quickMatches } from "./quick";
import type { Game } from "./types";

const game = (id: string, title: string, path?: string, extra: Partial<Game> = {}) =>
  ({
    id, title, genres: [], screenshots: [], addedAt: 1,
    copies: [{ id, source: path ? "emulated" : "manual", emulation: path ? { platform: "arcade", gamePath: path } : undefined }],
    ...extra,
  }) as unknown as Game;

describe("emulated game names", () => {
  const sf = game("a", "Street Fighter II", "E:\\Roms\\Arcade\\sf2.zip");
  it("shows the file on hover without changing the title", () => {
    expect(romFile(sf)).toBe("sf2.zip");
    expect(hoverTitle(sf)).toBe("Street Fighter II\nsf2.zip");
    expect(hoverTitle(game("b", "A PC game"))).toBe("A PC game");
  });
  it("uses the file name everywhere it is preferred, and goes back", () => {
    const renamed = { ...sf, preferFileName: true };
    expect(shownTitle(renamed)).toBe("sf2");
    expect(renamed.title).toBe("Street Fighter II");
    expect(hoverTitle(renamed)).toBe("Street Fighter II\nsf2.zip");
    expect(shownTitle({ ...renamed, preferFileName: undefined })).toBe("Street Fighter II");
    expect(shownTitle(game("b", "A PC game", undefined, { preferFileName: true }))).toBe("A PC game");
    const other = game("c", "Metal Slug");
    expect(sortGames([renamed, other], "title").map((g) => g.id)).toEqual(["c", "a"]);
    expect(sortGames([sf, other], "title").map((g) => g.id)).toEqual(["c", "a"]);
    expect(sortGames([{ ...sf, preferFileName: true }, game("d", "Tetris")], "title")[0].id).toBe("a");
    expect(quickMatches([renamed], "sf2")).toHaveLength(1);
  });
  it("finds a game by its title or file name", () => {
    expect(searchIndex(sf).text).toContain("sf2");
    expect(searchIndex(sf).text).toContain("street fighter");
  });
  it("only offers removal when every copy is emulated", () => {
    expect(emulatedOnly(sf)).toBe(true);
    expect(emulatedOnly({ ...sf, copies: [...sf.copies, { source: "steam" } as never] })).toBe(false);
  });
});

it("turns a ROM file name into a search phrase", () => {
  expect(searchName("Sweet Home (Japan) [T-En by TheSiege v2.0] [n].sfc")).toBe("Sweet Home");
  expect(searchName("Legend of Zelda, The - A Link to the Past (USA).sfc")).toBe("The Legend of Zelda - A Link to the Past");
  expect(searchName("Super_Metroid.smc")).toBe("Super Metroid");
  expect(searchName("[BIOS].bin")).toBe("[BIOS]");
});
