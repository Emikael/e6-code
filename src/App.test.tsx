// @vitest-environment jsdom
import { act, cleanup, render, screen } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { App } from "./App.tsx";
import {
  clearMocks,
  fakeCore,
  listed,
  settle,
  view,
} from "./test-support/core.ts";
import { declarations } from "./test-support/css.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

/** Sets the window's width, as the web view reports it, and tells the page it was resized. */
function setWidth(width: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  window.dispatchEvent(new Event("resize"));
}

/** The state the dock is drawn in, from the element that holds it. */
const dockState = () =>
  screen
    .getByRole("navigation")
    .closest("[data-dock]")
    ?.getAttribute("data-dock");

// The shell's style sheet, read from the file. Under jsdom, Vite rewrites new URL(…, import.meta.url) to a web
// address, so the path is built from this file's.
const SHELL_STYLES = readFileSync(
  join(dirname(fileURLToPath(import.meta.url)), "styles.css"),
  "utf8",
);

/** Applies the shell's style sheet to the page until the test ends. */
function useShellStyles() {
  const style = document.createElement("style");
  style.textContent = SHELL_STYLES;
  document.head.append(style);
}

// BD-003 fills the dock above the foot, and shows first run while no repository is held. The shell is tested here with
// one repository open, whose content column BD-004 fills; first run has its own tests (repositories.test.tsx).
beforeEach(() => {
  fakeCore(view({ repositories: [listed("factory-app")], open: 0 }));
});

/** Draws the app, and waits until it shows the core's answer. */
async function renderApp(theme = testTheme()) {
  const drawn = render(<App theme={theme} />);
  await settle();
  return drawn;
}

afterEach(() => {
  cleanup();
  clearMocks();
  setWidth(1440);
  document.head.replaceChildren();
  clearMarks();
});

describe("the shell", () => {
  it("puts the dock, a navigation region, before the content, the main region", async () => {
    await renderApp();
    const dock = screen.getByRole("navigation");
    const content = screen.getByRole("main");
    expect(
      dock.compareDocumentPosition(content) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).not.toBe(0);
  });

  // BD-004 fills the content column BD-003 left empty: the open repository's space, on Overview.
  it("fills the content with the open repository's space, and shows no version: the version is in the About window", async () => {
    const { container } = await renderApp();
    expect(screen.getByRole("main").textContent).toBe(
      "Ffactory-app/Users/someone/factory-app" +
        "OverviewPull requestsCodeAgents at workBranches" +
        "Overview will be here in a later build.",
    );
    // A version is a number; the app's name is the only text with a digit.
    expect(container.textContent?.replaceAll("E6 Code", "")).not.toMatch(/\d/);
  });

  it.each([
    ["light", "loop-mark.svg"],
    ["dark", "loop-mark-on-dark.svg"],
  ])(
    "shows the Loop from the art in the dock's foot: in %s, %s and no other",
    async (appearance, file) => {
      useShellStyles();
      await renderApp(testTheme("system", appearance));
      const shown = [...screen.getByRole("navigation").querySelectorAll("img")]
        .filter((image) => getComputedStyle(image).display !== "none")
        .map((image) => image.getAttribute("src")?.split("/").at(-1));
      expect(shown).toEqual([file]);
    },
  );

  // BD-004 adds the open repository's glow beside the Iris glow; space.test.tsx covers its colour.
  it("draws the Iris glow and the open repository's glow, which VoiceOver doesn't read", async () => {
    const { container } = await renderApp();
    const glows = [...container.querySelectorAll(".glow")];
    expect(glows.map((glow) => glow.getAttribute("data-colour"))).toEqual([
      null,
      "ocean",
    ]);
    for (const glow of glows) {
      expect(glow.getAttribute("aria-hidden")).toBe("true");
    }
  });
});

