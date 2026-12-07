// Runs before each test file (vite.config.ts). The app never imports this file.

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
