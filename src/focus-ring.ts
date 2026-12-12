/**
 * The focus ring where the page moves focus after a menu command (decision 0007). The menu's keys reach the core, not
 * the page, so after a click WebKit's `:focus-visible` doesn't match the element the page then focuses. The page marks
 * that element with this attribute, and the style sheet draws the same ring for the mark as for `:focus-visible`.
 */
export const RING_MARK = "data-focus-ring";

/** The element with the mark, if any: at most one has it. */
let marked: HTMLElement | null = null;

/** Takes the mark off, as the next pointer press does. */
function clear() {
  marked?.removeAttribute(RING_MARK);
  marked = null;
  document.removeEventListener("pointerdown", clear, true);
  document.removeEventListener("focusin", moveOn, true);
}

/** Takes the mark off as another element takes focus. The marked one taking it again, as the window comes back, doesn't. */
function moveOn(event: FocusEvent) {
  if (event.target !== marked) clear();
}

/**
 * Focuses `element` and marks it for the ring, until the next pointer press or until focus moves on. The body never
 * takes the mark, nor does an element that couldn't take focus. The shell, the rest of the page itself, would take it
 * here: the one caller that can focus it, Settings closing in `App.tsx`, doesn't pass it in.
 */
export function focusWithRing(element: HTMLElement | null | undefined) {
  if (!element) return;
  element.focus();
  if (document.activeElement !== element || element === document.body) return;
  clear();
  marked = element;
  element.setAttribute(RING_MARK, "");
  document.addEventListener("pointerdown", clear, true);
  document.addEventListener("focusin", moveOn, true);
}
