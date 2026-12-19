import type { Game } from "./types";

export interface DetailDraft {
  title: string;
  description: string;
  developer: string;
  publisher: string;
  /** yyyy-mm-dd, or empty. */
  released: string;
  genres: string;
}
export function detailDraft(game: Game): DetailDraft {
  return {
    title: game.title,
    description: game.description ?? "",
    developer: game.developer ?? "",
    publisher: game.publisher ?? "",
    released:
      game.releasedAt === undefined ? "" : new Date(game.releasedAt).toISOString().slice(0, 10),
    genres: game.genres.join(", "),
  };
}
/** Only what the person changed is written, so untouched fields keep following
 * the metadata sources. Clearing a field hands it back to them. */
export function detailPatch(
  stored: Game,
  before: DetailDraft,
  after: DetailDraft,
): Partial<Game> {
  const patch: Partial<Game> = {};
  const edited = new Set(stored.editedFields);
  const changed = (key: keyof DetailDraft) => after[key].trim() !== before[key].trim();
  const mark = (field: string, set: boolean) => (set ? edited.add(field) : edited.delete(field));
  const title = after.title.trim();
  if (title && changed("title")) {
    patch.title = title;
    patch.titleOverride = true;
  }
  for (const key of ["description", "developer", "publisher"] as const)
    if (changed(key)) {
      const value = after[key].trim();
      patch[key] = value || undefined;
      mark(key, !!value);
    }
  if (changed("genres")) {
    patch.genres = [...new Set(after.genres.split(",").map((g) => g.trim()).filter(Boolean))].slice(0, 20);
    mark("genres", !!patch.genres.length);
  }
  if (changed("released")) {
    const at = after.released ? Date.parse(`${after.released}T00:00:00Z`) : NaN;
    patch.releasedAt = Number.isFinite(at) && at >= 0 ? at : undefined;
    patch.year = patch.releasedAt === undefined ? undefined : new Date(at).getUTCFullYear();
    mark("releasedAt", patch.releasedAt !== undefined);
  }
  if (Object.keys(patch).length) patch.editedFields = [...edited];
  return patch;
}
/** Drops hand-edited fields from an automatic update. */
export function keepEdits(game: Game, patch: Partial<Game>): Partial<Game> {
  if (!game.editedFields?.length) return patch;
  const next = { ...patch };
  for (const field of game.editedFields) {
    delete next[field as keyof Game];
    if (field === "releasedAt") delete next.year;
  }
  return next;
}
