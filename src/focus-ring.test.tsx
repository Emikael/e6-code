// @vitest-environment jsdom
// BD-004 criterion 8 and decision 0007: the menu's keys reach the core, not the page, so WebKit draws no focus ring
// where focus moves after one of them. Where the page moves focus as the Repository menu acts, it marks the element
// that takes focus, and the style sheet draws the focus ring there (ENG-428). jsdom doesn't draw `:focus-visible` as
// WebKit does, so these tests check the mark: where it goes, that it goes with the next pointer press or the next move
// of focus, and that the ring's style covers it.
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
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App.tsx";
import { focusWithRing } from "./focus-ring.ts";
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

beforeEach(() => {
  setWidth(1440);
});

afterEach(() => {
  cleanup();
  clearMocks();
  clearMarks();
});

const WEB = listed("web");
const API = listed("api", "copper", "/Volumes/Work/api");
const TWO = view({ repositories: [WEB, API], open: 0 });
const ABC = ["alpha", "beta", "gamma"];
const THREE = (open: number, revision = 1) =>
  view({ repositories: ABC.map((name) => listed(name)), open, revision });

type Core = ReturnType<typeof fakeCore>;

async function start(first: View = TWO) {
  const core = fakeCore(first);
  render(<App theme={testTheme()} />);
  await settle();
  return core;
}

const tree = () =>
  within(screen.getByRole("navigation", { name: "Dock" })).getByRole("tree", {
    name: "Repositories",
  });
/** A row of the dock's tree, a repository's or a place's, by the name VoiceOver reads. */
const dockItem = (name: string) =>
  within(tree()).getByRole("treeitem", { name });
const panel = () => screen.getByRole("tabpanel");
const tab = (name: string) =>
  within(screen.getByRole("tablist", { name: "Places" })).getByRole("tab", {
    name,
  });
const press = (key: string) =>
  fireEvent.keyDown(document.activeElement ?? document.body, { key });

/** The elements marked for the focus ring. */
const ringed = () => Array.from(document.querySelectorAll("[data-focus-ring]"));

/** Checks that `element` has focus and is the one element with the ring. */
function ringIsOn(element: Element) {
  expect(document.activeElement).toBe(element);
  expect(ringed()).toEqual([element]);
}

/** Clicks a row of the dock's tree as WebKit does: the press focuses the row, as it can take focus, then it clicks. */
function clickRow(name: string) {
  const row = dockItem(name);
  fireEvent.pointerDown(row);
  fireEvent.mouseDown(row);
  act(() => {
    row.focus();
  });
  fireEvent.pointerUp(row);
  fireEvent.mouseUp(row);
  fireEvent.click(row);
}

