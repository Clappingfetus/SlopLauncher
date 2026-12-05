export type Direction = "up" | "down" | "left" | "right";

/** Moves focus to the nearest element in a direction, by on-screen position. */
export function moveFocus(direction: Direction, selector: string, root: ParentNode = document) {
  const items = [...root.querySelectorAll<HTMLElement>(selector)].filter(
    (el) => !el.hasAttribute("disabled") && el.getClientRects().length > 0,
  );
  const current = document.activeElement as HTMLElement | null;
  if (!current || !items.includes(current)) {
    const first = items.find((el) => {
      const r = el.getBoundingClientRect();
      return r.bottom > 80 && r.top < innerHeight && r.right > 0 && r.left < innerWidth;
    });
    first?.focus();
    return !!first;
  }
  const from = current.getBoundingClientRect();
  const horizontal = direction === "left" || direction === "right";
  const sign = direction === "right" || direction === "down" ? 1 : -1;
  let best: HTMLElement | undefined;
  let bestScore = Infinity;
  for (const item of items) {
    if (item === current) continue;
    const to = item.getBoundingClientRect();
    const dx = to.left + to.width / 2 - (from.left + from.width / 2);
    const dy = to.top + to.height / 2 - (from.top + from.height / 2);
    const along = sign * (horizontal ? dx : dy);
    const across = Math.abs(horizontal ? dy : dx);
    // Left and right stay on their own row.
    if (along <= 4 || (horizontal && across > from.height / 2)) continue;
    const score = along + across * 3;
    if (score < bestScore) {
      best = item;
      bestScore = score;
    }
  }
  if (!best) return false;
  best.focus({ preventScroll: true });
  best.scrollIntoView({ block: "nearest", inline: "nearest" });
  return true;
}
