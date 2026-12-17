// BD-010: Settings › Agents. One row per agent with Rename, its tool menu and Remove…, then Add an agent.
import {
  type KeyboardEvent,
  type RefObject,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";

import {
  addAgent,
  type AgentsView,
  canBeGiven,
  type Member,
  NAME_LIMIT,
  namedLike,
  removeAgent,
  renameAgent,
  ROLE_LIMIT,
  setAgentTool,
} from "../agents.ts";
import type { Runs, ToolRow } from "../coding-tools.ts";
import { Face } from "../face.tsx";
import { nameStyle, toolWords } from "../who-works.tsx";
import { type OpenAt, openSettingsTo } from "./open-at.ts";

/** A face in a row, as the design draws it (design §4, "Settings › Agents"). */
const FACE_SIZE = 26;

const GIVEN_TOOLS: readonly Runs[] = ["claudeCode", "codex"];

/** The one edit open in the section: a rename of one agent, or a new agent's row. */
type Edit =
  | { readonly kind: "rename"; readonly name: string; readonly text: string }
  | {
      readonly kind: "add";
      readonly name: string;
      readonly role: string;
      readonly tool: Runs | null;
    };

/**
 * Where focus goes once the section has drawn what it waits for: the field of the open edit, an agent's Rename, Add an
 * agent, or, after a removal, the row that followed the removed one once that has gone.
 */
type FocusTo =
  | { readonly kind: "editText" }
  | { readonly kind: "rename"; readonly name: string }
  | { readonly kind: "add" }
  | {
      readonly kind: "afterRemoval";
      readonly name: string;
      readonly at: number;
    };

/** A tool menu's choice: the tool, in 5b's chip words, and whether an agent can be given it now. */
interface Choice {
  readonly tool: Runs;
  readonly words: string;
  readonly given: boolean;
}

/** The tools an agent with `own` can be given, plus its own tool even when it can't be given. */
function choicesFor(
  tools: readonly ToolRow[],
  own: Runs | null,
): readonly Choice[] {
  return GIVEN_TOOLS.flatMap((tool) => {
    const state =
      tools.find((row) => row.tool === tool)?.state ?? ("checking" as const);
    const given = canBeGiven(state);
    return given || tool === own
      ? [{ tool, words: toolWords({ tool, state }), given }]
      : [];
  });
}

/** A name field's check: the name with its ends' spaces dropped, and the agent that has it, ignoring case. */
function checkName(
  agents: readonly Member[],
  text: string,
  except: string | null,
) {
  const name = text.trim();
  const usedBy = namedLike(agents, name, except);
  return { name, usedBy, ok: name !== "" && usedBy === undefined };
}

/** The new row's check: its name's, and whether its tool can be given. Add and Return both go by `ready`. */
function checkNew(view: AgentsView, name: string, tool: Runs | null) {
  const check = checkName(view.agents, name, null);
  const given = choicesFor(view.tools, tool).some(
    (choice) => choice.tool === tool && choice.given,
  );
  return { check, ready: check.ok && given };
}

/** The new row's start: the next member the core offers, with its tool. */
const newRow = (view: AgentsView): Edit => ({
  kind: "add",
  name: view.next.name,
  role: view.next.role,
  tool: view.next.tool,
});

/** Whether a new agent can be added now: once both tools have answered and one of them can be given. */
const canAdd = (view: AgentsView | null) =>
  view !== null && (view.offer.kind === "table" || view.offer.kind === "every");

/**
 * The Agents section. It shows the core's view of the agents, and asks the core for each change, which answers once the
 * change is saved or not; the core shows the alerts itself. One edit is open at a time. `addRequest` opens a new row,
 * each time it is a new request.
 */
export function AgentsSection({
  agents,
  sectionRef,
  addRequest,
}: {
  readonly agents: AgentsView | "asking" | "failed";
  readonly sectionRef: RefObject<HTMLElement | null>;
  readonly addRequest: OpenAt | null;
}) {
  const view = typeof agents === "object" ? agents : null;
  const titleId = useId();
  const [edit, setEdit] = useState<Edit | null>(null);
  const [focusTo, setFocusTo] = useState<FocusTo | null>(null);
  /** A change of the open edit is with the core: Return and Save wait for its answer. */
  const [pending, setPending] = useState<Edit | null>(null);
  const [refused, setRefused] = useState<Edit | null>(null);
  const saving = edit !== null && pending === edit;
  const current = useRef<Edit | null>(null);
  useLayoutEffect(() => {
    current.current = edit;
  }, [edit]);
  /** The agents whose removal question is open, so a second press doesn't ask again. */
  const removing = useRef(new Set<string>());
  const addButton = useRef<HTMLButtonElement>(null);

  // A request to open at a new row opens one, as React's derived state is kept; Settings then moves focus into it.
  const [seenRequest, setSeenRequest] = useState<OpenAt | null>(null);
  if (addRequest !== seenRequest && (addRequest === null || canAdd(view))) {
    setSeenRequest(addRequest);
    if (addRequest !== null && view !== null && canAdd(view)) {
      setEdit(newRow(view));
      setFocusTo({ kind: "editText" });
    }
  }

  // Focus moves once what it goes to is drawn: a renamed agent's row may come with a later view than the answer, and a
  // removed row may go before or after the answer.
  useLayoutEffect(() => {
    if (focusTo === null) return;
    const section = sectionRef.current;
    const renameOf = (name: string) =>
      [...(section?.querySelectorAll<HTMLElement>("[data-rename]") ?? [])].find(
        (button) => button.dataset.rename === name,
      );
    let target: HTMLElement | null | undefined = null;
    switch (focusTo.kind) {
      case "editText":
        target = section?.querySelector<HTMLElement>("[data-edit-name]");
        break;
      case "rename":
        target = renameOf(focusTo.name);
        break;
      case "add":
        target = addButton.current;
        break;
      case "afterRemoval": {
        const list = view?.agents ?? [];
        if (list.some((agent) => agent.name === focusTo.name)) return;
        const next = list[focusTo.at];
        target = next
          ? (renameOf(next.name) ??
            section?.querySelector<HTMLElement>("[data-edit-name]"))
          : addButton.current;
        break;
      }
    }
    if (!target) return;
    target.focus();
    setFocusTo(null);
  }, [focusTo, view, sectionRef]);

  const open = (next: Edit) => {
    setEdit(next);
    setFocusTo({ kind: "editText" });
  };

  const close = (focus: FocusTo) => {
    setEdit(null);
    setFocusTo(focus);
  };

  const finish = (answer: string | null, focus: FocusTo) => {
    setPending((active) => (active === edit ? null : active));
    if (current.current !== edit) return;
    if (answer === "refused") {
      setRefused(edit);
      setFocusTo({ kind: "editText" });
    } else close(focus);
  };

  const rename = async (name: string, text: string) => {
    if (view === null || saving) return;
    const check = checkName(view.agents, text, name);
    if (!check.ok) return;
    setPending(edit);
    const answer = await renameAgent(name, check.name);
    finish(answer, {
      kind: "rename",
      name: answer === "saved" ? check.name : name,
    });
  };

  const add = async (name: string, role: string, tool: Runs | null) => {
    if (view === null || saving || tool === null) return;
    const { check, ready } = checkNew(view, name, tool);
    if (!ready) return;
    setPending(edit);
    const answer = await addAgent(check.name, role.trim(), tool);
    finish(answer, { kind: "add" });
  };

  const remove = async (name: string, at: number) => {
    if (removing.current.has(name)) return;
    removing.current.add(name);
    const answer = await removeAgent(name);
    removing.current.delete(name);
    if (answer === "removed") {
      setEdit((active) =>
        active?.kind === "rename" && active.name === name ? null : active,
      );
    }
    if (answer === "removed" || answer === "gone") {
      setFocusTo({ kind: "afterRemoval", name, at });
    }
  };

  const adding = edit?.kind === "add" ? edit : null;
  const addOff = !canAdd(view);
  const list = view?.agents ?? [];
  if (
    view !== null &&
    edit?.kind === "rename" &&
    !list.some((agent) => agent.name === edit.name)
  ) {
    const name = edit.text.trim();
    if (saving && list.some((agent) => agent.name === name)) {
      setFocusTo({ kind: "rename", name });
    }
    setEdit(null);
  }

  return (
    <section
      ref={sectionRef}
      className="glass-card settings-card"
      aria-labelledby={titleId}
      onKeyDown={
        edit
          ? editKeys(null, () =>
              close(
                edit.kind === "add"
                  ? { kind: "add" }
                  : { kind: "rename", name: edit.name },
              ),
            )
          : undefined
      }
    >
      <h2 id={titleId} className="settings-card-title" tabIndex={-1}>
        Agents
      </h2>
      {view !== null && list.length === 0 && adding === null && (
        <p className="agent-empty">No agents yet</p>
      )}
      {(list.length > 0 || adding !== null) && (
        <ul className="agent-rows">
          {list.map((agent, at) => (
            <AgentRow
              key={agent.name}
              agent={agent}
              agents={list}
              tools={view?.tools ?? []}
              renaming={
                edit?.kind === "rename" && edit.name === agent.name
                  ? edit.text
                  : null
              }
              saving={saving}
              onRename={() =>
                open({ kind: "rename", name: agent.name, text: agent.name })
              }
              onType={(text) =>
                setEdit({ kind: "rename", name: agent.name, text })
              }
              onSave={(text) => void rename(agent.name, text)}
              onCancel={() => close({ kind: "rename", name: agent.name })}
              onRemove={() => void remove(agent.name, at)}
            />
          ))}
          {adding !== null && view !== null && (
            <NewRow
              edit={adding}
              view={view}
              saving={saving}
              onChange={setEdit}
              onAdd={() => void add(adding.name, adding.role, adding.tool)}
              onCancel={() => close({ kind: "add" })}
            />
          )}
        </ul>
      )}
      {edit && refused === edit && (
        <p className="agent-used" role="alert">
          Check the name and coding tool. This change was refused.
        </p>
      )}
      <div className="agent-foot">
        <button
          ref={addButton}
          type="button"
          className="agent-button"
          aria-disabled={addOff || undefined}
          onClick={() => {
            if (view !== null && !addOff) open(newRow(view));
          }}
        >
          Add an agent
        </button>
        {view?.offer.kind === "nothing" && (
          <button
            type="button"
            className="agent-link"
            onClick={() => openSettingsTo({ section: "codingTools" })}
          >
            Install Claude Code or Codex first
          </button>
        )}
      </div>
    </section>
  );
}

/** Esc cancels an edit and Settings stays open; Return in a field saves it. */
function editKeys(onSave: (() => void) | null, onCancel: () => void) {
  return (event: KeyboardEvent<HTMLElement>) => {
    if (
      event.defaultPrevented ||
      event.metaKey ||
      event.ctrlKey ||
      event.altKey
    )
      return;
    if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) {
      event.stopPropagation();
      return;
    }
    if (event.key === "Escape") {
      event.preventDefault();
      onCancel();
    } else if (
      onSave &&
      event.key === "Enter" &&
      event.target instanceof HTMLInputElement
    ) {
      event.preventDefault();
      onSave();
    }
  };
}

