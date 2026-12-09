// @vitest-environment jsdom
// BD-004: the open repository's space in the content column: its header, the tabs of its five places and their
// placeholders, which place it opens on, and how the Repository menu's places and Settings meet; and the open
// repository's card in the dock, which holds the same places. The core is a stand-in (test-support/core.ts); its own
// tests cover the Repository menu (src-tauri/tests/menu.rs and dock.rs).
import {
  act,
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

/**
 * Draws the app with the core showing `first`, and waits until the page shows it. `crossfade` runs a switch of space;
 * without it a switch is instant.
 */
async function start(
  first: View = TWO,
  crossfade?: (update: () => void) => void,
) {
  const core = fakeCore(first);
  const drawn = render(<App theme={testTheme()} crossfade={crossfade} />);
  await settle();
  return { core, ...drawn };
}

const dock = () => screen.getByRole("navigation", { name: "Dock" });
const content = () => screen.getByRole("main");
/** The dock's list: a tree, whose open repository holds its places. */
const tree = () => within(dock()).getByRole("tree", { name: "Repositories" });
/** A row of the dock's tree, a repository's or a place's, by the name VoiceOver reads. */
const dockItem = (name: string) =>
  within(tree()).getByRole("treeitem", { name });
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

/** What VoiceOver reads a row of the dock's tree by: its label, or its text when it has none. */
const spoken = (row: Element | null) =>
  row?.getAttribute("aria-label") ?? row?.textContent ?? null;
/** The rows of the dock's tree in order, each by what VoiceOver reads. */
const dockRows = () => within(tree()).getAllByRole("treeitem").map(spoken);
/** The open card's places: the rows at the tree's second level. */
const dockPlaces = () =>
  within(tree())
    .queryAllByRole("treeitem")
    .filter((row) => row.getAttribute("aria-level") === "2");
/** The rows VoiceOver announces as selected. */
const selectedInDock = () =>
  within(tree()).queryAllByRole("treeitem", { selected: true }).map(spoken);
/** The rows of the dock's tree that Tab stops at. */
const dockStops = () =>
  within(tree())
    .getAllByRole("treeitem")
    .filter((row) => row.tabIndex === 0)
    .map(spoken);
/** Presses `key` where focus is; says whether the page left the key's default action alone. */
const press = (key: string, held: object = {}) =>
  fireEvent.keyDown(document.activeElement ?? document.body, { key, ...held });
const focused = () => spoken(document.activeElement);
/** Moves focus down the dock's tree from the open repository, `steps` rows. */
function arrowDown(steps: number) {
  dockItem("web").focus();
  for (let step = 0; step < steps; step += 1) press("ArrowDown");
}

describe("the open repository's card in the dock (criteria 1, 2 and 3)", () => {
  it("holds the open repository's glyph and name, then its five places in order, with no counts", async () => {
    await start();
    expect(
      within(tree())
        .getAllByRole("treeitem")
        .map((row) => [
          spoken(row),
          row.getAttribute("aria-level"),
          row.getAttribute("aria-posinset"),
          row.getAttribute("aria-setsize"),
        ]),
    ).toEqual([
      ["web", "1", "1", "2"],
      ...NAMES.map((name, at) => [name, "2", String(at + 1), "5"]),
      ["api", "1", "2", "2"],
    ]);
    const glyph = dockItem("web").querySelector(".glyph");
    expect(glyph?.textContent).toBe("W");
    expect(glyph?.getAttribute("data-colour")).toBe("ocean");
    for (const place of dockPlaces()) {
      const icons = place.querySelectorAll("svg");
      expect(icons, spoken(place) ?? "").toHaveLength(1);
      expect(icons[0]?.getAttribute("aria-hidden")).toBe("true");
      expect(icons[0]?.getAttribute("width")).toBe("16");
    }
    expect(tree().textContent).not.toMatch(/\d/);
  });

  it("speaks each repository by its name alone, the open one included, without what waits (criterion 8)", async () => {
    await start();
    for (const name of ["web", "api"]) {
      expect(dockItem(name).getAttribute("aria-level")).toBe("1");
    }
    expect(tree().textContent).not.toMatch(/waits/i);
  });

  it("announces the open repository and the current place as selected, and follows a place chosen in the tabs (criterion 8)", async () => {
    await start();
    expect(selectedInDock()).toEqual(["web", "Overview"]);
    fireEvent.click(tab("Branches"));
    expect(selectedInDock()).toEqual(["web", "Branches"]);
  });

  it("follows the repository the user opens, which holds its places, on Overview (criterion 2)", async () => {
    const { core } = await start();
    fireEvent.click(dockItem("Code"));
    fireEvent.click(dockItem("api"));
    expect(core.sent).toEqual([
      { command: "open_repository", args: { index: 1 } },
    ]);
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(dockRows()).toEqual(["web", "api", ...NAMES]);
    expect(selectedInDock()).toEqual(["api", "Overview"]);
    expect(
      dockItem("api").querySelector(".glyph")?.getAttribute("data-colour"),
    ).toBe("copper");
  });

  it.each(NAMES)(
    "shows %s's placeholder when it is chosen in the dock, and marks it there and in the tabs",
    async (name) => {
      const { core } = await start();
      fireEvent.click(tab(name === "Code" ? "Branches" : "Code"));
      fireEvent.click(dockItem(name));
      expect(selected()).toEqual([name]);
      expect(selectedInDock()).toEqual(["web", name]);
      expect(panel().textContent).toBe(placeholderOf(name));
      expect(core.sent).toEqual([]);
    },
  );
});

describe("the dock from the keyboard (criterion 8)", () => {
  it("is one Tab stop, on the open repository", async () => {
    await start();
    expect(dockStops()).toEqual(["web"]);
  });

  it("moves with ↓ and ↑ through the repositories and the open one's places, focus alone, and stops at the ends", async () => {
    const { core } = await start();
    dockItem("web").focus();
    const order = ["web", ...NAMES, "api"];
    for (const name of order.slice(1)) {
      expect(press("ArrowDown"), name).toBe(false);
      expect(focused()).toBe(name);
      expect(dockStops()).toEqual([name]);
    }
    press("ArrowDown");
    expect(focused()).toBe("api");
    for (const name of order.slice(0, -1).reverse()) {
      expect(press("ArrowUp"), name).toBe(false);
      expect(focused()).toBe(name);
    }
    press("ArrowUp");
    expect(focused()).toBe("web");
    expect(selectedInDock()).toEqual(["web", "Overview"]);
    expect(selected()).toEqual(["Overview"]);
    expect(core.sent).toEqual([]);
  });

  it("chooses the focused place with Return, keeping focus on it, and opens the focused repository with Return", async () => {
    const { core } = await start();
    arrowDown(3);
    expect(focused()).toBe("Code");
    expect(press("Enter")).toBe(false);
    expect(selected()).toEqual(["Code"]);
    expect(selectedInDock()).toEqual(["web", "Code"]);
    expect(focused()).toBe("Code");
    expect(core.sent).toEqual([]);
    for (let step = 0; step < 3; step += 1) press("ArrowDown");
    expect(focused()).toBe("api");
    expect(press("Enter")).toBe(false);
    expect(core.sent).toEqual([
      { command: "open_repository", args: { index: 1 } },
    ]);
  });

  it.each([
    ["⌘", { metaKey: true }],
    ["⌃", { ctrlKey: true }],
    ["⌥", { altKey: true }],
  ])(
    "leaves ↑, ↓ and Return on a place with %s held to macOS",
    async (_held, modifier) => {
      await start();
      arrowDown(2);
      for (const key of ["ArrowUp", "ArrowDown"]) {
        expect(press(key, modifier), key).toBe(true);
      }
      press("Enter", modifier);
      expect(focused()).toBe("Pull requests");
      expect(selected()).toEqual(["Overview"]);
    },
  );

  it("skips a folder being added, which can't be opened", async () => {
    await start(
      view({ ...TWO, open: 1, busy: { name: "notes", step: "adding" } }),
    );
    dockItem("api").focus();
    for (let step = 0; step < 6; step += 1) press("ArrowDown");
    expect(focused()).toBe("Branches");
    const busy = within(tree()).getByRole("treeitem", { name: /notes/ });
    expect(busy.getAttribute("aria-disabled")).toBe("true");
    expect(busy.getAttribute("aria-level")).toBe("1");
  });

  it("keeps one Tab stop when the focused place goes as the window narrows, and focus goes to the open repository", async () => {
    await start();
    arrowDown(3);
    act(() => setWidth(1119));
    expect(dockPlaces()).toEqual([]);
    expect(dockStops()).toEqual(["web"]);
    expect(focused()).toBe("web");
  });

  it("keeps one Tab stop when the focused place goes as another repository opens, and focus goes to that one", async () => {
    const { core } = await start();
    arrowDown(3);
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(dockStops()).toEqual(["api"]);
    expect(focused()).toBe("api");
  });
});

// The Repository menu changes the place or the open repository wherever focus is. Focus in the tab row or the dock's
// tree moves with the row's Tab stop; focus anywhere else stays (decision 0007).
describe("focus as the Repository menu changes the place or the repository (criterion 8)", () => {
  it("moves from a tab to the tab of the place the core sends, as ⌘3 makes it", async () => {
    const { core } = await start();
    tab("Overview").focus();
    await core.goTo("code");
    expect(document.activeElement).toBe(tab("Code"));
    expect(tabs().filter((each) => each.tabIndex === 0)).toEqual([tab("Code")]);
  });

  it("moves from a tab to Overview's tab when another repository opens, as ⌃⌘↓ makes it", async () => {
    const { core } = await start();
    fireEvent.click(tab("Code"));
    tab("Code").focus();
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(title()).toBe("api");
    expect(document.activeElement).toBe(tab("Overview"));
  });

  it("moves from the open repository's row to the repository the core opens, as ⌃⌘↓ makes it", async () => {
    const { core } = await start();
    dockItem("web").focus();
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(focused()).toBe("api");
    expect(dockStops()).toEqual(["api"]);
  });

  const ABC = ["alpha", "beta", "gamma"];
  const THREE = (open: number, revision = 1) =>
    view({ repositories: ABC.map((name) => listed(name)), open, revision });
  /** Opens the repository of the row named `name` as the user does: the row takes focus as it is clicked, or Return. */
  const OPEN_BY = {
    "a click": (name: string) => {
      dockItem(name).focus();
      fireEvent.click(dockItem(name));
    },
    Return: (name: string) => {
      dockItem(name).focus();
      press("Enter");
    },
  };

  // The row takes focus while another repository is open, then opens its own: when the menu opens the one that was
  // open before, focus moves to that one's row all the same.
  it.each([
    ["⌃⌘↑", "the last", "a click", "gamma", "beta"],
    ["⌃⌘↑", "the last", "Return", "gamma", "beta"],
    ["⌃⌘↑", "a middle", "Return", "beta", "alpha"],
    ["⌃⌘↓", "the first", "Return", "alpha", "beta"],
  ] as const)(
    "moves, as %s makes it, from %s repository's row, opened with %s, to the row of the repository that opens",
    async (_keys, _which, how, row, before) => {
      const { core } = await start(THREE(ABC.indexOf(before)));
      OPEN_BY[how](row);
      expect(core.sent).toEqual([
        { command: "open_repository", args: { index: ABC.indexOf(row) } },
      ]);
      await core.show(THREE(ABC.indexOf(row), 2));
      expect(focused()).toBe(row);
      await core.show(THREE(ABC.indexOf(before), 3));
      expect(focused()).toBe(before);
      expect(dockStops()).toEqual([before]);
    },
  );

  it("moves from a repository's row the user moved to, not the open one's, to the row of the repository that opens", async () => {
    const { core } = await start(THREE(1));
    dockItem("alpha").focus();
    await core.show(THREE(2, 2));
    expect(focused()).toBe("gamma");
    expect(dockStops()).toEqual(["gamma"]);
  });

  it("leaves the dock's Tab stop on the open repository's row once another repository has opened, not on the place that had focus", async () => {
    const { core } = await start();
    arrowDown(3);
    expect(focused()).toBe("Code");
    panel().focus();
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    await core.show(view({ ...TWO, revision: 3, open: 0 }));
    expect(dockStops()).toEqual(["web"]);
  });

  it("stays on a place in the dock as the core sends another place: that row stays the dock's Tab stop", async () => {
    const { core } = await start();
    arrowDown(1);
    expect(focused()).toBe("Overview");
    await core.goTo("code");
    expect(selectedInDock()).toEqual(["web", "Code"]);
    expect(focused()).toBe("Overview");
    expect(dockStops()).toEqual(["Overview"]);
  });

  it("stays on the place that shows, as the core sends another place or opens another repository", async () => {
    const { core } = await start();
    panel().focus();
    await core.goTo("code");
    expect(document.activeElement).toBe(panel());
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(title()).toBe("api");
    expect(document.activeElement).toBe(panel());
  });
});

describe("a place chosen in the dock while Settings is open (criterion 10)", () => {
  it("closes Settings and shows the place clicked", async () => {
    await start();
    openSettings();
    expect(settingsShows()).toBe(true);
    fireEvent.click(dockItem("Agents at work"));
    expect(settingsShows()).toBe(false);
    expect(selected()).toEqual(["Agents at work"]);
  });

  it("closes Settings and shows the place Return chooses, keeping focus on it", async () => {
    await start();
    openSettings();
    dockItem("Pull requests").focus();
    press("Enter");
    expect(settingsShows()).toBe(false);
    expect(selected()).toEqual(["Pull requests"]);
    expect(document.activeElement).toBe(dockItem("Pull requests"));
  });
});

// Settings takes the space's place, so the tab or the place it was opened from is drawn anew as it closes, and the
// place or the repository may change while it is open. Focus returns to the Tab stop of the group it was opened from:
// the selected tab, the place that shows, or the dock's row (BD-005 criterion 1, decision 0007).
describe("focus as Settings closes over the space (criterion 10)", () => {
  /** ⌘, and the menu item tell the page with this event (src-tauri/src/menu.rs). */
  const openSettingsWithKeys = () =>
    act(() => {
      window.dispatchEvent(new Event("e6-open-settings"));
    });
  const CLOSE = [
    ["Esc", () => press("Escape")],
    [
      "the back button",
      () =>
        fireEvent.click(within(content()).getByRole("button", { name: "web" })),
    ],
  ] as const;

  it.each(CLOSE)(
    "returns to the tab it was opened from, closed with %s",
    async (_how, close) => {
      await start();
      fireEvent.click(tab("Code"));
      tab("Code").focus();
      openSettingsWithKeys();
      expect(settingsShows()).toBe(true);
      close();
      expect(settingsShows()).toBe(false);
      expect(document.activeElement).toBe(tab("Code"));
    },
  );

  it("returns to the selected tab when it was opened from a tab, closed with Esc after focus moved to the dock", async () => {
    await start();
    fireEvent.click(tab("Code"));
    tab("Code").focus();
    openSettingsWithKeys();
    dockItem("web").focus();
    press("Escape");
    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(tab("Code"));
  });

  it.each(CLOSE)(
    "returns to the place it was opened from, closed with %s",
    async (_how, close) => {
      await start();
      fireEvent.click(tab("Code"));
      panel().focus();
      openSettingsWithKeys();
      close();
      expect(settingsShows()).toBe(false);
      expect(document.activeElement).toBe(panel());
      expect(panel().textContent).toBe(placeholderOf("Code"));
    },
  );

  it("returns to the tab of the place the core sends, opened from a tab, as ⌘3 makes it", async () => {
    const { core } = await start();
    tab("Overview").focus();
    openSettingsWithKeys();
    await core.goTo("code");
    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(tab("Code"));
  });

  it("returns to the row of the repository the core opens, opened from a place in the dock, as ⌃⌘↓ makes it", async () => {
    const { core } = await start();
    dockItem("Pull requests").focus();
    openSettingsWithKeys();
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(settingsShows()).toBe(false);
    expect(focused()).toBe("api");
    expect(dockStops()).toEqual(["api"]);
  });

  it("falls back to the selected tab when it was opened with focus on the page itself", async () => {
    await start();
    fireEvent.click(tab("Code"));
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    openSettingsWithKeys();
    press("Escape");
    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(tab("Code"));
  });
});

describe("the open card in narrow windows (criterion 6)", () => {
  it("holds the places at 1120 px; at 1119 px they are in the tabs alone, and the open repository is still marked", async () => {
    setWidth(1120);
    await start();
    expect(dockPlaces().map(spoken)).toEqual(NAMES);
    act(() => setWidth(1119));
    expect(dockRows()).toEqual(["web", "api"]);
    expect(selectedInDock()).toEqual(["web"]);
    expect(tabs().map((each) => each.textContent)).toEqual(NAMES);
    act(() => setWidth(1120));
    expect(dockPlaces().map(spoken)).toEqual(NAMES);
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
      for (const role of ["textbox", "searchbox", "combobox"]) {
        expect(screen.queryAllByRole(role), role).toEqual([]);
      }
      // The one status is BD-006's announcer, which says nothing until a removal: it is no badge.
      expect(
        screen.queryAllByRole("status").map((status) => status.textContent),
      ).toEqual([""]);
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
          declaration.blocks.length === 1 && declaration.blocks[0] === selector,
      )
      .map((declaration) => [declaration.property, declaration.value]),
  );

// Criterion 5 and the description's Colour rule (design §5.2 and §5.3): the open repository's colour tints a glow
// behind the content, beside the Iris glow, and the border and shadow of its dock card. Opening another repository
// changes both. With Reduce Transparency there is no glow.
describe("the open repository's colour (criterion 5)", () => {
  const glows = () => [...document.querySelectorAll(".glow")];
  const colourOf = (element: Element | null | undefined) =>
    element?.getAttribute("data-colour");
  const card = () => dock().querySelector(".dock-card");

  it("tints a second glow and the open card, and both follow the repository the user opens (criterion 2)", async () => {
    const { core } = await start();
    expect(glows().map(colourOf)).toEqual([null, "ocean"]);
    expect(colourOf(card())).toBe("ocean");
    fireEvent.click(dockItem("api"));
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(glows().map(colourOf)).toEqual([null, "copper"]);
    expect(colourOf(card())).toBe("copper");
  });

  // Design screen 7 draws Settings with the Iris glow only, while the open card keeps its colour (decision 0007).
  it("draws only the Iris glow while Settings shows, and the second glow again once Settings closes", async () => {
    const { core } = await start();
    openSettings();
    expect(settingsShows()).toBe(true);
    expect(glows().map(colourOf)).toEqual([null]);
    expect(colourOf(card())).toBe("ocean");
    fireEvent.keyDown(document.activeElement ?? document.body, {
      key: "Escape",
    });
    expect(settingsShows()).toBe(false);
    expect(glows().map(colourOf)).toEqual([null, "ocean"]);
    openSettings();
    expect(glows().map(colourOf)).toEqual([null]);
    await core.goTo("code");
    expect(settingsShows()).toBe(false);
    expect(glows().map(colourOf)).toEqual([null, "ocean"]);
  });

  // Where the second glow sits (decision 0007): under the Iris glow, at the content column's bottom right, where the
  // design's overview render draws the colour; in short windows it stops 360 px under the Iris glow's top. In Chrome
  // with the app's markup and styles, from 600 × 400 to 1440 × 900, it then reached no text outside a panel beyond the
  // blur's faint edge on the placeholder at 600 px wide; at the bottom without the stop it came up under the
  // placeholder and the tabs at the minimum size.
  it("puts the second glow under the Iris glow, at the window's bottom, but no higher than 360 px under the Iris glow's top", () => {
    const iris = rule(".glow");
    expect(iris).toMatchObject({
      "--glow-size": "420px",
      width: "var(--glow-size)",
      height: "var(--glow-size)",
    });
    const stop = Number.parseFloat(iris.top ?? "") + 360;
    expect(rule(".repository-glow")).toMatchObject({
      top: `max(${stop}px, 100% - var(--glow-size))`,
    });
    // It keeps the Iris glow's size and its distance from the column's right edge.
    for (const property of ["right", "left", "bottom", "width", "height"]) {
      expect(rule(".repository-glow")).not.toHaveProperty(property);
    }
  });

  it("hides the second glow from VoiceOver, and from Reduce Transparency's rule for glows", async () => {
    await start();
    const second = glows()[1];
    expect(second?.getAttribute("aria-hidden")).toBe("true");
    // The rule hides every element with the glow class (App.test.tsx checks it).
    expect(second?.classList.contains("glow")).toBe(true);
  });

  it("draws the second glow as the Iris glow, in the repository's fill", () => {
    expect(rule(".repository-glow")).toMatchObject({
      background: "var(--tile-fill)",
    });
    expect(rule(".repository-glow")).not.toHaveProperty("filter");
    expect(rule(".repository-glow")).not.toHaveProperty("opacity");
    // Both rules weigh the same, so the fill wins over Iris only by coming later in the sheet.
    const at = (selector: string) =>
      sheet.findIndex(
        (declaration) =>
          declaration.blocks[0] === selector &&
          declaration.property === "background",
      );
    expect(at(".repository-glow")).toBeGreaterThan(at(".glow"));
  });

  it("draws the open card's border all round in the colour at 33%, its top highlight inside it, and its shadow in the colour", () => {
    expect(rule(".dock-card")).toMatchObject({
      "box-shadow": "var(--tile-card-shadow)",
    });
    expect(rule(".dock-card::before")).toMatchObject({
      border: "1px solid var(--tile-card-border)",
      "box-shadow": "inset 0 1px 0 var(--e6-glass-highlight)",
    });
    expect(rule(".dock-card::before")).not.toHaveProperty("border-top-color");
  });

  it("keeps the card's border under Reduce Transparency, and drops its shadow as the glass's", () => {
    expect(rule(':root[data-transparency="reduced"] .dock-card')).toEqual({
      "box-shadow": "none",
    });
    expect(
      rule(':root[data-transparency="reduced"] .dock-card::before'),
    ).toEqual({});
  });
});

// Criterion 6 and "Narrow windows": tab labels never wrap, and the header holds down to the minimum window size. The
// test setup (jsdom) doesn't lay pages out. In Chrome on this Mac, with the app's markup and styles (decision 0007),
// the tab row was 467 px wide; with the header on one row, the tabs ran past the window at 600 px and the name was
// cut to 45 px at 700 px.
describe("the header in narrow windows (criterion 6)", () => {
  const TAB_ROW = 467;

  it("moves the tabs to a row of their own, at its start, when they and 160 px of title don't fit beside the glyph", () => {
    expect(rule(".space-header")).toMatchObject({
      "flex-wrap": "wrap",
      "min-height": "58px",
      "row-gap": "10px",
    });
    expect(rule(".space-header")).not.toHaveProperty("height");
    expect(rule(".space-title")).toMatchObject({ flex: "1 1 160px" });
    expect(rule(".place-tabs")).toMatchObject({ flex: "none" });
    expect(rule(".place-tabs")).not.toHaveProperty("margin-left");
  });

  it("has room for the tab row in the narrow content column at the minimum window width", () => {
    const config = JSON.parse(
      readFileSync(
        join(
          dirname(fileURLToPath(import.meta.url)),
          "../src-tauri/tauri.conf.json",
        ),
        "utf8",
      ),
    ) as { app: { windows: { minWidth: number }[] } };
    const minWidth = config.app.windows[0]?.minWidth ?? 0;
    const px = (value: string | undefined) => Number.parseFloat(value ?? "");
    const narrowDock = px(rule('.shell[data-dock="narrow"]')["--dock-width"]);
    const margin = px(rule(".shell")["--content-margin"]);
    expect(minWidth - narrowDock - margin).toBeGreaterThanOrEqual(TAB_ROW);
  });
});

// Criterion 11 and "Motion": switching spaces crossfades the content column. space-crossfade.ts runs the crossfade
// through the web view's view transition, or at once with Reduce Motion on; here the test holds it, to see which
// changes are switches and what shows before and after. In Chrome with the app's markup and styles (decision 0007),
// a crossfade of the whole window ghosted the dock's open card between its rows.
describe("switching spaces (criterion 11)", () => {
  /** A crossfade that holds each switch until the test finishes it, as the view transition holds its update. */
  function held() {
    const updates: (() => void)[] = [];
    const crossfade = (update: () => void) => {
      updates.push(update);
    };
    const finish = () => {
      act(() => {
        for (const update of updates.splice(0)) update();
      });
    };
    return { crossfade, updates, finish };
  }

  it("crossfades when another repository opens: the old space shows until the crossfade draws the new one", async () => {
    const { crossfade, updates, finish } = held();
    const { core } = await start(TWO, crossfade);
    fireEvent.click(dockItem("api"));
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(updates).toHaveLength(1);
    expect(title()).toBe("web");
    finish();
    expect(title()).toBe("api");
    expect(selected()).toEqual(["Overview"]);
  });

  // The view transition takes the new look as soon as the update returns, so the update can't leave the drawing to
  // React's next turn.
  it("has the new space drawn by the time the crossfade's update returns", async () => {
    const { crossfade, updates } = held();
    const { core } = await start(TWO, crossfade);
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(updates).toHaveLength(1);
    const [update] = updates;
    act(() => {
      update?.();
      expect(title()).toBe("api");
    });
  });

  it("draws the newest view once the crossfade runs, when more came while it waited", async () => {
    const { crossfade, updates, finish } = held();
    const { core } = await start(TWO, crossfade);
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    await core.show(
      view({ repositories: [WEB, API, listed("docs")], open: 1, revision: 3 }),
    );
    expect(updates).toHaveLength(1);
    expect(title()).toBe("web");
    finish();
    expect(title()).toBe("api");
    expect(dockItem("docs")).toBeTruthy();
    expect(updates).toEqual([]);
  });

  it("doesn't crossfade the first view, a change of place, or a view that keeps the same repository open", async () => {
    const { crossfade, updates } = held();
    const { core } = await start(TWO, crossfade);
    fireEvent.click(tab("Code"));
    await core.goTo("branches");
    await core.show(
      view({ repositories: [WEB, API, listed("docs")], open: 0, revision: 2 }),
    );
    // The same repository at another place in the list.
    await core.show(view({ repositories: [API, WEB], open: 1, revision: 3 }));
    expect(updates).toEqual([]);
    expect(title()).toBe("web");
    expect(selected()).toEqual(["Branches"]);
  });

  it("doesn't crossfade the first repository opening from first run: there was no space before it", async () => {
    const { crossfade, updates } = held();
    const { core } = await start(view(), crossfade);
    await core.show(view({ repositories: [WEB], open: 0, revision: 2 }));
    expect(updates).toEqual([]);
    expect(title()).toBe("web");
  });

  // While a switch runs the page marks the root (space-crossfade.ts): the content column then fades on its own, and
  // the rest of the window, the dock and the glows among it, shows the new space at once. The glows don't move.
  it("fades the content column only, while the root is marked", () => {
    expect(rule(':root[data-crossfade="space"] .content')).toEqual({
      "view-transition-name": "space",
    });
    expect(
      rule(':root[data-crossfade="space"]::view-transition-old(root)'),
    ).toEqual({ display: "none" });
    expect(
      rule(':root[data-crossfade="space"]::view-transition-new(root)'),
    ).toEqual({ animation: "none" });
  });

  const PARTS = [
    "::view-transition-group(space)",
    "::view-transition-old(space)",
    "::view-transition-new(space)",
  ];
  /** The values of a property for one part of the crossfade, in rules inside the blocks `outer`. */
  const valuesFor = (part: string, property: string, outer: string[]) =>
    sheet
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

  // Design §7 M1 allows 300 ms at most; the theme's crossfade takes 200 (decision 0003), and so does this one.
  it.each(PARTS)("lasts 200 ms, within the design's 300: %s", (part) => {
    const durations = valuesFor(part, "animation-duration", []);
    expect(durations).toEqual(["200ms"]);
    expect(Number.parseFloat(durations[0] ?? "")).toBeLessThanOrEqual(300);
  });

  it.each(PARTS)("has no animation under Reduce Motion: %s", (part) => {
    expect(
      valuesFor(part, "animation", ["@media (prefers-reduced-motion: reduce)"]),
    ).toEqual(["none"]);
  });
});

describe("the space's styles", () => {
  it("draws the header at least 58 px high, 28 px from the top, with the glyph at 52 px and radius 15", () => {
    expect(rule(".space")).toMatchObject({ "padding-top": "28px" });
    expect(rule(".space-header")).toMatchObject({ "min-height": "58px" });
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
    // The start shrinks; the folder's name keeps its width, but never more than the line's, so a name too long for
    // the line alone gives way with its own ellipsis.
    expect(rule(".space-path-head")).toMatchObject({
      flex: "0 1000 auto",
      "min-width": "0",
      overflow: "hidden",
      "text-overflow": "ellipsis",
      "white-space": "nowrap",
    });
    expect(rule(".space-path-tail")).toMatchObject({
      flex: "0 0 auto",
      "max-width": "100%",
      overflow: "hidden",
      "text-overflow": "ellipsis",
      "white-space": "nowrap",
    });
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

// §6 Dock · open space. The card's glass is BD-003's; its tint is under "the open repository's colour".
describe("the open card's styles", () => {
  it("draws the open repository's glyph at 34 px with radius 10, and its name at 14 px, in the full dock", () => {
    expect(rule('.shell[data-dock="full"] .dock-card .glyph')).toMatchObject({
      width: "34px",
      height: "34px",
      "border-radius": "10px",
      "font-size": "15.64px",
    });
    expect(
      rule('.shell[data-dock="full"] .dock-card .repository-name'),
    ).toMatchObject({ "font-size": "14px" });
  });

  it("draws each place 30 px high with radius 9, and the current one filled at weight 600", () => {
    expect(rule(".dock-place")).toMatchObject({
      height: "30px",
      "border-radius": "9px",
    });
    expect(rule('.dock-place[aria-selected="true"]')).toMatchObject({
      background: "var(--e6-bg-pressed)",
      "font-weight": "600",
    });
  });

  it("never fills the open repository's own row: its glyph doesn't sit on a selected row", () => {
    const filled = sheet.filter(
      (declaration) =>
        declaration.blocks.some((block) =>
          /\.repository\[aria-selected="true"\]/.test(block),
        ) && declaration.property.startsWith("background"),
    );
    expect(filled).toEqual([]);
  });

  it("gives the places' text only the text-primary or text-secondary role, at full strength", () => {
    const ROLES = ["var(--e6-text-primary)", "var(--e6-text-secondary)"];
    const card = sheet.filter((declaration) =>
      declaration.blocks.some((block) => /\.dock-(card|places?)\b/.test(block)),
    );
    expect(rule(".dock-place")).toHaveProperty("color");
    for (const { property, value } of card) {
      if (/^(color|-webkit-text-fill-color)$/.test(property)) {
        expect(ROLES, property).toContain(value);
      }
      expect(["opacity", "filter", "mix-blend-mode"]).not.toContain(property);
    }
  });
});
