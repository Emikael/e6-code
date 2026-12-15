// @vitest-environment jsdom
// BD-010 in the page: screen 5b, "Who works for you?", when it shows, what it says, its tools row, Start, its keys, and
// the rest of the window while it waits. The core is a stand-in (test-support/core.ts); the core's own tests cover what
// a start creates and saves (src-tauri/src/agents).
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { App } from "./App.tsx";
import { OPEN_SETTINGS_EVENT } from "./coding-tools.ts";
import {
  type AgentsCore,
  type AgentsSent,
  agentsView,
  CHOSEN,
  clearMocks,
  fakeCore,
  listed,
  settle,
  tools,
  view,
  type View,
} from "./test-support/core.ts";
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

const ONE = [listed("factory-app")];
const TWO = [listed("factory-app"), listed("notes", "rose")];
const WAITING = agentsView();

const content = () => screen.getByRole("main");
const dock = () => screen.getByRole("navigation");
const title = () =>
  within(content()).queryByRole("heading", {
    level: 1,
    name: "Who works for you?",
  });
/** The open space's tabs, which show only once the choice is made. */
const tabs = () => within(content()).queryByRole("tablist");
const options = () => within(content()).getByRole("radiogroup");
const team = () =>
  within(content()).getByRole("radio", { name: "Start with a developer team" });
const alone = () =>
  within(content()).getByRole("radio", { name: "Start with one agent" });
const action = () =>
  within(content()).getByRole("button", {
    name: /^Start with (this team|Builder)$/,
  });
const toolChips = () =>
  within(
    within(content()).getByRole("list", { name: "Coding tools on this Mac" }),
  )
    .getAllByRole("listitem")
    .map((item) => item.textContent);
/** The chip with the repository's name: its words, its tone and whether it has an icon. */
function chip(words: string) {
  const found = within(content()).getByText(words);
  return {
    tone: found.getAttribute("data-tone"),
    icon: found.querySelector("svg") !== null,
  };
}
const press = (key: string, held: object = {}) =>
  fireEvent.keyDown(document.activeElement ?? document.body, { key, ...held });

/** Draws the app with the core answering `first` and the agents as `agents` says, and waits until the page shows it. */
async function start(first: View, agents: AgentsCore = { agents: WAITING }) {
  const core = fakeCore(first, agents);
  const drawn = render(<App theme={testTheme()} />);
  await settle();
  return { core, ...drawn };
}

const starts = (core: ReturnType<typeof fakeCore>) =>
  core.sent.filter(({ command }) => command === "start_agents");

describe("after the first repository is added (criterion 1)", () => {
  it("shows 5b with 'is added' and its check icon, both options, the team chosen and the five tool chips", async () => {
    const { core } = await start(view());
    await core.show(view({ revision: 2, repositories: ONE, open: 0 }));
    expect(title()).not.toBeNull();
    expect(tabs()).toBeNull();
    expect(
      within(content()).getByText(
        "Start with a team or with one agent. You can add, change or remove agents at any time.",
      ),
    ).toBeDefined();
    expect(chip("factory-app is added")).toEqual({ tone: "ok", icon: true });
    expect(within(options()).getAllByRole("radio")).toHaveLength(2);
    expect(team().getAttribute("aria-checked")).toBe("true");
    expect(alone().getAttribute("aria-checked")).toBe("false");
    expect(within(content()).getByText("Ready-made")).toBeDefined();
    expect(
      within(content()).getByText(
        "Five agents, one role each. Rename, remove or change any of them later in Settings.",
      ),
    ).toBeDefined();
    expect(
      within(content()).getByText(
        "One agent takes every task. Add others when you need them.",
      ),
    ).toBeDefined();
    expect(action().textContent).toContain("Start with this team");
    expect(toolChips()).toEqual([
      "Claude Code",
      "Codex",
      "Gemini · not found",
      "Grok · not found",
      "OpenCode · not found",
    ]);
  });

  it("shows another repository's space once the choice is made", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: CHOSEN,
    });
    await core.show(view({ revision: 2, repositories: TWO, open: 1 }));
    expect(title()).toBeNull();
    expect(
      within(content()).getByRole("heading", { level: 1 }).textContent,
    ).toBe("notes");
  });
});

