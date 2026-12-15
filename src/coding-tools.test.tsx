// @vitest-environment jsdom
// BD-009: Settings › Coding tools, its five rows, Check again, Get and Sign in, and opening Settings at one tool's row.
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App.tsx";
import { openSettingsAt } from "./coding-tools.ts";
import { declarations } from "./test-support/css.ts";
import { CHOSEN, view } from "./test-support/core.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

const HERE = dirname(fileURLToPath(import.meta.url));

/** One row as the core sends it (src-tauri/src/coding_tools/view.rs, `RowView`). */
interface RowView {
  tool: string;
  state: string;
  version: string | null;
}

const TOOLS = ["claudeCode", "codex", "gemini", "grok", "openCode"] as const;
const NAMES = ["Claude Code", "Codex", "Gemini", "Grok", "OpenCode"];

/** The five rows, each in `states`' state, in order, with the versions given. */
function rows(
  states: readonly string[],
  versions: readonly (string | null)[] = [],
): RowView[] {
  return TOOLS.map((tool, index) => ({
    tool,
    state: states[index] ?? "checking",
    version: versions[index] ?? null,
  }));
}

const NONE = rows(Array(5).fill("notFound"));
const SIGNED_OUT_LINE = "E6 Code doesn't use keys set in a Terminal.";
const CANT_TELL_LINE =
  "E6 Code can't tell if you're signed in. Agents can still use it.";
const CHANGEABLE_LINE =
  "E6 Code won't run it: another account on this Mac can change it.";

/** What the core answers Settings' ask for the rows with: rows, a promise of them, or an error. */
let answer: RowView[] | Promise<RowView[]> | "refuse" | null = NONE;
/** The commands the page sent to the core, with what they carried, apart from those that keep it up to date. */
let sent: { command: string; args: unknown }[] = [];

beforeEach(() => {
  answer = NONE;
  sent = [];
  mockWindows("main");
  mockIPC(
    (command, args) => {
      if (command === "repositories") return view();
      if (command === "shortcuts") return [];
      // The choice of agents is made, so the space shows (BD-010).
      if (command === "agents") return CHOSEN;
      if (command === "coding_tools") {
        sent.push({ command, args });
        if (answer === "refuse") throw new Error("the core gave no rows");
        return answer;
      }
      if (!command.startsWith("plugin:")) sent.push({ command, args });
      return null;
    },
    { shouldMockEvents: true },
  );
});

afterEach(() => {
  vi.useRealTimers();
  cleanup();
  clearMocks();
  clearMarks();
  document.head.replaceChildren();
  Reflect.deleteProperty(Element.prototype, "scrollIntoView");
});

function drawApp() {
  return render(<App theme={testTheme()} />);
}

/** Opens Settings as the menu item and ⌘, do, and lets the core's answer arrive. */
async function openSettings() {
  await act(async () => {
    window.dispatchEvent(new Event("e6-open-settings"));
  });
}

/** The core tells the page of a look's progress. */
async function told(shown: RowView[]) {
  await act(async () => {
    await emit("coding-tools", shown);
  });
}

const section = () => screen.getByRole("region", { name: "Coding tools" });
const toolRows = () => within(section()).getAllByRole("listitem");
const rowOf = (name: string) => {
  const found = toolRows().find(
    (row) => row.querySelector(".tool-name")?.textContent === name,
  );
  if (!found) throw new Error(`No row for ${name}`);
  return found;
};

/** What a row reads, part by part, in the order a screen reader reads it. */
const parts = (row: HTMLElement) =>
  [...row.children]
    .map((part) => part.textContent ?? "")
    .filter((text) => text !== "");

const buttonsIn = (row: HTMLElement) =>
  within(row)
    .queryAllByRole("button")
    .map((button) => button.getAttribute("aria-label") ?? button.textContent);

