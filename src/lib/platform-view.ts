import { isEmulated } from "./artwork";
import type { Copy, Game } from "./types";
import type { Filter } from "./library";
import { isCollectionFilter } from "./collections";

export type PlatformView = "both" | "pc" | "emulated";
export const platformViews: [PlatformView, string][] = [
  ["pc", "PC"],
  ["emulated", "Emulated"],
  ["both", "Both"],
];

const emulatedCopy = (copy: Copy) => copy.source === "emulated" || !!copy.emulation;

export function platformCopyMatcher(view: PlatformView) {
  if (view === "both") return undefined;
  return (copy: Copy) => emulatedCopy(copy) === (view === "emulated");
}

/** A game with both kinds of copy belongs to both views. */
export function onPlatform(game: Game, view: PlatformView): boolean {
  if (view === "both") return true;
  if (view === "emulated") return isEmulated(game);
  return !game.copies.length || game.copies.some((copy) => !emulatedCopy(copy));
}

/** Source and Hidden views keep their own scope; the switch is not shown there. */
export function hasPlatformSwitch(filter: Filter): boolean {
  return (
    filter === "all" ||
    filter === "recent" ||
    filter === "favorites" ||
    isCollectionFilter(filter)
  );
}
