/** Controller navigation: every big picture screen is a list of rows of items.
 * Left and right move inside a row; up and down change rows. */
export type Direction = "up" | "down" | "left" | "right";

export function nextPosition(
  rows: number[],
  row: number,
  column: number,
  direction: Direction,
  /** Where a row was last left; absent for grids, which keep the column. */
  remembered: (row: number) => number | undefined = () => undefined,
): [number, number] {
  if (direction === "left") return [row, Math.max(0, column - 1)];
  if (direction === "right") return [row, Math.min((rows[row] ?? 1) - 1, column + 1)];
  const step = direction === "up" ? -1 : 1;
  let target = row + step;
  while (target >= 0 && target < rows.length && !rows[target]) target += step;
  if (target < 0 || target >= rows.length) return [row, column];
  return [target, Math.min(rows[target] - 1, remembered(target) ?? column)];
}

const memory = new WeakMap<Element, number>();
const rowsOf = (root: ParentNode) =>
  [...root.querySelectorAll<HTMLElement>("[data-row]")]
    .map((element) => ({
      element,
      // A menu entry is its own one-item row.
      items: element.matches("[data-item]:not(:disabled)")
        ? [element]
        : [...element.querySelectorAll<HTMLElement>("[data-item]:not(:disabled)")],
    }))
    .filter((row) => row.items.length);

/** Moves focus inside `root`. Returns false at an edge. */
export function moveWithin(root: HTMLElement, direction: Direction): boolean {
  const rows = rowsOf(root);
  const active = document.activeElement as HTMLElement | null;
  const row = rows.findIndex((r) => r.items.includes(active!));
  if (row < 0) {
    focusItem(rows[0]?.items[0]);
    return !!rows.length;
  }
  const column = rows[row].items.indexOf(active!);
  memory.set(rows[row].element, column);
  const [r, c] = nextPosition(
    rows.map((x) => x.items.length),
    row,
    column,
    direction,
    (i) => {
      const { element, items } = rows[i];
      if (element.hasAttribute("data-grid")) return undefined;
      // A setting is entered on its current choice.
      const chosen = items.findIndex((item) => item.getAttribute("aria-pressed") === "true");
      return memory.get(element) ?? Math.max(0, chosen);
    },
  );
  if (r === row && c === column) return false;
  focusItem(rows[r].items[c]);
  return true;
}

export function focusItem(item: HTMLElement | undefined | null) {
  if (!item) return;
  item.focus({ preventScroll: true });
  item.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" });
  // Keep the row's heading and the neighbours in view, not just the item.
  const row = item.closest<HTMLElement>("[data-row]");
  if (row?.hasAttribute("data-center")) row.scrollIntoView({ block: "center", behavior: "smooth" });
  const track = item.closest<HTMLElement>("[data-track]");
  if (track) {
    const left = item.offsetLeft - track.clientWidth * 0.18;
    track.scrollTo({ left, behavior: "smooth" });
  }
}
