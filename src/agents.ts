// BD-010: the agents as the page sees them, the core's command that starts them, and the page's reading of both.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

import {
  readRows,
  type Runs,
  type Shown,
  type ToolRow,
} from "./coding-tools.ts";

/** The head colours, in look order (src-tauri/src/agents/looks.rs, `Hue`). */
const HUES: ReadonlySet<string> = new Set([
  "hue-250",
  "hue-325",
  "hue-50",
  "hue-130",
  "hue-175",
  "hue-85",
  "hue-215",
  "hue-15",
]);

/** A look: a character from 1 to 8 and a head colour. */
export interface Look {
  readonly character: number;
  readonly colour: string;
}

/** An agent, or one that a start would create, whose tool is none while no tool can be given. */
export interface Member {
  readonly name: string;
  readonly role: string;
  readonly tool: Runs | null;
  readonly look: Look;
}

/** What a start would give the new agents (src-tauri/src/agents/offer.rs). */
export type Offer =
  | { readonly kind: "waiting" }
  | { readonly kind: "nothing" }
  | { readonly kind: "table" }
  | { readonly kind: "every"; readonly tool: Runs };

/** What the core sends about the agents (src-tauri/src/agents/app.rs, `AgentsView`). */
export interface AgentsView {
  /** The view's number: a view with a lower one is older (src-tauri/src/agents/app.rs). */
  readonly serial: number;
  readonly chosen: boolean;
  readonly agents: readonly Member[];
  readonly offer: Offer;
  readonly tools: readonly ToolRow[];
  readonly team: readonly Member[];
  readonly one: readonly Member[];
  /** What **Add an agent** starts with: no tool while none can be given. */
  readonly next: Member;
}

/** The two starts of screen 5b. */
export type Start = "team" | "one";

/** What a start did (src-tauri/src/agents/roster.rs, `Started`). */
export type Started = "created" | "alreadyChosen" | "cantCreate" | "notSaved";

const isRuns = (value: unknown): value is Runs =>
  value === "claudeCode" || value === "codex";

const record = (value: unknown): Record<string, unknown> | null =>
  typeof value === "object" && value !== null && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : null;

function readLook(value: unknown): Look | null {
  const look = record(value);
  if (look === null) return null;
  const { character, colour } = look;
  if (
    typeof character !== "number" ||
    !Number.isInteger(character) ||
    character < 1 ||
    character > 8
  ) {
    return null;
  }
  if (typeof colour !== "string" || !HUES.has(colour)) return null;
  return { character, colour };
}

/** The members of a list, or null when one isn't a member; `toolless` lets a member have no tool. */
function readMembers(
  value: unknown,
  toolless: boolean,
): readonly Member[] | null {
  if (!Array.isArray(value)) return null;
  const read: Member[] = [];
  for (const each of value as unknown[]) {
    const member = record(each);
    if (member === null) return null;
    const { name, role, tool } = member;
    const look = readLook(member.look);
    if (typeof name !== "string" || typeof role !== "string" || look === null)
      return null;
    if (!isRuns(tool) && !(toolless && tool === null)) return null;
    read.push({ name, role, tool, look });
  }
  return read;
}

function readOffer(value: unknown): Offer | null {
  const offer = record(value);
  if (offer === null) return null;
  const { kind, tool } = offer;
  if (kind === "waiting" || kind === "nothing" || kind === "table")
    return { kind };
  if (kind === "every" && isRuns(tool)) return { kind, tool };
  return null;
}

/** The agents' view the core sent, or null when the page can't read it. */
export function readAgents(value: unknown): AgentsView | null {
  const view = record(value);
  if (
    view === null ||
    typeof view.chosen !== "boolean" ||
    typeof view.serial !== "number" ||
    !Number.isSafeInteger(view.serial)
  ) {
    return null;
  }
  const agents = readMembers(view.agents, false);
  const offer = readOffer(view.offer);
  const tools = readRows(view.tools);
  const team = readMembers(view.team, true);
  const one = readMembers(view.one, true);
  const next = readMembers([view.next], true)?.[0];
  if (
    agents === null ||
    offer === null ||
    tools === null ||
    team === null ||
    one === null ||
    next === undefined
  ) {
    return null;
  }
  return {
    serial: view.serial,
    chosen: view.chosen,
    agents,
    offer,
    tools,
    team,
    one,
    next,
  };
}

/** The event that carries the agents' view (src-tauri/src/agents/app.rs, `AGENTS_EVENT`). */
const AGENTS_EVENT = "agents";

/**
 * The agents' view, "asking" before the core has answered, or "failed" when it gave none the page can read. The page
 * listens for the core's view before it asks, so no change is missed. It drops a view numbered lower than the one it
 * shows, as the answer to its ask can be once a change has told it a newer view, or a view built before another but
 * sent after it. A view that can't be read later leaves the last one.
 */