describe("at a start with no choice made (criterion 2)", () => {
  it("shows 5b with 'opens after you choose' and no icon", async () => {
    await start(view({ repositories: ONE, open: 0 }));
    expect(title()).not.toBeNull();
    expect(chip("factory-app opens after you choose")).toEqual({
      tone: "neutral",
      icon: false,
    });
  });

  it("shows first run with no repository", async () => {
    await start(view());
    expect(title()).toBeNull();
    expect(
      within(content()).getByRole("heading", {
        level: 1,
        name: "Bring your first repository",
      }),
    ).toBeDefined();
  });

  it("shows neither 5b nor the space before the core has answered about the agents", async () => {
    await start(view({ repositories: ONE, open: 0 }), { agents: "never" });
    expect(title()).toBeNull();
    expect(tabs()).toBeNull();
  });

  it("shows the space when the core gives no agents, as if the choice were made", async () => {
    await start(view({ repositories: ONE, open: 0 }), { agents: "refuse" });
    expect(title()).toBeNull();
    expect(tabs()).not.toBeNull();
  });
});

describe("the offer (criteria 4 and 6)", () => {
  it("before both tools have answered, the button is off, their chips are checking and Install doesn't show", async () => {
    await start(view({ repositories: ONE, open: 0 }), {
      agents: agentsView({
        offer: { kind: "waiting" },
        tools: tools({ claudeCode: "checking", codex: "checking" }),
      }),
    });
    expect(action().hasAttribute("disabled")).toBe(true);
    expect(toolChips().slice(0, 2)).toEqual([
      "Claude Code · checking…",
      "Codex · checking…",
    ]);
    expect(within(content()).queryByText("Install a coding tool")).toBeNull();
  });

  it("with no tool to give, the options and the button are off and Install links to both tools", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: agentsView({
        offer: { kind: "nothing" },
        tools: tools({
          claudeCode: "notFound",
          codex: "notFound",
          gemini: "cantRunYet",
        }),
      }),
    });
    expect(action().hasAttribute("disabled")).toBe(true);
    expect(team().getAttribute("aria-disabled")).toBe("true");
    expect(alone().getAttribute("aria-disabled")).toBe("true");
    expect(within(content()).getByText("Install a coding tool")).toBeDefined();
    // The links speak as BD-009's Get button does, with its arrow-square-out icon hidden from VoiceOver.
    for (const name of ["Claude Code", "Codex"]) {
      const link = within(content()).getByRole("button", {
        name: `Get ${name}, opens in your browser`,
      });
      expect(link.textContent).toBe(`Get ${name}`);
      expect(link.querySelector("svg")?.getAttribute("aria-hidden")).toBe(
        "true",
      );
      fireEvent.click(link);
    }
    await settle();
    expect(core.sent).toEqual([
      { command: "get_tool", args: { tool: "claudeCode" } },
      { command: "get_tool", args: { tool: "codex" } },
    ]);
  });

  it("turns the options and the button on when a tool appears later", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: agentsView({
        offer: { kind: "nothing" },
        tools: tools({ claudeCode: "notFound", codex: "notFound" }),
      }),
    });
    await core.tellAgents(agentsView());
    expect(action().hasAttribute("disabled")).toBe(false);
    expect(team().getAttribute("aria-disabled")).not.toBe("true");
    expect(within(content()).queryByText("Install a coding tool")).toBeNull();
  });
});

