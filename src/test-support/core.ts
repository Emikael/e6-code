// A stand-in for the core, for the tests of the page's repositories (BD-003). The app never imports this file.

import { act } from "@testing-library/react";
import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";

/**
 * A repository in the dock, as the core sends it, with whether its folder was there when last checked (BD-006), and
 * its branch and remote as last read, or null (BD-007).
 */
export interface Listed {
  path: string;
  name: string;
  colour: string;
  folder: "found" | "missing" | "refused";
  branch: string | null;
  remote: string | null;
}

/** What the core sends the page: the repositories, adding one, and the revision of this view. */
export interface View {
  revision: number;
  repositories: Listed[];
  open: number | null;
  busy: { name: string; step: "adding" | "settingUp" } | null;
  prompt: ({ kind: string } & Record<string, string>) | null;
  /** The number of the prompt that shows: a new one each time the core shows a prompt. */
  promptSerial: number;
  choosing: boolean;
  /**
   * The last repository removed, with its number, new for each removal (BD-006). The core always sends it: when a test
   * leaves it out, the stand-in sends none.
   */
  removed?: { serial: number; name: string } | null;
}

/** A view with no repository, nothing being added and nothing to say, changed by `parts`. */
export function view(parts: Partial<View> = {}): View {
  return {
    revision: 1,
    repositories: [],
    open: null,
    busy: null,
    prompt: null,
    promptSerial: 0,
    choosing: false,
    removed: null,
    ...parts,
  };
}

/**
 * A repository named after its folder, in the user's home folder unless `path` says otherwise, whose branch and remote
 * the core hasn't read.
 */
export function listed(
  name: string,
  colour = "ocean",
  path = `/Users/someone/${name}`,
): Listed {
  return { path, name, colour, folder: "found", branch: null, remote: null };
}

/** A coding tool, by the core's name for it (BD-009). */
export type ToolId = "claudeCode" | "codex" | "gemini" | "grok" | "openCode";

/** What one of the five tools' chips shows, as the core sends it (BD-009). */
export type ToolState =
  | "checking"
  | "ready"
  | "signedOut"
  | "found"
  | "changeable"
  | "cantRunYet"
  | "notFound";

/** An agent, or one that a start would create, as the core sends it (BD-010). */
export interface AgentSent {
  name: string;
  role: string;
  tool: "claudeCode" | "codex" | null;
  look: { character: number; colour: string };
}

/** What the core sends the page about the agents (src-tauri/src/agents/app.rs, `AgentsView`). */
export interface AgentsSent {
  /** The view's number: the page drops a view older than the one it shows. */
  serial: number;
  chosen: boolean;
  agents: AgentSent[];
  offer:
    | { kind: "waiting" }
    | { kind: "nothing" }
    | { kind: "table" }
    | { kind: "every"; tool: "claudeCode" | "codex" };
  tools: { tool: ToolId; state: ToolState; version: string | null }[];
  team: AgentSent[];
  one: AgentSent[];
  /** What **Add an agent** starts with in Settings. */
  next: AgentSent;
}

/** The head colours in look order (src-tauri/src/agents/looks.rs). */
const HUES = [
  "hue-250",
  "hue-325",
  "hue-50",
  "hue-130",
  "hue-175",
  "hue-85",
  "hue-215",
  "hue-15",
];

/** Look `number` of the design's table: that row's character in that row's colour. */
export const look = (number: number) => ({
  character: number,
  colour: HUES[number - 1] ?? "hue-250",
});

/** The five tools in BD-009's order, each in the state `states` gives it, else "ready" for Claude Code and Codex. */
export function tools(
  states: Partial<Record<ToolId, ToolState>> = {},
): AgentsSent["tools"] {
  const order: ToolId[] = ["claudeCode", "codex", "gemini", "grok", "openCode"];
  return order.map((tool) => ({
    tool,
    state:
      states[tool] ??
      (tool === "claudeCode" || tool === "codex" ? "ready" : "notFound"),
    version: null,
  }));
}

/** The ready-made team with the tools of the team table (BD-010). */
export const TEAM: AgentSent[] = [
  { name: "Builder", role: "Builds features", tool: "codex", look: look(1) },
  {
    name: "Reviewer",
    role: "Reviews pull requests",
    tool: "claudeCode",
    look: look(2),
  },
  { name: "Fixer", role: "Fixes bugs", tool: "codex", look: look(3) },
  {
    name: "Ops",
    role: "Dependencies and CI",
    tool: "claudeCode",
    look: look(4),
  },
  {
    name: "Scout",
    role: "Explores and plans",
    tool: "claudeCode",
    look: look(5),
  },
];

