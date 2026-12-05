// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";

import { declarations } from "../test-support/css.ts";
import { fakeSystem } from "../test-support/media.ts";
import { type Crossfade, followTheme } from "./appearance.ts";

const read = (path: string) =>
  readFileSync(new URL(path, import.meta.url), "utf8");

/**
 * A page root as the core marks it (BD-005): the user's choice and macOS's own appearance. With no marks, the page runs
 * outside the app, as in a browser during development.
 */
function markedRoot(choice?: string, macos?: string) {
  const root = document.createElement("html");
  if (choice !== undefined) root.dataset.themeChoice = choice;
  if (macos !== undefined) root.dataset.macosAppearance = macos;
  return root;
}

/** The core marks the page again, then tells it, as its script does. */
function coreMarks(
  root: HTMLElement,
  events: EventTarget,
  choice: string,
  macos: string,
) {
  root.dataset.themeChoice = choice;
  root.dataset.macosAppearance = macos;
  events.dispatchEvent(new Event("e6-theme"));
}

/** Starts following the theme with crossfades that wait until the test runs them. */
function start(
  root: HTMLElement,
  system = fakeSystem(false),
  save = vi.fn((choice: string) => Promise.resolve(choice)),
) {
  const events = new EventTarget();
  const updates: (() => void)[] = [];
  const crossfade: Crossfade = (update) => updates.push(update);
  const theme = followTheme({
    root,
    events,
    media: system.media,
    crossfade,
    save,
  });
  const runCrossfades = () => {
    for (const update of updates.splice(0)) update();
  };
  return { theme, events, updates, runCrossfades, system, save };
}

describe("the theme the page shows", () => {
  it.each([
    ["system", "dark", "dark"],
    ["system", "light", "light"],
    ["light", "dark", "light"],
    ["dark", "light", "dark"],
  ])(
    "shows the core's marks at once when it starts: choice %s, macOS %s → %s",
    (choice, macos, shown) => {
      const root = markedRoot(choice, macos);
      // The web view's own dark query says the opposite: the marks win.
      const { theme, updates } = start(root, fakeSystem(macos !== "dark"));
      expect(root.dataset.appearance).toBe(shown);
      expect(theme.get()).toEqual({ choice, macos, shown });
      expect(updates).toEqual([]);
    },
  );

  it("follows the web view's dark query, with System, when the core hasn't marked the page", () => {
    const root = markedRoot();
    const { theme, system, updates, runCrossfades } = start(
      root,
      fakeSystem(true),
    );
    expect(theme.get()).toEqual({
      choice: "system",
      macos: "dark",
      shown: "dark",
    });

    system.setDark(false);
    expect(updates).toHaveLength(1);
    runCrossfades();
    expect(root.dataset.appearance).toBe("light");
    expect(theme.get().macos).toBe("light");
  });

  it("reads a mark it doesn't know as no mark", () => {
    const root = markedRoot("sepia", "grey");
    const { theme } = start(root, fakeSystem(true));
    expect(theme.get()).toEqual({
      choice: "system",
      macos: "dark",
      shown: "dark",
    });
  });
});

describe("following macOS (BD-005 criteria 3 and 4)", () => {
  it("crossfades with System when the core says macOS changed", () => {
    const root = markedRoot("system", "dark");
    const { theme, events, updates, runCrossfades } = start(root);
    coreMarks(root, events, "system", "light");
    expect(theme.get().macos).toBe("light");
    expect(updates).toHaveLength(1);
    expect(root.dataset.appearance).toBe("dark");
    runCrossfades();
    expect(root.dataset.appearance).toBe("light");
  });

  it("leaves a chosen theme when macOS changes, and still knows macOS's appearance", () => {
    const root = markedRoot("light", "dark");
    const { theme, events, updates } = start(root);
    coreMarks(root, events, "light", "light");
    coreMarks(root, events, "light", "dark");
    expect(updates).toEqual([]);
    expect(root.dataset.appearance).toBe("light");
    expect(theme.get()).toEqual({
      choice: "light",
      macos: "dark",
      shown: "light",
    });
  });

  it("crossfades once when both the core and the web view's query report the same change", () => {
    const root = markedRoot("system", "light");
    const system = fakeSystem(false);
    const { events, updates, runCrossfades } = start(root, system);
    coreMarks(root, events, "system", "dark");
    system.setDark(true);
    expect(updates).toHaveLength(1);
    runCrossfades();
    expect(root.dataset.appearance).toBe("dark");
  });

  it("follows the web view's dark query with System even after the core marked the page", () => {
    // macOS holds its change notice back from the core while the app isn't active; the web view's query doesn't wait.
    const root = markedRoot("system", "light");
    const system = fakeSystem(false);
    const { theme, updates, runCrossfades } = start(root, system);
    system.setDark(true);
    expect(updates).toHaveLength(1);
    runCrossfades();
    expect(root.dataset.appearance).toBe("dark");
    expect(theme.get()).toEqual({
      choice: "system",
      macos: "dark",
      shown: "dark",
    });
  });

  it("follows the web view's dark query again after System is chosen, when the core hasn't marked the page", () => {
    // In a browser during development there is no core: the query is the only word on macOS's appearance.
    const root = markedRoot();
    const system = fakeSystem(false);
    const { theme, runCrossfades } = start(root, system);
    system.setDark(true);
    theme.choose("light");
    system.setDark(false);
    theme.choose("system");
    runCrossfades();
    expect(root.dataset.appearance).toBe("light");
    expect(theme.get()).toEqual({
      choice: "system",
      macos: "light",
      shown: "light",
    });
  });

  it("leaves the web view's dark query alone with Light or Dark chosen, since it then follows the choice", () => {
    const root = markedRoot("light", "dark");
    const system = fakeSystem(false);
    const { theme, updates } = start(root, system);
    system.setDark(true);
    system.setDark(false);
    expect(updates).toEqual([]);
    expect(theme.get()).toEqual({
      choice: "light",
      macos: "dark",
      shown: "light",
    });
  });

  it("tells its subscribers each time the state changes, and not when nothing changed", () => {
    const root = markedRoot("system", "dark");
    const { theme, events } = start(root);
    const heard = vi.fn();
    const unsubscribe = theme.subscribe(heard);
    coreMarks(root, events, "system", "dark");
    expect(heard).not.toHaveBeenCalled();
    coreMarks(root, events, "system", "light");
    expect(heard).toHaveBeenCalledTimes(1);
    unsubscribe();
    coreMarks(root, events, "system", "dark");
    expect(heard).toHaveBeenCalledTimes(1);
  });

  it("gives the same state object until something changes", () => {
    const root = markedRoot("system", "dark");
    const { theme, events } = start(root);
    const first = theme.get();
    coreMarks(root, events, "system", "dark");
    expect(theme.get()).toBe(first);
  });
});

