// Runs before each test file (vite.config.ts). The app never imports this file.
import { beforeEach } from "vitest";

// jsdom has no resize observer, which the dock's list uses (dock-list.tsx). One that never reports stands in, as for a
// list whose room never changes. A test can put its own in its place.
class QuietResizeObserver implements ResizeObserver {
  observe(): void {
    // Nothing is laid out, so no size ever changes.
  }
  unobserve(): void {
    // Nothing is watched.
  }
  disconnect(): void {
    // Nothing is watched.
  }
}

if (!("ResizeObserver" in globalThis)) {
  globalThis.ResizeObserver = QuietResizeObserver;
}

// jsdom lays nothing out, so it has no scrollIntoView, which first run's offers use (prompt.tsx). Before each test, one
// that does nothing stands in when none is there, as a test that put its own in may have taken it away. Tests that run
// outside a page have no Element.
beforeEach(() => {
  if (
    typeof Element !== "undefined" &&
    typeof Element.prototype.scrollIntoView !== "function"
  ) {
    Element.prototype.scrollIntoView = () => {
      // Nothing is laid out, so nothing scrolls.
    };
  }
});
