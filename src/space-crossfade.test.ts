// @vitest-environment jsdom
// BD-004 "Motion" and criterion 11: switching spaces crossfades the content column through the web view's view
// transition, and is instant with Reduce Motion on, or where the web view has no view transitions, as the theme's
// crossfade is (decision 0003). The page marks the root while a switch runs, so the style sheet fades the content
// column only (decision 0007); space.test.tsx checks those rules and which changes are switches.
import { describe, expect, it } from "vitest";

import { crossfadeSpaces } from "./space-crossfade.ts";
import { fakeSystem } from "./test-support/media.ts";

/** A view transition the test holds: it records each update, and the mark at its start, and ends when told. */
function heldTransitions(root: HTMLElement) {
  const started: {
    update: () => void;
    markAtStart: string | undefined;
    end: () => void;
  }[] = [];
  const start = (update: () => void) => {
    let end = () => undefined as void;
    const finished = new Promise<void>((resolve) => {
      end = resolve;
    });
    started.push({ update, markAtStart: root.dataset.crossfade, end });
    return { finished };
  };
  return { start, started };
}

/** Lets the page hear that a transition ended. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("switching spaces", () => {
  it("crossfades through the view transition, which draws the new space, with the root marked until it ends", async () => {
    const root = document.createElement("html");
    const { start, started } = heldTransitions(root);
    const crossfade = crossfadeSpaces({
      root,
      media: fakeSystem(true).media,
      start,
    });
    let drawn = "web";
    crossfade(() => {
      drawn = "api";
    });
    expect(started).toHaveLength(1);
    // The mark is there when the old look is taken, so the content column fades on its own.
    expect(started[0]?.markAtStart).toBe("space");
    expect(drawn).toBe("web");
    started[0]?.update();
    expect(drawn).toBe("api");
    expect(root.dataset.crossfade).toBe("space");
    started[0]?.end();
    await settle();
    expect(root.dataset.crossfade).toBeUndefined();
  });

  it("keeps the mark while a later switch runs, when the one before it ends", async () => {
    const root = document.createElement("html");
    const { start, started } = heldTransitions(root);
    const crossfade = crossfadeSpaces({
      root,
      media: fakeSystem(false).media,
      start,
    });
    crossfade(() => undefined);
    crossfade(() => undefined);
    started[0]?.end();
    await settle();
    expect(root.dataset.crossfade).toBe("space");
    started[1]?.end();
    await settle();
    expect(root.dataset.crossfade).toBeUndefined();
  });

  it("is instant with Reduce Motion on, read at each switch, and starts no view transition", () => {
    const root = document.createElement("html");
    const { start, started } = heldTransitions(root);
    const system = fakeSystem(true);
    const crossfade = crossfadeSpaces({ root, media: system.media, start });
    system.setReducedMotion(true);
    let drawn = "web";
    crossfade(() => {
      drawn = "api";
    });
    expect(drawn).toBe("api");
    expect(started).toEqual([]);
    expect(root.dataset.crossfade).toBeUndefined();
  });

  it("is instant where the web view has no view transitions", () => {
    const root = document.createElement("html");
    const crossfade = crossfadeSpaces({
      root,
      media: fakeSystem(true).media,
      start: undefined,
    });
    let drawn = "web";
    crossfade(() => {
      drawn = "api";
    });
    expect(drawn).toBe("api");
    expect(root.dataset.crossfade).toBeUndefined();
  });
});
