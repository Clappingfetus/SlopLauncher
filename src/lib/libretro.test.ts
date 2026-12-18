import { describe, expect, it } from "vitest";
import { createGapPolicy, gapProviderEnabled } from "./gaps";
import { presentGame } from "./enrichment";
import { identity } from "./enrichment-identity";
import { baselineMetadata, needsDiscovery } from "./metadata-scan";
import type { Game, ProviderId, ProviderStatus } from "./types";

const status = { revision: 3 } as ProviderStatus;
const late = (): Game => ({
  id: "late-rom",
  title: "Homebrew Quest",
  copies: [
    {
      id: "emulated:late-rom",
      source: "emulated",
      sourceId: "late-rom",
      installed: true,
      emulation: { platform: "snes", profileId: "p", gamePath: "C:\\roms\\q.sfc" },
    },
  ],
  genres: [],
  screenshots: [],
  favorite: false,
  status: "unplayed",
  notes: "",
  addedAt: 1,
});
function found(game: Game, provider: ProviderId, cover: string, revision = 0): Game {
  return {
    ...game,
    enrichment: {
      ...game.enrichment,
      [provider]: {
        status: "ready",
        checkedAt: 1,
        nextCheckAt: 2,
        fingerprint: identity(game, provider, revision),
        data: { cover },
      },
    },
  };
}

describe("emulated box art", () => {
  it("looks up new ROMs without any connected service, but keeps the player's art", () => {
    const enabled = createGapPolicy();
    expect(enabled(late(), "libretro", status)).toBe(true);
    expect(gapProviderEnabled(late(), "libretro", status)).toBe(true);
    for (const game of [
      { ...late(), cover: "local" },
      { ...late(), metadataLocked: true },
    ])
      expect(enabled(game, "libretro", status)).toBe(false);
  });
  it("prefers archive box art over IGDB and drops it after a rename", () => {
    const igdbOnly = found(late(), "igdb", "igdb-cover", 3);
    expect(presentGame(igdbOnly, 3).cover).toBe("igdb-cover");
    const both = found(igdbOnly, "libretro", "archive-cover");
    expect(presentGame(both, 3).cover).toBe("archive-cover");
    expect(presentGame({ ...both, cover: "mine" }, 3).cover).toBe("mine");
    expect(presentGame({ ...both, title: "Other" }, 3).cover).toBeUndefined();
  });
  it("gives libraries scanned before this source one lookup", () => {
    const old = baselineMetadata(late());
    expect(needsDiscovery(old, "libretro")).toBe(true);
    expect(needsDiscovery(old, "igdb")).toBe(false);
  });
});
