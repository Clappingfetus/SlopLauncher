import type { Copy, Game } from "./types";
import { gameContextIdentity } from "./versions";

const supported = new Set(["steam", "epic", "gog", "itch", "amazon"]);
const key = (gameId: string, copyId: string) =>
  JSON.stringify([gameId, copyId]);
const identity = (copy: Copy) =>
  JSON.stringify([
    copy.source,
    copy.sourceId,
    copy.installPath,
    copy.executable,
  ]);
export interface InstallWatch {
  gameId: string;
  copyId: string;
  source: string;
  sourceId: string;
  fingerprint: string;
  addedAt: number;
  startedAt: number;
}
interface InstallProbe {
  watch: InstallWatch;
  gameIdentity: string;
}

// Session-only evidence checks. No startup scans, download estimates, or timer per game.
export class InstallationWatch {
  private jobs = new Map<string, InstallWatch>();
  constructor(private readonly getGame: (id: string) => Game | undefined) {}

  start(game: Game, copy: Copy, now = Date.now()) {
    if (copy.installed || !supported.has(copy.source)) return;
    this.jobs.set(key(game.id, copy.id), {
      gameId: game.id,
      copyId: copy.id,
      source: copy.source,
      sourceId: copy.sourceId,
      fingerprint: identity(copy),
      addedAt: game.addedAt,
      startedAt: now,
    });
  }
  clear() {
    this.jobs.clear();
  }
  pending(now = Date.now()) {
    const probes: InstallProbe[] = [];
    for (const [key, job] of this.jobs) {
      const game = this.getGame(job.gameId),
        copy = game?.copies.find((c) => c.id === job.copyId);
      if (
        !game ||
        !copy ||
        copy.installed ||
        game.addedAt !== job.addedAt ||
        identity(copy) !== job.fingerprint ||
        now - job.startedAt >= 2 * 60 * 60_000
      ) {
        this.jobs.delete(key);
      } else {
        probes.push({ watch: job, gameIdentity: gameContextIdentity(game, copy) });
      }
    }
    return probes;
  }
  apply(
    games: Game[],
    discovered: Game[],
    requested: InstallProbe[],
    now = Date.now(),
  ) {
    const current = new Map(
      this.pending(now).map(({ watch, gameIdentity }) => [watch, gameIdentity]),
    );
    if (!discovered.length) return games;
    const active = requested.filter(
      ({ watch, gameIdentity }) => current.get(watch) === gameIdentity,
    );
    if (!active.length) return games;

    // A source scan reports all installations. Retain only evidence that can
    // satisfy a still-current watch, keyed by the source's own catalog ID.
    const evidence = new Map<string, Map<string, Copy | undefined>>();
    for (const { watch } of active) {
      let byId = evidence.get(watch.source);
      if (!byId) {
        byId = new Map();
        evidence.set(watch.source, byId);
      }
      byId.set(watch.sourceId, undefined);
    }
    for (const game of discovered) {
      for (const copy of game.copies) {
        const byId = evidence.get(copy.source);
        if (byId?.has(copy.sourceId) && copy.installed && copy.available !== false)
          byId.set(copy.sourceId, copy);
      }
    }

    const updates = new Map<string, Map<string, Copy>>();
    for (const { watch: job } of active) {
      const found = evidence.get(job.source)?.get(job.sourceId);
      if (!found) continue;
      let copies = updates.get(job.gameId);
      if (!copies) {
        copies = new Map();
        updates.set(job.gameId, copies);
      }
      copies.set(job.copyId, found);
      this.jobs.delete(key(job.gameId, job.copyId));
    }
    if (!updates.size) return games;
    let changed = false;
    const result = games.map((game) => {
      const updatesForGame = updates.get(game.id);
      if (!updatesForGame) return game;
      let updated = false;
      const copies = game.copies.map((copy) => {
        const found = updatesForGame.get(copy.id);
        if (!found) return copy;
        changed = updated = true;
        return {
          ...copy,
          installed: true,
          available: true,
          installPath: found.installPath,
          executable: found.executable ?? copy.executable,
          installSizeBytes: found.installSizeBytes,
          launchUrl: found.launchUrl ?? copy.launchUrl,
        };
      });
      return updated ? { ...game, copies } : game;
    });
    return changed ? result : games;
  }
}
