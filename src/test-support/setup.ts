// Runs before each test file (vite.config.ts). The app never imports this file.
import { beforeEach } from "vitest";

import { vi } from "vitest";

// Every test in a page test file, one that runs in jsdom, gets 30 s, not vitest's 5 s. The first test in a file draws
// the page for the first time in its worker, which under real load took up to 11.1 s. A test long after the first
// draw can pass 5 s too: on a Mac slowed down about 3.5 times (scripts/tests-under-load.ts --paused=0.75), one in
// src/settings.test.tsx took 6.3 s. So drawing once before the first test would not let every test keep 5 s (ENG-447).
if (typeof window !== "undefined") {
  vi.setConfig({ testTimeout: 30_000 });
}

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
