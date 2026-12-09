// @vitest-environment jsdom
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

// BD-006 in the page: a missing or refused folder in the dock, a dock item's menu, and what follows a removal. The core
// is a stand-in (test-support/core.ts); the core's own tests (src-tauri/tests/removing.rs) cover the menus, the
// confirmation, the folder checks and the removal itself.

function setWidth(width: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  window.dispatchEvent(new Event("resize"));
}

const FULL = 1280;
const NARROW = 1024;

beforeEach(() => setWidth(FULL));

afterEach(() => {
  cleanup();
  clearMocks();
  document.head.replaceChildren();
  clearMarks();
  setWidth(NARROW);
});

async function start(first: View) {
  const core = fakeCore(first);
  render(<App theme={testTheme()} />);
  await settle();
  return core;
}

const dock = () => screen.getByRole("navigation", { name: "Dock" });
// BD-004 makes the dock's list a tree: the repositories are its rows at the first level, the open one's places at the
// second.
const list = () => within(dock()).getByRole("tree", { name: "Repositories" });
const items = () =>
  within(list())
    .queryAllByRole("treeitem")
    .filter(
      (row) =>
        row.getAttribute("aria-level") === "1" &&
        row.getAttribute("aria-disabled") !== "true",
    );
const openItem = () => {
  const open = items().find(
    (item) => item.getAttribute("aria-selected") === "true",
  );
  if (!open) throw new Error("no open item");
  return open;
};

const missing = (item: Listed): Listed => ({ ...item, folder: "missing" });
const refused = (item: Listed): Listed => ({ ...item, folder: "refused" });

const NOT_FOUND = "Folder not found";
const DENIED = "macOS denied access";

const NOTES = listed("notes");
const FACTORY = listed("factory-app", "copper");
const DESIGN = listed("design", "olive");
const THREE = [NOTES, FACTORY, DESIGN];

describe("a repository whose folder is missing (criteria 1 and 2)", () => {
  it("shows Folder not found under the name, with an icon, and VoiceOver reads it", async () => {
    await start(view({ repositories: [NOTES, missing(FACTORY)], open: 0 }));
    const item = within(list()).getByRole("treeitem", {
      name: "factory-app",
      description: NOT_FOUND,
    });
    const status = within(item).getByText(NOT_FOUND);
    expect(status.closest(".repository")).toBe(item);
    expect(item.querySelector(".repository-status svg")).not.toBeNull();
    expect(
      within(list())
        .getByRole("treeitem", { name: "notes" })
        .getAttribute("aria-describedby"),
    ).toBeNull();
  });

  it("is as before, with the same colour and place, once the folder is back", async () => {
    const before = view({ repositories: THREE, open: 0 });
    const core = await start(before);
    const drawn = () => items().map((item) => item.outerHTML);
    const asFound = drawn();

    await core.show({
      ...before,
      revision: 2,
      repositories: [NOTES, missing(FACTORY), DESIGN],
    });
    expect(within(list()).getByText(NOT_FOUND)).toBeTruthy();
    expect(
      items()[1]?.querySelector(".glyph")?.getAttribute("data-colour"),
    ).toBe("copper");

    await core.show({ ...before, revision: 3 });
    expect(drawn()).toEqual(asFound);
  });

  it("says that macOS denied access for a folder that is there but refused, not Folder not found", async () => {
    await start(view({ repositories: [refused(NOTES)], open: 0 }));
    expect(
      within(list()).getByRole("treeitem", {
        name: "notes",
        description: DENIED,
      }),
    ).toBeTruthy();
    expect(within(dock()).queryByText(NOT_FOUND)).toBeNull();
  });
});

describe("a missing or refused repository in a narrow window (criterion 4)", () => {
  beforeEach(() => setWidth(NARROW));

  it("has Folder not found in its glyph's tooltip and VoiceOver label", async () => {
    await start(view({ repositories: [NOTES, missing(FACTORY)], open: 0 }));
    const item = items()[1];
    expect(item?.getAttribute("aria-label")).toBe(`factory-app, ${NOT_FOUND}`);
    expect(item?.getAttribute("title")).toBe(`factory-app\n${NOT_FOUND}`);
    expect(items()[0]?.getAttribute("aria-label")).toBe("notes");
  });

  it("has the access message there for a refused one", async () => {
    await start(view({ repositories: [refused(NOTES)], open: 0 }));
    expect(items()[0]?.getAttribute("aria-label")).toBe(`notes, ${DENIED}`);
    expect(items()[0]?.getAttribute("title")).toBe(`notes\n${DENIED}`);
  });
});

