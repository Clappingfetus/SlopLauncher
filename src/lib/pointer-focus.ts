// Chromium keeps the keyboard focus ring on a dropdown after it is used with the
// mouse. Mark dropdowns reached by pointer so the ring is left to keyboard users.
export function installPointerFocus(root: Document = document) {
  const selectOf = (target: EventTarget | null) =>
    target instanceof Element ? target.closest("select") : null;
  root.addEventListener(
    "pointerdown",
    (event) => selectOf(event.target)?.setAttribute("data-pointer", ""),
    true,
  );
  const clear = (event: Event) => selectOf(event.target)?.removeAttribute("data-pointer");
  root.addEventListener("keydown", clear, true);
  root.addEventListener("focusout", clear, true);
}
