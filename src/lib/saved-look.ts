// The theme lives in the library, which loads after the window opens. Remember the
// last look here so the startup animation is drawn in it from the first frame.
import { applyTheme } from "./themes";

const key = "sloplauncher.look";

export function showLook(root: HTMLElement, theme: unknown, accent?: unknown) {
  applyTheme(root, theme, accent);
  try {
    localStorage.setItem(key, JSON.stringify({ theme, accent }));
  } catch {
    // Without storage the next start simply opens in the default theme.
  }
}

export function restoreLook(root: HTMLElement) {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? "null");
    if (saved) applyTheme(root, saved.theme, saved.accent);
  } catch {
    // A damaged entry is ignored and rewritten once the library loads.
  }
}
