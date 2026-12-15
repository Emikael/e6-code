// @vitest-environment jsdom
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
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
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App.tsx";
import {
  clearMocks,
  fakeCore,
  listed,
  settle,
  view,
  type View,
} from "./test-support/core.ts";
import { declarations } from "./test-support/css.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

// BD-003 in the page: first run, the dock's list and its Add card or row, the offers and messages, and drops. The core
// is a stand-in (test-support/core.ts); the core's own tests cover what it does with each command.

const HERE = dirname(fileURLToPath(import.meta.url));

function setWidth(width: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  window.dispatchEvent(new Event("resize"));
}

function setPixelRatio(ratio: number) {
  Object.defineProperty(window, "devicePixelRatio", {
    configurable: true,
    value: ratio,
  });
}

// Each test starts in the design's 1440 pt window on a 1x screen, whichever test ran before it, or none.
beforeEach(() => {
  setWidth(1440);
  setPixelRatio(1);
});

afterEach(() => {
  cleanup();
  clearMocks();
  clearMarks();
});

const dock = () => screen.getByRole("navigation");
const content = () => screen.getByRole("main");
// BD-004 makes the dock's list a tree: each repository is a row at its first level, and the open one's places are rows
// at the second, while the window is wide enough to show them.
const list = () => within(dock()).getByRole("tree", { name: "Repositories" });
/** The rows at the list's first level: the repositories, and a folder being added. */
const rows = () =>
  within(list())
    .queryAllByRole("treeitem")
    .filter((row) => row.getAttribute("aria-level") === "1");
/** The repositories' rows, without a folder being added, which can't be opened. */
const items = () =>
  rows().filter((row) => row.getAttribute("aria-disabled") !== "true");
const glyphOf = (element: Element) => element.querySelector(".glyph");

/** Draws the app with the core answering `first`, and waits until the page shows it. */
async function start(first: View) {
  const core = fakeCore(first);
  const drawn = render(<App theme={testTheme()} />);
  await settle();
  return { core, ...drawn };
}

const ONE = [listed("factory-app")];

describe("first run (criterion 1)", () => {
  it("shows screen 5's words: the Loop, the title and line, and one card for a local folder", async () => {
    await start(view());
    const main = within(content());
    expect(
      main.getByRole("heading", {
        level: 1,
        name: "Bring your first repository",
      }),
    ).toBeDefined();
    expect(
      main.getByText(
        "Agents work in your own folders. Nothing is pushed without you.",
      ),
    ).toBeDefined();
    const card = main
      .getByRole("heading", { level: 2, name: "Add a local folder" })
      .parentElement?.closest("section");
    if (!card) throw new Error("the folder card is missing");
    const inCard = within(card);
    expect(inCard.getByText("Drop a folder here")).toBeDefined();
    expect(inCard.getByText("Any git repository on this Mac")).toBeDefined();
    expect(
      inCard.getByRole("button", { name: "Choose folder…" }),
    ).toBeDefined();
    expect(inCard.getByText("⌘O").tagName).toBe("KBD");
    expect(
      inCard.getByText(
        "Not a git repository yet? E6 Code offers to set one up.",
      ),
    ).toBeDefined();
    expect(content().querySelectorAll("section.folder-card")).toHaveLength(1);
  });

  it("shows the Repositories label and the highlighted Add card in the dock, above the foot", async () => {
    await start(view());
    const nav = within(dock());
    const label = nav.getByText("Repositories");
    const add = nav.getByRole("button", {
      name: "Add a repository",
      description: "A git repository on this Mac. Your repositories show here.",
    });
    expect(add.classList.contains("add-card")).toBe(true);
    const foot = dock().querySelector(".dock-foot");
    if (!foot) throw new Error("the foot is missing");
    expect(
      label.compareDocumentPosition(add) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).not.toBe(0);
    expect(
      add.compareDocumentPosition(foot) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).not.toBe(0);
    expect(items()).toEqual([]);
  });

  it("has no jump field, pinned list, status badge, New task, dispatch bar, cloning or team choice", async () => {
    await start(view());
    expect(screen.queryByRole("searchbox")).toBeNull();
    expect(screen.queryByRole("textbox")).toBeNull();
    expect(document.body.textContent).not.toMatch(
      /jump to anything|⌘K|needs you|review queue|new task|dispatch|clone|cloning|who works for you|team/i,
    );
    expect(document.querySelector(".badge, .status-badge")).toBeNull();
  });

  it.each([
    [
      "Choose folder…",
      () => within(content()).getByRole("button", { name: "Choose folder…" }),
    ],
    [
      "the dock's Add card",
      () => within(dock()).getByRole("button", { name: "Add a repository" }),
    ],
  ])("opens the folder chooser from %s", async (_, button) => {
    const { core } = await start(view());
    fireEvent.click(button());
    await settle();
    expect(core.commands()).toEqual(["add_repository"]);
  });

  it("draws the hero's Iris glow in place of the shell's, so there is still one glow", async () => {
    const { container } = await start(view());
    expect(container.querySelectorAll(".glow")).toHaveLength(0);
    const glows = container.querySelectorAll(".hero-glow");
    expect(glows).toHaveLength(1);
    expect(glows[0]?.getAttribute("aria-hidden")).toBe("true");
  });

  it("shows the Loop at the top of the hero, as decoration: the title says it", async () => {
    await start(view());
    const loops = content().querySelectorAll("img.hero-loop");
    expect(loops).toHaveLength(2);
    for (const loop of loops) expect(loop.getAttribute("alt")).toBe("");
  });

  it("shows whenever the app holds no repository, from the first answer, whose revision can be 0", async () => {
    await start(view({ revision: 0 }));
    expect(
      within(content()).getByRole("heading", {
        name: "Bring your first repository",
      }),
    ).toBeDefined();
  });
});