export function useAgents(): AgentsView | "asking" | "failed" {
  const [agents, setAgents] = useState<AgentsView | "asking" | "failed">(
    "asking",
  );

  useEffect(() => {
    let stopped = false;
    let told = false;
    let stopListening: UnlistenFn | undefined;
    const take = (value: unknown) => {
      const read = readAgents(value);
      if (read === null)
        throw new Error("The core sent agents the page can't read.");
      setAgents((shown) =>
        typeof shown === "object" && shown.serial > read.serial ? shown : read,
      );
    };

    listen<unknown>(AGENTS_EVENT, (event) => {
      if (stopped) return;
      try {
        take(event.payload);
        told = true;
      } catch (error) {
        console.error("Could not show the agents.", error);
      }
    })
      .then((stop) => {
        if (stopped) {
          stop();
          return;
        }
        stopListening = stop;
        return invoke<unknown>("agents").then((answer) => {
          if (!stopped) take(answer);
        });
      })
      .catch((error: unknown) => {
        console.error("Could not show the agents.", error);
        if (!stopped && !told) setAgents("failed");
      });

    return () => {
      stopped = true;
      stopListening?.();
    };
  }, []);

  return agents;
}

const STARTED: ReadonlySet<string> = new Set<Started>([
  "created",
  "alreadyChosen",
  "cantCreate",
  "notSaved",
]);

/**
 * Asks the core to create the agents of `start`. Null when the core gave no answer the page can read, which the page
 * takes as nothing created. The core shows the alert of a failed save itself.
 */
export async function startAgents(start: Start): Promise<Started | null> {
  try {
    const answer = await invoke<unknown>("start_agents", { start });
    if (typeof answer === "string" && STARTED.has(answer))
      return answer as Started;
    console.error("The core sent a start the page can't read.", answer);
  } catch (error) {
    console.error("Could not start the agents.", error);
  }
  return null;
}

/** The longest name and role, in characters, once the spaces at their ends are dropped (src-tauri/src/agents/roster.rs). */
export const NAME_LIMIT = 40;
export const ROLE_LIMIT = 80;

/** Whether an agent can be given a tool in this state: found and runnable, also signed out (src-tauri/src/agents/offer.rs). */
export const canBeGiven = (state: Shown) =>
  state === "ready" || state === "signedOut" || state === "found";

/** The agent whose name `name` is once its ends' spaces are dropped, ignoring case, other than `except`, if any. */
export function namedLike(
  agents: readonly Member[],
  name: string,
  except: string | null,
): Member | undefined {
  const fold = (value: string) =>
    value.toLowerCase().toUpperCase().toLowerCase();
  const wanted = fold(name.trim());
  return agents.find(
    (agent) => agent.name !== except && fold(agent.name) === wanted,
  );
}

/** What a change in Settings › Agents did (src-tauri/src/agents/roster.rs, `Changed`). */
export type Changed = "saved" | "refused" | "notSaved";

/** What a removal did (src-tauri/src/agents/app.rs, `Removed`). */
export type Removed = "removed" | "cancelled" | "notSaved" | "gone";

const CHANGED: ReadonlySet<string> = new Set<Changed>([
  "saved",
  "refused",
  "notSaved",
]);
const REMOVED: ReadonlySet<string> = new Set<Removed>([
  "removed",
  "cancelled",
  "notSaved",
  "gone",
]);

/** Sends `command` and gives its answer when it is one of `known`, else null, which the page takes as nothing done. */
async function ask<T extends string>(
  command: string,
  args: Record<string, unknown>,
  known: ReadonlySet<string>,
): Promise<T | null> {
  try {
    const answer = await invoke<unknown>(command, args);
    if (typeof answer === "string" && known.has(answer)) return answer as T;
    console.error(
      `The core sent an answer to ${command} the page can't read.`,
      answer,
    );
  } catch (error) {
    console.error(`Could not ${command.replaceAll("_", " ")}.`, error);
  }
  return null;
}

/** Renames the agent `name` to `to`. The core shows the alert of a failed save itself, here and below. */
export const renameAgent = (name: string, to: string) =>
  ask<Changed>("rename_agent", { name, to }, CHANGED);

/** Gives the agent `name` the tool `tool`. */
export const setAgentTool = (name: string, tool: Runs) =>
  ask<Changed>("set_agent_tool", { name, tool }, CHANGED);

/** Adds an agent with the look the core picks. */
export const addAgent = (name: string, role: string, tool: Runs) =>
  ask<Changed>("add_agent", { name, role, tool }, CHANGED);

/** Asks in a native alert whether to remove the agent `name`, and removes it on Remove. */
export const removeAgent = (name: string) =>
  ask<Removed>("remove_agent", { name }, REMOVED);