describe("the five rows (criteria 1 and 24)", () => {
  it("shows five rows in order with none installed, each Not found with Get and the tool's name", async () => {
    drawApp();
    await openSettings();
    expect(toolRows().map((row) => parts(row))).toEqual(
      NAMES.map((name) => [name, "Not found", `Get ${name}`]),
    );
    expect(toolRows().map((row) => buttonsIn(row))).toEqual(
      NAMES.map((name) => [`Get ${name}, opens in your browser`]),
    );
  });

  it("shows each state's chip, version, line and action with some installed", async () => {
    answer = rows(
      ["ready", "signedOut", "cantRunYet", "notFound", "notFound"],
      ["2.1.3", "0.42.0"],
    );
    drawApp();
    await openSettings();
    expect(toolRows().map((row) => parts(row))).toEqual([
      ["Claude Code", "Ready", "2.1.3"],
      ["Codex", "Signed out", "0.42.0", SIGNED_OUT_LINE, "Sign in"],
      ["Gemini", "Found · can't run yet"],
      ["Grok", "Not found", "Get Grok"],
      ["OpenCode", "Not found", "Get OpenCode"],
    ]);
    expect(toolRows().map((row) => buttonsIn(row))).toEqual([
      [],
      ["Sign in to Codex"],
      [],
      ["Get Grok, opens in your browser"],
      ["Get OpenCode, opens in your browser"],
    ]);
  });

  it("shows Found with its reason, and no button, with all installed", async () => {
    answer = rows(
      ["found", "changeable", "cantRunYet", "cantRunYet", "cantRunYet"],
      [null, "0.42.0"],
    );
    drawApp();
    await openSettings();
    expect(toolRows().map((row) => parts(row))).toEqual([
      ["Claude Code", "Found", CANT_TELL_LINE],
      ["Codex", "Found", CHANGEABLE_LINE],
      ["Gemini", "Found · can't run yet"],
      ["Grok", "Found · can't run yet"],
      ["OpenCode", "Found · can't run yet"],
    ]);
    expect(toolRows().flatMap((row) => buttonsIn(row))).toEqual([]);
  });

  it("draws the version after the name, and gives each chip an icon that isn't read", async () => {
    answer = rows(
      ["ready", "signedOut", "cantRunYet", "notFound", "found"],
      ["2.1.3", "0.42.0"],
    );
    drawApp();
    await openSettings();
    const codex = rowOf("Codex");
    const version = codex.querySelector(".tool-version");
    expect(version?.textContent).toBe("0.42.0");
    const name = codex.querySelector(".tool-name");
    expect(name && version && getOrder(version) > getOrder(name)).toBe(true);
    for (const row of toolRows()) {
      const chip = row.querySelector(".tool-chip");
      expect(chip?.querySelector("svg")?.getAttribute("aria-hidden")).toBe(
        "true",
      );
    }
  });
});

/** Where a part of a row is drawn: the style sheet's `order` for its class. */
function getOrder(part: Element) {
  const sheet = declarations(readFileSync(join(HERE, "styles.css"), "utf8"));
  const found = sheet.find(
    (declaration) =>
      declaration.property === "order" &&
      declaration.blocks.length === 1 &&
      [...part.classList].some((name) => declaration.blocks[0] === `.${name}`),
  );
  return Number(found?.value ?? 0);
}

describe("a row with no result yet (criterion 9)", () => {
  it("reads Checking… only after half a second, while the others show their results", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    answer = rows(["checking", "ready", "notFound", "notFound", "notFound"]);
    drawApp();
    await openSettings();
    expect(parts(rowOf("Claude Code"))).toEqual(["Claude Code"]);
    expect(parts(rowOf("Codex"))).toEqual(["Codex", "Ready"]);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(400);
    });
    expect(parts(rowOf("Claude Code"))).toEqual(["Claude Code"]);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(200);
    });
    expect(parts(rowOf("Claude Code"))).toEqual(["Claude Code", "Checking…"]);
    await told(rows(["ready", "ready", "notFound", "notFound", "notFound"]));
    expect(parts(rowOf("Claude Code"))).toEqual(["Claude Code", "Ready"]);
  });

  it("shows five rows before the core answers", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    answer = new Promise(() => {});
    drawApp();
    await openSettings();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(600);
    });
    expect(toolRows().map((row) => parts(row))).toEqual(
      NAMES.map((name) => [name, "Checking…"]),
    );
  });

  it("when the core gives no rows, shows the names without Checking…, and Check again asks for them again", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    answer = "refuse";
    drawApp();
    await openSettings();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(600);
    });
    expect(toolRows().map((row) => parts(row))).toEqual(
      NAMES.map((name) => [name]),
    );
    expect(error).toHaveBeenCalled();
    error.mockRestore();
    answer = NONE;
    await act(async () => {
      fireEvent.click(
        within(section()).getByRole("button", { name: "Check again" }),
      );
    });
    expect(sent.map((each) => each.command)).toEqual([
      "coding_tools",
      "coding_tools",
    ]);
    expect(toolRows().map((row) => parts(row)[1])).toEqual(
      Array(5).fill("Not found"),
    );
  });
});