/** Builder alone, as **Start with Builder** would create it. */
export const ALONE: AgentSent[] = [
  {
    name: "Builder",
    role: "Builds, fixes and reviews",
    tool: "codex",
    look: look(1),
  },
];

/**
 * The agents' view with no choice made, both tools ready and the team table offered, changed by `parts`. Tests that
 * aren't about BD-010 get one with the choice made, so the open repository's space shows.
 */
export function agentsView(parts: Partial<AgentsSent> = {}): AgentsSent {
  return {
    serial: 1,
    chosen: false,
    agents: [],
    offer: { kind: "table" },
    tools: tools(),
    team: TEAM,
    one: ALONE,
    next: {
      name: "Reviewer",
      role: "Reviews pull requests",
      tool: "claudeCode",
      look: look(1),
    },
    ...parts,
  };
}

/** The choice made, with the team. */
export const CHOSEN: AgentsSent = agentsView({
  chosen: true,
  agents: TEAM,
  next: { name: "", role: "", tool: "codex", look: look(6) },
});

/** A view as the core sends it, with every field. */
const asSent = (shown: View): View => ({ removed: null, ...shown });

/** A command the page sent to the core, with its arguments. */
export interface Sent {
  command: string;
  args: unknown;
}

/** The commands that keep the page up to date with the core: they aren't the user's. */
const UPDATES = new Set(["repositories", "agents"]);

/** How the stand-in answers the agents (BD-010); each part is left out for the default. */
export interface AgentsCore {
  /**
   * The answer to the page's ask for the agents: a view, a promise of one, "never" to give no answer, or "refuse" for
   * an error. By default the choice is made.
   */
  agents?: AgentsSent | Promise<AgentsSent> | "never" | "refuse";
  /** The answer to `start_agents`, or a promise of it: "created" by default. */
  started?: string | Promise<string>;
  /**
   * The answers to other commands, by name, each a value or a promise of one, read as each command arrives, so a test
   * can change them between steps. A command not named here gets null.
   */
  answers?: Record<string, unknown>;
}

/**
 * Stands in for the core: the window is "main", events go between the page and the test, and the core answers the
 * page's first ask for the repositories with `first`, which can be a promise the test settles later. With "never" it
 * doesn't answer, and with "refuse" it answers with an error. It answers the ask for the agents as the second argument
 * says. Every other command is recorded.
 */
export function fakeCore(
  first: View | Promise<View> | "never" | "refuse",
  { agents = CHOSEN, started = "created", answers = {} }: AgentsCore = {},
) {
  const sent: Sent[] = [];
  mockWindows("main");
  mockIPC(
    (command, args) => {
      if (command === "repositories") {
        if (first === "refuse") throw new Error("the core gave no view");
        if (first === "never") return new Promise(() => {});
        return Promise.resolve(first).then(asSent);
      }
      if (command === "agents") {
        if (agents === "refuse") throw new Error("the core gave no agents");
        if (agents === "never") return new Promise(() => {});
        return Promise.resolve(agents);
      }
      if (command === "start_agents") {
        sent.push({ command, args });
        return Promise.resolve(started);
      }
      // Settings asks for the menu's shortcuts; these tests don't look at them.
      if (command === "shortcuts") return [];
      if (!UPDATES.has(command)) sent.push({ command, args });
      return command in answers ? answers[command] : null;
    },
    { shouldMockEvents: true },
  );
  return {
    sent,
    /** The names of the commands sent, in order. */
    commands: () => sent.map((each) => each.command),
    /** The core shows a change, as it does after each one. */
    show: (shown: View) =>
      act(async () => {
        await emit("repositories", asSent(shown));
      }),
    /** The core tells the page the agents changed, as it does after each change and each answer of a tool's check. */
    tellAgents: (told: AgentsSent) =>
      act(async () => {
        await emit("agents", told);
      }),
    /**
     * The core sends the page to a place of the open repository, as the Repository menu's items and ⌘1 to ⌘5 make it
     * (BD-004), by the name in src-tauri/src/menu.rs.
     */
    goTo: (place: string) =>
      act(async () => {
        await emit("place", place);
      }),
    /**
     * Things dropped on the window from Finder, at a place from the web view's top left in the page's pixels, which is
     * how macOS gives it at any screen scale.
     */
    drop: (paths: string[], position: { x: number; y: number }) =>
      act(async () => {
        await emit("tauri://drag-drop", { paths, position });
      }),
  };
}

/** Lets the page's promises settle, so any command it was going to send has been sent. */
export const settle = () =>
  act(() => new Promise<void>((done) => setTimeout(done, 0)));

export { clearMocks };
