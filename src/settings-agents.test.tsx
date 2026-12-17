// @vitest-environment jsdom
// BD-010 in Settings: the Agents section, its rows, Rename, the tool menu, Remove…, Add an agent, and opening Settings
// at Agents. The core is a stand-in (test-support/core.ts); the core's own tests cover what each change saves, the
// removal question and the alert of a failed save (src-tauri/src/agents).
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
import { OPEN_SETTINGS_EVENT } from "./coding-tools.ts";
import { declarations } from "./test-support/css.ts";
import {
  ALONE,
  type AgentSent,
  type AgentsSent,
  agentsView,
  CHOSEN,
  clearMocks,
  fakeCore,
  listed,
  look,
  settle,
  TEAM,
  tools,
  view,
} from "./test-support/core.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

const HERE = dirname(fileURLToPath(import.meta.url));

/** The commands Settings › Agents sends, and the commands that only keep the page up to date. */
const CHANGES = new Set([
  "rename_agent",
  "set_agent_tool",
  "add_agent",
  "remove_agent",
]);

/** The answers of the stand-in core, changed by each test before it acts. */
let answers: Record<string, unknown> = {};
let scrolled: string[] = [];

beforeEach(() => {
  answers = {
    rename_agent: "saved",
    set_agent_tool: "saved",
    add_agent: "saved",
    remove_agent: "removed",
  };
  scrolled = [];
  Element.prototype.scrollIntoView = vi.fn(function (this: Element) {
    scrolled.push(this.querySelector("h2")?.textContent ?? "");
  });
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: 1440,
  });
});

afterEach(() => {
  cleanup();
  clearMocks();
  clearMarks();
  Reflect.deleteProperty(Element.prototype, "scrollIntoView");
});

/** Builder alone, after **Start with Builder**: **Add an agent** starts on Reviewer with look 2. */
const ONE_AGENT = agentsView({
  chosen: true,
  agents: ALONE,
  next: {
    name: "Reviewer",
    role: "Reviews pull requests",
    tool: "claudeCode",
    look: look(2),
  },
});

/** The page with one open repository and the agents of `agents`; Settings isn't open yet. */
async function drawApp(agents: AgentsSent = CHOSEN) {
  const core = fakeCore(
    view({ repositories: [listed("factory-app")], open: 0 }),
    {
      agents,
      answers,
    },
  );
  render(<App theme={testTheme()} />);
  await settle();
  return core;
}

/** Asks the page to open Settings, as the menu item and ⌘, do, with `detail` naming where. */
async function askToOpen(detail?: unknown) {
  await act(async () => {
    window.dispatchEvent(new CustomEvent(OPEN_SETTINGS_EVENT, { detail }));
  });
  await settle();
}

/** The page with Settings open and the agents of `agents`. */
async function openAgents(agents: AgentsSent = CHOSEN) {
  const core = await drawApp(agents);
  await askToOpen();
  return core;
}

/** The commands of Settings › Agents that the page sent, with what they carried. */
const changes = (core: Awaited<ReturnType<typeof drawApp>>) =>
  core.sent.filter(({ command }) => CHANGES.has(command));

const settings = () => screen.queryByRole("region", { name: "Settings" });
const section = () => screen.getByRole("region", { name: "Agents" });
const entry = (name: string) =>
  within(
    screen.getByRole("navigation", { name: "Settings sections" }),
  ).getByRole("button", { name });
const rows = () =>
  within(section())
    .queryAllByRole("listitem")
    .filter((row) => row.hasAttribute("data-agent"));
const rowOf = (name: string) => {
  const found = rows().find(
    (row) => row.querySelector(".agent-name")?.textContent === name,
  );
  if (!found) throw new Error(`No row for ${name}`);
  return found;
};
const button = (name: string) =>
  within(section()).getByRole("button", { name });
const menuOf = (name: string) =>
  within(section()).getByRole<HTMLSelectElement>("combobox", {
    name: `Coding tool for ${name}`,
  });
const field = (name: string) =>
  within(section()).getByRole<HTMLInputElement>("textbox", { name });
const addAnAgent = () => button("Add an agent");
const newRow = () => section().querySelector<HTMLElement>(".agent-row-new");

/** The words of the menu's current choice. */
const current = (menu: HTMLSelectElement) =>
  menu.selectedOptions[0]?.textContent ?? "";
const choices = (menu: HTMLSelectElement) =>
  [...menu.options].map((option) => option.textContent);

/** What a row reads: the name, the role and the tool, in the words of 5b's chips. */
const reads = (row: HTMLElement) => {
  const menu = row.querySelector("select");
  return [
    row.querySelector(".agent-name")?.textContent,
    row.querySelector(".agent-role")?.textContent,
    menu ? current(menu) : null,
  ];
};

