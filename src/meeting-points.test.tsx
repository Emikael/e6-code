// @vitest-environment jsdom
// BD-005's meeting points with BD-003: Settings and the repositories, first run and adding one.
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { StrictMode } from "react";
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  onTestFinished,
  vi,
} from "vitest";

import { App, FULL_DOCK_FROM } from "./App.tsx";
import {
  clearMocks,
  fakeCore,
  listed,
  settle,
  type View,
  view,
} from "./test-support/core.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

afterEach(() => {
  cleanup();
  clearMocks();
  document.head.replaceChildren();
  clearMarks();
});

/** Renders the app as src/main.tsx mounts it, in StrictMode. */
function renderApp() {
  render(
    <StrictMode>
      <App theme={testTheme()} />
    </StrictMode>,
  );
}

/** Starts the app on what the core shows first, and waits until the page shows it. */
async function start(first: View) {
  const core = fakeCore(first);
  renderApp();
  await settle();
  return core;
}

function openSettings() {
  fireEvent.click(screen.getByRole("button", { name: "Settings" }));
}

/** The menu item and ⌘, both tell the page with this event (src-tauri/src/menu.rs, OPEN_SETTINGS_SCRIPT). */
function openFromMenu() {
  act(() => {
    window.dispatchEvent(new Event("e6-open-settings"));
  });
}

const settingsShows = () =>
  screen.queryByRole("heading", { level: 1, name: "Settings" }) !== null;

const firstRunShows = () =>
  screen.queryByRole("heading", {
    level: 1,
    name: "Bring your first repository",
  }) !== null;

// jsdom's window is 1024 px wide, under FULL_DOCK_FROM, so the dock is narrow and names each item by its label.
const dock = () => screen.getByRole("navigation", { name: "Dock" });

/** Sets the window's width as WebKit reports it, and tells the page it changed. */
function setWidth(width: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  window.dispatchEvent(new Event("resize"));
}
/** The open repository's row in the dock's tree, marked selected at its first level (BD-004). */
function openItem(): HTMLElement {
  const open = within(dock())
    .getAllByRole("treeitem", { selected: true })
    .find((row) => row.getAttribute("aria-level") === "1");
  if (!open) throw new Error("no repository is open in the dock");
  return open;
}

/** The app shell, which takes focus on a click on a blank part of the page. */
function shell(): HTMLElement {
  const found = document.querySelector<HTMLElement>(".shell");
  if (!found) throw new Error("the app shell isn't in the page");
  return found;
}

function backButton(): HTMLElement {
  const back = document.querySelector<HTMLElement>(".back-button");
  if (!back) throw new Error("Settings has no back button");
  return back;
}

const TWO_OPEN = view({
  repositories: [listed("web"), listed("api", "moss")],
  open: 0,
});

describe("Settings opened from first run", () => {
  it("keeps the dock's Add a repository card and goes back to first run", async () => {
    await start(view());
    openSettings();

    expect(settingsShows()).toBe(true);
    expect(firstRunShows()).toBe(false);
    expect(
      within(dock())
        .getByRole("button", { name: "Add a repository" })
        .classList.contains("add-card"),
    ).toBe(true);

    fireEvent.click(backButton());

    expect(settingsShows()).toBe(false);
    expect(firstRunShows()).toBe(true);
  });
});

describe("Settings' back button with a repository open", () => {
  it("carries the open repository's name and returns to it", async () => {
    await start(TWO_OPEN);
    openSettings();

    expect(backButton().textContent).toBe("web");

    fireEvent.click(backButton());

    expect(settingsShows()).toBe(false);
    expect(openItem().getAttribute("aria-label")).toBe("web");
  });
});

describe("Settings' back button with a long repository name", () => {
  const LONG = "a-repository-with-a-name-far-longer-than-the-back-button-holds";

  it("keeps the whole name as the button's spoken name", async () => {
    await start(view({ repositories: [listed(LONG)], open: 0 }));
    openSettings();

    const settings = screen.getByRole("region", { name: "Settings" });
    expect(within(settings).getByRole("button", { name: LONG })).toBe(
      backButton(),
    );
  });
});