describe("the focus ring as ⌃⌘↑ or ⌃⌘↓ moves focus in the dock's tree (decision 0007)", () => {
  it.each([
    ["⌃⌘↓", "gamma"],
    ["⌃⌘↑", "alpha"],
  ] as const)(
    "shows on the row of the repository that opens as %s acts, after a click on the open one's row",
    async (_keys, opens) => {
      const core = await start(THREE(1));
      clickRow("beta");
      await core.show(THREE(ABC.indexOf(opens), 2));
      ringIsOn(dockItem(opens));
    },
  );

  it("shows on the row of the repository that opens, from a repository's row the user moved to", async () => {
    const core = await start(THREE(1));
    dockItem("alpha").focus();
    await core.show(THREE(2, 2));
    ringIsOn(dockItem("gamma"));
  });

  it("shows on the row of the repository that opens, from a place clicked in the card that goes", async () => {
    const core = await start();
    clickRow("Code");
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    ringIsOn(dockItem("api"));
  });

  it("shows on one row only: the next command moves it with focus", async () => {
    const core = await start(THREE(0));
    clickRow("alpha");
    await core.show(THREE(1, 2));
    await core.show(THREE(2, 3));
    ringIsOn(dockItem("gamma"));
  });

  it("shows on the row of the repository ⌃⌘↑ goes back to after ⌃⌘↓, the one open before both", async () => {
    const core = await start(THREE(1));
    clickRow("beta");
    await core.show(THREE(2, 2));
    await core.show(THREE(1, 3));
    ringIsOn(dockItem("beta"));
  });

  it.each([
    ["on the row that has it", () => dockItem("api")],
    ["on the place that shows", panel],
  ])("goes with the next pointer press, %s", async (_where, target) => {
    const core = await start();
    clickRow("web");
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(ringed()).toHaveLength(1);
    fireEvent.pointerDown(target());
    expect(ringed()).toEqual([]);
  });

  it("goes as focus moves on, as ↓ moves it to the next row", async () => {
    const core = await start();
    clickRow("web");
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(ringed()).toHaveLength(1);
    press("ArrowDown");
    expect(document.activeElement).toBe(dockItem("Overview"));
    expect(ringed()).toEqual([]);
  });

  it("stays while the window loses focus and gets it back", async () => {
    const core = await start();
    clickRow("web");
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    const row = dockItem("api");
    fireEvent.focusOut(row);
    fireEvent.focusIn(row);
    ringIsOn(row);
  });

  it("doesn't show on the row of a repository the user opens with a click", async () => {
    const core = await start();
    clickRow("api");
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    expect(document.activeElement).toBe(dockItem("api"));
    expect(ringed()).toEqual([]);
  });

  it("doesn't show as a focused place goes when the window narrows", async () => {
    await start();
    clickRow("Code");
    act(() => setWidth(1119));
    expect(document.activeElement).toBe(dockItem("web"));
    expect(ringed()).toEqual([]);
  });

  // A removal is BD-006's: its focus move is left as it is, whether the row with focus goes or stays.
  it("doesn't show as a removal moves focus to the open repository's row", async () => {
    const core = await start(view({ repositories: [WEB, API], open: 1 }));
    clickRow("api");
    await core.show(
      view({
        repositories: [WEB],
        open: 0,
        revision: 2,
        removed: { serial: 1, name: "api" },
      }),
    );
    expect(document.activeElement).toBe(dockItem("web"));
    expect(ringed()).toEqual([]);
  });

  it("doesn't show as removing the open repository moves focus from a row the user moved to", async () => {
    const core = await start(THREE(2));
    dockItem("alpha").focus();
    await core.show(
      view({
        repositories: ["alpha", "beta"].map((name) => listed(name)),
        open: 1,
        revision: 2,
        removed: { serial: 1, name: "gamma" },
      }),
    );
    expect(document.activeElement).toBe(dockItem("beta"));
    expect(ringed()).toEqual([]);
  });
});

describe("the focus ring as the Repository menu moves focus along the tabs (decision 0007)", () => {
  it("shows on Code's tab as ⌘3 moves focus there from Overview's tab", async () => {
    const core = await start();
    tab("Overview").focus();
    await core.goTo("code");
    ringIsOn(tab("Code"));
  });

  it("shows on Overview's tab as ⌃⌘↓ opens another repository with focus on Code's tab", async () => {
    const core = await start();
    fireEvent.click(tab("Code"));
    tab("Code").focus();
    await core.show(view({ ...TWO, revision: 2, open: 1 }));
    ringIsOn(tab("Overview"));
  });

  it.each([
    ["a place in the dock", () => dockItem("Overview")],
    ["the place that shows", panel],
  ])(
    "doesn't show as ⌘3 leaves focus where it is, on %s",
    async (_where, stays) => {
      const core = await start();
      stays().focus();
      await core.goTo("code");
      expect(document.activeElement).toBe(stays());
      expect(ringed()).toEqual([]);
    },
  );
});