async function click(element: Element) {
  await act(async () => {
    fireEvent.click(element);
  });
  await settle();
}

/** Presses a key where focus is, as the web view does. */
async function press(key: string, held: Partial<Record<Held, true>> = {}) {
  await act(async () => {
    fireEvent.keyDown(document.activeElement ?? document.body, {
      key,
      ...held,
    });
  });
  await settle();
}

type Held = "metaKey" | "ctrlKey" | "altKey";

async function type(input: HTMLInputElement, text: string) {
  await act(async () => {
    fireEvent.change(input, { target: { value: text } });
  });
}

/** A promise the test settles later, for an answer that comes after the change it answers. */
function later<T>() {
  let settleWith: (value: T) => void = () => {};
  const promise = new Promise<T>((done) => {
    settleWith = done;
  });
  return { promise, settleWith };
}

/** The team with `name` renamed `to`. */
const renamed = (name: string, to: string): AgentSent[] =>
  TEAM.map((agent) => (agent.name === name ? { ...agent, name: to } : agent));

const without = (name: string): AgentsSent => ({
  ...CHOSEN,
  serial: 2,
  agents: TEAM.filter((agent) => agent.name !== name),
});

describe("the section and its rows (criterion 11)", () => {
  it("shows one row per agent in creation order, each with its face at rest, name, role and tool", async () => {
    await openAgents();
    expect(rows().map(reads)).toEqual([
      ["Builder", "Builds features", "Codex"],
      ["Reviewer", "Reviews pull requests", "Claude Code"],
      ["Fixer", "Fixes bugs", "Codex"],
      ["Ops", "Dependencies and CI", "Claude Code"],
      ["Scout", "Explores and plans", "Claude Code"],
    ]);
    const faces = rows().map((row) => {
      const face = row.querySelector("svg");
      const name = row.querySelector<HTMLElement>(".agent-name");
      return {
        size: face?.getAttribute("width"),
        hidden: face?.getAttribute("aria-hidden"),
        head: face?.querySelector("g[fill]")?.getAttribute("fill"),
        dark: name?.style.getPropertyValue("--who-name-dark"),
      };
    });
    // Design §4 draws the face at 26 px; looks 1 and 2 have the heads and dark name colours of 5b's tests.
    expect(faces[0]).toEqual({
      size: "26",
      hidden: "true",
      head: "#4697e4",
      dark: "#59aaf8",
    });
    expect(faces[1]).toMatchObject({ size: "26", head: "#d084d5" });
    expect(addAnAgent()).toBeTruthy();
  });

  it("reads No agents yet with Add an agent when there are none", async () => {
    await openAgents(agentsView({ chosen: true, agents: [] }));
    expect(rows()).toEqual([]);
    expect(within(section()).getByText("No agents yet")).toBeTruthy();
    expect(addAnAgent().getAttribute("aria-disabled")).toBeNull();
  });

  it("follows later answers, in the words of 5b's chips", async () => {
    const core = await openAgents();
    const told = async (codex: string, serial: number) =>
      core.tellAgents({
        ...CHOSEN,
        serial,
        tools: tools({ codex: codex as "ready" }),
      });
    await told("signedOut", 2);
    expect(current(menuOf("Builder"))).toBe("Codex · sign in");
    await told("changeable", 3);
    expect(current(menuOf("Builder"))).toBe("Codex · can't run");
    await told("notFound", 4);
    expect(current(menuOf("Builder"))).toBe("Codex · not found");
    await core.tellAgents({
      ...CHOSEN,
      serial: 5,
      agents: renamed("Fixer", "Mender"),
    });
    expect(rows().map((row) => reads(row)[0])).toEqual([
      "Builder",
      "Reviewer",
      "Mender",
      "Ops",
      "Scout",
    ]);
  });
});

