// @vitest-environment jsdom
// BD-005: Settings, the theme tiles, the dock foot's two chips, and the list of keyboard shortcuts.
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App.tsx";
import { declarations } from "./test-support/css.ts";
import { clearMarks, coreMarks, testTheme } from "./test-support/theme.ts";

interface Shortcut {
  name: string;
  group: string;
  keys: string[];
}

/** The place items' one row, as design screen 7 names it. */
const PLACES_ROW =
  "Go to a place: Overview, Pull requests, Code, Agents at work, Branches";

/**
 * What the core's menu holds in this build (src-tauri/src/menu.rs, `shortcuts`): BD-004's five place items share one
 * row, whose last keycap spans their keys.
 */
const MENU_SHORTCUTS: Shortcut[] = [
  { name: "Open settings", group: "app", keys: ["⌘", ","] },
  { name: "Add a repository folder", group: "app", keys: ["⌘", "O"] },
  { name: PLACES_ROW, group: "repositories", keys: ["⌘", "1–5"] },
  { name: "Previous repository", group: "repositories", keys: ["⌃", "⌘", "↑"] },
  { name: "Next repository", group: "repositories", keys: ["⌃", "⌘", "↓"] },
];

let menuShortcuts: Shortcut[] = MENU_SHORTCUTS;
/** The commands the page sent to the core, with what they carried. */
const sent: { command: string; payload: unknown }[] = [];

beforeEach(() => {
  menuShortcuts = MENU_SHORTCUTS;
  mockWindows("main");
  mockIPC((command, payload) => {
    sent.push({ command, payload });
    if (command === "shortcuts") return menuShortcuts;
    return undefined;
  });
  setWidth(1440);
});

afterEach(() => {
  cleanup();
  clearMocks();
  clearMarks();
  sent.length = 0;
  document.head.replaceChildren();
});

function setWidth(width: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: width,
  });
  window.dispatchEvent(new Event("resize"));
}

function drawApp(choice = "system", macos = "dark") {
  const theme = testTheme(choice, macos);
  return render(<App theme={theme} />);
}

const settingsChip = () => screen.getByRole("button", { name: "Settings" });
const themeChip = () => screen.getByRole("button", { name: /^Theme: / });
const settings = () => screen.queryByRole("region", { name: "Settings" });
const content = () => screen.getByRole("main");

/** The menu item and ⌘, both tell the page with this event (src-tauri/src/menu.rs, OPEN_SETTINGS_SCRIPT). */
function openFromMenu() {
  act(() => {
    window.dispatchEvent(new Event("e6-open-settings"));
  });
}

/** Presses a key where focus is, as the web view does. */
function press(key: string, held: Partial<Record<string, boolean>> = {}) {
  const target = document.activeElement ?? document.body;
  return fireEvent.keyDown(target, { key, ...held });
}

/**
 * A click on a part that can't take focus. WebKit moves focus to the nearest element that can take it, or to the body
 * when there is none; jsdom doesn't, so the test does that part.
 */
function clickBlank(element: Element) {
  fireEvent.mouseDown(element);
  const focusable = element.closest<HTMLElement>("[tabindex]");
  if (focusable) focusable.focus();
  else if (document.activeElement instanceof HTMLElement)
    document.activeElement.blur();
  fireEvent.mouseUp(element);
  fireEvent.click(element);
}

/**
 * A pointer press as WebKit does it on macOS: a press on a button doesn't focus the button. Unless the press's
 * mouse-down is cancelled, focus moves to the nearest other element that can take it (the shell), or to the body.
 */
function pressInWebKit(element: Element) {
  fireEvent.pointerDown(element);
  if (fireEvent.mouseDown(element)) {
    const focusable = element.closest<HTMLElement>("[tabindex]:not(button)");
    act(() => {
      if (focusable) focusable.focus();
      else if (document.activeElement instanceof HTMLElement)
        document.activeElement.blur();
    });
  }
  fireEvent.pointerUp(element);
  fireEvent.mouseUp(element);
  fireEvent.click(element);
}

const MODIFIERS = [
  ["⌘", { metaKey: true }],
  ["⌃", { ctrlKey: true }],
  ["⌥", { altKey: true }],
] as const;

