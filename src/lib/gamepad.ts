export type PadAction = "up" | "down" | "left" | "right" | "accept" | "back" | "play" | "search" | "previous" | "next" | "menu" | "pageup" | "pagedown" | "view";
// Standard mapping: A, B, X, Y, bumpers, Start and the d-pad.
const buttons: [number, PadAction][] = [
  [0, "accept"], [1, "back"], [2, "play"], [3, "search"], [4, "previous"], [5, "next"],
  [6, "pageup"], [7, "pagedown"], [8, "view"], [9, "menu"], [12, "up"], [13, "down"], [14, "left"], [15, "right"],
];

/** Polls controllers while one is connected; directions repeat when held. */
export function watchGamepads(act: (action: PadAction) => void) {
  if (typeof navigator === "undefined" || !navigator.getGamepads) return () => {};
  const held = new Map<PadAction, number>();
  let frame = 0;
  const poll = (now: number) => {
    const pads = [...navigator.getGamepads()].filter((pad): pad is Gamepad => !!pad);
    if (!pads.length) {
      frame = 0;
      return;
    }
    const down = new Set<PadAction>();
    for (const pad of pads) {
      for (const [index, action] of buttons) if (pad.buttons[index]?.pressed) down.add(action);
      const [x = 0, y = 0] = pad.axes;
      if (x < -0.6) down.add("left");
      if (x > 0.6) down.add("right");
      if (y < -0.6) down.add("up");
      if (y > 0.6) down.add("down");
    }
    // Ignore input meant for a game while this window is in the background.
    const focused = document.hasFocus();
    for (const action of down) {
      const due = held.get(action);
      const repeats = action === "up" || action === "down" || action === "left" || action === "right";
      if (due === undefined) {
        held.set(action, now + 400);
        if (focused) act(action);
      } else if (repeats && now >= due) {
        held.set(action, now + 130);
        if (focused) act(action);
      }
    }
    for (const action of held.keys()) if (!down.has(action)) held.delete(action);
    frame = requestAnimationFrame(poll);
  };
  const start = () => {
    if (!frame) frame = requestAnimationFrame(poll);
  };
  window.addEventListener("gamepadconnected", start);
  start();
  return () => {
    window.removeEventListener("gamepadconnected", start);
    cancelAnimationFrame(frame);
    frame = 0;
  };
}
