// Back and forward across pages, like a browser. Views are plain snapshots.
export interface View {
  page: "home" | "library" | "settings" | "setup" | "stats" | "store" | "downloads";
  filter: string;
  shelf: string | null;
  gameId: string | null;
}
const same = (a: View, b: View) =>
  a.page === b.page &&
  a.gameId === b.gameId &&
  (a.page !== "library" || (a.filter === b.filter && a.shelf === b.shelf));

export function createViewHistory(limit = 100) {
  let views: View[] = [];
  let index = -1;
  return {
    record(view: View) {
      if (index >= 0 && same(views[index], view)) {
        views[index] = view;
        return;
      }
      views = [...views.slice(0, index + 1), view].slice(-limit);
      index = views.length - 1;
    },
    /** Moves one step, skipping views whose game or collection has gone. */
    step(delta: 1 | -1, valid: (view: View) => boolean = () => true) {
      let next = index + delta;
      while (next >= 0 && next < views.length) {
        if (valid(views[next]) && !same(views[next], views[index])) {
          index = next;
          return views[next];
        }
        next += delta;
      }
    },
  };
}