// Settings takes focus as it opens; the menu that closes it then returns focus where 0007 says, and WebKit draws no
// ring there. Each case is opened from one place with ⌘, then closed by the menu.
describe("the focus ring as the Repository menu closes Settings (decision 0007)", () => {
  /** ⌘, and the menu item tell the page with this event (src-tauri/src/menu.rs). */
  const openSettingsWithKeys = () =>
    act(() => {
      window.dispatchEvent(new Event("e6-open-settings"));
    });
  const settingsChip = () => screen.getByRole("button", { name: "Settings" });
  const settingsShows = () =>
    screen.queryByRole("heading", { level: 1, name: "Settings" }) !== null;
  const toCode = (core: Core) => core.goTo("code");
  const toApi = (core: Core) =>
    core.show(view({ ...TWO, revision: 2, open: 1 }));
  /** The app shell, which takes focus on a click on a blank part of the page. */
  function shell(): HTMLElement {
    const found = document.querySelector<HTMLElement>(".shell");
    if (!found) throw new Error("the app shell isn't in the page");
    return found;
  }
  const back = () =>
    fireEvent.click(screen.getByRole("button", { name: "web" }));

  it.each([
    ["a tab", "⌘3", () => tab("Overview").focus(), toCode, () => tab("Code")],
    [
      "a place in the dock",
      "⌃⌘↓",
      () => dockItem("Pull requests").focus(),
      toApi,
      () => dockItem("api"),
    ],
    ["the place that shows", "⌘3", () => panel().focus(), toCode, panel],
    [
      "the page itself",
      "⌘3",
      () => (document.activeElement as HTMLElement | null)?.blur(),
      toCode,
      () => tab("Code"),
    ],
  ] as const)(
    "shows where focus returns, opened from %s and closed with %s",
    async (_from, _keys, focusOpener, menu, returnsTo) => {
      const core = await start();
      focusOpener();
      openSettingsWithKeys();
      expect(settingsShows()).toBe(true);
      await menu(core);
      expect(settingsShows()).toBe(false);
      ringIsOn(returnsTo());
    },
  );

  it("shows on the settings chip, opened with a click on it and closed with ⌘3", async () => {
    const core = await start();
    fireEvent.click(settingsChip());
    expect(settingsShows()).toBe(true);
    await core.goTo("code");
    expect(settingsShows()).toBe(false);
    ringIsOn(settingsChip());
  });

  it.each([
    ["Esc", () => press("Escape")],
    ["the back button", back],
  ])(
    "doesn't show where focus returns as %s closes it",
    async (_how, close) => {
      await start();
      tab("Overview").focus();
      openSettingsWithKeys();
      close();
      expect(settingsShows()).toBe(false);
      expect(document.activeElement).toBe(tab("Overview"));
      expect(ringed()).toEqual([]);
    },
  );

  // From the page itself focus goes on to the selected tab, which Esc and the back button don't mark either.
  it.each([
    ["Esc", () => press("Escape")],
    ["the back button", back],
  ])(
    "doesn't show on the selected tab as %s closes it, opened with focus on the shell",
    async (_how, close) => {
      await start();
      shell().focus();
      openSettingsWithKeys();
      expect(settingsShows()).toBe(true);
      close();
      expect(settingsShows()).toBe(false);
      expect(document.activeElement).toBe(tab("Overview"));
      expect(ringed()).toEqual([]);
    },
  );

  // In first run there is no tab for focus to go on to, so it stays on the shell, the page itself, which isn't marked.
  it("doesn't go on the shell as a folder chosen after ⌘O closes Settings in first run, opened and left with focus there", async () => {
    const core = await start(view());
    shell().focus();
    openSettingsWithKeys();
    // A click on a blank part of Settings gives focus to the shell.
    shell().focus();
    expect(document.activeElement).toBe(shell());
    // ⌘O: the folder chooser opens, which keeps Settings, and the folder chosen is then added.
    await core.show(view({ revision: 2, choosing: true }));
    expect(settingsShows()).toBe(true);
    await core.show(
      view({ revision: 3, busy: { name: "notes", step: "adding" } }),
    );
    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(shell());
    expect(ringed()).toEqual([]);
  });
});