describe("looks while Settings is open (criteria 10 and 11)", () => {
  it("asks the core for the rows each time Settings opens", async () => {
    drawApp();
    await openSettings();
    fireEvent.click(screen.getByRole("button", { name: "Back" }));
    await openSettings();
    expect(sent.map((each) => each.command)).toEqual([
      "coding_tools",
      "coding_tools",
    ]);
  });

  it("follows each later look while open", async () => {
    drawApp();
    await openSettings();
    await told(
      rows(["ready", "signedOut", "notFound", "notFound", "notFound"]),
    );
    expect(parts(rowOf("Codex"))[1]).toBe("Signed out");
    await told(rows(["ready", "ready", "notFound", "notFound", "notFound"]));
    expect(parts(rowOf("Codex"))[1]).toBe("Ready");
  });

  it("keeps a look's rows that arrive before the answer to its ask", async () => {
    let give: (shown: RowView[]) => void = () => {};
    answer = new Promise((resolve) => {
      give = resolve;
    });
    drawApp();
    await openSettings();
    await told(rows(["ready", "ready", "notFound", "notFound", "notFound"]));
    await act(async () => {
      give(NONE);
    });
    expect(parts(rowOf("Codex"))[1]).toBe("Ready");
  });

  it("sends Check again, and a row that had a result reads Checking… at once while the look runs", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    answer = rows(["ready", "ready", "notFound", "notFound", "notFound"]);
    drawApp();
    await openSettings();
    fireEvent.click(
      within(section()).getByRole("button", { name: "Check again" }),
    );
    expect(sent.map((each) => each.command)).toEqual([
      "coding_tools",
      "check_tools_again",
    ]);
    await told(rows(["checking", "ready", "checking", "checking", "checking"]));
    expect(toolRows().map((row) => parts(row)[1])).toEqual([
      "Checking…",
      "Ready",
      "Checking…",
      "Checking…",
      "Checking…",
    ]);
  });
});

describe("Get and Sign in (criteria 12 and 13)", () => {
  it("Get asks the core to open that tool's page, and sends nothing else", async () => {
    answer = rows(["ready", "notFound", "notFound", "notFound", "notFound"]);
    drawApp();
    await openSettings();
    fireEvent.click(
      screen.getByRole("button", { name: "Get Codex, opens in your browser" }),
    );
    fireEvent.click(
      screen.getByRole("button", { name: "Get Gemini, opens in your browser" }),
    );
    expect(sent.slice(1)).toEqual([
      { command: "get_tool", args: { tool: "codex" } },
      { command: "get_tool", args: { tool: "gemini" } },
    ]);
  });

  it("Sign in asks the core to start that tool's own sign-in, and sends nothing else", async () => {
    answer = rows([
      "signedOut",
      "signedOut",
      "notFound",
      "notFound",
      "notFound",
    ]);
    drawApp();
    await openSettings();
    fireEvent.click(screen.getByRole("button", { name: "Sign in to Codex" }));
    fireEvent.click(
      screen.getByRole("button", { name: "Sign in to Claude Code" }),
    );
    expect(sent.slice(1)).toEqual([
      { command: "sign_in_tool", args: { tool: "codex" } },
      { command: "sign_in_tool", args: { tool: "claudeCode" } },
    ]);
  });
});