describe("a dock item's menu (criteria 3 and 5)", () => {
  it("opens the core's menu for that item on a right-click, in place of the web page's", async () => {
    const core = await start(view({ repositories: THREE, open: 0 }));
    const target = items()[2];
    if (!target) throw new Error("no third item");
    expect(fireEvent.contextMenu(target)).toBe(false);
    expect(core.sent).toEqual([
      { command: "repository_menu", args: { index: 2 } },
    ]);
  });

  it("never removes anything itself: the core asks first", async () => {
    const core = await start(view({ repositories: THREE, open: 0 }));
    for (const item of items()) fireEvent.contextMenu(item);
    expect(
      core.commands().every((command) => command === "repository_menu"),
    ).toBe(true);
  });
});

describe("after a removal (criterion 7, and the announcement of criterion 10)", () => {
  const announced = () => screen.getByRole("status").textContent;

  it("moves focus to the next item when the open one was removed, and announces it", async () => {
    const before = view({ repositories: THREE, open: 1 });
    const core = await start(before);
    expect(announced()).toBe("");
    await core.show({
      ...before,
      revision: 2,
      repositories: [NOTES, DESIGN],
      open: 1,
      removed: { serial: 1, name: "factory-app" },
    });
    expect(openItem().textContent).toContain("design");
    expect(document.activeElement).toBe(openItem());
    expect(announced()).toBe("factory-app removed from E6 Code");
  });

  it("moves focus to the one above when the last was removed", async () => {
    const before = view({ repositories: THREE, open: 2 });
    const core = await start(before);
    await core.show({
      ...before,
      revision: 2,
      repositories: [NOTES, FACTORY],
      open: 1,
      removed: { serial: 1, name: "design" },
    });
    expect(openItem().textContent).toContain("factory-app");
    expect(document.activeElement).toBe(openItem());
  });

  it("keeps the open one as it is, with focus on it, when another was removed", async () => {
    const before = view({ repositories: THREE, open: 2 });
    const core = await start(before);
    await core.show({
      ...before,
      revision: 2,
      repositories: [FACTORY, DESIGN],
      open: 1,
      removed: { serial: 1, name: "notes" },
    });
    expect(openItem().textContent).toContain("design");
    expect(document.activeElement).toBe(openItem());
    expect(announced()).toBe("notes removed from E6 Code");
  });

  it("puts the Tab stop back on the open one when the item the arrows reached was removed", async () => {
    const SITE = listed("site");
    const before = view({ repositories: [...THREE, SITE], open: 0 });
    const core = await start(before);
    const [notes, factory] = items();
    notes?.focus();
    fireEvent.keyDown(notes as Element, { key: "ArrowDown" });
    fireEvent.keyDown(factory as Element, { key: "ArrowDown" });
    expect(items().map((item) => item.tabIndex)).toEqual([-1, -1, 0, -1]);

    await core.show({
      ...before,
      revision: 2,
      repositories: [NOTES, FACTORY, SITE],
      removed: { serial: 1, name: "design" },
    });
    expect(items().map((item) => item.tabIndex)).toEqual([0, -1, -1]);
    expect(document.activeElement).toBe(openItem());
  });

  it("shows first run when the only one was removed, with focus on Add a repository", async () => {
    const before = view({ repositories: [NOTES], open: 0 });
    const core = await start(before);
    await core.show(
      view({ revision: 2, removed: { serial: 1, name: "notes" } }),
    );
    expect(
      screen.getByRole("heading", {
        level: 1,
        name: "Bring your first repository",
      }),
    ).toBeTruthy();
    expect(document.activeElement).toBe(
      within(dock()).getByRole("button", { name: "Add a repository" }),
    );
    expect(announced()).toBe("notes removed from E6 Code");
  });

  it("announces a second removal of a repository with the same name again, once it was added back", async () => {
    const before = view({ repositories: THREE, open: 0 });
    const core = await start(before);
    await core.show({
      ...before,
      revision: 2,
      repositories: [NOTES, DESIGN],
      removed: { serial: 1, name: "factory-app" },
    });
    expect(announced()).toBe("factory-app removed from E6 Code");

    const changes: MutationRecord[] = [];
    const watch = new MutationObserver((records) => changes.push(...records));
    watch.observe(screen.getByRole("status"), {
      childList: true,
      characterData: true,
      subtree: true,
    });
    await core.show({
      ...before,
      revision: 3,
      repositories: [NOTES, DESIGN],
      removed: { serial: 2, name: "factory-app" },
    });
    changes.push(...watch.takeRecords());
    watch.disconnect();
    expect(changes).not.toEqual([]);
    expect(announced()).toBe("factory-app removed from E6 Code");
  });

  it("announces each removal once, and not one made before the page first drew", async () => {
    const before = view({
      repositories: THREE,
      open: 0,
      removed: { serial: 4, name: "old" },
    });
    const core = await start(before);
    expect(announced()).toBe("");
    expect(document.activeElement).toBe(document.body);

    await core.show({ ...before, revision: 2, open: 1 });
    expect(announced()).toBe("");

    await core.show({
      ...before,
      revision: 3,
      repositories: [NOTES, DESIGN],
      removed: { serial: 5, name: "factory-app" },
    });
    expect(announced()).toBe("factory-app removed from E6 Code");
  });
});