/** The line under a name that another agent has, which the field names as its description. */
function UsedLine({
  id,
  usedBy,
}: {
  readonly id: string;
  readonly usedBy: Member;
}) {
  return (
    <p id={id} className="agent-used">
      {`An agent named ${usedBy.name} exists`}
    </p>
  );
}

/** A coding tool menu: its choices in 5b's chip words, off when no tool can be given. */
function ToolMenu({
  label,
  choices,
  value,
  onChoose,
}: {
  readonly label: string;
  readonly choices: readonly Choice[];
  readonly value: Runs | null;
  readonly onChoose: (tool: Runs) => void;
}) {
  return (
    <select
      className="agent-tool"
      aria-label={label}
      value={value ?? ""}
      disabled={!choices.some((choice) => choice.given)}
      onChange={(event) => {
        const chosen = choices.find(
          (choice) => choice.tool === event.target.value,
        );
        if (chosen) onChoose(chosen.tool);
      }}
    >
      {choices.map((choice) => (
        <option key={choice.tool} value={choice.tool}>
          {choice.words}
        </option>
      ))}
    </select>
  );
}

function AgentRow({
  agent,
  agents,
  tools,
  renaming,
  saving,
  onRename,
  onType,
  onSave,
  onCancel,
  onRemove,
}: {
  readonly agent: Member;
  readonly agents: readonly Member[];
  readonly tools: readonly ToolRow[];
  /** The name being typed while this agent is renamed, else null. */
  readonly renaming: string | null;
  readonly saving: boolean;
  readonly onRename: () => void;
  readonly onType: (text: string) => void;
  readonly onSave: (text: string) => void;
  readonly onCancel: () => void;
  readonly onRemove: () => void;
}) {
  const usedId = useId();
  const check =
    renaming === null ? null : checkName(agents, renaming, agent.name);
  return (
    <li
      className="agent-row"
      data-agent=""
      onKeyDown={
        renaming === null
          ? undefined
          : editKeys(() => onSave(renaming), onCancel)
      }
    >
      <Face look={agent.look} size={FACE_SIZE} />
      <span className="agent-text">
        {renaming === null ? (
          <span className="agent-name" style={nameStyle(agent.look)}>
            {agent.name}
          </span>
        ) : (
          <input
            className="agent-field"
            aria-label={`Name for ${agent.name}`}
            aria-describedby={check?.usedBy ? usedId : undefined}
            maxLength={NAME_LIMIT}
            value={renaming}
            data-edit-name=""
            onChange={(event) => onType(event.target.value)}
          />
        )}
        <span className="agent-role">{agent.role}</span>
        {check?.usedBy && <UsedLine id={usedId} usedBy={check.usedBy} />}
      </span>
      {renaming === null ? (
        <button
          type="button"
          className="agent-button"
          aria-label={`Rename ${agent.name}`}
          data-rename={agent.name}
          onClick={onRename}
        >
          Rename
        </button>
      ) : (
        <span className="agent-actions">
          <button
            type="button"
            className="agent-button"
            disabled={!check?.ok || saving}
            onClick={() => onSave(renaming)}
          >
            Save
          </button>
          <button type="button" className="agent-button" onClick={onCancel}>
            Cancel
          </button>
        </span>
      )}
      <ToolMenu
        label={`Coding tool for ${agent.name}`}
        choices={choicesFor(tools, agent.tool)}
        value={agent.tool}
        onChoose={(tool) => {
          if (tool !== agent.tool) void setAgentTool(agent.name, tool);
        }}
      />
      <button
        type="button"
        className="agent-button"
        aria-label={`Remove ${agent.name}`}
        onClick={onRemove}
      >
        Remove…
      </button>
    </li>
  );
}