describe("opening and closing Settings (criterion 1)", () => {
  it("opens from the menu item and ⌘, in the content column, keeps the dock, and marks the settings chip", () => {
    drawApp();
    expect(settings()).toBeNull();
    expect(settingsChip().getAttribute("aria-current")).toBeNull();

    openFromMenu();
    const view = settings();
    expect(view).not.toBeNull();
    expect(content().contains(view)).toBe(true);
    expect(screen.getByRole("navigation", { name: "Dock" })).toBeDefined();
    expect(view?.contains(document.activeElement)).toBe(true);
    expect(settingsChip().getAttribute("aria-current")).toBe("page");
  });

  it("opens from the settings chip, and Esc closes it, shows what was there before and returns focus to the chip", () => {
    drawApp();
    const chip = settingsChip();
    chip.focus();
    fireEvent.click(chip);
    expect(settings()).not.toBeNull();

    const pressed = press("Escape");
    expect(pressed).toBe(false);
    expect(settings()).toBeNull();
    expect(content().childNodes).toHaveLength(0);
    expect(document.activeElement).toBe(chip);
    expect(settingsChip().getAttribute("aria-current")).toBeNull();
  });

  it("returns focus to the chip it was opened from, even where a click doesn't focus a button", () => {
    drawApp();
    fireEvent.click(settingsChip());
    press("Escape");
    expect(document.activeElement).toBe(settingsChip());
  });

  it("closes with the back button and returns focus to where it was opened from", () => {
    drawApp();
    themeChip().focus();
    openFromMenu();
    fireEvent.click(screen.getByRole("button", { name: "Back" }));
    expect(settings()).toBeNull();
    expect(document.activeElement).toBe(themeChip());
  });

  it("stays open, and remembers where it was opened from, when ⌘, is pressed again", () => {
    drawApp();
    themeChip().focus();
    openFromMenu();
    openFromMenu();
    expect(settings()).not.toBeNull();
    press("Escape");
    expect(document.activeElement).toBe(themeChip());
  });

  it("returns focus to the theme chip when it was opened with ⌘, from the open theme menu", () => {
    drawApp();
    fireEvent.click(themeChip());
    expect(screen.getAllByRole("menuitemradio")).toContain(
      document.activeElement,
    );
    openFromMenu();
    expect(settings()).not.toBeNull();
    press("Escape");
    expect(settings()).toBeNull();
    expect(document.activeElement).toBe(themeChip());
  });

  it("closes with Esc while focus is on a chip in the dock", () => {
    drawApp();
    openFromMenu();
    settingsChip().focus();
    press("Escape");
    expect(settings()).toBeNull();
  });

  it("closes with Esc after a click on a blank part of Settings or of the dock", () => {
    drawApp();
    openFromMenu();
    const view = settings();
    if (!view) throw new Error("Settings didn't open");
    clickBlank(within(view).getByText("E6 Code on this Mac"));
    expect(document.activeElement).not.toBe(document.body);
    press("Escape");
    expect(settings()).toBeNull();

    openFromMenu();
    clickBlank(screen.getByRole("navigation", { name: "Dock" }));
    expect(document.activeElement).not.toBe(document.body);
    press("Escape");
    expect(settings()).toBeNull();
  });

  it("closes only the theme chip's menu when Esc is pressed in it over Settings", () => {
    drawApp();
    openFromMenu();
    fireEvent.click(themeChip());
    expect(screen.getByRole("menu")).toBeDefined();

    press("Escape");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(settings()).not.toBeNull();
    expect(document.activeElement).toBe(themeChip());

    press("Escape");
    expect(settings()).toBeNull();
  });

  it.each(MODIFIERS)(
    "does nothing with Esc while %s is held",
    (_sign, held) => {
      drawApp();
      openFromMenu();
      const pressed = press("Escape", held);
      expect(pressed).toBe(true);
      expect(settings()).not.toBeNull();

      fireEvent.click(themeChip());
      expect(press("Escape", held)).toBe(true);
      expect(screen.getByRole("menu")).toBeDefined();
    },
  );

  it("does nothing with Esc while Settings is closed", () => {
    drawApp();
    settingsChip().focus();
    expect(press("Escape")).toBe(true);
    expect(settings()).toBeNull();
    expect(document.activeElement).toBe(settingsChip());
  });

  it.each(["Enter", "q", "ArrowDown", ","])(
    "does nothing with other keys: %s",
    (key) => {
      drawApp();
      openFromMenu();
      expect(press(key)).toBe(true);
      expect(settings()).not.toBeNull();
    },
  );
});

