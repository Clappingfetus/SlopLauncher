import { writable } from "svelte/store";
import type { Game } from "./types";

/** What a store's own client is doing right now, read from its records. */
export interface ObservedDownload {
  copyId: string;
  source: string;
  sourceId: string;
  title: string;
  kind: "install" | "update";
  state: "active" | "queued" | "paused" | "pending";
  bytesDone: number | null;
  bytesTotal: number | null;
}

/** An install the user asked for here; the store's client does the work. */
export interface DownloadRequest {
  copyId: string;
  gameId: string;
  requestedAt: number;
}

export interface DownloadRow {
  copyId: string;
  gameId: string;
  title: string;
  source: string;
  sourceId: string;
  kind: "install" | "update";
  /** `waiting` means asked for, but the store has not shown it yet. */
  state: "active" | "queued" | "paused" | "pending" | "waiting";
  /** 0..1, or null when the store does not report progress. */
  progress: number | null;
  bytesDone: number | null;
  bytesTotal: number | null;
  /** The store can report real progress (as opposed to hand-off only). */
  tracked: boolean;
}

/** Requests the store never picked up are dropped after this long. */
export const REQUEST_TTL = 30 * 60 * 1000;

const order = { active: 0, queued: 1, waiting: 2, paused: 3, pending: 4 } as const;

export function progressOf(item: { bytesDone: number | null; bytesTotal: number | null }) {
  if (item.bytesDone === null || !item.bytesTotal) return null;
  return Math.max(0, Math.min(1, item.bytesDone / item.bytesTotal));
}

/**
 * Joins observed downloads and requests onto the current library by copy id.
 * Anything whose game has been removed or rematched drops out, so a late
 * result can never attach to a different game.
 */
export function mergeDownloads(
  observed: ObservedDownload[],
  requests: DownloadRequest[],
  games: Game[],
  now = Date.now(),
): DownloadRow[] {
  const byCopy = new Map<string, { game: Game; installed: boolean }>();
  for (const game of games)
    for (const copy of game.copies)
      if (copy.source !== "emulated" && copy.source !== "manual")
        byCopy.set(copy.id, { game, installed: copy.installed });
  const rows: DownloadRow[] = [];
  const seen = new Set<string>();
  for (const item of observed) {
    const owner = byCopy.get(item.copyId);
    if (!owner || seen.has(item.copyId)) continue;
    seen.add(item.copyId);
    rows.push({
      copyId: item.copyId,
      gameId: owner.game.id,
      title: owner.game.title,
      source: item.source,
      sourceId: item.sourceId,
      kind: item.kind,
      state: item.state,
      progress: progressOf(item),
      bytesDone: item.bytesDone,
      bytesTotal: item.bytesTotal,
      tracked: true,
    });
  }
  for (const request of requests) {
    const owner = byCopy.get(request.copyId);
    if (!owner || seen.has(request.copyId) || owner.installed) continue;
    if (now - request.requestedAt > REQUEST_TTL) continue;
    seen.add(request.copyId);
    const copy = owner.game.copies.find((c) => c.id === request.copyId)!;
    rows.push({
      copyId: request.copyId,
      gameId: owner.game.id,
      title: owner.game.title,
      source: copy.source,
      sourceId: copy.sourceId,
      kind: "install",
      state: "waiting",
      progress: null,
      bytesDone: null,
      bytesTotal: null,
      tracked: copy.source === "steam",
    });
  }
  return rows.sort(
    (a, b) => order[a.state] - order[b.state] || a.title.localeCompare(b.title),
  );
}

/** Rows that are actually in flight, for badges and the sidebar count. */
export const inFlight = (rows: DownloadRow[]) =>
  rows.filter((row) => row.state !== "pending" && row.state !== "paused");

export const downloadRows = writable<ReadonlyMap<string, DownloadRow>>(new Map());
export function publishDownloads(rows: DownloadRow[]) {
  const next = new Map(rows.map((row) => [row.gameId, row] as const));
  downloadRows.update((current) => {
    if (
      current.size === next.size &&
      [...next].every(([id, row]) => JSON.stringify(current.get(id)) === JSON.stringify(row))
    )
      return current;
    return next;
  });
}

export function formatBytes(bytes: number | null) {
  if (bytes === null) return "";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  return `${value >= 10 || unit === 0 ? Math.round(value) : value.toFixed(1)} ${units[unit]}`;
}

export const stateLabel: Record<DownloadRow["state"], string> = {
  active: "Downloading",
  queued: "Queued",
  paused: "Paused",
  pending: "Update available",
  waiting: "Waiting for store",
};