describe("opening or adding a repository while Settings is open", () => {
  it("closes Settings when a dock item is clicked, the open one included", async () => {
    const core = await start(TWO_OPEN);
    openSettings();
    fireEvent.click(within(dock()).getByRole("treeitem", { name: /api/ }));

    expect(core.sent).toContainEqual({
      command: "open_repository",
      args: { index: 1 },
    });
    expect(settingsShows()).toBe(false);

    openSettings();
    fireEvent.click(within(dock()).getByRole("treeitem", { name: /web/ }));

    expect(settingsShows()).toBe(false);
  });

  it("closes Settings when Return opens a dock item", async () => {
    await start(TWO_OPEN);
    openSettings();
    fireEvent.keyDown(within(dock()).getByRole("treeitem", { name: /web/ }), {
      key: "Enter",
    });

    expect(settingsShows()).toBe(false);
  });

  it("closes Settings when the core shows another repository open", async () => {
    const core = await start(TWO_OPEN);
    openSettings();
    await core.show({ ...TWO_OPEN, revision: 2, open: 1 });

    expect(settingsShows()).toBe(false);
    expect(openItem().getAttribute("aria-label")).toBe("api");
  });

  it("closes Settings when a folder chosen from ⌘O or Add a repository is being added", async () => {
    const core = await start(TWO_OPEN);
    openSettings();
    fireEvent.click(
      within(dock()).getByRole("button", { name: "Add a repository" }),
    );
    expect(core.commands()).toContain("add_repository");

    await core.show({ ...TWO_OPEN, revision: 2, choosing: true });
    expect(settingsShows()).toBe(true);

    await core.show({
      ...TWO_OPEN,
      revision: 3,
      busy: { name: "notes", step: "adding" },
    });
    expect(settingsShows()).toBe(false);

    await core.show({
      revision: 4,
      repositories: [...TWO_OPEN.repositories, listed("notes")],
      open: 2,
      busy: null,
      prompt: null,
      promptSerial: 0,
      choosing: false,
    });
    expect(openItem().getAttribute("aria-label")).toBe("notes");
  });
});

// BD-006's meeting point with BD-005: a removal isn't the user opening a repository, so Settings stays.
describe("removing the open repository while Settings is open", () => {
  it("keeps Settings open, and its back button names the one that opens next, then Back with none left", async () => {
    const web = listed("web");
    const shown = view({ repositories: [web, listed("api", "moss")], open: 1 });
    const core = await start(shown);
    openSettings();
    expect(backButton().textContent).toBe("api");

    await core.show({
      ...shown,
      revision: 2,
      repositories: [web],
      open: 0,
      removed: { serial: 1, name: "api" },
    });
    expect(settingsShows()).toBe(true);
    expect(backButton().textContent).toBe("web");

    await core.show(view({ revision: 3, removed: { serial: 2, name: "web" } }));
    expect(settingsShows()).toBe(true);
    expect(backButton().textContent).toBe("Back");
    expect(firstRunShows()).toBe(false);
  });

  it("still closes Settings when the user opens a repository after a removal", async () => {
    const shown = view({
      repositories: [listed("web"), listed("api", "moss"), listed("cli")],
      open: 2,
    });
    const core = await start(shown);
    openSettings();
    const removed = {
      ...shown,
      revision: 2,
      repositories: shown.repositories.slice(0, 2),
      open: 1,
      removed: { serial: 1, name: "cli" },
    };
    await core.show(removed);
    expect(settingsShows()).toBe(true);

    await core.show({ ...removed, revision: 3, open: 0 });
    expect(settingsShows()).toBe(false);
  });
});

