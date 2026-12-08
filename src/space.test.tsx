// @vitest-environment jsdom
// BD-004: the open repository's space in the content column: its header, the tabs of its five places and their
// placeholders, which place it opens on, and how the Repository menu's places and Settings meet. The core is a
// stand-in (test-support/core.ts); its own tests cover the Repository menu (src-tauri/tests/menu.rs and dock.rs).
import {
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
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
  type View,
  view,
} from "./test-support/core.ts";
import { declarations } from "./test-support/css.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

function setWidth(width: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  window.dispatchEvent(new Event("resize"));
}

// Each test starts in the design's 1440 pt window, whichever test ran before it, or none.
beforeEach(() => {
  setWidth(1440);
});

afterEach(() => {
  cleanup();
  clearMocks();
  document.head.replaceChildren();
  clearMarks();
});

/** The five places, in the order of the tabs and of ⌘1 to ⌘5, each with the name the core sends it by. */
const PLACES = [
  ["Overview", "overview"],
  ["Pull requests", "pull-requests"],
  ["Code", "code"],
  ["Agents at work", "agents-at-work"],
  ["Branches", "branches"],
] as const;

const NAMES = PLACES.map(([name]) => name);

const WEB = listed("web");
const API = listed("api", "copper", "/Volumes/Work/api");
const TWO = view({ repositories: [WEB, API], open: 0 });

/** Draws the app with the core showing `first`, and waits until the page shows it. */
async function start(first: View = TWO) {
  const core = fakeCore(first);
  const drawn = render(<App theme={testTheme()} />);
  await settle();
  return { core, ...drawn };
}

const dock = () => screen.getByRole("navigation", { name: "Dock" });
const content = () => screen.getByRole("main");
/** The repository's item in the dock, by its name. */
const dockItem = (name: string) => within(dock()).getByRole("button", { name });
const title = () =>
  within(content()).getByRole("heading", { level: 1 }).textContent;
const tabList = () => screen.getByRole("tablist", { name: "Places" });
const tabs = () => within(tabList()).getAllByRole("tab");
const tab = (name: string) => within(tabList()).getByRole("tab", { name });
const selected = () =>
  within(tabList())
    .getAllByRole("tab", { selected: true })
    .map((each) => each.textContent);
const panel = () => screen.getByRole("tabpanel");
const settingsShows = () =>
  screen.queryByRole("heading", { level: 1, name: "Settings" }) !== null;
const openSettings = () =>
  fireEvent.click(screen.getByRole("button", { name: "Settings" }));

/** The space header's glyph: the first glyph in the content column. */
function headerGlyph(): HTMLElement {
  const glyph = content().querySelector<HTMLElement>(".glyph");
  if (!glyph) throw new Error("the space header has no glyph");
  return glyph;
}

/** The folder's path under the name, found by its tooltip, which is the whole path. */
const pathShown = (path: string) => within(content()).getByTitle(path);

/** What the place shows, for the place named `name`. */
const placeholderOf = (name: string) =>
  `${name} will be here in a later build.`;

describe("the space header (criterion 1)", () => {
  it("shows the open repository's glyph, name and folder path, and the five places' tabs in order, with no counts", async () => {
    await start();
    const glyph = headerGlyph();
    expect(glyph.textContent).toBe("W");
    expect(glyph.getAttribute("data-colour")).toBe("ocean");
    expect(glyph.getAttribute("aria-hidden")).toBe("true");
    expect(title()).toBe("web");
    expect(pathShown("/Users/someone/web").textContent).toBe(
      "/Users/someone/web",
    );
    expect(tabs().map((each) => each.textContent)).toEqual(NAMES);
    expect(tabList().textContent).not.toMatch(/\d/);
  });

  it("follows the repository the user opens: glyph, colour, name, path and tabs (criterion 2)", async () => {
    const { core } = await start();
    fireEvent.click(tab("Code"));
    fireEvent.click(dockItem("api"));
    expect(core.sent).toEqual([
      { command: "open_repository", args: { index: 1 } },
    ]);
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(title()).toBe("api");
    expect(headerGlyph().textContent).toBe("A");
    expect(headerGlyph().getAttribute("data-colour")).toBe("copper");
    expect(pathShown("/Volumes/Work/api").textContent).toBe(
      "/Volumes/Work/api",
    );
    expect(selected()).toEqual(["Overview"]);
  });

  it("is in narrow windows too, where the tabs alone hold the places", async () => {
    setWidth(1119);
    await start();
    expect(title()).toBe("web");
    expect(tabs().map((each) => each.textContent)).toEqual(NAMES);
  });
});

