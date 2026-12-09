// @vitest-environment jsdom
// BD-007 in the page: each dock item's branch line, its tooltip and VoiceOver label, and the remote in the space
// header. The core is a stand-in (test-support/core.ts). The core's own tests read real repositories: which branch or
// commit id and which remote it sends, origin before the others included (src-tauri/tests/branch.rs), and when it
// reads them again (src-tauri/tests/dock.rs).
import { cleanup, render, screen, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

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
import { declarations } from "./test-support/css.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

const HERE = dirname(fileURLToPath(import.meta.url));

function setWidth(width: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  window.dispatchEvent(new Event("resize"));
}

/** Just under the width at which the dock shows its items whole (App.tsx, FULL_DOCK_FROM). */
const NARROW = 1119;

beforeEach(() => setWidth(1440));

afterEach(() => {
  cleanup();
  clearMocks();
  clearMarks();
});

async function start(first: View) {
  const core = fakeCore(first);
  render(<App theme={testTheme()} />);
  await settle();
  return core;
}

const dock = () => screen.getByRole("navigation", { name: "Dock" });
const content = () => screen.getByRole("main");
/** The repositories' rows, at the first level of the dock's tree. */
const items = () =>
  within(within(dock()).getByRole("tree", { name: "Repositories" }))
    .queryAllByRole("treeitem")
    .filter((row) => row.getAttribute("aria-level") === "1");
/** The line under an item's name in the full dock, or null when it has none. */
const lineUnder = (row: Element | undefined) =>
  row?.querySelector(".repository-name")?.nextElementSibling ?? null;
const lines = () => items().map((row) => lineUnder(row)?.textContent ?? null);
const labels = () => items().map((row) => row.getAttribute("aria-label"));
const tooltips = () => items().map((row) => row.getAttribute("title"));
/** The header's second line, under the open repository's name. */
function secondLine(): HTMLElement {
  const name = within(content()).getByRole("heading", { level: 1 });
  const line = name.nextElementSibling;
  if (!(line instanceof HTMLElement))
    throw new Error("the header has no second line");
  return line;
}

/** A repository as the core sends it once it has read the folder's branch and remote. */
const on = (
  repository: Listed,
  branch: string | null,
  remote: string | null = null,
): Listed => ({ ...repository, branch, remote });
/** A repository whose folder is gone or refused, as the core sends it: without a branch or a remote. */
const away = (repository: Listed, folder: "missing" | "refused"): Listed => ({
  ...repository,
  folder,
  branch: null,
  remote: null,
});

const DOCS = on(listed("docs-site"), "main", "acme/docs-site");
const NOTES = on(listed("notes", "copper"), "trunk");
/** A repository whose git information couldn't be read: the core sends no branch and no remote. */
const PLAIN = listed("plain", "olive");
const THREE = [DOCS, NOTES, PLAIN];

// The test setup (jsdom) doesn't lay pages out, so the line's look is pinned in the style sheet.
const sheet = declarations(readFileSync(join(HERE, "styles.css"), "utf8"));
/** The properties declared directly in the top-level rules for each of the element's classes. */
function stylesOf(element: Element | null) {
  const classes = [...(element?.classList ?? [])].map((name) => `.${name}`);
  return Object.fromEntries(
    sheet
      .filter(
        (declaration) =>
          declaration.blocks.length === 1 &&
          classes.includes(declaration.blocks[0] ?? ""),
      )
      .map((declaration) => [declaration.property, declaration.value]),
  );
}

describe("the branch line (criterion 1)", () => {
  it("shows each item's branch under its name, the open one too, in the monospace font and the secondary text role", async () => {
    await start(view({ repositories: THREE, open: 0 }));
    expect(lines()).toEqual(["main", "trunk", null]);
    // §6 Dock · repository item: the branch is mono 11.5 in text-secondary.
    expect(stylesOf(lineUnder(items()[0]))).toMatchObject({
      "font-family": "var(--e6-font-code)",
      "font-size": "11.5px",
      color: "var(--e6-text-secondary)",
    });
  });

  it("reads each item's name and then its branch, as in design §8's “docs-site, on main”", async () => {
    await start(view({ repositories: THREE, open: 1 }));
    expect(labels()).toEqual([
      "docs-site, on main",
      "notes, on trunk",
      "plain",
    ]);
    // The label says it, so VoiceOver doesn't read the line a second time.
    expect(lineUnder(items()[0])?.getAttribute("aria-hidden")).toBe("true");
  });

  it("follows the branch the core reads next, without a restart", async () => {
    const core = await start(view({ repositories: THREE, open: 0 }));
    await core.show(
      view({
        revision: 2,
        repositories: [on(DOCS, "feature"), NOTES, PLAIN],
        open: 0,
      }),
    );
    expect(lines()).toEqual(["feature", "trunk", null]);
    expect(labels()[0]).toBe("docs-site, on feature");
  });
});

describe("no branch to show (criterion 2)", () => {
  it("shows the commit id of a detached checkout and the branch of a repository with no commit, as the core sends them", async () => {
    await start(
      view({
        repositories: [
          on(listed("detached"), "1a2b3c4"),
          on(listed("new"), "trunk"),
        ],
        open: 0,
      }),
    );
    expect(lines()).toEqual(["1a2b3c4", "trunk"]);
    expect(labels()).toEqual(["detached, on 1a2b3c4", "new, on trunk"]);
  });

  it("has no branch line when the git information can't be read, and the header shows the folder's path", async () => {
    await start(view({ repositories: [PLAIN, DOCS], open: 0 }));
    expect(lines()).toEqual([null, "main"]);
    expect(labels()[0]).toBe("plain");
    expect(tooltips()[0]).toBe("plain");
    expect(secondLine().textContent).toBe("/Users/someone/plain");
    expect(secondLine().getAttribute("title")).toBe("/Users/someone/plain");
  });
});

describe("a long branch name (criterion 3)", () => {
  const LONG =
    "feature/eng-419-a-branch-name-far-longer-than-the-dock-has-room-for";

  it("is shortened by the style sheet, and is whole in the tooltip and the VoiceOver label", async () => {
    await start(view({ repositories: [on(DOCS, LONG)], open: 0 }));
    const line = lineUnder(items()[0]);
    expect(line?.textContent).toBe(LONG);
    expect(stylesOf(line)).toMatchObject({
      overflow: "hidden",
      "text-overflow": "ellipsis",
      "white-space": "nowrap",
    });
    expect(tooltips()).toEqual([`docs-site\n${LONG}`]);
    expect(labels()).toEqual([`docs-site, on ${LONG}`]);
    // The line gives way inside the words beside the glyph, which can shrink below their text's width.
    expect(stylesOf(line?.parentElement ?? null)).toMatchObject({
      "min-width": "0",
    });
  });
});

describe("narrow windows (criterion 3)", () => {
  it("below 1120 px, puts the name and the branch in each glyph's tooltip and VoiceOver label, and draws no line", async () => {
    setWidth(NARROW);
    await start(view({ repositories: THREE, open: 0 }));
    expect(labels()).toEqual([
      "docs-site, on main",
      "notes, on trunk",
      "plain",
    ]);
    expect(tooltips()).toEqual(["docs-site\nmain", "notes\ntrunk", "plain"]);
    expect(items().map((row) => row.textContent)).toEqual(["D", "N", "P"]);
  });

  it("at 1120 px, draws the line under the name, and keeps the branch in the tooltip", async () => {
    setWidth(NARROW + 1);
    await start(view({ repositories: THREE, open: 0 }));
    expect(lines()).toEqual(["main", "trunk", null]);
    expect(tooltips()).toEqual(["docs-site\nmain", "notes\ntrunk", "plain"]);
  });

  it.each([1440, NARROW])(
    "has no item that says “nothing waits”, at %i px",
    async (width) => {
      setWidth(width);
      await start(view({ repositories: THREE, open: 0 }));
      for (const row of items()) {
        for (const said of [
          row.textContent,
          row.getAttribute("aria-label"),
          row.getAttribute("title"),
        ]) {
          expect(said ?? "").not.toMatch(/nothing waits/i);
        }
      }
      expect(dock().textContent).not.toMatch(/nothing waits/i);
    },
  );
});

describe("the header's second line (criterion 4)", () => {
  it.each([
    ["a GitHub remote, as owner/name", DOCS, "acme/docs-site"],
    [
      "another remote, as its host and path",
      on(listed("site"), "main", "git.example.com/team/site"),
      "git.example.com/team/site",
    ],
    ["the folder's path, with no remote", NOTES, "/Users/someone/notes"],
  ])("shows %s", async (_, repository, shown) => {
    await start(view({ repositories: [repository], open: 0 }));
    expect(secondLine().textContent).toBe(shown);
    expect(secondLine().getAttribute("title")).toBe(shown);
  });

  it("follows the open repository and the remote the core reads next", async () => {
    const core = await start(view({ repositories: THREE, open: 0 }));
    expect(secondLine().textContent).toBe("acme/docs-site");
    await core.show(view({ revision: 2, repositories: THREE, open: 1 }));
    expect(secondLine().textContent).toBe("/Users/someone/notes");
    await core.show(
      view({
        revision: 3,
        repositories: [DOCS, on(NOTES, "trunk", "acme/notes"), PLAIN],
        open: 1,
      }),
    );
    expect(secondLine().textContent).toBe("acme/notes");
  });
});

// Built beside BD-006: the words of a missing or refused folder take the branch line's place, and the branch comes
// back with the folder. When the core reads it again is in src-tauri/tests/dock.rs.
describe("beside BD-006's missing folders (criterion 11)", () => {
  it("shows Folder not found where the branch line was, the folder's path in the header, and the branch once the folder is back", async () => {
    const core = await start(view({ repositories: [DOCS, NOTES], open: 0 }));
    expect(lines()).toEqual(["main", "trunk"]);
    expect(secondLine().textContent).toBe("acme/docs-site");

    await core.show(
      view({
        revision: 2,
        repositories: [away(DOCS, "missing"), away(NOTES, "refused")],
        open: 0,
      }),
    );
    expect(lines()).toEqual(["Folder not found", "macOS denied access"]);
    expect(secondLine().textContent).toBe("/Users/someone/docs-site");

    await core.show(
      view({ revision: 3, repositories: [DOCS, NOTES], open: 0 }),
    );
    expect(lines()).toEqual(["main", "trunk"]);
    expect(secondLine().textContent).toBe("acme/docs-site");
  });

  it("in a narrow window, carries the folder's words in the glyph's tooltip and label instead of the branch", async () => {
    setWidth(NARROW);
    const core = await start(view({ repositories: [DOCS, NOTES], open: 0 }));
    expect(labels()).toEqual(["docs-site, on main", "notes, on trunk"]);

    await core.show(
      view({
        revision: 2,
        repositories: [away(DOCS, "missing"), away(NOTES, "refused")],
        open: 0,
      }),
    );
    expect(labels()).toEqual([
      "docs-site, Folder not found",
      "notes, macOS denied access",
    ]);
    expect(tooltips()).toEqual([
      "docs-site\nFolder not found",
      "notes\nmacOS denied access",
    ]);
  });
});

describe("a view whose branch or remote the page can't read", () => {
  beforeEach(() => {
    vi.spyOn(console, "error").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it.each([
    ["a branch that isn't text", { ...DOCS, branch: 7 }],
    ["a remote that isn't text", { ...DOCS, remote: { host: "acme" } }],
    ["no branch", { ...DOCS, branch: undefined }],
  ])(
    "says the page couldn't show the repositories, for %s",
    async (_, sent) => {
      await start(view({ repositories: [sent as unknown as Listed], open: 0 }));
      expect(within(content()).getByRole("alert").textContent).toContain(
        "E6 Code couldn't show your repositories",
      );
    },
  );
});
