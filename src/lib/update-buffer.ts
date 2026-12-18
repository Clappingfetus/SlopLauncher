import type { Game } from "./types";

/** A change to one game. It returns the record unchanged if it no longer applies. */
export type GameChange = (game: Game) => Game;

/**
 * Collects scraper results and publishes them together. Publishing one result at
 * a time makes a large library rebuild every view many times a second.
 *
 * `get` shows each game with its waiting changes, so the scraper never sees an
 * older record than the one it just wrote. Changes are replayed onto whatever
 * the library holds now: edits made in the meantime are kept, and results for a
 * removed or rematched game are dropped.
 */
export class GameUpdateBuffer {
  private staged = new Map<
    string,
    { changes: GameChange[]; base?: Game; next?: Game }
  >();
  private timer: ReturnType<typeof setTimeout> | undefined;
  private published = 0;
  constructor(
    private options: {
      get: (id: string) => Game | undefined;
      publish: (changed: Map<string, Game>) => void;
      interval: number;
    },
  ) {}
  get(id: string): Game | undefined {
    const base = this.options.get(id);
    const entry = this.staged.get(id);
    if (!base || !entry) return base;
    if (entry.base !== base) {
      entry.base = base;
      entry.next = entry.changes.reduce((game, change) => change(game), base);
    }
    return entry.next;
  }
  stage(id: string, change: GameChange) {
    const current = this.get(id);
    if (!current) return;
    const next = change(current);
    if (next === current) return;
    const entry = this.staged.get(id) ?? { changes: [] };
    entry.changes.push(change);
    entry.base = this.options.get(id);
    entry.next = next;
    this.staged.set(id, entry);
    this.timer ??= setTimeout(
      () => this.flush(),
      Math.max(100, this.options.interval - (Date.now() - this.published)),
    );
  }
  flush() {
    clearTimeout(this.timer);
    this.timer = undefined;
    const changed = new Map<string, Game>();
    for (const id of this.staged.keys()) {
      const next = this.get(id);
      if (next && next !== this.options.get(id)) changed.set(id, next);
    }
    this.staged.clear();
    if (!changed.size) return;
    this.published = Date.now();
    this.options.publish(changed);
  }
  clear() {
    clearTimeout(this.timer);
    this.timer = undefined;
    this.staged.clear();
  }
}
