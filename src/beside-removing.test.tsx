// @vitest-environment jsdom
// BD-004's meeting points with BD-006 (criterion 12), in the page: a dock item's right-click menu on the open card,
// the space of a repository whose folder is missing, and the space after a removal. The core is a stand-in
// (test-support/core.ts); the core's own tests cover the one Repository menu (src-tauri/tests/menu.rs and
// native_menu.rs) and Previous and Next beside the folder checks (src-tauri/tests/removing.rs).
import {
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { App } from "./App.tsx";
import {
  clearMocks,
  fakeCore,
  type Listed,
  listed,
  settle,
  type View,
  view,
} from "./test-support/core.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

function setWidth(width: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  window.dispatchEvent(new Event("resize"));
}

beforeEach(() => setWidth(1440));

afterEach(() => {
  cleanup();
  clearMocks();
  document.head.replaceChildren();
  clearMarks();
});

async function start(first: View) {
  const core = fakeCore(first);
  render(<App theme={testTheme()} />);
  await settle();
  return core;
}

/** The five places, in the order of the tabs and of ⌘1 to ⌘5, each with the name the core sends it by. */
const PLACES = [
  ["Overview", "overview"],
  ["Pull requests", "pull-requests"],
  ["Code", "code"],
  ["Agents at work", "agents-at-work"],
  ["Branches", "branches"],
] as const;

const dock = () => screen.getByRole("navigation", { name: "Dock" });
const content = () => screen.getByRole("main");
const tree = () => within(dock()).getByRole("tree", { name: "Repositories" });
const dockItem = (name: string) =>
  within(tree()).getByRole("treeitem", { name });
const title = () =>
  within(content()).getByRole("heading", { level: 1 }).textContent;
const tabList = () => screen.getByRole("tablist", { name: "Places" });
const tab = (name: string) => within(tabList()).getByRole("tab", { name });
const selected = () =>
  within(tabList())
    .getAllByRole("tab", { selected: true })
    .map((each) => each.textContent);
const panel = () => screen.getByRole("tabpanel");
const placeholderOf = (name: string) =>
  `${name} will be here in a later build.`;

const missing = (item: Listed): Listed => ({ ...item, folder: "missing" });
const refused = (item: Listed): Listed => ({ ...item, folder: "refused" });

const NOTES = listed("notes");
const FACTORY = listed("factory-app", "copper", "/Volumes/Work/factory-app");
const DESIGN = listed("design", "olive");
const THREE = [NOTES, FACTORY, DESIGN];

describe("the open card's right-click menu (criterion 12)", () => {
  it("opens the open item's menu on a right-click anywhere on its card, its places included, and chooses no place", async () => {
    const core = await start(view({ repositories: THREE, open: 1 }));
    const card = dockItem("factory-app").closest("li");
    if (!card) throw new Error("the open item has no card");
    const places = within(card)
      .getAllByRole("treeitem")
      .filter((row) => row.getAttribute("aria-level") === "2");
    expect(places).toHaveLength(PLACES.length);
    for (const target of [...places, card]) {
      expect(fireEvent.contextMenu(target)).toBe(false);
    }
    expect(core.sent).toEqual(
      [...places, card].map(() => ({
        command: "repository_menu",
        args: { index: 1 },
      })),
    );
    expect(selected()).toEqual(["Overview"]);
  });
});

describe("the space of a repository whose folder is missing (criterion 12)", () => {
  const GONE = view({ repositories: [NOTES, missing(FACTORY)], open: 1 });

  /** Each place says `words`, with an icon, and announces nothing as it shows. */
  function sayEach(words: string) {
    const shown = panel();
    expect(shown.textContent).toBe(words);
    expect(shown.querySelector("svg")?.getAttribute("aria-hidden")).toBe(
      "true",
    );
    expect(within(shown).queryAllByRole("status")).toEqual([]);
    expect(within(shown).queryAllByRole("alert")).toEqual([]);
  }

  it("keeps the folder's path in the header, and every place says Folder not found: by its tab, in the dock and from the menu", async () => {
    const core = await start(GONE);
    expect(title()).toBe("factory-app");
    expect(within(content()).getByTitle(FACTORY.path).textContent).toBe(
      FACTORY.path,
    );
    sayEach("Folder not found");
    for (const [name] of PLACES) {
      fireEvent.click(tab(name));
      expect(selected()).toEqual([name]);
      sayEach("Folder not found");
    }
    for (const [name] of PLACES) {
      fireEvent.click(dockItem(name));
      expect(selected()).toEqual([name]);
      sayEach("Folder not found");
    }
    for (const [name, place] of PLACES) {
      await core.goTo(place);
      expect(selected()).toEqual([name]);
      sayEach("Folder not found");
    }
  });

  it("shows the place's placeholder again once the folder is back, on the same place", async () => {
    const core = await start(GONE);
    fireEvent.click(tab("Code"));
    await core.show({ ...GONE, revision: 2, repositories: [NOTES, FACTORY] });
    expect(selected()).toEqual(["Code"]);
    expect(panel().textContent).toBe(placeholderOf("Code"));
  });

  it("says that macOS denied access in every place for a folder that is there but refused", async () => {
    await start(view({ repositories: [NOTES, refused(FACTORY)], open: 1 }));
    for (const [name] of PLACES) {
      fireEvent.click(tab(name));
      sayEach("macOS denied access");
    }
  });
});

describe("the space after a removal (criterion 12)", () => {
  it("shows the space of the repository that opens next, on Overview, when the open one is removed from another place", async () => {
    const before = view({ repositories: THREE, open: 1 });
    const core = await start(before);
    fireEvent.click(tab("Code"));
    await core.show({
      ...before,
      revision: 2,
      repositories: [NOTES, DESIGN],
      open: 1,
      removed: { serial: 1, name: "factory-app" },
    });
    expect(title()).toBe("design");
    expect(selected()).toEqual(["Overview"]);
    expect(panel().textContent).toBe(placeholderOf("Overview"));
    expect(dockItem("Overview").getAttribute("aria-selected")).toBe("true");
  });

  it("shows first run when the only one is removed from another place", async () => {
    const core = await start(view({ repositories: [NOTES], open: 0 }));
    fireEvent.click(tab("Branches"));
    await core.show(
      view({ revision: 2, removed: { serial: 1, name: "notes" } }),
    );
    expect(
      screen.getByRole("heading", {
        level: 1,
        name: "Bring your first repository",
      }),
    ).toBeTruthy();
    expect(screen.queryByRole("tablist")).toBeNull();
    expect(screen.queryByRole("tabpanel")).toBeNull();
  });
});
