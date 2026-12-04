// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";

import { declarations } from "../test-support/css.ts";
import { followAppearance } from "./appearance.ts";

const read = (path: string) =>
  readFileSync(new URL(path, import.meta.url), "utf8");

const DARK = "(prefers-color-scheme: dark)";
const REDUCED_MOTION = "(prefers-reduced-motion: reduce)";

/** A stand-in for the web view's media queries, whose answers the test changes. */
function fakeSystem(dark: boolean, reducedMotion = false) {
  const listeners = new Set<() => void>();
  const answers = new Map([
    [DARK, dark],
    [REDUCED_MOTION, reducedMotion],
  ]);
  const media = (query: string) => {
    if (!answers.has(query)) throw new Error(`unexpected query ${query}`);
    return {
      get matches() {
        return answers.get(query) === true;
      },
      addEventListener: (_type: "change", listener: () => void) => {
        if (query === DARK) listeners.add(listener);
      },
      removeEventListener: (_type: "change", listener: () => void) => {
        listeners.delete(listener);
      },
    };
  };
  return {
    media,
    setDark(value: boolean) {
      answers.set(DARK, value);
      for (const listener of [...listeners]) listener();
    },
    setReducedMotion(value: boolean) {
      answers.set(REDUCED_MOTION, value);
    },
    listenerCount: () => listeners.size,
  };
}

describe("following the macOS appearance", () => {
  it.each([
    [true, "dark"],
    [false, "light"],
  ])(
    "sets the appearance at once when it starts (dark: %s)",
    (dark, appearance) => {
      const root = document.createElement("html");
      const transition = vi.fn();
      followAppearance(root, fakeSystem(dark).media, transition);
      expect(root.dataset.appearance).toBe(appearance);
      expect(transition).not.toHaveBeenCalled();
    },
  );

  it("crossfades to the new appearance when macOS changes while the app runs", () => {
    const root = document.createElement("html");
    const system = fakeSystem(true);
    const updates: (() => void)[] = [];
    followAppearance(root, system.media, (update) => updates.push(update));

    system.setDark(false);
    expect(updates).toHaveLength(1);
    expect(root.dataset.appearance).toBe("dark");
    updates[0]?.();
    expect(root.dataset.appearance).toBe("light");
  });

  it("changes at once, with no crossfade, when Reduce Motion is on", () => {
    const root = document.createElement("html");
    const system = fakeSystem(true, true);
    const transition = vi.fn();
    followAppearance(root, system.media, transition);

    system.setDark(false);
    expect(transition).not.toHaveBeenCalled();
    expect(root.dataset.appearance).toBe("light");
  });

  it("reads Reduce Motion at each change, so turning it on or off while the app runs counts", () => {
    const root = document.createElement("html");
    const system = fakeSystem(true);
    const transition = vi.fn((update: () => void) => update());
    followAppearance(root, system.media, transition);

    system.setReducedMotion(true);
    system.setDark(false);
    expect(transition).not.toHaveBeenCalled();
    expect(root.dataset.appearance).toBe("light");

    system.setReducedMotion(false);
    system.setDark(true);
    expect(transition).toHaveBeenCalledTimes(1);
    expect(root.dataset.appearance).toBe("dark");
  });

  it("changes at once when the web view can't crossfade", () => {
    const root = document.createElement("html");
    const system = fakeSystem(false);
    followAppearance(root, system.media, undefined);

    system.setDark(true);
    expect(root.dataset.appearance).toBe("dark");
  });

  it("stops following when its stop function is called", () => {
    const root = document.createElement("html");
    const system = fakeSystem(true, true);
    const stop = followAppearance(root, system.media, undefined);

    stop();
    expect(system.listenerCount()).toBe(0);
    system.setDark(false);
    expect(root.dataset.appearance).toBe("dark");
  });

  it("starts following in main.tsx before React draws anything", () => {
    const main = read("../main.tsx");
    const follows = main.indexOf("followAppearance(");
    expect(follows).toBeGreaterThan(-1);
    expect(follows).toBeLessThan(main.indexOf("createRoot("));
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
