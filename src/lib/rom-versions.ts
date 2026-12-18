import { romKind } from "./console-view";
import type { Game, Settings } from "./types";

export const isRomGame = (game: Game) =>
  !!game.copies.length && game.copies.every((c) => !!c.emulation);

/** Whether the library shows one tile for the versions of an emulated game. */
export const groupsRomVersions = (settings: Settings) =>
  !settings.extras?.separateRomVersions;
export const groupsVersions = (settings: Settings) =>
  !!settings.hideDuplicateGames || groupsRomVersions(settings);

const bare = (text: string) =>
  text
    .replace(/\([^()]*\)|\[[^\]]*\]/g, " ")
    .replace(/, (The|A|An)\b/gi, "")
    .replace(/^\s*(the|a|an)\s+/i, "")
    .normalize("NFKC")
    .toLowerCase()
    .replace(/&/g, " and ")
    .replace(/['‘’]/g, "")
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim();

/** The game a ROM is a version of, so regions, translations and hacks line up. */
export function romBase(game: Game): string {
  const path = game.copies.find((c) => c.emulation)?.emulation?.gamePath ?? "";
  const file = path.split(/[\\/]/).pop() ?? "";
  // "Title Deluxe (Original Title modification)" names the game it changes.
  const changed = file.match(/\(([^()]+?) (?:modification|hack)\)/i)?.[1];
  return bare(changed && !/^(rom|a|the)$/i.test(changed) ? changed : game.title);
}

/** Which version a grouped tile starts on: an English or world original first. */
export function romRank(game: Game): number {
  const path = game.copies.find((c) => c.emulation)?.emulation?.gamePath ?? "";
  const kind = romKind(game);
  if (kind === "hack") return 4;
  if (kind === "translation") return 2;
  const name = path.split(/[\\/]/).pop() ?? "";
  if (/\((beta|proto|demo|sample)/i.test(name)) return 3;
  return /\((USA|US|U|World|Europe|E|En)[,)]/i.test(name) ? 0 : /\(Japan|\(J\)/i.test(name) ? 3 : 1;
}