/** The new agent's row: its name, role and tool, the look it will get, and Add and Cancel. */
function NewRow({
  edit,
  view,
  saving,
  onChange,
  onAdd,
  onCancel,
}: {
  readonly edit: Extract<Edit, { kind: "add" }>;
  readonly view: AgentsView;
  readonly saving: boolean;
  readonly onChange: (edit: Edit) => void;
  readonly onAdd: () => void;
  readonly onCancel: () => void;
}) {
  const usedId = useId();
  const { check, ready } = checkNew(view, edit.name, edit.tool);
  const choices = choicesFor(view.tools, edit.tool);
  return (
    <li
      className="agent-row agent-row-new"
      onKeyDown={editKeys(onAdd, onCancel)}
    >
      <Face look={view.next.look} size={FACE_SIZE} />
      <span className="agent-text">
        <input
          className="agent-field"
          aria-label="Name"
          aria-describedby={check.usedBy ? usedId : undefined}
          maxLength={NAME_LIMIT}
          value={edit.name}
          data-edit-name=""
          data-new-name=""
          onChange={(event) => onChange({ ...edit, name: event.target.value })}
        />
        <input
          className="agent-field"
          aria-label="Role"
          maxLength={ROLE_LIMIT}
          value={edit.role}
          onChange={(event) => onChange({ ...edit, role: event.target.value })}
        />
        {check.usedBy && <UsedLine id={usedId} usedBy={check.usedBy} />}
      </span>
      <ToolMenu
        label="Coding tool for the new agent"
        choices={choices}
        value={edit.tool}
        onChoose={(tool) => onChange({ ...edit, tool })}
      />
      <button
        type="button"
        className="agent-button"
        disabled={!ready || saving}
        onClick={onAdd}
      >
        Add
      </button>
      <button type="button" className="agent-button" onClick={onCancel}>
        Cancel
      </button>
    </li>
  );
}
