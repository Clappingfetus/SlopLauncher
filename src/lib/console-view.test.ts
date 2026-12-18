import { describe, expect, it } from "vitest";
import { consoleCounts, inConsoleView, romKind } from "./console-view";
import type { Game } from "./types";

const rom = (gamePath: string, platform = "nes") =>
  ({ copies: [{ id: gamePath, emulation: { platform, gamePath } }] }) as unknown as Game;

describe("emulated section views", () => {
  it("tells originals, translations and hacks apart from naming", () => {
    expect(romKind(rom("E:\\Roms\\NES\\Metroid (USA).nes"))).toBe("original");
    expect(romKind(rom("E:\\Roms\\NES\\Jesus (Japan) [T-En by Someone v1].nes"))).toBe("translation");
    expect(romKind(rom("E:\\Roms\\NES\\[Translations]\\Doki (Japan).zip"))).toBe("translation");
    expect(romKind(rom("E:\\Roms\\NES\\[ROM Hacks]\\Celeste.zip"))).toBe("hack");
    expect(romKind(rom("E:\\Roms\\NES\\Metroid Deluxe (Metroid modification) (1.1).nes"))).toBe("hack");
    expect(romKind(rom("E:\\Roms\\NES\\Gimmick! (Hack).nes"))).toBe("hack");
    expect(romKind(rom("E:\\Roms\\NES\\.hack - Infection (USA).iso"))).toBe("original");
    expect(romKind({ copies: [{ id: "pc" }] } as unknown as Game)).toBeUndefined();
  });
  it("counts systems and filters by system and version", () => {
    const games = [rom("a.nes"), rom("b.cue", "ps1"), rom("c.cue", "ps1")];
    expect(consoleCounts(games).map((c) => [c.id, c.count])).toEqual([["ps1", 2], ["nes", 1]]);
    expect(games.filter((g) => inConsoleView(g, "ps1", ""))).toHaveLength(2);
    expect(games.filter((g) => inConsoleView(g, "nes", "hack"))).toHaveLength(0);
    expect(games.filter((g) => inConsoleView(g, "", "original"))).toHaveLength(3);
  });
});
