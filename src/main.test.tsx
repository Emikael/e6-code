// @vitest-environment jsdom
// The page's start, as main.tsx runs it when the web view loads the page (BD-002, "Appearance"): it sets the
// appearance before React first draws the app, and a change of the macOS appearance crossfades through the web
// view's view transition, or is instant where the web view has none. A switch of space does the same (BD-004).
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import type { ReactElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { ThemeStore } from "./theme/appearance.ts";
import { fakeSystem } from "./test-support/media.ts";

/** The page's appearance each time React drew the app, and what it was asked to draw last. */
const drawn = vi.hoisted(() => ({
  appearances: [] as (string | undefined)[],
  last: undefined as unknown,
}));

// React's root is replaced by one that records the appearance as the app is drawn, and draws nothing.
vi.mock("react-dom/client", () => ({
  createRoot: () => ({
    render: (element: unknown) => {
      drawn.appearances.push(document.documentElement.dataset.appearance);
      drawn.last = element;
    },
  }),
}));

/** The theme main.tsx gave the app: `<StrictMode><App theme={…} /></StrictMode>`. */
function drawnTheme(): ThemeStore {
  const strict = drawn.last as ReactElement<{
    children: ReactElement<{ theme: ThemeStore }>;
  }>;
  return strict.props.children.props.theme;
}

/** The crossfade main.tsx gave the app for a switch of space: `<StrictMode><App crossfade={…} /></StrictMode>`. */
function drawnCrossfade(): unknown {
  const strict = drawn.last as ReactElement<{
    children: ReactElement<{ crossfade?: unknown }>;
  }>;
  return strict.props.children.props.crossfade;
}

/** A view transition that records each update and doesn't end in the test. */
function recordingTransition(updates: (() => void)[]) {
  return (update: () => void) => {
    updates.push(update);
    return { finished: new Promise<void>(() => undefined) };
  };
}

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
  drawn.last = undefined;
});

afterEach(() => {
  Reflect.deleteProperty(window, "matchMedia");
  Reflect.deleteProperty(document, "startViewTransition");
  delete document.documentElement.dataset.appearance;
  delete document.documentElement.dataset.themeChoice;
  delete document.documentElement.dataset.macosAppearance;
  delete document.documentElement.dataset.crossfade;
  document.body.innerHTML = "";
  clearMocks();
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

  it("asks the core to keep a choice with the command choose_theme and its argument choice (BD-005 criterion 8)", async () => {
    const sent: { command: string; payload: unknown }[] = [];
    mockIPC((command, payload) => {
      sent.push({ command, payload });
    });
    await loadPage(fakeSystem(false), undefined);
    drawnTheme().choose("dark");
    expect(sent).toEqual([
      { command: "choose_theme", payload: { choice: "dark" } },
    ]);
  });

  it("gives the app a crossfade for a switch of space, through the web view's view transition (BD-004 criterion 11)", async () => {
    const updates: (() => void)[] = [];
    await loadPage(fakeSystem(false), recordingTransition(updates));
    const crossfade = drawnCrossfade();
    expect(crossfade).toBeTypeOf("function");
    let space = "web";
    (crossfade as (update: () => void) => void)(() => {
      space = "api";
    });
    expect(updates).toHaveLength(1);
    expect(document.documentElement.dataset.crossfade).toBe("space");
    expect(space).toBe("web");
    updates[0]?.();
    expect(space).toBe("api");
  });

  it.each([
    ["the web view has no view transitions", false, false],
    ["Reduce Motion is on", true, true],
  ])(
    "switches spaces at once where %s",
    async (_where, reducedMotion, transitions) => {
      const updates: (() => void)[] = [];
      await loadPage(
        fakeSystem(false, reducedMotion),
        transitions ? recordingTransition(updates) : undefined,
      );
      let space = "web";
      (drawnCrossfade() as (update: () => void) => void)(() => {
        space = "api";
      });
      expect(space).toBe("api");
      expect(updates).toEqual([]);
      expect(document.documentElement.dataset.crossfade).toBeUndefined();
    },
  );
});
