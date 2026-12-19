import { describe, expect, it } from "vitest";
import { hasPlatformSwitch, onPlatform, platformCopyMatcher } from "./platform-view";
import type { Copy, Game } from "./types";

const copy = (source: Copy["source"]): Copy => ({
  id: source,
  source,
  sourceId: "1",
  installed: true,
});
const game = (...copies: Copy[]) => ({ copies }) as Game;

describe("platform view", () => {
  it("sorts games by where their copies run", () => {
    const pc = game(copy("steam"));
    const rom = game(copy("emulated"));
    const both = game(copy("steam"), copy("emulated"));
    expect([pc, rom, both].map((g) => onPlatform(g, "pc"))).toEqual([true, false, true]);
    expect([pc, rom, both].map((g) => onPlatform(g, "emulated"))).toEqual([false, true, true]);
    expect([pc, rom, both].every((g) => onPlatform(g, "both"))).toBe(true);
  });
  it("narrows copies only when one side is chosen", () => {
    expect(platformCopyMatcher("both")).toBeUndefined();
    expect(platformCopyMatcher("pc")!(copy("manual"))).toBe(true);
    expect(platformCopyMatcher("emulated")!(copy("manual"))).toBe(false);
  });
  it("is offered on the library, recent, favorite and collection views", () => {
    expect(["all", "recent", "favorites", "collection:a"].every((f) => hasPlatformSwitch(f as never))).toBe(true);
    expect(["steam", "emulated", "hidden"].some((f) => hasPlatformSwitch(f as never))).toBe(false);
  });
});