describe("the back button (criterion 2)", () => {
  it("shows the back arrow and Back with no repository", () => {
    drawApp();
    openFromMenu();
    const back = screen.getByRole("button", { name: "Back" });
    expect(back.textContent).toBe("Back");
    expect(back.querySelector("svg[data-icon='back']")).not.toBeNull();
  });
});

describe("the theme tiles (criteria 3, 4 and 12)", () => {
  const tile = (name: RegExp | string) => screen.getByRole("radio", { name });

  it("selects System with nothing stored, and its line names macOS's appearance and follows it", () => {
    drawApp("system", "dark");
    openFromMenu();
    expect((tile(/^System/) as HTMLInputElement).checked).toBe(true);
    expect(screen.getByText("Follows macOS. Now dark.")).toBeDefined();

    act(() => coreMarks("system", "light"));
    expect(screen.getByText("Follows macOS. Now light.")).toBeDefined();
  });

  it("makes the window light at once when Light is chosen with macOS dark, keeps it when macOS changes, and System follows macOS again", () => {
    drawApp("system", "dark");
    openFromMenu();
    fireEvent.click(tile("Light"));
    const root = document.documentElement;
    expect(root.dataset.appearance).toBe("light");
    expect(sent).toContainEqual({
      command: "choose_theme",
      payload: { choice: "light" },
    });
    expect((tile("Light") as HTMLInputElement).checked).toBe(true);

    act(() => coreMarks("light", "light"));
    act(() => coreMarks("light", "dark"));
    expect(root.dataset.appearance).toBe("light");

    fireEvent.click(tile(/^System/));
    expect(root.dataset.appearance).toBe("dark");
  });

  it("are one group of radio buttons that the keyboard reaches, with the spoken names of design §8", () => {
    drawApp("system", "dark");
    openFromMenu();
    const group = screen.getByRole("group", { name: "Theme" });
    const radios = within(group).getAllByRole("radio");
    expect(radios).toEqual([
      within(group).getByRole("radio", {
        name: "System, follows macOS, now dark",
      }),
      within(group).getByRole("radio", { name: "Light" }),
      within(group).getByRole("radio", { name: "Dark" }),
    ]);
    // Native radio buttons with one name: Tab reaches the group, and the arrow keys move the choice (WebKit's own
    // behaviour, which jsdom doesn't run; the live check covers it).
    expect(
      new Set(radios.map((radio) => (radio as HTMLInputElement).name)).size,
    ).toBe(1);
    for (const radio of radios) {
      expect(radio.tagName).toBe("INPUT");
      expect((radio as HTMLInputElement).type).toBe("radio");
      expect(radio.getAttribute("tabindex")).toBeNull();
    }
    radios[2]?.focus();
    fireEvent.click(radios[2] as HTMLElement);
    expect(document.documentElement.dataset.appearance).toBe("dark");
    expect((radios[2] as HTMLInputElement).checked).toBe(true);
  });
});

