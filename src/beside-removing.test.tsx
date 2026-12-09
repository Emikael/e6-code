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
const tree = () => within(dock()).getByRole("tree", { name: "Repositories" });
const dockItem = (name: string) =>
  within(tree()).getByRole("treeitem", { name });
const tabList = () => screen.getByRole("tablist", { name: "Places" });
const selected = () =>
  within(tabList())
    .getAllByRole("tab", { selected: true })
    .map((each) => each.textContent);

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
