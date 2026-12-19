import type { Copy } from "./types";

export interface TrackedPlay {
  totalSeconds: number;
  sessionCount: number;
  lastSessionAt: number;
}
/** Time a launcher, emulator or RetroAchievements recorded for one copy. */
export interface PlayRecord {
  copyId: string;
  ref: string;
  provider: "gog" | "epic" | "itch" | "retroarch" | "retroachievements";
  seconds: number;
  raId?: number;
}
export interface PlayPatch {
  gameId: string;
  records: PlayRecord[];
}
interface Played {
  copies?: Copy[];
  steamActivity?: { totalMinutes?: number }[];
  trackedPlay?: TrackedPlay;
  sourcePlay?: PlayRecord[];
}
export function playTimeLabel(minutes: number) {
  if (minutes < 1) return "Less than a minute";
  if (minutes < 60) return `${Math.round(minutes)} min`;
  const hours = minutes / 60;
  return `${hours < 10 ? Math.round(hours * 10) / 10 : Math.round(hours)} h`;
}
/** Records that still belong to the copy and achievement set they were read for. */
export function currentRecords(game: Played) {
  return (game.sourcePlay ?? []).filter((r) =>
    game.copies?.some(
      (c) =>
        c.id === r.copyId &&
        c.sourceId === r.ref &&
        (!r.raId || !c.emulation?.retroAchievementsGameId || c.emulation.retroAchievementsGameId === r.raId),
    ),
  );
}
const launcherMinutes = (game: Played) =>
  (game.steamActivity ?? []).reduce((sum, a) => sum + (a.totalMinutes ?? 0), 0) +
  currentRecords(game)
    .filter((r) => r.provider === "gog" || r.provider === "epic" || r.provider === "itch")
    .reduce((sum, r) => sum + r.seconds / 60, 0);
const trackedMinutes = (game: Played) => (game.trackedPlay?.totalSeconds ?? 0) / 60;

/** Minutes for one game across its versions. A store copy shows its launcher's
 * time, or ours when it has none. Emulated versions count as one game:
 * RetroAchievements first, else the longer of the emulator's time and ours. */
export function playMinutesAcross(versions: Played[]): number | undefined {
  let total = 0;
  const emulated: Played[] = [];
  for (const game of versions) {
    if (game.copies?.some((c) => c.source === "emulated")) emulated.push(game);
    else total += launcherMinutes(game) || trackedMinutes(game);
  }
  if (emulated.length) {
    const records = emulated.flatMap(currentRecords);
    const sum = (provider: string, key: (r: PlayRecord) => unknown) =>
      [...new Map(records.filter((r) => r.provider === provider).map((r) => [key(r), r.seconds])).values()]
        .reduce((a, b) => a + b, 0) / 60;
    const launcher = emulated.reduce((a, g) => a + launcherMinutes(g), 0);
    const achievements = sum("retroachievements", (r) => r.raId ?? r.copyId);
    const emulator = sum("retroarch", (r) => r.copyId);
    const tracked = emulated.reduce((a, g) => a + trackedMinutes(g), 0);
    total += achievements
      ? launcher + achievements
      : launcher
        ? launcher + emulator
        : Math.max(emulator, tracked);
  }
  return total > 0 ? total : undefined;
}
export function playMinutes(game: Played): number | undefined {
  return playMinutesAcross([game]);
}
