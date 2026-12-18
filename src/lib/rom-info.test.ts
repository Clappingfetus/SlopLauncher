import { describe, expect, it } from "vitest";
import { romInfo } from "./rom-info";
import type { Game } from "./types";

const rom = (file: string) =>
  Object.fromEntries(
    romInfo({ copies: [{ id: "a", emulation: { gamePath: `E:\\r\\${file}` } }] } as unknown as Game),
  );

describe("file details", () => {
  it("reads region, language and format", () => {
    expect(rom("Metroid (USA, Europe) (En,Fr) (Rev A).nes")).toEqual({
      Version: "Original release",
      Region: "USA, Europe",
      Language: "English, French",
      Revision: "Rev A",
      Format: "NES",
    });
  });
  it("credits translations and names the game a hack changes", () => {
    const t = rom("Sweet Home (Japan) [T-En by TheSiege v2.0] [Add by GAFF v1.0] [n].zip");
    expect(t.Version).toBe("Fan translation");
    expect(t.Translation).toBe("English by TheSiege, v2.0");
    expect(t["Extra patches"]).toBe("GAFF v1.0");
    const h = rom("Metroid Deluxe (Metroid modification) (1.1).nes");
    expect([h.Version, h["Based on"], h.Revision]).toEqual(["ROM hack", "Metroid", "1.1"]);
  });
});
