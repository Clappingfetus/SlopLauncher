import { preferredCopy } from "./library";
import { needsDiscovery } from "./metadata-scan";
import type { Game } from "./types";

/** Systems whose game files can be identified; matches `ra_hash::supported`. */
const hashable = new Set([
  "nes", "snes", "n64", "gb", "gbc", "gba", "genesis", "mastersystem", "gamegear", "sega32x",
  "virtualboy", "colecovision", "ngp", "wonderswan", "atari2600", "atari7800", "lynx", "pcengine",
  "arcade", "ps1", "ps2", "psp", "dreamcast",
]);

/** An emulated game that still needs its achievement set found. */
export function needsRetroMatch(game: Game) {
  const emulation = preferredCopy(game)?.source === "emulated" ? preferredCopy(game)?.emulation : undefined;
  return !!emulation && !emulation.retroAchievementsGameId && hashable.has(emulation.platform);
}

/** One automatic try per game identity, again if the service could not answer,
 * so unlinking a game by hand sticks. */
export function retroMatchDue(game: Game) {
  return (
    needsRetroMatch(game) &&
    (needsDiscovery(game, "retroachievements") || game.enrichment?.retroachievements?.status === "unavailable")
  );
}

export function retroMatchId(data: unknown): number | undefined {
  const id = (data as { retroMatch?: { gameId?: unknown } } | undefined)?.retroMatch?.gameId;
  return typeof id === "number" && id > 0 ? id : undefined;
}