describe("the tools row (criterion 7)", () => {
  it("reads as the design's words for each state", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    const states: [AgentsSent["tools"][number]["state"], string][] = [
      ["ready", "Codex"],
      ["found", "Codex"],
      ["signedOut", "Codex · sign in"],
      ["changeable", "Codex · can't run"],
      ["notFound", "Codex · not found"],
      ["checking", "Codex · checking…"],
    ];
    for (const [state, words] of states) {
      await core.tellAgents(agentsView({ tools: tools({ codex: state }) }));
      expect(toolChips()[1]).toBe(words);
    }
    await core.tellAgents(
      agentsView({ tools: tools({ gemini: "cantRunYet" }) }),
    );
    expect(toolChips()[2]).toBe("Gemini · can't run yet");
  });

  it("shows a check on a tool that can be given and starts a signed out tool's sign-in", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: agentsView({ tools: tools({ claudeCode: "signedOut" }) }),
    });
    const list = within(content()).getByRole("list", {
      name: "Coding tools on this Mac",
    });
    const [claude, codex] = within(list).getAllByRole("listitem");
    expect(codex?.querySelector("svg")).not.toBeNull();
    fireEvent.click(
      within(claude as HTMLElement).getByRole("button", {
        name: "Claude Code · sign in",
      }),
    );
    await settle();
    expect(core.sent).toEqual([
      { command: "sign_in_tool", args: { tool: "claudeCode" } },
    ]);
  });
});

describe("Start (criteria 3 and 8)", () => {
  it("starts the team and opens the space on Overview, with focus on its tab", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    fireEvent.click(action());
    await settle();
    await core.tellAgents(CHOSEN);
    expect(starts(core)).toEqual([
      { command: "start_agents", args: { start: "team" } },
    ]);
    expect(title()).toBeNull();
    const selected = within(content()).getByRole("tab", { selected: true });
    expect(selected.textContent).toContain("Overview");
    expect(document.activeElement).toBe(selected);
  });

  it("starts one agent when that option is chosen", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    fireEvent.click(alone());
    expect(alone().getAttribute("aria-checked")).toBe("true");
    expect(action().textContent).toContain("Start with Builder");
    fireEvent.click(action());
    await settle();
    expect(starts(core)).toEqual([
      { command: "start_agents", args: { start: "one" } },
    ]);
  });

  it("keeps 5b when saving fails, and starts again on the next press", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: WAITING,
      started: "notSaved",
    });
    fireEvent.click(action());
    await settle();
    expect(title()).not.toBeNull();
    expect(action().hasAttribute("disabled")).toBe(false);
    fireEvent.click(action());
    await settle();
    expect(starts(core)).toHaveLength(2);
  });

  it("sends one start for two quick presses and for Return held down", async () => {
    let answer: (started: string) => void = () => {};
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: WAITING,
      started: new Promise<string>((done) => {
        answer = done;
      }),
    });
    fireEvent.click(action());
    fireEvent.click(action());
    team().focus();
    press("Enter");
    press("Enter", { repeat: true });
    await settle();
    expect(starts(core)).toHaveLength(1);
    answer("created");
    await settle();
  });

  it("starts nothing on a held Return's repeat alone, with no start in flight", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: WAITING,
      started: "notSaved",
    });
    team().focus();
    press("Enter", { repeat: true });
    await settle();
    expect(starts(core)).toEqual([]);
    press("Enter");
    await settle();
    expect(starts(core)).toHaveLength(1);
  });
});

describe("the members' faces and names on 5b (BD-010, Looks)", () => {
  it("shows each member's resting face at 30 px in its look's colour, and its name in that colour", async () => {
    await start(view({ repositories: ONE, open: 0 }));
    const members = (option: HTMLElement) =>
      [...option.querySelectorAll(".who-member")].map((member) => {
        const face = member.querySelector("svg");
        const name = member.querySelector<HTMLElement>(".who-member-name");
        return {
          name: name?.textContent,
          size: face?.getAttribute("width"),
          head: face?.querySelector("g[fill]")?.getAttribute("fill"),
          dark: name?.style.getPropertyValue("--who-name-dark"),
          light: name?.style.getPropertyValue("--who-name-light"),
        };
      });
    // Design §5.1: looks 1 to 5 for the team, look 1 alone; the names' dark colours are the 5b drawing's.
    expect(members(team())).toEqual([
      {
        name: "Builder",
        size: "30",
        head: "#4697e4",
        dark: "#59aaf8",
        light: "#0060a6",
      },
      {
        name: "Reviewer",
        size: "30",
        head: "#d084d5",
        dark: "#d084d5",
        light: "#833c88",
      },
      {
        name: "Fixer",
        size: "30",
        head: "#e9884d",
        dark: "#e9884d",
        light: "#944300",
      },
      {
        name: "Ops",
        size: "30",
        head: "#87b651",
        dark: "#87b651",
        light: "#446b00",
      },
      {
        name: "Scout",
        size: "30",
        head: "#00c0a0",
        dark: "#00c0a0",
        light: "#006e5b",
      },
    ]);
    expect(members(alone())).toEqual([
      {
        name: "Builder",
        size: "30",
        head: "#4697e4",
        dark: "#59aaf8",
        light: "#0060a6",
      },
    ]);
  });
});