describe("Rename (criterion 12)", () => {
  it("makes the name editable in place, and Return saves it without the spaces at its ends", async () => {
    const core = await openAgents();
    await click(button("Rename Fixer"));
    const input = field("Name for Fixer");
    expect(input.value).toBe("Fixer");
    expect(document.activeElement).toBe(input);
    expect(rowOf("Builder").querySelector("input")).toBeNull();

    await type(input, "  Mender  ");
    await press("Enter");
    expect(changes(core)).toEqual([
      { command: "rename_agent", args: { name: "Fixer", to: "Mender" } },
    ]);
    await core.tellAgents({
      ...CHOSEN,
      serial: 2,
      agents: renamed("Fixer", "Mender"),
    });
    expect(section().querySelector("input")).toBeNull();
    expect(reads(rowOf("Mender"))).toEqual(["Mender", "Fixes bugs", "Codex"]);
    expect(document.activeElement).toBe(button("Rename Mender"));
  });

  it("saves with Save too", async () => {
    const core = await openAgents();
    await click(button("Rename Ops"));
    await type(field("Name for Ops"), "Pipes");
    await click(button("Save"));
    expect(changes(core)).toEqual([
      { command: "rename_agent", args: { name: "Ops", to: "Pipes" } },
    ]);
  });

  it("cancels with Esc, which leaves Settings open; the next Esc closes it", async () => {
    const core = await openAgents();
    await click(button("Rename Fixer"));
    await type(field("Name for Fixer"), "Mender");
    await press("Escape");
    expect(settings()).not.toBeNull();
    expect(section().querySelector("input")).toBeNull();
    expect(reads(rowOf("Fixer"))[0]).toBe("Fixer");
    expect(document.activeElement).toBe(button("Rename Fixer"));
    expect(changes(core)).toEqual([]);
    await press("Escape");
    expect(settings()).toBeNull();
  });

  it("turns Save off for an empty name, a name of spaces and another agent's name in other case", async () => {
    const core = await openAgents();
    await click(button("Rename Fixer"));
    const input = field("Name for Fixer");
    for (const name of ["", "   "]) {
      await type(input, name);
      expect(button("Save")).toHaveProperty("disabled", true);
    }
    await type(input, " builder ");
    expect(button("Save")).toHaveProperty("disabled", true);
    const line = within(section()).getByText("An agent named Builder exists");
    expect(input.getAttribute("aria-describedby")).toBe(line.id);
    await press("Enter");
    expect(changes(core)).toEqual([]);
    expect(field("Name for Fixer")).toBe(input);
  });

  it("saves the agent's own name in other case", async () => {
    const core = await openAgents();
    await click(button("Rename Fixer"));
    await type(field("Name for Fixer"), "FIXER");
    expect(button("Save")).toHaveProperty("disabled", false);
    expect(within(section()).queryByText(/An agent named/)).toBeNull();
    await press("Enter");
    expect(changes(core)).toEqual([
      { command: "rename_agent", args: { name: "Fixer", to: "FIXER" } },
    ]);
  });

  it("keeps a name to 40 characters", async () => {
    await openAgents();
    await click(button("Rename Fixer"));
    expect(field("Name for Fixer").maxLength).toBe(40);
  });

  it("sends a rename once, however often Return is pressed before the answer", async () => {
    const answer = later<string>();
    answers.rename_agent = answer.promise;
    const core = await openAgents();
    await click(button("Rename Fixer"));
    await type(field("Name for Fixer"), "Mender");
    await press("Enter");
    await press("Enter");
    expect(changes(core)).toHaveLength(1);
    await act(async () => {
      answer.settleWith("saved");
    });
  });
});

describe("the tool menu (criterion 13)", () => {
  it("lists Claude Code and Codex when both can be given, and never Gemini, Grok or OpenCode", async () => {
    await openAgents(
      agentsView({
        chosen: true,
        agents: TEAM,
        tools: tools({ gemini: "ready", grok: "found", openCode: "ready" }),
      }),
    );
    expect(choices(menuOf("Fixer"))).toEqual(["Claude Code", "Codex"]);
    expect(current(menuOf("Fixer"))).toBe("Codex");
  });

  it("says sign in on a signed out tool", async () => {
    await openAgents(
      agentsView({
        chosen: true,
        agents: TEAM,
        tools: tools({ claudeCode: "signedOut" }),
      }),
    );
    expect(choices(menuOf("Fixer"))).toEqual([
      "Claude Code · sign in",
      "Codex",
    ]);
  });

  it("shows the agent's own tool as current when it can't be given, and lists only the one that can", async () => {
    await openAgents(
      agentsView({
        chosen: true,
        agents: TEAM,
        tools: tools({ codex: "notFound" }),
      }),
    );
    expect(current(menuOf("Fixer"))).toBe("Codex · not found");
    expect(choices(menuOf("Fixer"))).toEqual([
      "Claude Code",
      "Codex · not found",
    ]);
    expect(choices(menuOf("Ops"))).toEqual(["Claude Code"]);
    expect(menuOf("Fixer").disabled).toBe(false);
  });

  it("is off when neither tool can be given", async () => {
    await openAgents(
      agentsView({
        chosen: true,
        agents: TEAM,
        offer: { kind: "nothing" },
        tools: tools({ claudeCode: "changeable", codex: "notFound" }),
      }),
    );
    expect(menuOf("Fixer").disabled).toBe(true);
    expect(current(menuOf("Fixer"))).toBe("Codex · not found");
    expect(current(menuOf("Ops"))).toBe("Claude Code · can't run");
  });

  it("saves a choice at once", async () => {
    const core = await openAgents();
    await act(async () => {
      fireEvent.change(menuOf("Fixer"), { target: { value: "claudeCode" } });
    });
    await settle();
    expect(changes(core)).toEqual([
      {
        command: "set_agent_tool",
        args: { name: "Fixer", tool: "claudeCode" },
      },
    ]);
  });
});

