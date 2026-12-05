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
