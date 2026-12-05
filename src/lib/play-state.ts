import { writable } from "svelte/store";
/** Games being started or currently timed, for cover and button feedback. */
export const playStates = writable<ReadonlyMap<string, "launching" | "running">>(new Map());
export function setPlayState(id: string, state?: "launching" | "running") {
  playStates.update((current) => {
    if (current.get(id) === state) return current;
    const next = new Map(current);
    if (state) next.set(id, state);
    else next.delete(id);
    return next;
  });
}