describe("opening Settings at one tool's row (criterion 14)", () => {
  let scrolled: string[] = [];
  beforeEach(() => {
    scrolled = [];
    Element.prototype.scrollIntoView = vi.fn(function (this: Element) {
      scrolled.push(
        this.querySelector(".tool-name")?.textContent ??
          this.querySelector("h2")?.textContent ??
          "",
      );
    });
  });

  const entry = (name: string) =>
    within(
      screen.getByRole("navigation", { name: "Settings sections" }),
    ).getByRole("button", { name });

  it("brings the row into view, gives it keyboard focus and marks Coding tools in the list", async () => {
    drawApp();
    await act(async () => {
      openSettingsAt("codex");
    });
    const codex = rowOf("Codex");
    expect(document.activeElement).toBe(codex);
    expect(scrolled).toContain("Codex");
    expect(entry("Coding tools").getAttribute("aria-current")).toBe("true");
    expect(entry("Appearance").getAttribute("aria-current")).toBeNull();
  });

  it("moves to another tool's row while Settings is open", async () => {
    drawApp();
    await openSettings();
    await act(async () => {
      openSettingsAt("grok");
    });
    expect(document.activeElement).toBe(rowOf("Grok"));
    expect(scrolled).toContain("Grok");
  });

  it("opens at the top for a tool it doesn't know", async () => {
    drawApp();
    await act(async () => {
      window.dispatchEvent(
        new CustomEvent("e6-open-settings", { detail: { tool: "nano" } }),
      );
    });
    const settingsView = screen.getByRole("region", { name: "Settings" });
    expect(document.activeElement).toBe(settingsView);
    expect(entry("Appearance").getAttribute("aria-current")).toBe("true");
  });
});

describe("the section in Settings (criteria 15 and 16)", () => {
  // BD-010 puts Agents between Appearance and Coding tools (src/settings-agents.test.tsx).
  it("sits between Agents and Keyboard shortcuts, and choosing it brings it into view and marks it", async () => {
    const scrolled: string[] = [];
    Element.prototype.scrollIntoView = vi.fn(function (this: Element) {
      scrolled.push(this.querySelector("h2")?.textContent ?? "");
    });
    drawApp();
    await openSettings();
    const list = screen.getByRole("navigation", { name: "Settings sections" });
    const names = within(list)
      .getAllByRole("button")
      .map((entry) => entry.textContent);
    expect(names.slice(names.indexOf("Coding tools") - 1)).toEqual([
      "Agents",
      "Coding tools",
      "Keyboard shortcuts",
    ]);
    fireEvent.click(within(list).getByRole("button", { name: "Coding tools" }));
    expect(scrolled).toEqual(["Coding tools"]);
    expect(
      within(list)
        .getByRole("button", { name: "Coding tools" })
        .getAttribute("aria-current"),
    ).toBe("true");
  });

  it("has buttons the keyboard reaches, with the spoken names of design §4", async () => {
    answer = rows([
      "signedOut",
      "notFound",
      "cantRunYet",
      "notFound",
      "notFound",
    ]);
    drawApp();
    await openSettings();
    const buttons = within(section()).getAllByRole("button");
    expect(
      buttons.map(
        (button) => button.getAttribute("aria-label") ?? button.textContent,
      ),
    ).toEqual([
      "Sign in to Claude Code",
      "Get Codex, opens in your browser",
      "Get Grok, opens in your browser",
      "Get OpenCode, opens in your browser",
      "Check again",
    ]);
    for (const button of buttons) {
      expect(button.tagName).toBe("BUTTON");
      expect(button.getAttribute("type")).toBe("button");
      expect(button.getAttribute("tabindex")).toBeNull();
    }
    const get = screen.getByRole("button", {
      name: "Get Codex, opens in your browser",
    });
    expect(get.querySelector("svg")?.getAttribute("aria-hidden")).toBe("true");
  });

  it("draws its buttons as targets of at least 24 px, and lets rows and the narrow section list wrap", () => {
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
    expect(rule(".tool-button")).toMatchObject({
      "min-width": "24px",
      "min-height": "24px",
    });
    expect(rule(".tool-row")).toMatchObject({ "flex-wrap": "wrap" });
    expect(rule('.shell[data-dock="narrow"] .section-list')).toMatchObject({
      "flex-wrap": "wrap",
    });
  });
});