describe("Remove… (criterion 14)", () => {
  it("asks the core, and Cancel changes nothing and leaves focus on Remove…", async () => {
    answers.remove_agent = "cancelled";
    const core = await openAgents();
    const remove = button("Remove Fixer");
    expect(remove.textContent).toBe("Remove…");
    remove.focus();
    await click(remove);
    expect(changes(core)).toEqual([
      { command: "remove_agent", args: { name: "Fixer" } },
    ]);
    expect(reads(rowOf("Fixer"))[0]).toBe("Fixer");
    expect(document.activeElement).toBe(button("Remove Fixer"));
    expect(settings()).not.toBeNull();
  });

  it("moves focus to the next row once the row has gone, when the answer comes first", async () => {
    const core = await openAgents();
    button("Remove Fixer").focus();
    await click(button("Remove Fixer"));
    await core.tellAgents(without("Fixer"));
    expect(rows().map((row) => reads(row)[0])).toEqual([
      "Builder",
      "Reviewer",
      "Ops",
      "Scout",
    ]);
    expect(document.activeElement).toBe(button("Rename Ops"));
  });

  it("moves focus to the next row when the row goes before the answer comes", async () => {
    const answer = later<string>();
    answers.remove_agent = answer.promise;
    const core = await openAgents();
    button("Remove Fixer").focus();
    await click(button("Remove Fixer"));
    await core.tellAgents(without("Fixer"));
    await act(async () => {
      answer.settleWith("removed");
    });
    await settle();
    expect(document.activeElement).toBe(button("Rename Ops"));
  });

  it("moves focus to Add an agent after the last row", async () => {
    const core = await openAgents();
    await click(button("Remove Scout"));
    await core.tellAgents(without("Scout"));
    expect(document.activeElement).toBe(addAnAgent());
  });

  it("asks once, however often Remove… is pressed before the answer", async () => {
    const answer = later<string>();
    answers.remove_agent = answer.promise;
    const core = await openAgents();
    await click(button("Remove Fixer"));
    await click(button("Remove Fixer"));
    expect(changes(core)).toHaveLength(1);
    await act(async () => {
      answer.settleWith("cancelled");
    });
  });
});