describe("adding the first repository while Settings is open", () => {
  it("keeps Settings while the folder chooser is open and after it is cancelled", async () => {
    const core = await start(view());
    openSettings();
    fireEvent.click(
      within(dock()).getByRole("button", { name: "Add a repository" }),
    );
    expect(core.commands()).toContain("add_repository");

    await core.show(view({ revision: 2, choosing: true }));
    expect(settingsShows()).toBe(true);

    await core.show(view({ revision: 3, choosing: false }));
    expect(settingsShows()).toBe(true);
    expect(firstRunShows()).toBe(false);
  });

  it("closes Settings once a folder is chosen, and first run shows the adding", async () => {
    const core = await start(view());
    openSettings();
    await core.show(view({ revision: 2, choosing: true }));
    await core.show(
      view({ revision: 3, busy: { name: "notes", step: "adding" } }),
    );

    expect(settingsShows()).toBe(false);
    expect(firstRunShows()).toBe(true);
  });

  it("closes Settings once a folder is chosen, and first run shows the offer", async () => {
    const core = await start(view());
    openSettings();
    await core.show(view({ revision: 2, choosing: true }));
    await core.show(
      view({
        revision: 3,
        prompt: { kind: "offerInit", name: "notes" },
        promptSerial: 1,
      }),
    );

    expect(settingsShows()).toBe(false);
    expect(
      screen.getByRole("group", { name: "notes isn't a git repository" }),
    ).toBeTruthy();
  });

  it("closes Settings when the folder chooser doesn't open, and first run shows its message", async () => {
    const core = await start(view());
    openSettings();
    await core.show(view({ revision: 2, choosing: true }));
    await core.show(
      view({
        revision: 3,
        prompt: { kind: "chooserDidntOpen" },
        promptSerial: 1,
      }),
    );

    expect(settingsShows()).toBe(false);
    const shown = screen.getByRole("group", {
      name: "The folder chooser didn't open",
    });
    fireEvent.click(within(shown).getByRole("button", { name: "Try again" }));
    expect(core.commands()).toContain("choose_another_folder");
  });
});

describe("where focus goes as Settings closes", () => {
  /** Opens Settings from the settings chip, with focus on it as after a press. */
  function openFromChip(): HTMLElement {
    const chip = screen.getByRole("button", { name: "Settings" });
    chip.focus();
    fireEvent.click(chip);
    return chip;
  }

  it("returns to where Settings was opened from on Esc, with focus on another dock control", async () => {
    await start(TWO_OPEN);
    const chip = openFromChip();
    const themeChip = screen.getByRole("button", { name: /^Theme: / });
    themeChip.focus();
    fireEvent.keyDown(themeChip, { key: "Escape" });

    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(chip);
  });

  it("goes to the selected tab on Esc when Settings was opened with focus on the shell, as after a click on a blank part", async () => {
    await start(TWO_OPEN);
    shell().focus();
    expect(document.activeElement).toBe(shell());
    openFromMenu();
    const inSettings = document.activeElement as HTMLElement;
    expect(inSettings.closest(".settings")).not.toBeNull();
    fireEvent.keyDown(inSettings, { key: "Escape" });

    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(
      screen.getByRole("tab", { selected: true }),
    );
  });

  it("stays on the dock item the user opened", async () => {
    await start(TWO_OPEN);
    openFromChip();
    const item = within(dock()).getByRole("treeitem", { name: /api/ });
    item.focus();
    fireEvent.click(item);

    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(item);
  });

  it("stays on a dock control outside Settings when the core shows another repository open", async () => {
    const core = await start(TWO_OPEN);
    openFromChip();
    const themeChip = screen.getByRole("button", { name: /^Theme: / });
    themeChip.focus();
    await core.show({ ...TWO_OPEN, revision: 2, open: 1 });

    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(themeChip);
  });

  it("returns to where Settings was opened from when the core shows another repository open", async () => {
    const core = await start(TWO_OPEN);
    const chip = openFromChip();
    expect(document.activeElement?.closest(".settings")).not.toBeNull();
    await core.show({ ...TWO_OPEN, revision: 2, open: 1 });

    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(chip);
  });

  it("returns to where Settings was opened from when the core shows another repository open, with focus on the shell", async () => {
    const core = await start(TWO_OPEN);
    const chip = openFromChip();
    // A click on a blank part of Settings gives focus to the shell.
    shell().focus();
    expect(document.activeElement).toBe(shell());
    await core.show({ ...TWO_OPEN, revision: 2, open: 1 });

    expect(settingsShows()).toBe(false);
    expect(document.activeElement).toBe(chip);
  });
});

