import type { Game } from "./types";

export interface DriveItem {
  game: Game;
  bytes?: number;
}
export interface Drive {
  /** "C:", "\\server\share" or "" when the copy records no folder. */
  root: string;
  bytes: number;
  unsized: number;
  items: DriveItem[];
}
export function driveOf(path: string | undefined) {
  const value = path?.trim().replace(/\//g, "\\") ?? "";
  const letter = /^([a-z]):\\?/i.exec(value);
  if (letter) return `${letter[1].toUpperCase()}:`;
  return /^\\\\[^\\?]+\\[^\\]+/.exec(value)?.[0] ?? "";
}
/** Installed copies grouped by drive. A folder shared by two entries counts once. */
export function driveUsage(games: Game[]): Drive[] {
  const drives = new Map<string, Drive>();
  const counted = new Set<string>();
  for (const game of games)
    for (const copy of game.copies) {
      if (!copy.installed || copy.available === false) continue;
      const path = copy.emulation?.gamePath ?? copy.installPath ?? copy.executable;
      const key = path?.toLowerCase() ?? `${copy.source}:${copy.sourceId}:${game.id}`;
      if (counted.has(key)) continue;
      counted.add(key);
      const root = driveOf(path);
      let drive = drives.get(root);
      if (!drive) drives.set(root, (drive = { root, bytes: 0, unsized: 0, items: [] }));
      const bytes = copy.installSizeBytes && copy.installSizeBytes > 0 ? copy.installSizeBytes : undefined;
      if (bytes) drive.bytes += bytes;
      else drive.unsized++;
      drive.items.push({ game, bytes });
    }
  for (const drive of drives.values())
    drive.items.sort(
      (a, b) => (b.bytes ?? 0) - (a.bytes ?? 0) || a.game.title.localeCompare(b.game.title),
    );
  // Unknown location goes last.
  return [...drives.values()].sort(
    (a, b) => Number(!a.root) - Number(!b.root) || a.root.localeCompare(b.root),
  );
}
export function sizeLabel(bytes: number) {
  const gib = bytes / 1024 ** 3;
  if (gib >= 1024) return `${(gib / 1024).toFixed(2)} TB`;
  if (gib >= 1) return `${gib.toFixed(1)} GB`;
  return `${Math.max(1, Math.round(bytes / 1024 ** 2))} MB`;
}