describe("Add an agent (criterion 15)", () => {
  it("adds a row in edit mode, filled with the next member, its tool and the look it will get", async () => {
    await openAgents(ONE_AGENT);
    await click(addAnAgent());
    const row = newRow();
    if (!row) throw new Error("No new row");
    expect(field("Name").value).toBe("Reviewer");
    expect(field("Role").value).toBe("Reviews pull requests");
    const menu = within(section()).getByRole<HTMLSelectElement>("combobox", {
      name: "Coding tool for the new agent",
    });
    expect(menu.value).toBe("claudeCode");
    expect(choices(menu)).toEqual(["Claude Code", "Codex"]);
    expect(row.querySelector("svg g[fill]")?.getAttribute("fill")).toBe(
      "#d084d5",
    );
    expect(document.activeElement).toBe(field("Name"));
    expect(within(row).getByRole("button", { name: "Add" })).toBeTruthy();
    expect(within(row).getByRole("button", { name: "Cancel" })).toBeTruthy();
  });

  it("adds with Return, then fills the next free member", async () => {
    const core = await openAgents(ONE_AGENT);
    await click(addAnAgent());
    await press("Enter");
    expect(changes(core)).toEqual([
      {
        command: "add_agent",
        args: {
          name: "Reviewer",
          role: "Reviews pull requests",
          tool: "claudeCode",
        },
      },
    ]);
    await core.tellAgents({
      ...ONE_AGENT,
      serial: 2,
      agents: [...ALONE, { ...TEAM[1], look: look(2) } as AgentSent],
      next: { name: "Fixer", role: "Fixes bugs", tool: "codex", look: look(3) },
    });
    expect(newRow()).toBeNull();
    expect(document.activeElement).toBe(addAnAgent());
    await click(addAnAgent());
    expect(field("Name").value).toBe("Fixer");
    expect(field("Role").value).toBe("Fixes bugs");
  });

  it("adds with Add, with the tool chosen in the menu", async () => {
    const core = await openAgents(ONE_AGENT);
    await click(addAnAgent());
    await act(async () => {
      fireEvent.change(
        within(section()).getByRole("combobox", {
          name: "Coding tool for the new agent",
        }),
        { target: { value: "codex" } },
      );
    });
    await click(button("Add"));
    expect(changes(core)).toEqual([
      {
        command: "add_agent",
        args: {
          name: "Reviewer",
          role: "Reviews pull requests",
          tool: "codex",
        },
      },
    ]);
  });

  it("starts empty once Reviewer, Fixer, Ops and Scout are used", async () => {
    await openAgents();
    await click(addAnAgent());
    expect(field("Name").value).toBe("");
    expect(field("Role").value).toBe("");
    expect(
      within(section()).getByRole<HTMLSelectElement>("combobox", {
        name: "Coding tool for the new agent",
      }).value,
    ).toBe("codex");
  });

  it("drops the row with Esc or Cancel and leaves Settings open", async () => {
    const core = await openAgents(ONE_AGENT);
    await click(addAnAgent());
    await press("Escape");
    expect(newRow()).toBeNull();
    expect(settings()).not.toBeNull();
    expect(document.activeElement).toBe(addAnAgent());
    await click(addAnAgent());
    await click(button("Cancel"));
    expect(newRow()).toBeNull();
    expect(document.activeElement).toBe(addAnAgent());
    expect(changes(core)).toEqual([]);
  });

  it("turns Add off for an empty or used name, and accepts an empty role", async () => {
    const core = await openAgents(ONE_AGENT);
    await click(addAnAgent());
    await type(field("Name"), "  ");
    expect(button("Add")).toHaveProperty("disabled", true);
    await type(field("Name"), "BUILDER");
    expect(button("Add")).toHaveProperty("disabled", true);
    const line = within(section()).getByText("An agent named Builder exists");
    expect(field("Name").getAttribute("aria-describedby")).toBe(line.id);
    await press("Enter");
    expect(changes(core)).toEqual([]);

    await type(field("Name"), " Tester ");
    await type(field("Role"), "");
    expect(button("Add")).toHaveProperty("disabled", false);
    await press("Enter");
    expect(changes(core)).toEqual([
      {
        command: "add_agent",
        args: { name: "Tester", role: "", tool: "claudeCode" },
      },
    ]);
  });

  it("sends nothing on Return once the chosen tool can't be given, and keeps the row and its name", async () => {
    const core = await openAgents(ONE_AGENT);
    await click(addAnAgent());
    await type(field("Name"), "Critic");
    await core.tellAgents({
      ...ONE_AGENT,
      serial: 2,
      tools: tools({ claudeCode: "notFound" }),
    });
    expect(button("Add")).toHaveProperty("disabled", true);
    field("Name").focus();
    await press("Enter");
    expect(changes(core)).toEqual([]);
    expect(newRow()).not.toBeNull();
    expect(field("Name").value).toBe("Critic");
  });

  it("keeps a name to 40 characters and a role to 80", async () => {
    await openAgents(ONE_AGENT);
    await click(addAnAgent());
    expect(field("Name").maxLength).toBe(40);
    expect(field("Role").maxLength).toBe(80);
  });

  it("is one edit at a time: Rename drops the new row", async () => {
    await openAgents(ONE_AGENT);
    await click(addAnAgent());
    await click(button("Rename Builder"));
    expect(newRow()).toBeNull();
    expect(document.activeElement).toBe(field("Name for Builder"));
  });
});

describe("with neither tool to give (criterion 16)", () => {
  const NEITHER = agentsView({
    chosen: true,
    agents: ALONE,
    offer: { kind: "nothing" },
    tools: tools({ claudeCode: "notFound", codex: "changeable" }),
    next: { ...ONE_AGENT.next, tool: null },
  });

  it("turns Add an agent off, and the line opens Settings at Coding tools", async () => {
    await openAgents(NEITHER);
    expect(addAnAgent().getAttribute("aria-disabled")).toBe("true");
    await click(addAnAgent());
    expect(newRow()).toBeNull();
    await click(button("Install Claude Code or Codex first"));
    expect(entry("Coding tools").getAttribute("aria-current")).toBe("true");
    expect(entry("Agents").getAttribute("aria-current")).toBeNull();
    expect(scrolled).toContain("Coding tools");
    expect(document.activeElement).toBe(
      screen.getByRole("heading", { level: 2, name: "Coding tools" }),
    );
  });

  it("turns Add an agent off without the line until both tools have their first answer", async () => {
    await openAgents(
      agentsView({
        chosen: true,
        agents: ALONE,
        offer: { kind: "waiting" },
        tools: tools({ codex: "checking" }),
        next: { ...ONE_AGENT.next, tool: null },
      }),
    );
    expect(addAnAgent().getAttribute("aria-disabled")).toBe("true");
    expect(
      within(section()).queryByText("Install Claude Code or Codex first"),
    ).toBeNull();
  });
});