describe("keys and VoiceOver on 5b (criterion 9)", () => {
  it("speaks each option with its agents' names, roles and tools", async () => {
    await start(view({ repositories: ONE, open: 0 }));
    const description = (radio: HTMLElement) =>
      (radio.getAttribute("aria-describedby") ?? "")
        .split(" ")
        .map((id) => document.getElementById(id)?.textContent ?? "")
        .join(" ");
    const spokenTeam = description(team());
    for (const words of [
      "Builder, Builds features, Codex",
      "Reviewer, Reviews pull requests, Claude Code",
      "Fixer, Fixes bugs, Codex",
      "Ops, Dependencies and CI, Claude Code",
      "Scout, Explores and plans, Claude Code",
    ]) {
      expect(spokenTeam).toContain(words);
    }
    expect(description(alone())).toContain(
      "Builder, Builds, fixes and reviews, Codex",
    );
  });

  it("moves between the options with the arrow keys, which are one Tab stop", async () => {
    await start(view({ repositories: ONE, open: 0 }));
    expect(team().tabIndex).toBe(0);
    expect(alone().tabIndex).toBe(-1);
    team().focus();
    press("ArrowDown");
    expect(alone().getAttribute("aria-checked")).toBe("true");
    expect(document.activeElement).toBe(alone());
    expect(alone().tabIndex).toBe(0);
    expect(team().tabIndex).toBe(-1);
    press("ArrowUp");
    expect(team().getAttribute("aria-checked")).toBe("true");
    press("ArrowRight");
    expect(alone().getAttribute("aria-checked")).toBe("true");
    press("ArrowLeft");
    expect(team().getAttribute("aria-checked")).toBe("true");
  });

  it.each([
    ["⌘", { metaKey: true }],
    ["⌃", { ctrlKey: true }],
    ["⌥", { altKey: true }],
    ["⌃⌘", { metaKey: true, ctrlKey: true }],
  ])("leaves an arrow key with %s held to the menus", async (_name, held) => {
    await start(view({ repositories: ONE, open: 0 }));
    team().focus();
    for (const key of ["ArrowDown", "ArrowUp", "ArrowLeft", "ArrowRight"]) {
      press(key, held);
      expect(team().getAttribute("aria-checked")).toBe("true");
    }
  });

  it("starts with Return from an option, the one chosen", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    team().focus();
    press("ArrowDown");
    press("Enter");
    await settle();
    expect(starts(core)).toEqual([
      { command: "start_agents", args: { start: "one" } },
    ]);
  });

  it("starts with Return with focus on the page itself", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    (document.activeElement as HTMLElement | null)?.blur();
    press("Enter");
    await settle();
    expect(starts(core)).toEqual([
      { command: "start_agents", args: { start: "team" } },
    ]);
  });

  it("leaves Return to another button, to the dock, and with ⌘", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: agentsView({ tools: tools({ codex: "signedOut" }) }),
    });
    within(content()).getByRole("button", { name: "Codex · sign in" }).focus();
    press("Enter");
    within(dock()).getByRole("treeitem", { name: "factory-app" }).focus();
    press("Enter");
    within(dock()).getByRole("button", { name: "Settings" }).focus();
    press("Enter");
    team().focus();
    press("Enter", { metaKey: true });
    await settle();
    expect(starts(core)).toEqual([]);
  });

  it.each([
    ["⌘", { metaKey: true }],
    ["⌃", { ctrlKey: true }],
    ["⌥", { altKey: true }],
    ["⇧", { shiftKey: true }],
  ])(
    "starts nothing on Return with %s held, from the page or an option",
    async (_name, held) => {
      const { core } = await start(view({ repositories: ONE, open: 0 }));
      (document.activeElement as HTMLElement | null)?.blur();
      press("Enter", held);
      team().focus();
      press("Enter", held);
      await settle();
      expect(starts(core)).toEqual([]);
    },
  );

  it("leaves Return to a dialog that shows over 5b", async () => {
    const { core } = await start(
      view({
        repositories: ONE,
        open: 0,
        prompt: { kind: "chooserDidntOpen" },
      }),
    );
    (document.activeElement as HTMLElement | null)?.blur();
    press("Enter");
    await settle();
    expect(starts(core)).toEqual([]);
  });

  it("starts nothing on Return while Settings is open", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    await act(async () => {
      window.dispatchEvent(new CustomEvent(OPEN_SETTINGS_EVENT));
    });
    expect(title()).toBeNull();
    (document.activeElement as HTMLElement | null)?.blur();
    press("Enter");
    await settle();
    expect(starts(core)).toEqual([]);
  });

  it("stops hearing Return once 5b goes", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    await core.tellAgents(CHOSEN);
    expect(title()).toBeNull();
    (document.activeElement as HTMLElement | null)?.blur();
    press("Enter");
    await settle();
    expect(starts(core)).toEqual([]);
  });
});

