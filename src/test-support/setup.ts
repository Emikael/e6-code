// Runs before each test file (vite.config.ts). The app never imports this file.

import { vi } from "vitest";

// In a page test file, one that runs in jsdom, the first test draws the page for the first time in its worker. On a busy
// Mac that took up to 11 s, past vitest's 5 s, and the tests after it up to 5.2 s, 0.15 s at the median (ENG-447). The
// limit is set here rather than in a vitest project for the page tests: such a project started all the page files
// first, all at once, and on a busy Mac some of their workers then took longer than vitest waits for one to start.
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