describe("a change that can't be saved (criterion 17)", () => {
  it("closes the rename and shows what was saved", async () => {
    answers.rename_agent = "notSaved";
    await openAgents();
    await click(button("Rename Fixer"));
    await type(field("Name for Fixer"), "Mender");
    await press("Enter");
    expect(section().querySelector("input")).toBeNull();
    expect(reads(rowOf("Fixer"))[0]).toBe("Fixer");
    expect(document.activeElement).toBe(button("Rename Fixer"));
  });

  it("keeps the saved tool in the menu", async () => {
    answers.set_agent_tool = "notSaved";
    await openAgents();
    await act(async () => {
      fireEvent.change(menuOf("Fixer"), { target: { value: "claudeCode" } });
    });
    await settle();
    expect(current(menuOf("Fixer"))).toBe("Codex");
  });

  it("closes the new row and keeps the rows", async () => {
    answers.add_agent = "notSaved";
    await openAgents(ONE_AGENT);
    await click(addAnAgent());
    await press("Enter");
    expect(newRow()).toBeNull();
    expect(rows().map((row) => reads(row)[0])).toEqual(["Builder"]);
    expect(document.activeElement).toBe(addAnAgent());
  });

  it("keeps the row after a removal that wasn't saved", async () => {
    answers.remove_agent = "notSaved";
    await openAgents();
    button("Remove Fixer").focus();
    await click(button("Remove Fixer"));
    expect(reads(rowOf("Fixer"))[0]).toBe("Fixer");
    expect(document.activeElement).toBe(button("Remove Fixer"));
  });
});

describe("the section in Settings, its keyboard and its spoken names (criteria 11 and 21)", () => {
  it("sits between Appearance and Coding tools, and choosing it brings it into view and marks it", async () => {
    await openAgents();
    const list = screen.getByRole("navigation", { name: "Settings sections" });
    expect(
      within(list)
        .getAllByRole("button")
        .map((each) => each.textContent),
    ).toEqual(["Appearance", "Agents", "Coding tools", "Keyboard shortcuts"]);
    await click(entry("Agents"));
    expect(scrolled).toEqual(["Agents"]);
    expect(entry("Agents").getAttribute("aria-current")).toBe("true");
  });

  it("names each row's controls after its agent, all reached by Tab", async () => {
    await openAgents();
    const controls = [
      ...rowOf("Fixer").querySelectorAll<HTMLElement>("button, select"),
    ];
    expect(
      controls.map(
        (each) => each.getAttribute("aria-label") ?? each.textContent,
      ),
    ).toEqual(["Rename Fixer", "Coding tool for Fixer", "Remove Fixer"]);
    for (const control of controls) {
      expect(["BUTTON", "SELECT"]).toContain(control.tagName);
      expect(control.getAttribute("tabindex")).toBeNull();
    }
    expect(addAnAgent().tagName).toBe("BUTTON");
  });

  it("opens Settings at Agents, with focus on its heading", async () => {
    await drawApp();
    await askToOpen({ section: "agents" });
    expect(entry("Agents").getAttribute("aria-current")).toBe("true");
    expect(entry("Appearance").getAttribute("aria-current")).toBeNull();
    expect(scrolled).toContain("Agents");
    expect(document.activeElement).toBe(
      screen.getByRole("heading", { level: 2, name: "Agents" }),
    );
  });

  it("opens Settings at a new row, with focus in its name field, also while Settings is open", async () => {
    await drawApp(ONE_AGENT);
    await askToOpen({ newAgent: true });
    expect(entry("Agents").getAttribute("aria-current")).toBe("true");
    expect(document.activeElement).toBe(field("Name"));
    expect(field("Name").value).toBe("Reviewer");

    await press("Escape");
    expect(newRow()).toBeNull();
    await click(entry("Appearance"));
    await askToOpen({ newAgent: true });
    expect(entry("Agents").getAttribute("aria-current")).toBe("true");
    expect(document.activeElement).toBe(field("Name"));
  });

  it("leaves Return and Esc with ⌘, ⌃ or ⌥ held to the menus, in a rename and in a new row", async () => {
    const core = await openAgents(ONE_AGENT);
    const held: Held[] = ["metaKey", "ctrlKey", "altKey"];
    await click(button("Rename Builder"));
    await type(field("Name for Builder"), "Maker");
    for (const key of held) {
      await press("Enter", { [key]: true });
      await press("Escape", { [key]: true });
      expect(field("Name for Builder").value).toBe("Maker");
    }
    await click(button("Cancel"));
    await click(addAnAgent());
    for (const key of held) {
      await press("Enter", { [key]: true });
      await press("Escape", { [key]: true });
      expect(newRow()).not.toBeNull();
    }
    expect(changes(core)).toEqual([]);
  });

  it("sends only the changes the user made, and starts no tool", async () => {
    answers.remove_agent = "cancelled";
    const core = await openAgents();
    await click(button("Rename Fixer"));
    await type(field("Name for Fixer"), "Mender");
    await press("Enter");
    await act(async () => {
      fireEvent.change(menuOf("Ops"), { target: { value: "codex" } });
    });
    await click(button("Remove Scout"));
    await click(addAnAgent());
    await type(field("Name"), "Tester");
    await press("Enter");
    expect(
      core.sent
        .map(({ command }) => command)
        .filter((command) => command !== "coding_tools"),
    ).toEqual(["rename_agent", "set_agent_tool", "remove_agent", "add_agent"]);
  });

  it("draws its buttons and menus as targets of at least 24 px, and lets rows wrap", () => {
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
    for (const selector of [".agent-button", ".agent-tool"]) {
      expect(rule(selector)).toMatchObject({
        "min-width": "24px",
        "min-height": "24px",
      });
    }
    expect(rule(".agent-row")).toMatchObject({ "flex-wrap": "wrap" });
  });
});