describe("the shell before the core answers", () => {
  it("shows the shell alone: no first run, no list and no Add card", async () => {
    fakeCore("never");
    const { container } = render(<App theme={testTheme()} />);
    await settle();
    expect(content().childNodes).toHaveLength(0);
    expect(within(dock()).queryByRole("tree")).toBeNull();
    // The dock's foot keeps its theme and settings chips (BD-005); no other button shows.
    expect(
      within(dock())
        .queryAllByRole("button")
        .map((button) => button.getAttribute("title")),
    ).toEqual(["Theme: System", "Settings"]);
    expect(container.querySelectorAll(".glow")).toHaveLength(1);
  });

  it("stops listening, and asks for nothing, when it goes before the core says it listens", async () => {
    // A core that holds the page's request to listen until the test lets it through.
    const sent: { command: string; args: unknown }[] = [];
    let listening: (id: number) => void = () => {};
    mockWindows("main");
    mockIPC((command, args) => {
      sent.push({ command, args });
      const asked = args as { event?: string } | undefined;
      if (
        command === "plugin:event|listen" &&
        asked?.event === "repositories"
      ) {
        return new Promise<number>((done) => {
          listening = done;
        });
      }
      return null;
    });
    const { unmount } = render(<App theme={testTheme()} />);
    await settle();
    unmount();
    listening(7);
    await settle();
    expect(sent).toContainEqual({
      command: "plugin:event|unlisten",
      args: { event: "repositories", eventId: 7 },
    });
    expect(sent.map((each) => each.command)).not.toContain("repositories");
  });
});

