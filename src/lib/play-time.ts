export interface TrackedPlay {
  totalSeconds: number;
  sessionCount: number;
  lastSessionAt: number;
}
export function playTimeLabel(minutes: number) {
  if (minutes < 1) return "Less than a minute";
  if (minutes < 60) return `${Math.round(minutes)} min`;
  const hours = minutes / 60;
  return `${hours < 10 ? Math.round(hours * 10) / 10 : Math.round(hours)} h`;
}
/** The larger of Steam's total and what was timed here, which overlap. */
export function playMinutes(game: {
  steamActivity?: { totalMinutes?: number }[];
  trackedPlay?: TrackedPlay;
}): number | undefined {
  const steam = (game.steamActivity ?? []).reduce((sum, a) => sum + (a.totalMinutes ?? 0), 0);
  const minutes = Math.max(steam, (game.trackedPlay?.totalSeconds ?? 0) / 60);
  return minutes > 0 ? minutes : undefined;
}