describe("while 5b waits (criterion 10)", () => {
  it("names a repository added while it waits, with 'is added'", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    await core.show(view({ revision: 2, repositories: TWO, open: 1 }));
    expect(title()).not.toBeNull();
    expect(chip("notes is added")).toEqual({ tone: "ok", icon: true });
  });

  it("names a repository switched to with 'opens after you choose'", async () => {
    const { core } = await start(view());
    await core.show(view({ revision: 2, repositories: ONE, open: 0 }));
    await core.show(view({ revision: 3, repositories: TWO, open: 1 }));
    await core.show(view({ revision: 4, repositories: TWO, open: 0 }));
    expect(title()).not.toBeNull();
    expect(chip("factory-app opens after you choose")).toEqual({
      tone: "neutral",
      icon: false,
    });
  });

  it("ignores ⌘1 to ⌘5 and a place in the dock: the space opens on Overview after the choice", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    await core.goTo("code");
    const places = within(dock())
      .getAllByRole("treeitem")
      .filter((row) => row.getAttribute("aria-level") === "2");
    const branches = places.find((row) =>
      row.textContent?.includes("Branches"),
    );
    if (branches) fireEvent.click(branches);
    expect(title()).not.toBeNull();
    await core.tellAgents(CHOSEN);
    expect(
      within(content()).getByRole("tab", { selected: true }).textContent,
    ).toContain("Overview");
  });

  it("closes Settings back to 5b, with focus on the chosen option", async () => {
    await start(view({ repositories: ONE, open: 0 }));
    fireEvent.click(alone());
    alone().focus();
    // ⌘, reaches the page from the menu with focus where it was.
    await act(async () => {
      window.dispatchEvent(new CustomEvent(OPEN_SETTINGS_EVENT));
    });
    expect(title()).toBeNull();
    press("Escape");
    expect(title()).not.toBeNull();
    expect(document.activeElement).toBe(alone());
  });

  it("shows the space when Settings closes after an agent was added there", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }));
    fireEvent.click(within(dock()).getByRole("button", { name: "Settings" }));
    await core.tellAgents(
      agentsView({ chosen: true, agents: CHOSEN.agents.slice(0, 1) }),
    );
    press("Escape");
    expect(title()).toBeNull();
    expect(tabs()).not.toBeNull();
  });

  it("drops a view older than the one it shows, so a late one doesn't bring 5b back", async () => {
    const { core } = await start(view({ repositories: ONE, open: 0 }), {
      agents: agentsView({ serial: 5 }),
    });
    expect(title()).not.toBeNull();
    await core.tellAgents({ ...CHOSEN, serial: 7 });
    expect(title()).toBeNull();
    await core.tellAgents(agentsView({ serial: 6 }));
    expect(title()).toBeNull();
    expect(tabs()).not.toBeNull();
  });
});