describe("the theme tiles' previews", () => {
  const HERE = dirname(fileURLToPath(import.meta.url));
  const VALUES = readFileSync(join(HERE, "theme/values.css"), "utf8");
  const STYLES = declarations(readFileSync(join(HERE, "styles.css"), "utf8"));
  /** The shared set's value of a name in one theme's block. */
  const setValue = (appearance: string, name: string) =>
    declarations(VALUES).find(
      (declaration) =>
        declaration.blocks
          .join(" ")
          .endsWith(`[data-appearance="${appearance}"]`) &&
        declaration.property === name,
    )?.value;
  /** The shared value a part of the preview paints its background with: `var(--e6-bg-base)` gives "--e6-bg-base". */
  const paintedWith = (selector: string) => {
    const background = STYLES.find(
      (declaration) =>
        declaration.blocks.join(" ") === selector &&
        declaration.property === "background",
    )?.value;
    const name = /^var\((--e6-[a-z-]+)\)$/.exec(background ?? "")?.[1];
    if (!name) throw new Error(`${selector} isn't painted from the shared set`);
    return name;
  };

  it("draws each tile in its own theme, and System half light and half dark, with the shared set's values", () => {
    const style = document.createElement("style");
    style.textContent = VALUES;
    document.head.append(style);
    // The window is dark, so a light half shows light values only if the preview carries its own theme.
    drawApp("system", "dark");
    openFromMenu();
    expect(document.documentElement.dataset.appearance).toBe("dark");
    const group = screen.getByRole("group", { name: "Theme" });
    const tiles = [...group.querySelectorAll("label")];
    const expected = [["light", "dark"], ["light"], ["dark"]];
    const parts = [
      ".theme-preview-half",
      ".theme-preview-sidebar",
      ".theme-preview-card",
    ];

    tiles.forEach((tile, index) => {
      const halves = [...tile.querySelectorAll(".theme-preview-half")];
      expect(halves).toHaveLength(expected[index]?.length ?? 0);
      halves.forEach((half, at) => {
        const appearance = expected[index]?.[at] ?? "";
        for (const selector of parts) {
          const part = half.matches(selector)
            ? half
            : half.querySelector(selector);
          // System's halves have no card.
          if (!part) continue;
          const name = paintedWith(selector);
          const shown = getComputedStyle(part).getPropertyValue(name);
          expect(shown, `${selector} in ${appearance}`).toBe(
            setValue(appearance, name),
          );
          expect(setValue(appearance, name)).toBeDefined();
        }
      });
    });
    expect(setValue("light", "--e6-bg-base")).not.toBe(
      setValue("dark", "--e6-bg-base"),
    );
  });
});

