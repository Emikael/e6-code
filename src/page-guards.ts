/** Where the user types: a field, a text area, or editable content. Its right-click keeps the text menu. */
const EDITABLE =
  'input, textarea, [contenteditable]:not([contenteditable="false"])';

function inEditable(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest(EDITABLE) !== null;
}

/**
 * Makes the page behave like a Mac app's window, not a web page (BD-002), and returns a function that removes what it
 * added. A dropped file or link never replaces the page, in every build. In a release build, right-click shows no web
 * page menu (such as Reload or Inspect Element), except in a field the user types in, where the text menu (Cut, Copy,
 * Paste) stays. A development build keeps the web page menu, so Inspect Element stays at hand.
 *
 * The page's styles do the rest: no scrolling or bounce as a whole, no text selection, the arrow pointer, and no
 * dragging of images. No key listener is added here: every shortcut is a menu item (BD-002, menus and shortcuts).
 */
export function installPageGuards(
  page: Window,
  { release }: { release: boolean },
): () => void {
  const stop = (event: Event) => event.preventDefault();
  const stopPageMenu = (event: Event) => {
    if (!inEditable(event.target)) event.preventDefault();
  };

  page.addEventListener("dragover", stop);
  page.addEventListener("drop", stop);
  if (release) page.addEventListener("contextmenu", stopPageMenu);

  return () => {
    page.removeEventListener("dragover", stop);
    page.removeEventListener("drop", stop);
    page.removeEventListener("contextmenu", stopPageMenu);
  };
}