describe("the dock's width", () => {
  it("is full at 1120 px: the Loop is decorative, so E6 Code is read once", async () => {
    setWidth(1120);
    await renderApp();
    expect(dockState()).toBe("full");
    expect(screen.getAllByText("E6 Code")).toHaveLength(1);
    expect(screen.queryAllByRole("img")).toEqual([]);
  });

  // BD-005 changes BD-002's criterion 4: the narrow foot shows the Loop and, under it, the theme and settings chips.
  it("is narrow at 1119 px: the foot shows the Loop, with E6 Code as its VoiceOver label and tooltip, and the two chips", async () => {
    setWidth(1119);
    await renderApp();
    expect(dockState()).toBe("narrow");
    const loop = screen.getByRole("img", { name: "E6 Code" });
    expect(loop.getAttribute("title")).toBe("E6 Code");
    expect(screen.queryByText("E6 Code")).toBeNull();
    expect(screen.getAllByRole("img")).toEqual([loop]);
    expect(
      [...document.querySelectorAll(".dock-chips button")].map((chip) =>
        chip.getAttribute("title"),
      ),
    ).toEqual(["Theme: System", "Settings"]);
  });

  it("follows the window while it is resized across 1120 px", async () => {
    setWidth(1440);
    await renderApp();
    expect(dockState()).toBe("full");
    act(() => setWidth(1119));
    expect(dockState()).toBe("narrow");
    expect(screen.getByRole("img", { name: "E6 Code" })).toBeDefined();
    act(() => setWidth(1120));
    expect(dockState()).toBe("full");
    expect(screen.getAllByText("E6 Code")).toHaveLength(1);
  });
});

describe("the shell's styles", () => {
  const sheet = declarations(SHELL_STYLES);
  /** The properties declared directly in the top-level rule with this selector. */
  const rule = (selector: string) =>
    Object.fromEntries(
      sheet
        .filter(
          (declaration) =>
            declaration.blocks.length === 1 &&
            declaration.blocks[0] === selector,
        )
        .map((declaration) => [declaration.property, declaration.value]),
    );

  it("gives the dock the design's width, padding and gap, and a narrow width below 1120 px", () => {
    expect(rule(".shell")).toMatchObject({ "--dock-width": "264px" });
    expect(rule('.shell[data-dock="narrow"]')).toEqual({
      "--dock-width": "82px",
    });
    expect(rule(".dock")).toMatchObject({
      width: "var(--dock-width)",
      padding: "56px 14px 14px",
      gap: "10px",
    });
    expect(rule('.shell[data-dock="narrow"] .dock')).toEqual({});
  });

  // The test setup (jsdom) doesn't lay pages out, so the margin is pinned here, in the style sheet.
  it("gives the content a 26 px right margin", () => {
    expect(rule(".shell")).toMatchObject({ "--content-margin": "26px" });
    expect(rule(".content")).toMatchObject({
      "margin-right": "var(--content-margin)",
    });
  });

  // Whatever lines up with the dock's edge or the window's right edge reads these two properties, so no copy of a
  // width can drift and open a gap at the window's edge.
  it("writes the dock's two widths once each, on the shell", () => {
    const writing = (length: string) =>
      sheet
        .filter((declaration) =>
          new RegExp(`(^|[^\\d.])${length}\\b`).test(declaration.value),
        )
        .map(
          (declaration) =>
            `${declaration.blocks.join(" ")} ${declaration.property}`,
        );
    expect(writing("264px")).toEqual([".shell --dock-width"]);
    expect(writing("82px")).toEqual([
      '.shell[data-dock="narrow"] --dock-width',
    ]);
  });

  it("draws the Loop at 24 px", () => {
    expect(rule(".loop")).toMatchObject({ width: "24px", height: "24px" });
  });

  it("gives the foot's text only the text-primary or text-secondary role, at full strength", () => {
    const ROLES = ["var(--e6-text-primary)", "var(--e6-text-secondary)"];
    const foot = sheet.filter((declaration) =>
      declaration.blocks.some((block) => /\.dock-(foot|name)\b/.test(block)),
    );
    expect(rule(".dock-name")).toHaveProperty("color");
    for (const { property, value } of foot) {
      if (/^(color|-webkit-text-fill-color)$/.test(property)) {
        expect(ROLES, property).toContain(value);
      }
      expect(["opacity", "filter", "mix-blend-mode"]).not.toContain(property);
    }
  });

  it("blurs one Iris glow with the shared set's blur and opacity, and draws none under Reduce Transparency", () => {
    expect(rule(".glow")).toMatchObject({
      background: "var(--e6-iris)",
      filter: "blur(var(--e6-glow-blur))",
      opacity: "var(--e6-glow-opacity)",
    });
    expect(rule(':root[data-transparency="reduced"] .glow')).toEqual({
      display: "none",
    });
  });

  // ENG-427: drawn with the rest of the page, the glows showed hard lines at multiples of 512 px of the window once it
  // had been inactive for a few seconds. Each glow, the open repository's included, asks for a layer of its own.
  it("asks WebKit for a layer of its own for each glow", () => {
    expect(rule(".glow")).toMatchObject({ "will-change": "transform" });
  });
});