describe("the theme chip (criteria 4 and 12)", () => {
  const icon = () =>
    themeChip().querySelector("svg")?.getAttribute("data-icon");

  it("shows the moon while the window is dark and the sun while it is light, and its name tells the choice", () => {
    drawApp("system", "dark");
    expect(icon()).toBe("moon");
    expect(themeChip().getAttribute("aria-label")).toBe("Theme: System");
    act(() => coreMarks("system", "light"));
    expect(icon()).toBe("sun");
    act(() => coreMarks("dark", "light"));
    expect(icon()).toBe("moon");
    expect(themeChip().getAttribute("aria-label")).toBe("Theme: Dark");
  });

  it("opens a menu with the three choices, the current one marked, and a choice applies it", () => {
    drawApp("system", "dark");
    fireEvent.click(themeChip());
    const menu = screen.getByRole("menu", { name: "Theme" });
    const items = within(menu).getAllByRole("menuitemradio");
    expect(items.map((item) => item.textContent)).toEqual([
      "System",
      "Light",
      "Dark",
    ]);
    expect(items.map((item) => item.getAttribute("aria-checked"))).toEqual([
      "true",
      "false",
      "false",
    ]);
    expect(document.activeElement).toBe(items[0]);

    fireEvent.click(within(menu).getByRole("menuitemradio", { name: "Light" }));
    expect(screen.queryByRole("menu")).toBeNull();
    expect(document.documentElement.dataset.appearance).toBe("light");
    expect(icon()).toBe("sun");
    expect(themeChip().getAttribute("aria-label")).toBe("Theme: Light");
    expect(sent).toContainEqual({
      command: "choose_theme",
      payload: { choice: "light" },
    });
  });

  it("agrees with the tiles", () => {
    drawApp("system", "dark");
    openFromMenu();
    fireEvent.click(screen.getByRole("radio", { name: "Dark" }));
    fireEvent.click(themeChip());
    expect(
      screen
        .getByRole("menuitemradio", { name: "Dark" })
        .getAttribute("aria-checked"),
    ).toBe("true");
    fireEvent.click(screen.getByRole("menuitemradio", { name: "Light" }));
    expect(
      (screen.getByRole("radio", { name: "Light" }) as HTMLInputElement)
        .checked,
    ).toBe(true);
  });

  it("closes with Esc, or a click elsewhere, and changes nothing", () => {
    drawApp("light", "dark");
    fireEvent.click(themeChip());
    press("Escape");
    expect(screen.queryByRole("menu")).toBeNull();

    fireEvent.click(themeChip());
    fireEvent.pointerDown(content());
    expect(screen.queryByRole("menu")).toBeNull();

    expect(document.documentElement.dataset.appearance).toBe("light");
    expect(
      sent.filter((message) => message.command === "choose_theme"),
    ).toEqual([]);
  });

  it("closes when focus leaves the chip and its menu, so the next Esc closes Settings, not a hidden menu", () => {
    drawApp("system", "dark");
    openFromMenu();
    fireEvent.click(themeChip());
    const items = screen.getAllByRole("menuitemradio");
    act(() => items[1]?.focus());
    expect(screen.queryByRole("menu")).not.toBeNull();

    // Tab out of the menu: focus moves on to the next control.
    act(() => settingsChip().focus());
    expect(screen.queryByRole("menu")).toBeNull();
    press("Escape");
    expect(settings()).toBeNull();
  });

  it("closes on Esc with focus back on the chip, and leaves Settings open", () => {
    drawApp("system", "dark");
    openFromMenu();
    fireEvent.click(themeChip());
    // Shift-Tab from the menu's choice lands on the chip, inside the chip and its menu.
    act(() => themeChip().focus());
    expect(screen.queryByRole("menu")).not.toBeNull();
    press("Escape");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(settings()).not.toBeNull();
  });

  it("opens and closes on each press of the chip, stays open on a press on its padding, and Esc then closes only the menu, as in WebKit", () => {
    drawApp("system", "dark");
    openFromMenu();
    const menu = () => screen.queryByRole("menu", { name: "Theme" });
    pressInWebKit(themeChip());
    expect(menu()).not.toBeNull();
    pressInWebKit(themeChip());
    expect(menu()).toBeNull();
    pressInWebKit(themeChip());
    expect(menu()).not.toBeNull();

    const padding = menu();
    if (padding) pressInWebKit(padding);
    expect(menu()).not.toBeNull();
    press("Escape");
    expect(menu()).toBeNull();
    expect(settings()).not.toBeNull();
  });

  it("moves between its choices with the arrow keys, and only with no ⌘, ⌃ or ⌥ held", () => {
    drawApp("system", "dark");
    fireEvent.click(themeChip());
    const items = screen.getAllByRole("menuitemradio");
    press("ArrowDown");
    expect(document.activeElement).toBe(items[1]);
    press("ArrowUp");
    expect(document.activeElement).toBe(items[0]);
    for (const [, held] of MODIFIERS) {
      expect(press("ArrowDown", held)).toBe(true);
      expect(document.activeElement).toBe(items[0]);
    }
  });
});

describe("the settings chip (criterion 12)", () => {
  it("has a spoken name and a tooltip, and Tab reaches both chips", () => {
    drawApp();
    for (const chip of [themeChip(), settingsChip()]) {
      expect(chip.tagName).toBe("BUTTON");
      expect(chip.getAttribute("tabindex")).toBeNull();
      expect(chip.getAttribute("title")).not.toBeNull();
      expect(chip.querySelector("svg")?.getAttribute("aria-hidden")).toBe(
        "true",
      );
    }
    expect(settingsChip().getAttribute("title")).toBe("Settings");
  });
});

describe("the page (criterion 11)", () => {
  // BD-009 adds Coding tools between the two, and BD-010 adds Agents before it; each changes this test to match.
  it("holds the four sections and no other, and choosing one brings it into view and marks it", () => {
    const scrolled: string[] = [];
    Element.prototype.scrollIntoView = vi.fn(function (this: Element) {
      scrolled.push(this.querySelector("h2")?.textContent ?? "");
    });
    drawApp();
    openFromMenu();
    const view = settings();
    if (!view) throw new Error("Settings didn't open");
    expect(within(view).getByRole("heading", { level: 1 }).textContent).toBe(
      "Settings",
    );
    expect(
      within(view)
        .getAllByRole("heading", { level: 2 })
        .map((heading) => heading.textContent),
    ).toEqual(["Appearance", "Agents", "Coding tools", "Keyboard shortcuts"]);

    const list = within(view).getByRole("navigation", {
      name: "Settings sections",
    });
    const entries = within(list).getAllByRole("button");
    expect(entries.map((entry) => entry.textContent)).toEqual([
      "Appearance",
      "Agents",
      "Coding tools",
      "Keyboard shortcuts",
    ]);
    expect(entries[0]?.getAttribute("aria-current")).toBe("true");

    fireEvent.click(
      within(list).getByRole("button", { name: "Keyboard shortcuts" }),
    );
    expect(scrolled).toEqual(["Keyboard shortcuts"]);
    expect(
      within(list)
        .getByRole("button", { name: "Keyboard shortcuts" })
        .getAttribute("aria-current"),
    ).toBe("true");
    expect(
      within(list)
        .getByRole("button", { name: "Appearance" })
        .getAttribute("aria-current"),
    ).toBeNull();
    Reflect.deleteProperty(Element.prototype, "scrollIntoView");
  });
});