it("keeps all 64 remaining actions when a look repeats", async () => {
  const agents = Array.from({ length: 65 }, (_, i) => ({
    ...TEAM[0]!,
    name: "Member " + i,
    look: {
      ...look((i % 8) + 1),
      colour: look((Math.floor(i / 8) % 8) + 1).colour,
    },
  }));
  const core = await openAgents({ ...CHOSEN, agents });
  await click(button("Remove Member 0"));
  const kept = agents.slice(1);
  await core.tellAgents({ ...CHOSEN, agents: kept, serial: 2 });
  expect(rows().map((row) => reads(row)[0])).toEqual(kept.map((a) => a.name));
  for (const [i, row] of rows().entries()) {
    const name = kept[i]!.name;
    expect(
      [...row.querySelectorAll("[aria-label]")].map((control) =>
        control.getAttribute("aria-label"),
      ),
    ).toEqual(
      expect.arrayContaining([
        "Rename " + name,
        "Coding tool for " + name,
        "Remove " + name,
      ]),
    );
  }
});

it("blocks STRASSE for both edits when Straße exists", async () => {
  const core = await openAgents({
    ...CHOSEN,
    agents: renamed("Scout", "Straße"),
  });
  for (const [control, label, submit] of [
    ["Rename Ops", "Name for Ops", "Save"],
    ["Add an agent", "Name", "Add"],
  ] as const) {
    await click(button(control));
    await type(field(label), "STRASSE");
    await press("Enter");
    expect(changes(core)).toHaveLength(0);
    expect(button(submit).hasAttribute("disabled")).toBe(true);
    expect(
      within(section()).getByText("An agent named Straße exists"),
    ).toBeTruthy();
    await press("Escape");
  }
});

it("explains refusal and leaves both drafts editable", async () => {
  answers.rename_agent = answers.add_agent = "refused";
  await openAgents();
  for (const [control, label] of [
    ["Rename Ops", "Name for Ops"],
    ["Add an agent", "Name"],
  ] as const) {
    await click(button(control));
    await type(field(label), "New\u2065");
    await press("Enter");
    expect(field(label).value).toBe("New\u2065");
    expect(within(section()).getByRole("alert").textContent).toContain("name");
    await type(field(label), "Better");
    expect(within(section()).queryByRole("alert")).toBeNull();
    await press("Escape");
  }
});

it.each(["reply", "list"])(
  "returns to the Ops draft when Fixer goes with %s first",
  async (first) => {
    const reply = later<string>();
    answers.remove_agent = reply.promise;
    const core = await openAgents();
    await click(button("Rename Ops"));
    await type(field("Name for Ops"), "Pipes");
    button("Remove Fixer").focus();
    await click(button("Remove Fixer"));
    if (first === "list") await core.tellAgents(without("Fixer"));
    await act(async () => reply.settleWith("removed"));
    await settle();
    if (first === "reply") await core.tellAgents(without("Fixer"));
    expect(document.activeElement).toBe(field("Name for Ops"));
    expect(field("Name for Ops").value).toBe("Pipes");
  },
);

it("takes two Escapes from Remove while editing", async () => {
  await openAgents();
  await click(button("Rename Ops"));
  button("Remove Ops").focus();
  await press("Escape");
  expect(document.activeElement).toBe(button("Rename Ops"));
  await press("Escape");
  expect(settings()).toBeNull();
});

