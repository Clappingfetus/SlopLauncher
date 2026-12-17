import { describe, expect, it } from "vitest";
import { detectSystem, looksLikeContainer, profileForFolder } from "./rom-folders";

describe("system detection from folder names", () => {
  it("understands full names, company names, front-end short names and LaunchBox names", () => {
    const cases: [string, string][] = [
      ["SNES", "snes"],
      ["Super Nintendo", "snes"],
      ["Super Nintendo Entertainment System", "snes"],
      ["sfc", "snes"],
      ["psx", "ps1"],
      ["Sony Playstation", "ps1"],
      ["Sony - PlayStation 2", "ps2"],
      ["playstation3", "ps3"],
      ["Nintendo 64", "n64"],
      ["n64", "n64"],
      ["Nintendo Game Boy Advance", "gba"],
      ["Game Boy Color", "gbc"],
      ["gamecube", "gamecube"],
      ["Nintendo GameCube", "gamecube"],
      ["gc", "gamecube"],
      ["Nintendo Wii U", "wiiu"],
      ["wiiu", "wiiu"],
      ["Nintendo Switch", "switch"],
      ["Sega Genesis", "genesis"],
      ["megadrive", "genesis"],
      ["Sega Mega Drive - Genesis", "genesis"],
      ["Sega CD", "segacd"],
      ["megacd", "segacd"],
      ["Sega Dreamcast", "dreamcast"],
      ["dc", "dreamcast"],
      ["Microsoft Xbox 360", "xbox360"],
      ["xbox", "xbox"],
      ["NEC TurboGrafx-16", "pcengine"],
      ["pcenginecd", "pcengine"],
      ["SNK Neo Geo AES", "neogeo"],
      ["Atari 2600", "atari2600"],
      ["MAME", "arcade"],
      ["mame2003", "arcade"],
      ["fbneo", "arcade"],
      ["Arcade", "arcade"],
      ["3DO Interactive Multiplayer", "3do"],
      ["Nintendo DS", "nds"],
      ["nds", "nds"],
      ["3ds", "n3ds"],
      ["SNES ROMs", "snes"],
      ["Roms - PS2", "ps2"],
      ["PSP (Sony)", "psp"],
      ["wonderswancolor", "wonderswan"],
      ["Commodore Amiga", "amiga"],
    ];
    for (const [name, id] of cases) expect([name, detectSystem(name)]).toEqual([name, id]);
  });
  it("leaves unclear names for the person to choose", () => {
    expect(detectSystem("Backups 2019")).toBeUndefined();
    expect(detectSystem("Misc")).toBeUndefined();
    expect(detectSystem("Other consoles")).toBeUndefined();
  });
  it("recognises folders that hold a folder per system", () => {
    expect(looksLikeContainer("Roms")).toBe(true);
    expect(looksLikeContainer("EmulationStation")).toBe(true);
    expect(looksLikeContainer("SNES")).toBe(false);
  });
  it("picks the saved profile, else one that serves the console", () => {
    const profiles = [
      { id: "a", name: "A", platform: "nes", kind: "custom", executable: "x", arguments: ["{game}"], extraPlatforms: ["snes"] },
      { id: "b", name: "B", platform: "snes", kind: "snes9x", executable: "x", arguments: ["{game}"] },
    ] as never[];
    expect(profileForFolder({ platform: "snes" }, profiles)?.id).toBe("a");
    expect(profileForFolder({ platform: "snes", profileId: "b" }, profiles)?.id).toBe("b");
    expect(profileForFolder({ platform: "ps1" }, profiles)).toBeUndefined();
  });
});