describe("when the page can't get the repositories", () => {
  // The page also writes the error to the console, for whoever looks; the tests keep it out of their output.
  beforeEach(() => {
    vi.spyOn(console, "error").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const saysItCouldNot = () => {
    const alert = within(content()).getByRole("alert");
    expect(
      within(alert).getByRole("heading", {
        name: "E6 Code couldn't show your repositories",
      }),
    ).toBeDefined();
    expect(
      within(alert).getByText("Quit E6 Code and open it again."),
    ).toBeDefined();
  };

  it("says so in the content, and what to do, when the core refuses the first ask", async () => {
    fakeCore("refuse");
    render(<App theme={testTheme()} />);
    await settle();
    saysItCouldNot();
    expect(within(dock()).queryByRole("tree")).toBeNull();
    expect(console.error).toHaveBeenCalled();
  });

  it("says so when the core's first answer isn't a view the page can read", async () => {
    fakeCore({ ...view(), revision: "first" } as unknown as View);
    render(<App theme={testTheme()} />);
    await settle();
    saysItCouldNot();
  });

  it("says so when the view has no number for its prompt", async () => {
    const unnumbered: Partial<View> = view({
      prompt: { kind: "severalFolders" },
    });
    delete unnumbered.promptSerial;
    fakeCore(unnumbered as View);
    render(<App theme={testTheme()} />);
    await settle();
    saysItCouldNot();
  });

  it("shows the repositories in its place when a change comes after all", async () => {
    const core = fakeCore("refuse");
    render(<App theme={testTheme()} />);
    await settle();
    saysItCouldNot();
    await core.show(
      view({ revision: 2, repositories: [listed("notes")], open: 0 }),
    );
    expect(within(content()).queryByRole("alert")).toBeNull();
    expect(items()).toHaveLength(1);
    expect(
      within(list()).getByRole("treeitem", { name: "notes" }),
    ).toBeDefined();
  });
});

describe("after adding (criterion 2)", () => {
  // BD-004 changes this criterion: the added repository's space opens in the content column.
  it("shows one dock item with its name, letter and colour, open, its space in the content column and the Add row under the items", async () => {
    const { core } = await start(view());
    await core.show(view({ revision: 2, repositories: ONE, open: 0 }));
    expect(items()).toHaveLength(1);
    const item = within(list()).getByRole("treeitem", { name: "factory-app" });
    expect(item.getAttribute("aria-selected")).toBe("true");
    const glyph = glyphOf(item);
    expect(glyph?.textContent).toBe("F");
    expect(glyph?.getAttribute("data-colour")).toBe("ocean");
    expect(glyph?.getAttribute("aria-hidden")).toBe("true");
    expect(
      within(content()).getByRole("heading", { level: 1 }).textContent,
    ).toBe("factory-app");
    const add = within(dock()).getByRole("button", {
      name: "Add a repository",
    });
    expect(add.classList.contains("add-row")).toBe(true);
    expect(add.textContent).toBe("Add a repository");
    expect(
      list().compareDocumentPosition(add) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).not.toBe(0);
    expect(within(dock()).getByText("Repositories")).toBeDefined();
  });

  it("opens the folder chooser from the Add row", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    fireEvent.click(
      within(dock()).getByRole("button", { name: "Add a repository" }),
    );
    await settle();
    expect(core.commands()).toEqual(["add_repository"]);
  });

  // First run goes once a repository is added, and with it Choose folder…, which had focus.
  it("moves focus to the open dock item when the first repository is added from Choose folder…", async () => {
    const { core } = await start(view());
    within(content()).getByRole("button", { name: "Choose folder…" }).focus();
    await core.show(
      view({ revision: 2, prompt: { kind: "offerInit", name: "notes" } }),
    );
    await core.show(
      view({ revision: 3, busy: { name: "notes", step: "settingUp" } }),
    );
    await core.show(
      view({ revision: 4, repositories: [listed("notes")], open: 0 }),
    );
    expect(document.activeElement).toBe(
      within(list()).getByRole("treeitem", { name: "notes" }),
    );
  });

  // The dock's Add card stays, as the Add row, so focus stays on it.
  it("keeps focus on the Add control when the first repository is added from the dock's Add card", async () => {
    const { core } = await start(view());
    within(dock()).getByRole("button", { name: "Add a repository" }).focus();
    await core.show(
      view({ revision: 2, repositories: [listed("notes")], open: 0 }),
    );
    expect(document.activeElement).toBe(
      within(dock()).getByRole("button", { name: "Add a repository" }),
    );
  });

  // Whether the folder chooser is open is the core's to know: it ignores ⌘O and the Add row meanwhile.
  it("draws the dock from a view that doesn't say whether the folder chooser is open", async () => {
    const shown: Partial<View> = view({ repositories: ONE, open: 0 });
    delete shown.choosing;
    await start(shown as View);
    expect(items()).toHaveLength(1);
  });

  it("shows the repositories in the order the core gives, and marks only the open one", async () => {
    await start(
      view({
        repositories: [
          listed("alpha"),
          listed("beta", "copper"),
          listed("gamma", "olive"),
        ],
        open: 1,
      }),
    );
    expect(items().map((item) => item.textContent)).toEqual([
      "Aalpha",
      "Bbeta",
      "Ggamma",
    ]);
    expect(items().map((item) => item.getAttribute("aria-selected"))).toEqual([
      "false",
      "true",
      "false",
    ]);
    expect(
      items().map((item) => glyphOf(item)?.getAttribute("data-colour")),
    ).toEqual(["ocean", "copper", "olive"]);
  });

  it("opens a repository on a click anywhere on its item", async () => {
    const { core } = await start(
      view({ repositories: [listed("alpha"), listed("beta")], open: 0 }),
    );
    const beta = within(list()).getByRole("treeitem", { name: "beta" });
    const name = beta.querySelector(".repository-name");
    if (!name) throw new Error("the item has no name");
    fireEvent.click(name);
    await settle();
    expect(core.sent).toEqual([
      { command: "open_repository", args: { index: 1 } },
    ]);
  });
});

describe("a folder being added", () => {
  it.each([
    ["adding", "Adding…"],
    ["settingUp", "Setting up git…"],
  ] as const)(
    "shows as a dock item at once, with a short progress line while it is %s",
    async (step, line) => {
      await start(view({ busy: { name: "factory-app", step } }));
      const busy = within(list()).getByText("factory-app").closest("li");
      if (!busy) throw new Error("the folder being added has no item");
      expect(within(busy).getByText(line)).toBeDefined();
      expect(within(busy).queryByRole("button")).toBeNull();
      expect(
        within(busy).getByRole("treeitem").getAttribute("aria-disabled"),
      ).toBe("true");
      expect(busy.getAttribute("aria-live")).toBeNull();
      expect(glyphOf(busy)?.getAttribute("data-colour")).toBeNull();
      expect(glyphOf(busy)?.textContent).toBe("F");
      expect(
        within(content()).getByRole("heading", {
          name: "Bring your first repository",
        }),
      ).toBeDefined();
    },
  );

  it("comes after the repositories already there", async () => {
    await start(
      view({
        repositories: ONE,
        open: 0,
        busy: { name: "notes", step: "adding" },
      }),
    );
    expect(rows().map((row) => row.textContent)).toEqual([
      "Ffactory-app",
      "NnotesAdding…",
    ]);
  });
});

describe("the order of changes", () => {
  it("ignores a change that reaches the page after a newer one", async () => {
    const { core } = await start(
      view({ revision: 1, repositories: ONE, open: 0 }),
    );
    await core.show(
      view({
        revision: 3,
        repositories: [...ONE, listed("notes", "copper")],
        open: 1,
      }),
    );
    await core.show(view({ revision: 2, repositories: ONE, open: 0 }));
    expect(items()).toHaveLength(2);
  });

  it("ignores the first answer when a newer change came before it", async () => {
    let answer: (shown: View) => void = () => {};
    const core = fakeCore(new Promise<View>((done) => (answer = done)));
    render(<App theme={testTheme()} />);
    await settle();
    await core.show(view({ revision: 1, repositories: ONE, open: 0 }));
    expect(items()).toHaveLength(1);
    answer(view({ revision: 0 }));
    await settle();
    expect(items()).toHaveLength(1);
    expect(
      within(content()).queryByRole("heading", {
        name: "Bring your first repository",
      }),
    ).toBeNull();
  });
});

/** An offer or message: its kind and fields, its title, words its text holds, and its buttons with the command each sends, the primary last. */
const PROMPTS: [
  string,
  Record<string, string>,
  string,
  RegExp[],
  [string, string][],
][] = [
  [
    "offerInit",
    { name: "notes" },
    "notes isn't a git repository",
    [
      /worktrees, checkpoints and diffs need git/i,
      /your files stay as they are/i,
    ],
    [
      ["Cancel", "leave_offer"],
      ["Initialize git", "accept_offer"],
    ],
  ],
  [
    "offerTop",
    { name: "src", top: "factory-app" },
    "src is inside factory-app",
    [/add the repository's top folder, factory-app/i],
    [
      ["Cancel", "leave_offer"],
      ["Add factory-app", "accept_offer"],
    ],
  ],
  [
    "offerMain",
    { name: "fix-login", main: "factory-app" },
    "fix-login is a linked worktree of factory-app",
    [/add the main repository, factory-app/i],
    [
      ["Cancel", "leave_offer"],
      ["Add factory-app", "accept_offer"],
    ],
  ],
  [
    "refused",
    { name: "mirror.git", reason: "bare" },
    "mirror.git can't be added",
    [
      /a bare repository, which has no folder to work in/i,
      /choose another folder/i,
    ],
    [["OK", "leave_offer"]],
  ],
  [
    "refused",
    { name: "fix-login", reason: "mainBare" },
    "fix-login can't be added",
    [/linked worktree of a bare repository/i, /choose another folder/i],
    [["OK", "leave_offer"]],
  ],
  [
    "refused",
    { name: "fix-login", reason: "mainGone" },
    "fix-login can't be added",
    [
      /linked worktree whose main repository is gone/i,
      /choose another folder/i,
    ],
    [["OK", "leave_offer"]],
  ],
  [
    "refused",
    { name: "fix-login", reason: "mainAtHomeOrDiskTop" },
    "fix-login can't be added",
    [
      /main repository is at your home folder or a disk's top folder/i,
      /choose another folder/i,
    ],
    [["OK", "leave_offer"]],
  ],
  [
    "refused",
    { name: "notes-fix", reason: "mainUnrecorded" },
    "notes-fix can't be added",
    [
      /linked worktree of a repository whose git data is kept apart from its folder/i,
      /git doesn't record where that folder is/i,
      /choose another folder/i,
    ],
    [["OK", "leave_offer"]],
  ],
  [
    "refused",
    { name: "hooks", reason: "gitDataAtHomeOrDiskTop" },
    "hooks can't be added",
    [/inside git's own data/i, /choose another folder/i],
    [["OK", "leave_offer"]],
  ],
  [
    "refused",
    { name: "notes.git", reason: "gitDataWithoutFolder" },
    "notes.git can't be added",
    [
      /inside git's own data/i,
      /can't find the folder that data belongs to/i,
      /choose another folder/i,
    ],
    [["OK", "leave_offer"]],
  ],
  [
    "homeOrDiskTop",
    { name: "someone" },
    "E6 Code doesn't add someone",
    [
      /your home folder or a disk's top folder/i,
      /choose a project folder inside it/i,
    ],
    [["OK", "leave_offer"]],
  ],
  [
    "already",
    { name: "factory-app" },
    "factory-app is already in E6 Code",
    [],
    [
      ["Cancel", "leave_offer"],
      ["Open it", "open_added"],
    ],
  ],
  [
    "unreadable",
    { name: "Secret" },
    "macOS denied access to Secret",
    [/E6 Code can't read this folder/i],
    [
      ["Cancel", "leave_offer"],
      ["Choose another folder", "choose_another_folder"],
    ],
  ],
  [
    "chooserDidntOpen",
    {},
    "The folder chooser didn't open",
    [/macOS didn't open it, so nothing was added/i],
    [
      ["Cancel", "leave_offer"],
      ["Try again", "choose_another_folder"],
    ],
  ],
  ["notAFolder", {}, "Drop a folder, not a file", [], [["OK", "leave_offer"]]],
  [
    "severalFolders",
    {},
    "Drop one folder at a time",
    [/E6 Code adds one repository at a time/i],
    [["OK", "leave_offer"]],
  ],
  [
    "noGit",
    {},
    "Git isn't installed",
    [/E6 Code needs git to add a repository/i, /xcode-select --install/],
    [["OK", "leave_offer"]],
  ],
  [
    "failed",
    { name: "factory-app", message: "fatal: bad config line 1" },
    "factory-app couldn't be added",
    [/fatal: bad config line 1/, /check the folder, then try again/i],
    [["OK", "leave_offer"]],
  ],
  [
    "initFailed",
    { name: "notes", message: "error: could not lock config file" },
    "Git couldn't be set up in notes",
    [
      /error: could not lock config file/,
      /nothing was added/i,
      /check the folder, then try again/i,
    ],
    [["OK", "leave_offer"]],
  ],
  [
    "notSaved",
    { name: "factory-app" },
    "factory-app couldn't be added. Try again.",
    [],
    [["OK", "leave_offer"]],
  ],
  [
    "gitSetUpNotAdded",
    { name: "notes" },
    "Git was set up in notes, but the repository wasn't added",
    [/add the folder again to add it/i],
    [["OK", "leave_offer"]],
  ],
];

describe("offers and messages with repositories present (criterion 8)", () => {
  it.each(PROMPTS)(
    "show %s as a dialog over the window, with its words and buttons",
    async (kind, fields, title, words, buttons) => {
      const { core } = await start(
        view({ repositories: ONE, open: 0, prompt: { kind, ...fields } }),
      );
      const dialog = screen.getByRole("dialog", { name: title });
      expect(dialog.getAttribute("aria-modal")).toBe("true");
      for (const word of words) expect(dialog.textContent).toMatch(word);
      const shown = within(dialog).getAllByRole("button");
      expect(shown.map((button) => button.textContent)).toEqual(
        buttons.map(([label]) => label),
      );
      expect(document.activeElement).toBe(shown.at(-1));
      for (const button of shown) fireEvent.click(button);
      await settle();
      expect(core.commands()).toEqual(buttons.map(([, command]) => command));
    },
  );

  it("keep the dock and the content out of reach while they show", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    expect(dock().hasAttribute("inert")).toBe(false);
    expect(content().hasAttribute("inert")).toBe(false);
    await core.show(
      view({
        revision: 2,
        repositories: ONE,
        open: 0,
        prompt: { kind: "notAFolder" },
      }),
    );
    expect(dock().hasAttribute("inert")).toBe(true);
    expect(content().hasAttribute("inert")).toBe(true);
    await core.show(view({ revision: 3, repositories: ONE, open: 0 }));
    expect(dock().hasAttribute("inert")).toBe(false);
    expect(content().hasAttribute("inert")).toBe(false);
  });

  it("are left with Esc, and with no Esc that holds ⌘, ⌃ or ⌥", async () => {
    const { core } = await start(
      view({
        repositories: ONE,
        open: 0,
        prompt: { kind: "offerInit", name: "notes" },
      }),
    );
    const dialog = screen.getByRole("dialog");
    for (const modifier of ["metaKey", "ctrlKey", "altKey"]) {
      expect(
        fireEvent.keyDown(dialog, { key: "Escape", [modifier]: true }),
      ).toBe(true);
    }
    await settle();
    expect(core.commands()).toEqual([]);
    expect(
      fireEvent.keyDown(document.activeElement ?? dialog, { key: "Escape" }),
    ).toBe(false);
    await settle();
    expect(core.commands()).toEqual(["leave_offer"]);
  });

  it("take focus themselves on a click outside their buttons, so Esc still leaves", async () => {
    const { core } = await start(
      view({
        repositories: ONE,
        open: 0,
        prompt: { kind: "offerInit", name: "notes" },
      }),
    );
    const dialog = screen.getByRole("dialog");
    // WebKit gives a click's focus to the nearest element that can take it.
    expect(dialog.getAttribute("tabindex")).toBe("-1");
    dialog.focus();
    expect(document.activeElement).toBe(dialog);
    expect(fireEvent.keyDown(dialog, { key: "Escape" })).toBe(false);
    await settle();
    expect(core.commands()).toEqual(["leave_offer"]);
  });

  it("give focus back to where it was when they go", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    const add = within(dock()).getByRole("button", {
      name: "Add a repository",
    });
    add.focus();
    await core.show(
      view({
        revision: 2,
        repositories: ONE,
        open: 0,
        prompt: { kind: "notAFolder" },
      }),
    );
    expect(document.activeElement).toBe(
      within(screen.getByRole("dialog")).getByRole("button", { name: "OK" }),
    );
    await core.show(view({ revision: 3, repositories: ONE, open: 0 }));
    expect(document.activeElement).toBe(add);
  });
});

describe("offers and messages on first run", () => {
  it("show in the first run screen, not as a dialog, with the dock in reach", async () => {
    const { core } = await start(
      view({ prompt: { kind: "already", name: "factory-app" } }),
    );
    expect(screen.queryByRole("dialog")).toBeNull();
    const shown = within(content()).getByRole("group", {
      name: "factory-app is already in E6 Code",
    });
    expect(dock().hasAttribute("inert")).toBe(false);
    expect(document.activeElement).toBe(
      within(shown).getByRole("button", { name: "Open it" }),
    );
    fireEvent.click(within(shown).getByRole("button", { name: "Open it" }));
    expect(fireEvent.keyDown(shown, { key: "Escape", altKey: true })).toBe(
      true,
    );
    expect(fireEvent.keyDown(shown, { key: "Escape" })).toBe(false);
    await settle();
    expect(core.commands()).toEqual(["open_added", "leave_offer"]);
    expect(
      within(content()).getByRole("heading", {
        name: "Bring your first repository",
      }),
    ).toBeDefined();
  });

  it("take focus themselves on a click outside their buttons, so Esc still leaves", async () => {
    const { core } = await start(
      view({ prompt: { kind: "offerInit", name: "notes" } }),
    );
    const shown = within(content()).getByRole("group", {
      name: "notes isn't a git repository",
    });
    expect(shown.getAttribute("tabindex")).toBe("-1");
    shown.focus();
    expect(document.activeElement).toBe(shown);
    expect(fireEvent.keyDown(shown, { key: "Escape" })).toBe(false);
    await settle();
    expect(core.commands()).toEqual(["leave_offer"]);
  });

  it("take focus again when the same message comes again", async () => {
    const several = { kind: "severalFolders" };
    const { core } = await start(view({ prompt: several, promptSerial: 1 }));
    const ok = () => within(content()).getByRole("button", { name: "OK" });
    expect(document.activeElement).toBe(ok());
    within(content()).getByRole("button", { name: "Choose folder…" }).focus();
    await core.show(
      view({ revision: 2, prompt: { ...several }, promptSerial: 2 }),
    );
    expect(document.activeElement).toBe(ok());
  });

  it("leave focus where the user moved it while the folder chooser opens and is cancelled", async () => {
    const offer = { kind: "offerInit", name: "notes" };
    const { core } = await start(view({ prompt: offer, promptSerial: 1 }));
    expect(document.activeElement).toBe(
      within(content()).getByRole("button", { name: "Initialize git" }),
    );
    const choose = within(content()).getByRole("button", {
      name: "Choose folder…",
    });
    choose.focus();
    await core.show(
      view({
        revision: 2,
        prompt: { ...offer },
        promptSerial: 1,
        choosing: true,
      }),
    );
    expect(document.activeElement).toBe(choose);
    await core.show(
      view({ revision: 3, prompt: { ...offer }, promptSerial: 1 }),
    );
    expect(document.activeElement).toBe(choose);
  });

  it("show the reason in the offer to set up git", async () => {
    await start(view({ prompt: { kind: "offerInit", name: "notes" } }));
    const shown = within(content()).getByRole("group", {
      name: "notes isn't a git repository",
    });
    expect(shown.textContent).toMatch(
      /worktrees, checkpoints and diffs need git/i,
    );
    expect(
      within(shown).getByRole("button", { name: "Initialize git" }),
    ).toBeDefined();
  });
});

describe("drops", () => {
  /** Places first run's drop zone at 100–500 × 200–400 in the page's CSS pixels. */
  function placeDropZone(container: HTMLElement) {
    const zone = container.querySelector(".drop-zone");
    if (!zone) throw new Error("first run has no drop zone");
    zone.getBoundingClientRect = () => new DOMRect(100, 200, 400, 200);
  }

  // On macOS a drop's place comes in the page's own pixels whatever the screen's scale, so the same place is used at
  // 1x and 2x. The page names no folder: the core adds what macOS told it was dropped, so a script in the page can't
  // name one.
  it.each([1, 2])(
    "asks the core to add what was dropped on first run's drop zone, on a %ix screen",
    async (ratio) => {
      const { core, container } = await start(view());
      placeDropZone(container);
      setPixelRatio(ratio);
      await core.drop(["/Users/someone/factory-app"], { x: 300, y: 300 });
      await settle();
      expect(core.sent).toEqual([{ command: "add_dropped", args: {} }]);
    },
  );

  it("leaves several dropped things to the core, which asks for one", async () => {
    const { core, container } = await start(view());
    placeDropZone(container);
    await core.drop(["/Users/someone/a", "/Users/someone/b"], {
      x: 300,
      y: 300,
    });
    await settle();
    expect(core.sent).toEqual([{ command: "add_dropped", args: {} }]);
  });

  // 600 × 600 is outside the drop zone, and half of it would be inside: the place is never scaled.
  it.each([1, 2])(
    "takes nothing dropped outside the drop zone, on a %ix screen",
    async (ratio) => {
      const { core, container } = await start(view());
      placeDropZone(container);
      setPixelRatio(ratio);
      await core.drop(["/Users/someone/factory-app"], { x: 600, y: 600 });
      await settle();
      expect(core.sent).toEqual([]);
    },
  );

  it("takes nothing dropped on the window with repositories present (criterion 8)", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    await core.drop(["/Users/someone/notes"], { x: 300, y: 300 });
    await settle();
    expect(core.sent).toEqual([]);
  });
});

describe("the tile's letter (criterion 9)", () => {
  it.each([
    ["factory-app", "F"],
    ["émile", "É"],
    ["u\u0308ber", "Ü"],
    ["_tools", "T"],
    ["🚀launch", "L"],
    ["2fa", "F"],
    ["2048", "2"],
    ["--", "#"],
    ["ßeta", "ß"],
    ["日本", "日"],
  ])(
    "is %s's first letter, upper case where that stays one letter: %s",
    async (name, letter) => {
      await start(view({ repositories: [listed(name)], open: 0 }));
      expect(glyphOf(items()[0] as Element)?.textContent).toBe(letter);
    },
  );

  it("adds the folder's path to the tooltip of each of two folders with the same name", async () => {
    await start(
      view({
        repositories: [
          listed("app", "ocean", "/Users/someone/work/app"),
          listed("app", "copper", "/Users/someone/play/app"),
          listed("notes", "olive"),
        ],
        open: 0,
      }),
    );
    expect(items().map((item) => item.getAttribute("title"))).toEqual([
      "app\n/Users/someone/work/app",
      "app\n/Users/someone/play/app",
      "notes",
    ]);
    expect(items().map((item) => item.textContent)).toEqual([
      "Aapp",
      "Aapp",
      "Nnotes",
    ]);
  });
});

describe("using the list (criterion 13)", () => {
  const THREE = [
    listed("alpha"),
    listed("beta", "copper"),
    listed("gamma", "olive"),
  ];
  const tabStops = () => items().map((item) => item.tabIndex);

  it("is one Tab stop, on the open repository", async () => {
    await start(view({ repositories: THREE, open: 1 }));
    expect(tabStops()).toEqual([-1, 0, -1]);
  });

  // In a full window ↑ and ↓ pass through the open repository's places too (space.test.tsx); in a narrow one the list
  // holds the repositories alone.
  it("moves with ↓ and ↑, stopping at the ends", async () => {
    setWidth(1119);
    await start(view({ repositories: THREE, open: 1 }));
    const [alpha, beta, gamma] = items();
    beta?.focus();
    expect(fireEvent.keyDown(beta as Element, { key: "ArrowDown" })).toBe(
      false,
    );
    expect(document.activeElement).toBe(gamma);
    fireEvent.keyDown(gamma as Element, { key: "ArrowDown" });
    expect(document.activeElement).toBe(gamma);
    fireEvent.keyDown(gamma as Element, { key: "ArrowUp" });
    fireEvent.keyDown(beta as Element, { key: "ArrowUp" });
    fireEvent.keyDown(alpha as Element, { key: "ArrowUp" });
    expect(document.activeElement).toBe(alpha);
    expect(tabStops()).toEqual([0, -1, -1]);
  });

  // Focus moves into the list only when first run goes (criterion 2). A later change leaves it where the user put it,
  // on the page itself included.
  it("leaves focus on the page when a later change moves the Tab stop", async () => {
    const { core } = await start(view({ repositories: THREE, open: 1 }));
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    await core.show(view({ revision: 2, repositories: THREE, open: 2 }));
    expect(tabStops()).toEqual([-1, -1, 0]);
    expect(document.activeElement).toBe(document.body);
  });

  it("opens the focused repository with Return", async () => {
    const { core } = await start(view({ repositories: THREE, open: 1 }));
    const gamma = items()[2] as HTMLElement;
    gamma.focus();
    expect(fireEvent.keyDown(gamma, { key: "Enter" })).toBe(false);
    await settle();
    expect(core.sent).toEqual([
      { command: "open_repository", args: { index: 2 } },
    ]);
  });

  it.each(["metaKey", "ctrlKey", "altKey"])(
    "does nothing with an arrow or Return that holds %s: those aren't menu items' keys",
    async (modifier) => {
      const { core } = await start(view({ repositories: THREE, open: 1 }));
      const beta = items()[1] as HTMLElement;
      beta.focus();
      expect(
        fireEvent.keyDown(beta, { key: "ArrowDown", [modifier]: true }),
      ).toBe(true);
      expect(
        fireEvent.keyDown(beta, { key: "ArrowUp", [modifier]: true }),
      ).toBe(true);
      // Return's default is kept back, as it was when the items were buttons, whose own click it would make.
      expect(fireEvent.keyDown(beta, { key: "Enter", [modifier]: true })).toBe(
        false,
      );
      expect(document.activeElement).toBe(beta);
      await settle();
      expect(core.sent).toEqual([]);
    },
  );

  it("in a narrow window, shows each glyph alone, whose VoiceOver label and tooltip are the name", async () => {
    setWidth(1119);
    const { core } = await start(view({ repositories: THREE, open: 1 }));
    expect(items().map((item) => item.getAttribute("aria-label"))).toEqual([
      "alpha",
      "beta",
      "gamma",
    ]);
    expect(items().map((item) => item.getAttribute("title"))).toEqual([
      "alpha",
      "beta",
      "gamma",
    ]);
    expect(dock().querySelectorAll(".repository-name")).toHaveLength(0);
    expect(within(dock()).queryByText("Repositories")).toBeNull();
    const add = within(dock()).getByRole("button", {
      name: "Add a repository",
    });
    expect(add.getAttribute("title")).toBe("Add a repository");
    expect(within(dock()).queryByText("Add a repository")).toBeNull();
    fireEvent.click(add);
    await settle();
    expect(core.commands()).toEqual(["add_repository"]);
  });

  it("in a narrow window on first run, makes the Add card an icon with the same label", async () => {
    setWidth(1119);
    await start(view());
    const add = within(dock()).getByRole("button", {
      name: "Add a repository",
    });
    expect(add.getAttribute("title")).toBe("Add a repository");
    expect(add.textContent).toBe("");
  });

  it("keeps a long name whole in the tooltip and the VoiceOver label", async () => {
    const name = "a-repository-whose-name-is-far-too-long-for-the-dock";
    await start(view({ repositories: [listed(name)], open: 0 }));
    const item = within(list()).getByRole("treeitem", { name });
    expect(item.getAttribute("title")).toBe(name);
  });
});

// A scroll view cuts off whatever lies outside it, the open item's glass shadow included, so the list scrolls only
// while its items don't fit its room (criterion 14). jsdom doesn't lay pages out and has no resize observer: these
// tests give the list its height and its items' by hand, and stand in for the observer.
describe("the list's room (criterion 14)", () => {
  const FOUR = [
    listed("alpha"),
    listed("beta", "copper"),
    listed("gamma", "olive"),
    listed("delta", "orchid"),
  ];
  /** Each resize observer the page made, with what it watches. */
  let observers: { tell: () => void; watched: Element[] }[] = [];

  beforeEach(() => {
    observers = [];
    vi.stubGlobal(
      "ResizeObserver",
      class {
        #watched: Element[] = [];
        constructor(callback: ResizeObserverCallback) {
          observers.push({
            tell: () => callback([], this as unknown as ResizeObserver),
            watched: this.#watched,
          });
        }
        observe(target: Element) {
          this.#watched.push(target);
        }
        unobserve(target: Element) {
          this.#watched.splice(this.#watched.indexOf(target), 1);
        }
        disconnect() {
          this.#watched.length = 0;
        }
      },
    );
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  /** Lays the list out: `room` px high, for items `needed` px high. */
  function layOut(needed: number, room: number) {
    for (const [property, value] of [
      ["scrollHeight", needed],
      ["clientHeight", room],
    ] as const) {
      Object.defineProperty(list(), property, { configurable: true, value });
    }
  }

  /** The list's room changes, as when the window is resized, and the observers that watch the list hear it. */
  function resize(needed: number, room: number) {
    layOut(needed, room);
    for (const observer of observers) {
      if (observer.watched.includes(list())) observer.tell();
    }
  }

  const scrolls = () => list().hasAttribute("data-scrolls");

  it("scrolls the list only while its items don't fit its room", async () => {
    await start(view({ repositories: FOUR, open: 1 }));
    resize(216, 160);
    expect(scrolls()).toBe(true);
    resize(216, 216);
    expect(scrolls()).toBe(false);
  });

  it("checks the room again when a repository comes", async () => {
    const { core } = await start(
      view({ repositories: FOUR.slice(0, 3), open: 1 }),
    );
    resize(164, 164);
    expect(scrolls()).toBe(false);
    layOut(216, 164);
    await core.show(view({ revision: 2, repositories: FOUR, open: 1 }));
    expect(scrolls()).toBe(true);
  });
});

describe("the styles of first run and the dock", () => {
  const sheet = declarations(readFileSync(join(HERE, "styles.css"), "utf8"));
  /** A value as CSS reads it, without the line breaks Prettier puts in a long one: no space after "(" or before ")". */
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

  it("gives the Repositories label the eyebrow's type", () => {
    expect(rule(".dock-eyebrow")).toMatchObject({
      "font-size": "var(--e6-type-eyebrow-size)",
      "font-weight": "var(--e6-type-eyebrow-weight)",
      "letter-spacing": "var(--e6-type-eyebrow-tracking)",
      "text-transform": "uppercase",
    });
  });

  it("gives a dock item §6's padding and radius, and its name 13.5/650, shortened when it doesn't fit", () => {
    expect(rule(".repository")).toMatchObject({
      padding: "10px 12px",
      "border-radius": "var(--e6-radius-dock-item)",
    });
    expect(rule(".repository-name")).toMatchObject({
      "font-size": "13.5px",
      "font-weight": "650",
      overflow: "hidden",
      "text-overflow": "ellipsis",
      "white-space": "nowrap",
    });
  });

  // BD-004: the card holds the open item and its places.
  it("puts the open item on a glass card", () => {
    expect(rule(".dock-card")).toMatchObject({
      background:
        "linear-gradient(var(--e6-glass-panel-top), var(--e6-glass-panel-bottom))",
      "backdrop-filter": "blur(var(--e6-glass-blur))",
    });
  });

  it("draws the glyph at 30 px with radius 9: a white letter at 800 and 0.46 × its size on a 145° gradient, with the highlight and shadow", () => {
    expect(rule(".glyph")).toMatchObject({
      width: "30px",
      height: "30px",
      "border-radius": "9px",
      color: "var(--e6-repository-letter)",
      "font-weight": "800",
      "font-size": "13.8px",
      background: "linear-gradient(145deg, var(--tile-fill), var(--tile-deep))",
      "box-shadow":
        "inset 0 1px 0 var(--e6-repository-glyph-highlight), 0 4px 14px var(--tile-shadow)",
    });
  });

  it.each([
    "ocean",
    "copper",
    "olive",
    "orchid",
    "bronze",
    "teal",
    "rose",
    "cobalt",
  ])("colours the %s tile from the shared set", (colour) => {
    // BD-004 gives the open repository's dock card and second glow the same colour, so any element marked with it
    // takes the set's values for that colour.
    expect(rule(`[data-colour="${colour}"]`)).toEqual({
      "--tile-fill": `var(--e6-repository-${colour}-fill)`,
      "--tile-deep": `var(--e6-repository-${colour}-deep)`,
      "--tile-shadow": `var(--e6-repository-${colour}-shadow)`,
      "--tile-card-border": `var(--e6-repository-${colour}-card-border)`,
      "--tile-card-shadow": `var(--e6-repository-${colour}-card-shadow)`,
    });
  });

  // While its items fit, the list cuts nothing off, so the open item's glass shadow shows whole (criterion 14). See
  // "the list's room" for when it scrolls.
  it("lets the list scroll only while it is marked as scrolling, while the Add row and the foot stay where they are", () => {
    expect(rule(".repository-list")).toMatchObject({ "min-height": "0" });
    expect(rule(".repository-list")).not.toHaveProperty("overflow");
    expect(rule(".repository-list")).not.toHaveProperty("overflow-y");
    expect(rule(".repository-list[data-scrolls]")).toEqual({
      "overflow-y": "auto",
    });
    expect(rule(".add-row")).toMatchObject({ flex: "none" });
    expect(rule(".dock-foot")).toMatchObject({ flex: "none" });
  });

  it("gives the Add card a dashed Iris border, radius 14 and padding 12 × 14", () => {
    expect(rule(".add-card")).toMatchObject({
      border: "1px dashed var(--e6-iris)",
      "border-radius": "var(--e6-radius-dock-item)",
      padding: "12px 14px",
    });
  });

  it("gives buttons §6's sizes, and the primary one the Iris gradient, white ink and an Iris shadow", () => {
    expect(rule(".button")).toMatchObject({
      height: "32px",
      "border-radius": "var(--e6-radius-button)",
      padding: "0 14px",
      "font-size": "13px",
      "font-weight": "600",
    });
    expect(rule(".button-primary")).toMatchObject({
      background: "linear-gradient(var(--e6-iris), var(--e6-iris-hover))",
      color: "var(--e6-iris-ink)",
      "box-shadow": "var(--e6-button-primary-shadow)",
    });
  });

  it("gives the keycap §6's size", () => {
    expect(rule(".keycap")).toMatchObject({
      height: "20px",
      "border-radius": "var(--e6-radius-keycap)",
      "font-size": "11px",
      "font-weight": "600",
    });
  });

  it("draws the folder card as a glass card, the title at 34/780 and the Loop at 132 px", () => {
    expect(rule(".glass-card")).toMatchObject({
      "border-radius": "var(--e6-radius-card)",
      padding: "18px 20px",
      "backdrop-filter": "blur(var(--e6-glass-blur))",
    });
    expect(rule(".first-run-title")).toMatchObject({
      "font-size": "var(--e6-type-first-run-title-size)",
      "font-weight": "var(--e6-type-first-run-title-weight)",
    });
    expect(rule(".hero-loop")).toMatchObject({
      width: "132px",
      height: "132px",
    });
  });

  // The test setup (jsdom) doesn't lay pages out. First run scrolls in the content column when it is taller than the
  // window: with an offer under the card, or at a larger text size (decision 0004). At the minimum size, 600 × 400, the
  // compact hero fits (first-run-short.test.tsx).
  it("lets first run scroll in the content column when the window is too low for it", () => {
    expect(rule(".first-run")).toMatchObject({ "overflow-y": "auto" });
  });

  // A scroll view cuts off whatever lies outside it. So that the hero's glow is cut only at the window's edges, as
  // the shell's is, and fades out whole down to 600 × 400 (criterion 14), first run's scroll view reaches under the
  // dock and across the content column's right margin, and its padding keeps the hero centred in the column.
  it("lays first run's scroll view under the dock and the right margin, with the hero still in the content column", () => {
    // The dock's width, in both widths, and the column's margin are the shell's properties, which the dock and the
    // content read too.
    expect(rule(".dock").width).toBe("var(--dock-width)");
    expect(rule(".content")["margin-right"]).toBe("var(--content-margin)");
    expect(rule(".first-run")).toMatchObject({
      top: "0",
      bottom: "0",
      left: "calc(-1 * var(--dock-width))",
      right: "calc(-1 * var(--content-margin))",
      "padding-left": "var(--dock-width)",
      "padding-right": "var(--content-margin)",
    });
    expect(rule('.shell[data-dock="narrow"] .first-run')).toEqual({});
  });

  // The dock and its drag strip come before the content in the page, so without this first run's scroll view would lie
  // over them and take their clicks and drags. The strips come after the dock, so they still lie over it.
  it("keeps the dock and the drag strips over first run, so they still take the pointer", () => {
    expect(rule(".first-run")).not.toHaveProperty("z-index");
    const dock = Number(rule(".dock")["z-index"]);
    expect(dock).toBeGreaterThan(0);
    expect(Number(rule(".drag-strip")["z-index"])).toBeGreaterThanOrEqual(dock);
  });

  it("draws the dialog solid on bg-raised, never as glass", () => {
    const dialog = rule(".dialog");
    expect(dialog).toMatchObject({
      background: "var(--e6-bg-raised)",
      border: "1px solid var(--e6-border-subtle)",
    });
    expect(dialog).not.toHaveProperty("backdrop-filter");
  });

  it("draws no hero glow under Reduce Transparency", () => {
    expect(rule(':root[data-transparency="reduced"] .hero-glow')).toEqual({
      display: "none",
    });
  });

  // ENG-427: the hero's glow is drawn as the shell's is, so it asks for a layer of its own too.
  it("asks WebKit for a layer of its own for the hero's glow, as for the shell's", () => {
    expect(rule(".hero-glow")).toMatchObject({ "will-change": "transform" });
  });
});