it.each(["reply", "list"])(
  "preserves Mender when the earlier save has a delayed %s",
  async (late) => {
    const reply = later<string>();
    answers.rename_agent = reply.promise;
    const core = await openAgents();
    await click(button("Rename Ops"));
    await type(field("Name for Ops"), "Pipes");
    await press("Enter");
    const update = () =>
      core.tellAgents({
        ...CHOSEN,
        serial: 2,
        agents: renamed("Ops", "Pipes"),
      });
    const finish = async () => {
      await act(async () => reply.settleWith("saved"));
      await settle();
    };
    if (late === "reply") await update();
    else await finish();
    await click(button("Rename Fixer"));
    await type(field("Name for Fixer"), "Mender");
    if (late === "reply") await finish();
    else await update();
    expect(document.activeElement).toBe(field("Name for Fixer"));
    expect(field("Name for Fixer").value).toBe("Mender");
  },
);

it.each([{ isComposing: true }, { keyCode: 229 }])(
  "ignores input method keys %j",
  async (flags) => {
    const core = await openAgents();
    for (const [control, label] of [
      ["Rename Ops", "Name for Ops"],
      ["Add an agent", "Name"],
    ] as const) {
      await click(button(control));
      await type(field(label), "Pipes");
      for (const key of ["Enter", "Escape"]) {
        expect(fireEvent.keyDown(field(label), { key, ...flags })).toBe(true);
        await settle();
        expect(changes(core)).toHaveLength(0);
        expect(document.activeElement).toBe(field(label));
      }
      await press("Escape");
    }
  },
);

it.each([true, false])(
  "honours a waiting new agent request unless cancelled (%s)",
  async (cancel) => {
    const core = await drawApp({
      ...ONE_AGENT,
      offer: { kind: "waiting" },
      tools: tools({ codex: "checking", claudeCode: "checking" }),
    });
    await askToOpen({ newAgent: true });
    expect(newRow()).toBeNull();
    if (cancel) await click(entry("Appearance"));
    await core.tellAgents({ ...ONE_AGENT, serial: 2 });
    if (cancel) expect(newRow()).toBeNull();
    else {
      expect(document.activeElement).toBe(field("Name"));
      await press("Escape");
      await core.tellAgents({ ...ONE_AGENT, serial: 3 });
      expect(newRow()).toBeNull();
    }
  },
);

it("does not resurrect a cancelled request on returning to Agents", async () => {
  const core = await drawApp({
    ...ONE_AGENT,
    offer: { kind: "waiting" },
    tools: tools({ codex: "checking", claudeCode: "checking" }),
  });
  await askToOpen({ newAgent: true });
  await click(entry("Appearance"));
  await core.tellAgents({ ...ONE_AGENT, serial: 2 });
  await click(entry("Agents"));
  expect(newRow()).toBeNull();
});

it.each(["reply", "list"])(
  "closes Settings on Escape after removing the edited row with %s first",
  async (first) => {
    const reply = later<string>();
    answers.remove_agent = reply.promise;
    const core = await openAgents();
    await click(button("Rename Ops"));
    await type(field("Name for Ops"), "Draft");
    button("Remove Ops").focus();
    await click(button("Remove Ops"));
    if (first === "list") await core.tellAgents(without("Ops"));
    await act(async () => reply.settleWith("removed"));
    await settle();
    if (first === "reply") await core.tellAgents(without("Ops"));
    expect(document.activeElement).toBe(button("Rename Scout"));
    expect(within(section()).queryByRole("textbox")).toBeNull();
    await press("Escape");
    expect(settings()).toBeNull();
  },
);

it("keeps a cancelled removal draft only until its row disappears", async () => {
  answers.remove_agent = "cancelled";
  const core = await openAgents();
  await click(button("Rename Ops"));
  await type(field("Name for Ops"), "Draft");
  await click(button("Remove Ops"));
  expect(field("Name for Ops").value).toBe("Draft");
  await core.tellAgents(without("Ops"));
  await core.tellAgents({ ...CHOSEN, serial: 3 });
  expect(within(section()).queryByRole("textbox")).toBeNull();
  await click(button("Rename Ops"));
  expect(field("Name for Ops").value).toBe("Ops");
});

it("focuses a saved rename when the new name arrives before the reply", async () => {
  const reply = later<string>();
  answers.rename_agent = reply.promise;
  const core = await openAgents();
  await click(button("Rename Ops"));
  await type(field("Name for Ops"), "Pipes");
  await press("Enter");
  await core.tellAgents({
    ...CHOSEN,
    serial: 2,
    agents: renamed("Ops", "Pipes"),
  });
  await act(async () => reply.settleWith("saved"));
  await settle();
  expect(document.activeElement).toBe(button("Rename Pipes"));
});