// The path is shortened in the middle: the start of the path gives way, with an ellipsis, and the last folder's name
// stays. The test setup (jsdom) doesn't lay pages out, so how it gives way is pinned in the style sheet below.
describe("the folder's path", () => {
  it("is read whole, and split before the last folder, whose name stays as the start gives way", async () => {
    await start(
      view({
        repositories: [
          listed("app", "ocean", "/Users/someone/Work/clients/app"),
        ],
        open: 0,
      }),
    );
    const path = pathShown("/Users/someone/Work/clients/app");
    expect(path.textContent).toBe("/Users/someone/Work/clients/app");
    expect([...path.children].map((part) => part.textContent)).toEqual([
      "/Users/someone/Work/clients",
      "/app",
    ]);
  });
});

describe("the tabs and their places (criterion 3)", () => {
  it("opens on Overview, whose tab is selected and names the place that shows its placeholder", async () => {
    await start();
    expect(selected()).toEqual(["Overview"]);
    const shown = panel();
    expect(shown.textContent).toBe(placeholderOf("Overview"));
    expect(shown.getAttribute("aria-labelledby")).toBe(tab("Overview").id);
    expect(tab("Overview").getAttribute("aria-controls")).toBe(shown.id);
  });

  it.each(NAMES)(
    "shows %s's placeholder when its tab is clicked, and marks that tab alone",
    async (name) => {
      await start();
      fireEvent.click(tab(name));
      expect(selected()).toEqual([name]);
      expect(panel().textContent).toBe(placeholderOf(name));
      expect(panel().getAttribute("aria-labelledby")).toBe(tab(name).id);
    },
  );
});

describe("the Repository menu's places (criterion 4)", () => {
  it.each(PLACES)(
    "goes to %s when the core sends %s, as ⌘1 to ⌘5 make it",
    async (name, place) => {
      const { core } = await start();
      fireEvent.click(tab(name === "Code" ? "Branches" : "Code"));
      await core.goTo(place);
      expect(selected()).toEqual([name]);
      expect(panel().textContent).toBe(placeholderOf(name));
    },
  );

  it("stays where it is when the core names a place the page doesn't know", async () => {
    const { core } = await start();
    fireEvent.click(tab("Code"));
    await core.goTo("settings");
    expect(selected()).toEqual(["Code"]);
  });
});

describe("the place a repository opens on (criterion 9)", () => {
  it("opens another repository on Overview, and the one left on another place on Overview again", async () => {
    const { core } = await start();
    fireEvent.click(tab("Code"));
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(selected()).toEqual(["Overview"]);
    fireEvent.click(tab("Branches"));
    await core.show(view({ ...TWO, revision: 3, open: 0 }));
    expect(title()).toBe("web");
    expect(selected()).toEqual(["Overview"]);
  });

  it("opens on Overview when the open repository's dock item is clicked", async () => {
    await start();
    fireEvent.click(tab("Code"));
    fireEvent.click(dockItem("web"));
    expect(selected()).toEqual(["Overview"]);
  });

  it("keeps its place while a folder is added, and opens the added repository on Overview", async () => {
    const { core } = await start(view({ repositories: [WEB], open: 0 }));
    fireEvent.click(tab("Code"));
    await core.show(
      view({
        revision: 2,
        repositories: [WEB],
        open: 0,
        busy: { name: "api", step: "adding" },
      }),
    );
    expect(selected()).toEqual(["Code"]);
    await core.show(view({ revision: 3, repositories: [WEB, API], open: 1 }));
    expect(title()).toBe("api");
    expect(selected()).toEqual(["Overview"]);
  });

  it("opens on Overview after a restart: the place isn't kept", async () => {
    await start();
    fireEvent.click(tab("Branches"));
    cleanup();
    render(<App theme={testTheme()} />);
    await settle();
    expect(title()).toBe("web");
    expect(selected()).toEqual(["Overview"]);
  });
});

