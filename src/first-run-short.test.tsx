// @vitest-environment jsdom
import { act, cleanup, render, screen, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App.tsx";
import { COMPACT_HERO_UP_TO } from "./first-run.tsx";
import { clearMocks, fakeCore, settle, view } from "./test-support/core.ts";
import { declarations } from "./test-support/css.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

// ENG-423: first run in short windows (screen 5, "Short windows"). A window at most 600 px tall gets the compact hero,
// so the minimum size, 600 × 400, needs no scrolling. jsdom lays nothing out: these tests pin the switch, the compact
// hero's values and the scroll cases; the sizes on screen are checked on the built app.

const HERE = dirname(fileURLToPath(import.meta.url));

function setSize(width: number, height: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  Object.defineProperty(window, "innerHeight", {
    configurable: true,
    value: height,
  });
  window.dispatchEvent(new Event("resize"));
}

beforeEach(() => {
  setSize(1440, 900);
});

afterEach(() => {
  cleanup();
  clearMocks();
  clearMarks();
});

const firstRun = () => {
  const found = document.querySelector(".first-run");
  if (!found) throw new Error("first run isn't showing");
  return found;
};

async function start(parts: Parameters<typeof view>[0] = {}) {
  const core = fakeCore(view(parts));
  render(<App theme={testTheme()} />);
  await settle();
  return core;
}

describe("the switch between the full and the compact hero", () => {
  it("is at 600 px: a window at most that tall gets the compact hero", () => {
    expect(COMPACT_HERO_UP_TO).toBe(600);
  });

  it.each([
    [1440, 900, "full"],
    [1000, 700, "full"],
    [600, 601, "full"],
    [600, 600, "compact"],
    [600, 400, "compact"],
  ])("at %i × %i shows the %s hero", async (width, height, hero) => {
    setSize(width, height);
    await start();
    expect(firstRun().getAttribute("data-hero")).toBe(hero);
  });

  it("switches at once while the window is resized across 600 px, both ways", async () => {
    setSize(600, 601);
    await start();
    expect(firstRun().getAttribute("data-hero")).toBe("full");
    act(() => {
      setSize(600, 600);
    });
    expect(firstRun().getAttribute("data-hero")).toBe("compact");
    act(() => {
      setSize(600, 601);
    });
    expect(firstRun().getAttribute("data-hero")).toBe("full");
  });

  it("keeps the Loop and the title together in one group, in both heroes", async () => {
    setSize(600, 400);
    await start();
    const head = firstRun().querySelector(".first-run-head");
    if (!head) throw new Error("the Loop and the title aren't grouped");
    expect(head.querySelectorAll(".hero-loop")).toHaveLength(2);
    expect(
      within(head as HTMLElement).getByRole("heading", {
        level: 1,
        name: "Bring your first repository",
      }),
    ).toBeDefined();
  });
});

describe("the compact hero's styles", () => {
  const sheet = declarations(readFileSync(join(HERE, "styles.css"), "utf8"));
  const unwrapped = (value: string) =>
    value.replace(/\s+/g, " ").replace(/\( /g, "(").replace(/ \)/g, ")");
  const rule = (selector: string) =>
    Object.fromEntries(
      sheet
        .filter(
          (declaration) =>
            declaration.blocks.length === 1 &&
            declaration.blocks[0] === selector,
        )
        .map((declaration) => [
          declaration.property,
          unwrapped(declaration.value),
        ]),
    );
  const COMPACT = '.first-run[data-hero="compact"]';

  it("puts the Loop and the title side by side in the full hero's column order otherwise", () => {
    expect(rule(".first-run-head")).toMatchObject({
      display: "flex",
      "flex-direction": "column",
      "align-items": "center",
    });
    expect(rule(`${COMPACT} .first-run-head`)).toMatchObject({
      "flex-direction": "row",
      "justify-content": "center",
      gap: "12px",
    });
  });

  it("draws the Loop at 48 px and the title in the space title's type, on one line, with no gap above it", () => {
    expect(rule(`${COMPACT} .hero-loop`)).toEqual({
      width: "48px",
      height: "48px",
    });
    expect(rule(`${COMPACT} .first-run-title`)).toEqual({
      margin: "0",
      "font-size": "var(--e6-type-space-title-size)",
      "font-weight": "var(--e6-type-space-title-weight)",
      "letter-spacing": "var(--e6-type-space-title-tracking)",
      "white-space": "nowrap",
    });
  });

  it("keeps 24 px above the Loop and title and under the card, and 40 px in the full hero", () => {
    expect(rule(".first-run-hero")).toMatchObject({ padding: "40px 0" });
    expect(rule(`${COMPACT} .first-run-hero`)).toEqual({
      padding: "24px 0",
    });
  });

  // The gaps under the pair (8 px) and above the card (28 px), and the card with its drop zone and text, keep the
  // full hero's values: the compact hero changes none of them.
  it("keeps the gaps around the line and the card at its full size", () => {
    expect(rule(".first-run-line")).toMatchObject({ margin: "8px 0 0" });
    expect(rule(".folder-card")).toMatchObject({ "margin-top": "28px" });
    const changed = sheet.filter(
      (declaration) =>
        declaration.blocks.some((block) => block.startsWith(COMPACT)) &&
        declaration.blocks.some((block) =>
          /\.(first-run-line|folder-card|drop-zone|keycap|button)/.test(block),
        ),
    );
    expect(changed).toEqual([]);
  });

  // The full hero: the glow's top is 60 px above the hero's, so its centre is 150 px under it; the title's top is
  // 40 + 132 + 20 = 192 px under it, 42 px lower. The compact hero keeps those 42 px: the title's line box sits in the
  // middle of the 48 px row, 24 px under the hero's top, and the glow's centre is 42 px above it.
  it("keeps the glow's centre 42 px above the title's top", () => {
    expect(rule(".hero-glow")).toMatchObject({
      top: "-60px",
      height: "420px",
    });
    expect(rule(`${COMPACT} .hero-glow`)).toEqual({
      top: "calc(24px + (48px - var(--e6-type-space-title-size) * var(--e6-type-body-line-height)) / 2 - 42px - 210px)",
    });
  });

  it("animates nothing in first run, so the switch is immediate", () => {
    const moving = sheet.filter(
      (declaration) =>
        /^(transition|animation)/.test(declaration.property) &&
        declaration.blocks.some((block) =>
          /first-run|hero|folder-card|drop-zone/.test(block),
        ),
    );
    expect(moving).toEqual([]);
  });

  // First run still scrolls when it is taller than the window: with an offer or message under the card, or at a
  // larger text size. Neither hero fixes a height or stops the scroll view.
  it("still scrolls when first run is taller than the window, in either hero", () => {
    expect(rule(".first-run")).toMatchObject({ "overflow-y": "auto" });
    const fixed = sheet.filter(
      (declaration) =>
        declaration.blocks.some((block) => block.startsWith(COMPACT)) &&
        /^(height|max-height|overflow)/.test(declaration.property) &&
        !declaration.blocks.some((block) => block.endsWith(".hero-loop")),
    );
    expect(fixed).toEqual([]);
  });
});

describe("an offer or message on first run", () => {
  let scrolled: { element: Element; options: unknown }[];
  const before = Element.prototype.scrollIntoView;

  beforeEach(() => {
    scrolled = [];
    Element.prototype.scrollIntoView = vi.fn(function (
      this: Element,
      options?: unknown,
    ) {
      scrolled.push({ element: this, options });
    });
  });

  afterEach(() => {
    Element.prototype.scrollIntoView = before;
  });

  it("scrolls first run only as far as needed to show all of it, when it appears", async () => {
    setSize(600, 400);
    await start({ prompt: { kind: "offerInit", name: "notes" } });
    const shown = screen.getByRole("group", {
      name: "notes isn't a git repository",
    });
    expect(scrolled).toEqual([
      { element: shown, options: { block: "nearest" } },
    ]);
  });

  it("scrolls it into view again when the same message comes again", async () => {
    setSize(600, 400);
    const several = { kind: "severalFolders" };
    const core = await start({ prompt: several, promptSerial: 1 });
    await core.show(
      view({ revision: 2, prompt: { ...several }, promptSerial: 2 }),
    );
    expect(scrolled).toHaveLength(2);
    expect(scrolled.map((call) => call.options)).toEqual([
      { block: "nearest" },
      { block: "nearest" },
    ]);
  });
});
