import type { Game } from "./types";

/** The ROM or disc file behind an emulated game, such as "sf2.zip". */
export function romFile(game: Game): string | undefined {
  const copy =
    game.copies.find((c) => c.id === game.preferredCopy && c.emulation) ??
    game.copies.find((c) => c.emulation);
  return copy?.emulation?.gamePath.split(/[\\/]/).pop() || undefined;
}
/** A ROM file name as a search phrase: without its extension and dump tags. */
export function searchName(file: string): string {
  const stem = file.replace(/\.[^.]+$/, "");
  const name = stem
    .replace(/\([^()]*\)|\[[^[\]]*\]/g, " ")
    .replace(/_/g, " ")
    .replace(/\s+/g, " ")
    .trim()
    // "Legend of Zelda, The - A Link to the Past" reads better with the article first.
    .replace(/^([^-]+?), (The|A|An)\b/i, "$2 $1");
  return name || stem;
}
/** The name the launcher shows. The stored title stays as the identity for lookups. */
export function shownTitle(game: Game): string {
  const file = game.preferFileName ? romFile(game) : undefined;
  return file ? file.replace(/\.[^.]+$/, "") : game.title;
}
export function hoverTitle(game: Game): string {
  const file = romFile(game);
  return file ? `${game.title}\n${file}` : game.title;
}
/** Games that exist here only as emulator files can be removed rather than uninstalled. */
export function emulatedOnly(game: Game): boolean {
  return game.copies.length > 0 && game.copies.every((c) => c.source === "emulated");
}