// ENG-425: a folder is being added, Settings opens, and the core's offer closes Settings as its dialog shows. Leaving
// the dialog returns focus where Settings' closing sends it (decision 0007), not to the page's body.
describe("where focus goes after a dialog that showed as Settings closed", () => {
  const ADDING = { ...TWO_OPEN, busy: { name: "notes", step: "adding" } };

  // WebKit gives no focus to an element in an inert part of the page, as the dock and the content are while a dialog
  // shows (HTML's inert attribute). jsdom does, so these tests make focus() follow WebKit.
  const focus = HTMLElement.prototype.focus;
  beforeEach(() => {
    vi.spyOn(HTMLElement.prototype, "focus").mockImplementation(function (
      this: HTMLElement,
      options?: FocusOptions,
    ) {
      if (this.closest("[inert]") === null) focus.call(this, options);
    });
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  /** Adds a folder from the dock's Add card, up to the step where it is being added. */
  async function startAdding() {
    const core = await start(TWO_OPEN);
    fireEvent.click(
      within(dock()).getByRole("button", { name: "Add a repository" }),
    );
    await core.show({ ...TWO_OPEN, revision: 2, choosing: true });
    await core.show({ ...ADDING, revision: 3 } as View);
    return core;
  }

  /** The offer arrives and closes Settings; the user leaves it with Esc, and the core shows what it leaves. */
  async function offerThenLeave(
    core: Awaited<ReturnType<typeof start>>,
    after: View = { ...TWO_OPEN, revision: 5 },
  ) {
    expect(document.activeElement?.closest(".settings")).not.toBeNull();
    await core.show({
      ...TWO_OPEN,
      revision: 4,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 1,
    });
    expect(settingsShows()).toBe(false);
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    await settle();
    expect(core.commands()).toContain("leave_offer");
    await core.show(after);
    expect(screen.queryByRole("dialog")).toBeNull();
  }

  const selectedTab = () => screen.getByRole("tab", { selected: true });

  it("returns to the selected tab when Settings was opened from a tab", async () => {
    const core = await startAdding();
    screen.getByRole("tab", { name: "Code" }).focus();
    openFromMenu();
    await offerThenLeave(core);

    expect(document.activeElement).toBe(selectedTab());
  });

  it("returns to the place that shows when Settings was opened from it", async () => {
    const core = await startAdding();
    screen.getByRole("tabpanel").focus();
    openFromMenu();
    await offerThenLeave(core);

    expect(document.activeElement).toBe(screen.getByRole("tabpanel"));
  });

  it("returns to the dock's Tab stop when Settings was opened from the dock's tree", async () => {
    const core = await startAdding();
    within(dock()).getByRole("treeitem", { name: /api/ }).focus();
    openFromMenu();
    await offerThenLeave(core);

    const stop = within(dock())
      .getAllByRole("treeitem")
      .find((row) => row.tabIndex === 0);
    expect(document.activeElement).toBe(stop);
  });

  it("keeps where Settings was opened from while the dialog still shows and the core shows another view", async () => {
    const core = await startAdding();
    within(dock()).getByRole("treeitem", { name: /api/ }).focus();
    openFromMenu();
    expect(document.activeElement?.closest(".settings")).not.toBeNull();
    const offer = { kind: "offerInit", name: "notes" } as const;
    await core.show({
      ...TWO_OPEN,
      revision: 4,
      prompt: offer,
      promptSerial: 1,
    });
    expect(settingsShows()).toBe(false);
    const dialog = screen.getByRole("dialog");

    // ⌘O over the offer: the core shows the chooser while the offer stays, so the page draws again under the dialog.
    await core.show({
      ...TWO_OPEN,
      revision: 5,
      choosing: true,
      prompt: { ...offer },
      promptSerial: 1,
    });
    expect(screen.getByRole("dialog")).toBe(dialog);
    expect(dialog.contains(document.activeElement)).toBe(true);

    // The chooser didn't open: the core puts its message in the offer's place, a new dialog under a new number.
    await core.show({
      ...TWO_OPEN,
      revision: 6,
      prompt: { kind: "chooserDidntOpen" },
      promptSerial: 2,
    });
    const message = screen.getByRole("dialog");
    expect(message.contains(document.activeElement)).toBe(true);

    fireEvent.keyDown(message, { key: "Escape" });
    await core.show({ ...TWO_OPEN, revision: 7 });
    expect(screen.queryByRole("dialog")).toBeNull();

    const stop = within(dock())
      .getAllByRole("treeitem")
      .find((row) => row.tabIndex === 0);
    expect(document.activeElement).toBe(stop);
  });

  it("goes to the selected tab when Settings was opened with focus on the page itself", async () => {
    const core = await startAdding();
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    openFromMenu();
    await offerThenLeave(core);

    expect(document.activeElement).toBe(selectedTab());
  });

  it("goes to the selected tab, not the content's first control, when that tab isn't the first", async () => {
    const core = await startAdding();
    const code = screen.getByRole("tab", { name: "Code" });
    fireEvent.click(code);
    expect(code.getAttribute("aria-selected")).toBe("true");
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    openFromMenu();
    await offerThenLeave(core);

    expect(document.activeElement).toBe(
      screen.getByRole("tab", { name: "Code" }),
    );
  });

  it("goes to the selected tab when Settings was opened with focus on the shell, as after a click on a blank part", async () => {
    const core = await startAdding();
    shell().focus();
    expect(document.activeElement).toBe(shell());
    openFromMenu();
    await offerThenLeave(core);

    expect(document.activeElement).toBe(selectedTab());
  });

  // ENG-428: only a move the menu makes shows the focus ring (decision 0007); the return after a dialog isn't one.
  it.each([
    [
      "a tab",
      () => screen.getByRole("tab", { name: "Code" }).focus(),
      selectedTab,
    ],
    [
      "a place in the dock",
      () =>
        within(dock()).getByRole("treeitem", { name: "Pull requests" }).focus(),
      () =>
        within(dock())
          .getAllByRole("treeitem")
          .find((row) => row.tabIndex === 0),
    ],
    ["the shell", () => shell().focus(), selectedTab],
    [
      "the page's body",
      () => (document.activeElement as HTMLElement | null)?.blur(),
      selectedTab,
    ],
  ] as const)(
    "shows no focus ring where it returns, Settings opened from %s",
    async (_from, focusOpener, returnsTo) => {
      // The dock shows the open repository's places only from FULL_DOCK_FROM wide.
      setWidth(FULL_DOCK_FROM);
      onTestFinished(() => setWidth(1024));
      const core = await startAdding();
      focusOpener();
      openFromMenu();
      await offerThenLeave(core);

      expect(document.activeElement).toBe(returnsTo());
      expect(document.querySelector("[data-focus-ring]")).toBeNull();
    },
  );

  it("returns where Settings was opened from, not to the shell, after a click on a blank part of Settings", async () => {
    const core = await startAdding();
    screen.getByRole("tab", { name: "Code" }).focus();
    openFromMenu();
    shell().focus();
    expect(document.activeElement).toBe(shell());
    await core.show({
      ...TWO_OPEN,
      revision: 4,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 1,
    });
    expect(settingsShows()).toBe(false);
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    await core.show({ ...TWO_OPEN, revision: 5 });
    expect(screen.queryByRole("dialog")).toBeNull();

    expect(document.activeElement).toBe(selectedTab());
  });

  it("returns to the element that had focus when it is still in the page", async () => {
    const core = await startAdding();
    screen.getByRole("tab", { name: "Code" }).focus();
    openFromMenu();
    const themeChip = screen.getByRole("button", { name: /^Theme: / });
    themeChip.focus();
    await core.show({
      ...TWO_OPEN,
      revision: 4,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 1,
    });
    expect(settingsShows()).toBe(false);
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    await core.show({ ...TWO_OPEN, revision: 5 });

    expect(document.activeElement).toBe(themeChip);
  });

  it("forgets where Settings was opened from once that dialog goes, though focus returned to an element in the page", async () => {
    const core = await startAdding();
    within(dock()).getByRole("treeitem", { name: /api/ }).focus();
    openFromMenu();
    const themeChip = screen.getByRole("button", { name: /^Theme: / });
    themeChip.focus();
    await core.show({
      ...TWO_OPEN,
      revision: 4,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 1,
    });
    expect(settingsShows()).toBe(false);
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    await core.show({ ...TWO_OPEN, revision: 5 });
    expect(document.activeElement).toBe(themeChip);

    // A second dialog shows with focus on a dock row, and the view after it no longer has that row.
    within(dock()).getByRole("treeitem", { name: /api/ }).focus();
    await core.show({
      ...TWO_OPEN,
      revision: 6,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 2,
    });
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    await core.show(
      view({ repositories: [listed("web")], open: 0, revision: 7 }),
    );
    expect(screen.queryByRole("dialog")).toBeNull();

    expect(document.activeElement).toBe(selectedTab());
  });

  /** A dialog shows with Settings closed; the user leaves it with Esc. */
  async function plainDialogThenLeave(core: Awaited<ReturnType<typeof start>>) {
    await core.show({
      ...TWO_OPEN,
      revision: 2,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 1,
    });
    expect(document.activeElement?.closest('[role="dialog"]')).not.toBeNull();
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    await core.show({ ...TWO_OPEN, revision: 3 });
    expect(screen.queryByRole("dialog")).toBeNull();
  }

  it("returns to the page's body after a dialog that showed with Settings closed and focus there", async () => {
    const core = await start(TWO_OPEN);
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    await plainDialogThenLeave(core);

    expect(document.activeElement).toBe(document.body);
  });

  it("returns to the shell after a dialog that showed with Settings closed and focus there", async () => {
    const core = await start(TWO_OPEN);
    shell().focus();
    expect(document.activeElement).toBe(shell());
    await plainDialogThenLeave(core);

    expect(document.activeElement).toBe(shell());
  });

  it("lands on first run's Choose folder… when no repository is left", async () => {
    const core = await startAdding();
    screen.getByRole("tab", { name: "Code" }).focus();
    openFromMenu();
    await offerThenLeave(core, view({ revision: 5 }));

    expect(firstRunShows()).toBe(true);
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "Choose folder…" }),
    );
  });
});

describe("Settings and a dialog", () => {
  it("doesn't open from the menu or ⌘, while a dialog shows, and the dialog stays", async () => {
    await start({
      ...TWO_OPEN,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 1,
    });
    openFromMenu();

    expect(settingsShows()).toBe(false);
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("closes when the first view brings a dialog, after the menu opened it before the core answered", async () => {
    let answer: (first: View) => void = () => {};
    fakeCore(
      new Promise<View>((settled) => {
        answer = settled;
      }),
    );
    renderApp();
    openFromMenu();
    expect(settingsShows()).toBe(true);

    answer({
      ...TWO_OPEN,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 1,
    });
    await settle();

    expect(settingsShows()).toBe(false);
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("closes when a prompt arrives as a dialog, and the dialog shows", async () => {
    const core = await start(TWO_OPEN);
    openSettings();
    await core.show({
      ...TWO_OPEN,
      revision: 2,
      prompt: { kind: "offerInit", name: "notes" },
      promptSerial: 1,
    });

    expect(settingsShows()).toBe(false);
    expect(screen.getByRole("dialog")).toBeTruthy();
  });
});