describe("the Repository menu while Settings is open (criterion 10)", () => {
  it("closes Settings and goes to the place the core sends", async () => {
    const { core } = await start();
    openSettings();
    expect(settingsShows()).toBe(true);
    await core.goTo("branches");
    expect(settingsShows()).toBe(false);
    expect(selected()).toEqual(["Branches"]);
  });

  it("closes Settings and opens the repository the core opens, as ⌃⌘↑ and ⌃⌘↓ make it, on Overview", async () => {
    const { core } = await start();
    fireEvent.click(tab("Code"));
    openSettings();
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(settingsShows()).toBe(false);
    expect(title()).toBe("api");
    expect(selected()).toEqual(["Overview"]);
  });

  // An item that is off doesn't take its shortcut, so macOS passes the keys on to the page, which mustn't act on them.
  const PREVIOUS = { key: "ArrowUp", metaKey: true, ctrlKey: true };
  const NEXT = { key: "ArrowDown", metaKey: true, ctrlKey: true };
  const PLACE_KEYS = ["1", "2", "3", "4", "5"].map((key) => ({
    key,
    metaKey: true,
  }));
  it.each([
    ["no repository", view(), [...PLACE_KEYS, PREVIOUS, NEXT]],
    ["the first repository open", TWO, [PREVIOUS]],
  ])(
    "keeps Settings open when an off item's keys are pressed, with %s",
    async (_case, first, keys) => {
      const { core } = await start(first);
      openSettings();
      expect(settingsShows()).toBe(true);
      for (const key of keys) {
        fireEvent.keyDown(document.activeElement ?? document.body, key);
      }
      expect(settingsShows()).toBe(true);
      expect(core.sent).toEqual([]);
    },
  );
});

describe("the tabs from the keyboard (criterion 8)", () => {
  /** The elements Tab stops at, in order: no element in the page sets a positive tab index. */
  const tabStops = () =>
    [...document.querySelectorAll<HTMLElement>("button, [tabindex]")].filter(
      (element) => element.tabIndex >= 0 && element.closest("[inert]") === null,
    );

  it("are one Tab stop, on the selected tab", async () => {
    await start();
    expect(tabs().filter((each) => each.tabIndex === 0)).toEqual([
      tab("Overview"),
    ]);
    fireEvent.click(tab("Agents at work"));
    expect(tabs().filter((each) => each.tabIndex === 0)).toEqual([
      tab("Agents at work"),
    ]);
  });

  it("move with ← and →, selecting the place as focus moves, and stop at the ends", async () => {
    await start();
    tab("Overview").focus();
    const press = (key: string) =>
      fireEvent.keyDown(document.activeElement ?? document.body, { key });
    press("ArrowLeft");
    expect(selected()).toEqual(["Overview"]);
    expect(document.activeElement).toBe(tab("Overview"));
    for (const name of NAMES.slice(1)) {
      press("ArrowRight");
      expect(selected()).toEqual([name]);
      expect(document.activeElement).toBe(tab(name));
      expect(panel().textContent).toBe(placeholderOf(name));
    }
    press("ArrowRight");
    expect(selected()).toEqual(["Branches"]);
    expect(document.activeElement).toBe(tab("Branches"));
    press("ArrowLeft");
    expect(selected()).toEqual(["Agents at work"]);
    expect(document.activeElement).toBe(tab("Agents at work"));
  });

  it.each([
    ["⌘", { metaKey: true }],
    ["⌃", { ctrlKey: true }],
    ["⌥", { altKey: true }],
  ])("leave ← and → with %s held to macOS", async (_held, modifier) => {
    await start();
    fireEvent.click(tab("Code"));
    tab("Code").focus();
    for (const key of ["ArrowLeft", "ArrowRight"]) {
      expect(fireEvent.keyDown(tab("Code"), { key, ...modifier }), key).toBe(
        true,
      );
    }
    expect(selected()).toEqual(["Code"]);
    expect(document.activeElement).toBe(tab("Code"));
  });

  it("take focus after the dock and before the place: dock, header, content", async () => {
    await start();
    const regions = tabStops().map((element) =>
      element.closest("nav")
        ? "dock"
        : element.getAttribute("role") === "tab"
          ? "header"
          : element.getAttribute("role") === "tabpanel"
            ? "content"
            : `other: ${element.outerHTML}`,
    );
    expect(regions.filter((region, at) => region !== regions[at - 1])).toEqual([
      "dock",
      "header",
      "content",
    ]);
    expect(regions.filter((region) => region !== "dock")).toEqual([
      "header",
      "content",
    ]);
  });
});

