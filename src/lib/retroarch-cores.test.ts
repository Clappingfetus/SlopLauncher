import { describe, expect, it } from "vitest";
import { analyzeCores, coreProfile, hasRetroArchProfile, otherCores } from "./retroarch-cores";

describe("RetroArch core setup", () => {
  it("picks the best installed core and suggests cores for the rest", () => {
    const r = analyzeCores(["MGBA_libretro.dll", "gambatte_libretro.dll"], ["gb", "gba", "snes", "ps3"]);
    expect(r.ready.map((x) => [x.platform, x.core.name])).toEqual([["gb", "Gambatte"], ["gba", "mGBA"]]);
    expect(r.missing.map((x) => x.platform)).toEqual(["snes"]);
    expect(r.missing[0].suggested[0].name).toBe("Snes9x");
  });
  it("builds a profile that points at the scanned core folder", () => {
    const p = coreProfile({ executable: "C:\\RA\\retroarch.exe" }, "snes", { file: "snes9x_libretro.dll", name: "Snes9x" }, "C:\\RA\\cores\\", "Super Nintendo");
    expect(p.corePath).toBe("C:\\RA\\cores\\snes9x_libretro.dll");
    expect(p.arguments).toContain("{core}");
    expect(hasRetroArchProfile([p], "snes")).toBe(true);
    expect(hasRetroArchProfile([p], "gba")).toBe(false);
  });
  it("reports cores it has no recommendation for", () => {
    expect(otherCores(["snes9x_libretro.dll", "weird_libretro.dll"])).toEqual(["weird_libretro.dll"]);
  });
});
