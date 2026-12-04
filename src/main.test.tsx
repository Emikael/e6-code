// @vitest-environment jsdom
// The page's start, as main.tsx runs it when the web view loads the page (BD-002, "Appearance"): it sets the
// appearance before React first draws the app, and a change of the macOS appearance crossfades through the web
// view's view transition, or is instant where the web view has none.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { fakeSystem } from "./test-support/media.ts";

/** The page's appearance each time React drew the app. */
const drawn = vi.hoisted(() => ({ appearances: [] as (string | undefined)[] }));

// React's root is replaced by one that records the appearance as the app is drawn, and draws nothing.
vi.mock("react-dom/client", () => ({
  createRoot: () => ({
    render: () => {
      drawn.appearances.push(document.documentElement.dataset.appearance);
    },
  }),
}));

/**
 * Loads main.tsx as the web view does, on a Mac with this system's appearance. `startViewTransition` is the web
 * view's view transition, or undefined where the web view has none.
 */
async function loadPage(
  system: ReturnType<typeof fakeSystem>,
  startViewTransition: ((update: () => void) => void) | undefined,
) {
  Object.defineProperty(window, "matchMedia", {
    value: system.media,
    configurable: true,
  });
  if (startViewTransition) {
    Object.defineProperty(document, "startViewTransition", {
      value: startViewTransition,
      configurable: true,
    });
  }
  vi.resetModules();
  await import("./main.tsx");
}

beforeEach(() => {
  document.body.innerHTML = '<div id="root"></div>';
  drawn.appearances = [];
});

afterEach(() => {
  Reflect.deleteProperty(window, "matchMedia");
  Reflect.deleteProperty(document, "startViewTransition");
  delete document.documentElement.dataset.appearance;
  document.body.innerHTML = "";
});

describe("the page's start", () => {
  it("runs where the web view has no view transition of its own", () => {
    expect("startViewTransition" in document).toBe(false);
  });

  it.each([
    [true, "dark"],
    [false, "light"],
  ])(
    "sets the appearance before React first draws the app (dark: %s)",
    async (dark, appearance) => {
      await loadPage(fakeSystem(dark), (update) => update());
      expect(drawn.appearances).toEqual([appearance]);
    },
  );

  it("crossfades a change of the macOS appearance through the web view's view transition", async () => {
    const system = fakeSystem(false);
    const updates: (() => void)[] = [];
    await loadPage(system, (update) => updates.push(update));

    system.setDark(true);
    expect(updates).toHaveLength(1);
    expect(document.documentElement.dataset.appearance).toBe("light");
    updates[0]?.();
    expect(document.documentElement.dataset.appearance).toBe("dark");
  });

  it("changes the appearance at once where the web view has no view transitions", async () => {
    const system = fakeSystem(false);
    await loadPage(system, undefined);

    system.setDark(true);
    expect(document.documentElement.dataset.appearance).toBe("dark");
  });
});
