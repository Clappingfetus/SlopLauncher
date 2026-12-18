import { describe, expect, it } from "vitest";
import { preferProfile } from "./system-profile";
import type { EmulatorProfile } from "./emulation";

const p = (id: string, platform: string) => ({ id, platform }) as EmulatorProfile;

describe("system default emulator", () => {
  it("moves the chosen profile ahead of the others for that system only", () => {
    const list = [p("nes", "nes"), p("a", "snes"), p("b", "snes")];
    expect(preferProfile(list, "snes", "b").map((x) => x.id)).toEqual(["nes", "b", "a"]);
    expect(preferProfile(list, "snes", "a")).toBe(list);
    expect(preferProfile(list, "snes", "gone")).toBe(list);
  });
});
