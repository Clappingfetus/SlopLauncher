/** "Play next": saved game ids in the order the person lined them up. A game may
 * have several versions, so callers pass every id that stands for it. */
export function queuePosition(queue: string[], ids: string[]) {
  return queue.findIndex((entry) => ids.includes(entry));
}
export function toggleQueued(queue: string[], ids: string[], id: string) {
  return queuePosition(queue, ids) < 0
    ? [...queue, id]
    : queue.filter((entry) => !ids.includes(entry));
}
/** Moves among the games that still exist, stepping over removed ones. */
export function moveQueued(queue: string[], ids: string[], delta: -1 | 1, exists: (id: string) => boolean) {
  const at = queuePosition(queue, ids);
  let to = at + delta;
  while (to >= 0 && to < queue.length && !exists(queue[to])) to += delta;
  if (at < 0 || to < 0 || to >= queue.length) return queue;
  const next = [...queue];
  [next[at], next[to]] = [next[to], next[at]];
  return next;
}
export function queuedGames<T extends { id: string }>(
  queue: string[],
  games: T[],
  members: (id: string) => { id: string }[],
): T[] {
  const shown = new Map<string, T>();
  for (const game of games) {
    shown.set(game.id, game);
    for (const member of members(game.id)) shown.set(member.id, game);
  }
  return [...new Set(queue.map((id) => shown.get(id)).filter((g): g is T => !!g))];
}