describe("the mark (focus-ring.ts)", () => {
  // A pointer press takes off a mark a test leaves, so that the next test starts without one.
  afterEach(() => {
    vi.restoreAllMocks();
    fireEvent.pointerDown(document.body);
  });

  /** Watches the listeners put on the document and taken off it from now on, and returns the type of each one still on. */
  function listenersOnDocument() {
    type Options = boolean | EventListenerOptions | undefined;
    const capture = (options: Options) =>
      typeof options === "boolean" ? options : (options?.capture ?? false);
    const on: [string, EventListenerOrEventListenerObject | null, boolean][] =
      [];
    const find = (
      type: string,
      listener: EventListenerOrEventListenerObject | null,
      options: Options,
    ) =>
      on.findIndex(
        (entry) =>
          entry[0] === type &&
          entry[1] === listener &&
          entry[2] === capture(options),
      );
    const add = document.addEventListener.bind(document);
    const remove = document.removeEventListener.bind(document);
    vi.spyOn(document, "addEventListener").mockImplementation(
      (type, listener, options) => {
        if (find(type, listener, options) < 0)
          on.push([type, listener, capture(options)]);
        add(type, listener, options);
      },
    );
    vi.spyOn(document, "removeEventListener").mockImplementation(
      (type, listener, options) => {
        const at = find(type, listener, options);
        if (at >= 0) on.splice(at, 1);
        remove(type, listener, options);
      },
    );
    return () => on.map(([type]) => type).sort();
  }

  it("doesn't go on the page itself", () => {
    expect(document.activeElement).toBe(document.body);
    focusWithRing(document.body);
    expect(ringed()).toEqual([]);
  });

  it.each([
    ["an element with no tab index", <p>text</p>],
    [
      "a disabled button",
      <button type="button" disabled>
        off
      </button>,
    ],
  ])("doesn't go on %s, which can't take focus", (_what, element) => {
    const { container } = render(element);
    const target = container.firstElementChild;
    if (!(target instanceof HTMLElement)) throw new Error("nothing is drawn");
    focusWithRing(target);
    expect(document.activeElement).toBe(document.body);
    expect(ringed()).toEqual([]);
  });

  it.each<[string, (other: HTMLElement) => void]>([
    ["a pointer press", (other) => fireEvent.pointerDown(other)],
    ["focus moving on", (other) => other.focus()],
  ])(
    "takes both its listeners off the document as it goes with %s",
    (_how, go) => {
      render(
        <>
          <button type="button">one</button>
          <button type="button">two</button>
        </>,
      );
      const [one, two] = screen.getAllByRole("button");
      if (!one || !two) throw new Error("the buttons aren't drawn");
      const listeners = listenersOnDocument();
      focusWithRing(one);
      expect(listeners()).toEqual(["focusin", "pointerdown"]);
      go(two);
      expect(ringed()).toEqual([]);
      expect(listeners()).toEqual([]);
    },
  );
});

describe("the focus ring's style (§5)", () => {
  const sheet = declarations(
    readFileSync(
      join(dirname(fileURLToPath(import.meta.url)), "styles.css"),
      "utf8",
    ),
  );
  /** Whether a declaration draws the ring: an outline other than none, or the ring's offset. */
  const drawsRing = ({
    property,
    value,
  }: {
    property: string;
    value: string;
  }) =>
    (property === "outline" && value !== "none") ||
    property === "outline-offset";
  /** The selectors of each rule that draws the ring, one list per rule. */
  const ringRules = () => [
    ...new Set(
      sheet
        .filter(drawsRing)
        .map((declaration) => declaration.blocks.join(" ")),
    ),
  ];

  it("is one rule, for :focus-visible and for the mark, so the two can't drift", () => {
    expect(ringRules().map((rule) => rule.split(", "))).toEqual([
      [":focus-visible", "[data-focus-ring]:focus"],
    ]);
  });

  // jsdom matches `:focus-visible` on any element with focus, so only the mark's half of the rule is checked here.
  it("covers the element the page marks while it has focus, and no other", () => {
    const mark = ringRules()
      .flatMap((rule) => rule.split(", "))
      .filter((selector) => selector !== ":focus-visible");
    expect(mark).toHaveLength(1);
    const covered = (element: Element) => element.matches(mark.join(", "));
    render(
      <>
        <button type="button">one</button>
        <button type="button">two</button>
      </>,
    );
    const [one, two] = screen.getAllByRole("button");
    if (!one || !two) throw new Error("the buttons aren't drawn");
    focusWithRing(one);
    expect([covered(one), covered(two)]).toEqual([true, false]);
    two.focus();
    expect([covered(one), covered(two)]).toEqual([false, false]);
    focusWithRing(two);
    fireEvent.pointerDown(document.body);
    expect([covered(one), covered(two)]).toEqual([false, false]);
  });

  // The shell, Settings, an offer and the inline prompt take focus only to keep it in the page. Their `outline: none`
  // weighs as much as the mark's selector, so it must come after the ring's rule to keep them without a ring.
  it("leaves no ring on the parts that take focus only to keep it in the page, marked or not", () => {
    const ring = sheet.findIndex(drawsRing);
    const none = sheet.flatMap(({ property, value, blocks }, at) =>
      property === "outline" && value === "none"
        ? blocks
            .join(" ")
            .split(", ")
            .map((selector) => ({ selector, at }))
        : [],
    );
    expect(none.map(({ selector }) => selector)).toEqual([
      ".dialog:focus",
      ".inline-prompt:focus",
      ".shell:focus",
      ".settings:focus",
    ]);
    for (const { at } of none) expect(at).toBeGreaterThan(ring);
  });
});