// A scroll view cuts off what lies outside it, so the page is one only while its cards don't fit: while they fit, the
// cards' glass shadows show whole (criterion 14), as with the dock's list (decision 0004).
describe("the page's room (criterion 14)", () => {
  /** Each resize observer the page made, with what it watches. */
  let observers: { tell: () => void; watched: Element[] }[] = [];
  /** How far the page is scrolled, kept across layouts as a window resize keeps it. */
  let scrolledBy = 0;

  beforeEach(() => {
    observers = [];
    scrolledBy = 0;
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

  /** The part of Settings that holds the two cards. */
  function page() {
    const found = settings()?.querySelector<HTMLElement>(".settings-page");
    if (!found) throw new Error("Settings has no page");
    return found;
  }

  /** The page's 26 px of bottom padding (styles.css, `.settings-page`). */
  const BOTTOM_PADDING = 26;

  /**
   * Lays the page out as WebKit does: `room` px high, with the last card ending `needed` px below the page's top edge
   * when it isn't scrolled. WebKit counts the bottom padding in the page's scroll height only while the page is a scroll
   * view, so that height is larger while the page is marked. Scrolling moves the cards up.
   */
  function layOut(needed: number, room: number) {
    const element = page();
    const marked = () => element.hasAttribute("data-scrolls");
    const furthest = () =>
      marked() ? Math.max(0, needed + BOTTOM_PADDING - room) : 0;
    // Only a scroll view keeps a scroll position, and never past its end.
    const scrolled = () => {
      scrolledBy = Math.min(scrolledBy, furthest());
      return scrolledBy;
    };
    const define = (target: object, property: string, get: () => unknown) => {
      Object.defineProperty(target, property, { configurable: true, get });
    };
    define(element, "clientHeight", () => room);
    define(element, "scrollHeight", () =>
      marked() ? needed + BOTTOM_PADDING : Math.max(needed, room),
    );
    Object.defineProperty(element, "scrollTop", {
      configurable: true,
      get: scrolled,
      set: (value: number) => {
        scrolledBy = Math.max(0, Math.min(value, furthest()));
      },
    });
    element.getBoundingClientRect = () => new DOMRect(0, 0, 400, room);
    const last = element.lastElementChild;
    if (last)
      last.getBoundingClientRect = () =>
        new DOMRect(0, 300 - scrolled(), 400, needed - 300);
  }

  /** Scrolls the page as far down as it goes. */
  function scrollToBottom() {
    page().scrollTop = page().scrollHeight - page().clientHeight;
  }

  /** `element` changes size, and the observers that watch it hear it. */
  function resized(element: Element) {
    for (const observer of observers) {
      if (observer.watched.includes(element)) observer.tell();
    }
  }

  const scrolls = () => page().hasAttribute("data-scrolls");

  it("scrolls the page only while its cards don't fit its room", () => {
    drawApp();
    openFromMenu();
    layOut(900, 600);
    resized(page());
    expect(scrolls()).toBe(true);
    layOut(600, 600);
    resized(page());
    expect(scrolls()).toBe(false);
  });

  // Live at 1000 × 665: shrunk to 600, scrolled to the bottom and grown back, the page stayed a scroll view, scrolled
  // 9 px, though a fresh open at that size isn't one. Whether the cards fit mustn't depend on whether the page scrolls
  // now. The bottom padding doesn't count toward fitting.
  it("gives the same answer at each size after a fresh open and after shrinking, scrolling to the bottom and growing", () => {
    const NEEDED = 630;
    for (const room of [400, 620, 640, 656, 700]) {
      drawApp();
      openFromMenu();
      layOut(NEEDED, room);
      resized(page());
      const fresh = scrolls();
      cleanup();

      drawApp();
      openFromMenu();
      layOut(NEEDED, 300);
      resized(page());
      expect(scrolls()).toBe(true);
      scrollToBottom();
      layOut(NEEDED, room);
      resized(page());
      expect({ room, scrolls: scrolls() }).toEqual({ room, scrolls: fresh });
      cleanup();
    }
  });

  it("doesn't count the bottom padding toward fitting, as a fresh open at the screenshots' sizes measured", () => {
    drawApp();
    openFromMenu();
    layOut(630, 640);
    resized(page());
    expect(scrolls()).toBe(false);
    layOut(641, 640);
    resized(page());
    expect(scrolls()).toBe(true);
  });

  it("checks the room again when a card grows, as when the shortcut list arrives", async () => {
    drawApp();
    openFromMenu();
    const shortcuts = await screen.findByRole("region", {
      name: "Keyboard shortcuts",
    });
    layOut(500, 500);
    resized(page());
    expect(scrolls()).toBe(false);
    layOut(700, 500);
    resized(shortcuts);
    expect(scrolls()).toBe(true);
  });
});

describe("the shortcut list (criterion 9)", () => {
  /** The rows under one group's heading: each row's name and keycaps. */
  async function groups() {
    openFromMenu();
    const section = await screen.findByRole("region", {
      name: "Keyboard shortcuts",
    });
    await within(section).findByText("Close settings");
    return within(section)
      .getAllByRole("list")
      .map((list) => ({
        group: document.getElementById(
          list.getAttribute("aria-labelledby") ?? "",
        )?.textContent,
        rows: within(list)
          .getAllByRole("listitem")
          .map((row) => [
            row.querySelector(".shortcut-name")?.textContent,
            [...row.querySelectorAll("kbd")].map((cap) => cap.textContent),
          ]),
      }));
  }

  // BD-004 changes this criterion: the Repositories group holds three rows, the five place shortcuts sharing one.
  it("holds the menu's shortcuts once, with their keys, plus the Esc row, and the Repositories group in three rows", async () => {
    drawApp();
    expect(await groups()).toEqual([
      {
        group: "App",
        rows: [
          ["Open settings", ["⌘", ","]],
          ["Add a repository folder", ["⌘", "O"]],
          ["Close settings", ["Esc"]],
        ],
      },
      {
        group: "Repositories",
        rows: [
          [PLACES_ROW, ["⌘", "1–5"]],
          ["Previous repository", ["⌃", "⌘", "↑"]],
          ["Next repository", ["⌃", "⌘", "↓"]],
        ],
      },
    ]);
    expect(
      sent.filter((message) => message.command === "shortcuts"),
    ).toHaveLength(1);
  });

  it("shows a shortcut added to the menu, in its group", async () => {
    menuShortcuts = [
      ...MENU_SHORTCUTS,
      { name: "A row added in a test", group: "app", keys: ["⇧", "⌘", "K"] },
    ];
    drawApp();
    expect((await groups())[0]).toEqual({
      group: "App",
      rows: [
        ["Open settings", ["⌘", ","]],
        ["Add a repository folder", ["⌘", "O"]],
        ["A row added in a test", ["⇧", "⌘", "K"]],
        ["Close settings", ["Esc"]],
      ],
    });
  });

  it("says that shortcuts with a menu item are also in the menu bar", async () => {
    drawApp();
    openFromMenu();
    const section = await screen.findByRole("region", {
      name: "Keyboard shortcuts",
    });
    expect(
      within(section).getByText(
        "Shortcuts with a menu item are also in the menu bar",
      ),
    ).toBeDefined();
  });
});

describe("the dock's foot in a narrow window (criterion 13)", () => {
  it("shows the Loop with both chips stacked under it, each with a tooltip", () => {
    setWidth(1119);
    drawApp();
    const foot = screen
      .getByRole("navigation", { name: "Dock" })
      .querySelector(".dock-foot");
    if (!foot) throw new Error("the dock has no foot");
    const loop = within(foot as HTMLElement).getByRole("img", {
      name: "E6 Code",
    });
    expect(loop.getAttribute("title")).toBe("E6 Code");
    const chips = within(foot as HTMLElement).getAllByRole("button");
    expect(chips).toEqual([themeChip(), settingsChip()]);
    for (const chip of chips) {
      expect(chip.getAttribute("title")).not.toBeNull();
      expect(
        loop.compareDocumentPosition(chip) & Node.DOCUMENT_POSITION_FOLLOWING,
      ).not.toBe(0);
    }
  });
});

describe("the styles of this slice", () => {
  const HERE = dirname(fileURLToPath(import.meta.url));
  const sheet = declarations(readFileSync(join(HERE, "styles.css"), "utf8"));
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

  it("draws the chips as 24 px targets", () => {
    expect(rule(".chip")).toMatchObject({ width: "24px", height: "24px" });
  });

  it("stacks the chips under the Loop in a narrow window", () => {
    expect(rule('.shell[data-dock="narrow"] .dock-foot')).toMatchObject({
      "flex-direction": "column",
    });
    expect(rule('.shell[data-dock="narrow"] .dock-chips')).toMatchObject({
      "flex-direction": "column",
    });
  });

  // While its cards fit, the page cuts nothing off, so their glass shadows show whole (criterion 14). See "the page's
  // room" for when it scrolls. While it scrolls, it cuts them at the edge of 4 px of room, as the dock's list does: the
  // room is taken back by a margin, so the cards stay where they were, and it is narrower than the gap to the section
  // list, so the page never covers the list.
  it("lets the page scroll only while it is marked as scrolling, with 4 px of room that keeps off the section list", () => {
    const page = rule(".settings-page");
    expect(page).toMatchObject({
      "min-height": "0",
      margin: "-4px -4px 0",
      padding: "4px 4px 26px",
    });
    expect(page).not.toHaveProperty("overflow");
    expect(page).not.toHaveProperty("overflow-y");
    expect(page).not.toHaveProperty("padding-bottom");
    expect(rule(".settings-page[data-scrolls]")).toEqual({
      "overflow-y": "auto",
    });
    const px = (value: string | undefined) => Number.parseFloat(value ?? "");
    expect(px(rule(".settings-body").gap)).toBeGreaterThan(4);
  });

  it("draws the theme menu solid, never glass", () => {
    const menu = rule(".theme-menu");
    expect(menu).toMatchObject({ background: "var(--e6-bg-raised)" });
    expect(Object.keys(menu)).not.toContain("backdrop-filter");
  });
});

// BD-005, "Shared pieces": BD-003 merged first, so this slice draws with its glass card and its icon imports instead of
// a second set.
describe("the pieces shared with BD-003", () => {
  const HERE = dirname(fileURLToPath(import.meta.url));

  it("draws Settings' cards and section list as the shared glass card", () => {
    drawApp();
    openFromMenu();
    const panels = document.querySelectorAll(".settings-card, .section-list");
    expect(panels.length).toBeGreaterThan(1);
    for (const panel of panels) expect(panel.classList).toContain("glass-card");
    const sheet = declarations(readFileSync(join(HERE, "styles.css"), "utf8"));
    const ownGlass = sheet.filter(
      (declaration) =>
        declaration.property === "backdrop-filter" &&
        declaration.blocks.some((block) =>
          /settings-card|section-list/.test(block),
        ),
    );
    expect(ownGlass).toEqual([]);
  });

  it("imports each icon from Phosphor's one entry per icon, as the dock does", () => {
    const files = [
      "App.tsx",
      "dock-list.tsx",
      "first-run.tsx",
      "dock/ThemeChip.tsx",
      "settings/Settings.tsx",
      "settings/CodingTools.tsx",
    ];
    const imports = files.flatMap((file) =>
      [
        ...readFileSync(join(HERE, file), "utf8").matchAll(
          /from "(@phosphor-icons\/react[^"]*)"/g,
        ),
      ].map((match) => `${file}: ${match[1]}`),
    );
    expect(imports.length).toBeGreaterThan(5);
    expect(
      imports.filter(
        (line) => !/: @phosphor-icons\/react\/[A-Z]\w*$/.test(line),
      ),
    ).toEqual([]);
  });
});