describe("choosing a theme (BD-005 criteria 4 and 8)", () => {
  it("applies the choice at once, marks the page, and asks the core to keep it", () => {
    const root = markedRoot("system", "dark");
    const { theme, updates, runCrossfades, save } = start(root);
    theme.choose("light");
    expect(save).toHaveBeenCalledWith("light");
    expect(theme.get()).toEqual({
      choice: "light",
      macos: "dark",
      shown: "light",
    });
    expect(root.dataset.themeChoice).toBe("light");
    expect(updates).toHaveLength(1);
    runCrossfades();
    expect(root.dataset.appearance).toBe("light");
  });

  it("crossfades nothing when the choice doesn't change what is shown", () => {
    const root = markedRoot("system", "dark");
    const { theme, updates } = start(root);
    theme.choose("dark");
    expect(updates).toEqual([]);
    expect(theme.get().choice).toBe("dark");
  });

  it("follows macOS again after System is chosen", () => {
    const root = markedRoot("light", "dark");
    const { theme, runCrossfades } = start(root);
    theme.choose("system");
    runCrossfades();
    expect(root.dataset.appearance).toBe("dark");
  });

  it("crossfades nothing when the core echoes the choice back", () => {
    const root = markedRoot("system", "dark");
    const { theme, events, updates, runCrossfades } = start(root);
    theme.choose("light");
    runCrossfades();
    coreMarks(root, events, "light", "dark");
    expect(updates).toEqual([]);
  });

  it("changes at once, with no crossfade, when Reduce Motion is on at that moment", () => {
    const root = markedRoot("system", "dark");
    const system = fakeSystem(false);
    const { theme, updates } = start(root, system);
    system.setReducedMotion(true);
    theme.choose("light");
    expect(updates).toEqual([]);
    expect(root.dataset.appearance).toBe("light");
  });

  it("changes at once when the web view can't crossfade", () => {
    const root = markedRoot("system", "dark");
    const events = new EventTarget();
    const theme = followTheme({
      root,
      events,
      media: fakeSystem(false).media,
      crossfade: undefined,
      save: () => Promise.resolve(),
    });
    theme.choose("light");
    expect(root.dataset.appearance).toBe("light");
  });

  it("keeps the choice for this run, with no message, when the core can't be asked", async () => {
    const root = markedRoot("system", "dark");
    const failed = vi.fn(() => Promise.reject(new Error("no core")));
    const errors = vi.spyOn(console, "error").mockImplementation(() => {});
    const { theme, runCrossfades } = start(root, fakeSystem(false), failed);
    theme.choose("light");
    runCrossfades();
    await Promise.resolve();
    expect(theme.get().choice).toBe("light");
    expect(root.dataset.appearance).toBe("light");
    errors.mockRestore();
  });
});

describe("stopping", () => {
  it("stops following the core and the web view's query", () => {
    const root = markedRoot("system", "dark");
    const system = fakeSystem(true);
    const { theme, events, updates } = start(root, system);
    theme.stop();
    expect(system.listenerCount()).toBe(0);
    coreMarks(root, events, "system", "light");
    expect(updates).toEqual([]);
    expect(theme.get().macos).toBe("dark");
  });
});

describe("the theme crossfade", () => {
  const sheet = declarations(read("../styles.css"));
  const PARTS = [
    "::view-transition-group(root)",
    "::view-transition-old(root)",
    "::view-transition-new(root)",
  ];
  const REDUCED = "@media (prefers-reduced-motion: reduce)";

  /** The value of a property for one part of the crossfade, in the blocks given by `outer`. */
  function valueFor(part: string, property: string, outer: string[]) {
    return sheet
      .filter(
        (declaration) =>
          declaration.property === property &&
          declaration.blocks.length === outer.length + 1 &&
          outer.every((block, index) => declaration.blocks[index] === block) &&
          (declaration.blocks.at(-1) ?? "")
            .split(",")
            .map((selector) => selector.trim())
            .includes(part),
      )
      .map((declaration) => declaration.value);
  }

  it.each(PARTS)("lasts 200 ms: %s", (part) => {
    expect(valueFor(part, "animation-duration", [])).toEqual(["200ms"]);
  });

  it.each(PARTS)("has no animation under Reduce Motion: %s", (part) => {
    expect(valueFor(part, "animation", [REDUCED])).toEqual(["none"]);
  });
});