// What the phase 2 table leaves out isn't drawn at all: not as an item that is off.
describe("what the space leaves out (criterion 7)", () => {
  it.each([1440, 1119])(
    "shows no status badge, count, New task, dispatch bar, jump field, pinned list or Update, at %i px",
    async (width) => {
      setWidth(width);
      const { container } = await start();
      // A count or a version is a number; the app's name is the only text with a digit.
      expect(container.textContent?.replaceAll("E6 Code", "")).not.toMatch(
        /\d/,
      );
      for (const role of ["textbox", "searchbox", "combobox", "status"]) {
        expect(screen.queryAllByRole(role), role).toEqual([]);
      }
      for (const words of [
        /new task/i,
        /dispatch/i,
        /hand work/i,
        /jump/i,
        /needs you/i,
        /review queue/i,
        /update/i,
      ]) {
        expect(screen.queryAllByText(words), String(words)).toEqual([]);
        expect(
          screen.queryAllByRole("button", { name: words }),
          String(words),
        ).toEqual([]);
      }
    },
  );
});

// The test setup (jsdom) doesn't lay pages out, so the space's look is pinned here, in the style sheet.
describe("the space's styles", () => {
  const sheet = declarations(
    readFileSync(
      join(dirname(fileURLToPath(import.meta.url)), "styles.css"),
      "utf8",
    ),
  );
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

  it("draws the header 58 px high, 28 px from the top, with the glyph at 52 px and radius 15", () => {
    expect(rule(".space")).toMatchObject({ "padding-top": "28px" });
    expect(rule(".space-header")).toMatchObject({ height: "58px" });
    expect(rule(".space-glyph")).toMatchObject({
      width: "52px",
      height: "52px",
      "border-radius": "15px",
    });
  });

  it("sets the name as the space's title, and the path in monospace, giving way at its start with an ellipsis", () => {
    expect(rule(".space-name")).toMatchObject({
      "font-size": "var(--e6-type-space-title-size)",
      "font-weight": "var(--e6-type-space-title-weight)",
      "letter-spacing": "var(--e6-type-space-title-tracking)",
    });
    expect(rule(".space-path")).toMatchObject({
      display: "flex",
      "font-family": "var(--e6-font-code)",
    });
    expect(rule(".space-path-head")).toMatchObject({
      overflow: "hidden",
      "text-overflow": "ellipsis",
      "white-space": "nowrap",
    });
    expect(rule(".space-path-tail")).toMatchObject({ "white-space": "nowrap" });
  });

  it("draws the tabs as a segmented control: a glass holder, tabs 28 px high whose labels never wrap, and the selected one filled", () => {
    expect(rule(".place-tabs")).toMatchObject({
      padding: "4px",
      "border-radius": "12px",
    });
    expect(rule(".place-tab")).toMatchObject({
      height: "28px",
      padding: "0 12px",
      "border-radius": "9px",
      "white-space": "nowrap",
    });
    expect(rule('.place-tab[aria-selected="true"]')).toMatchObject({
      background: "var(--e6-bg-pressed)",
      "box-shadow": "inset 0 1px 0 var(--e6-glass-highlight)",
    });
  });

  it("gives the header's and the place's text only the text-primary or text-secondary role, at full strength", () => {
    const ROLES = ["var(--e6-text-primary)", "var(--e6-text-secondary)"];
    const space = sheet.filter((declaration) =>
      declaration.blocks.some((block) => /\.(space|place)\b/.test(block)),
    );
    expect(rule(".space-name")).toHaveProperty("color");
    expect(rule(".space-path")).toHaveProperty("color");
    for (const { property, value } of space) {
      if (/^(color|-webkit-text-fill-color)$/.test(property)) {
        expect(ROLES, property).toContain(value);
      }
      expect(["opacity", "filter", "mix-blend-mode"]).not.toContain(property);
    }
  });
});
