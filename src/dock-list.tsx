// Each icon's own entry, as in first-run.tsx.
import { CodeIcon } from "@phosphor-icons/react/Code";
import { EyeIcon } from "@phosphor-icons/react/Eye";
import { GitBranchIcon } from "@phosphor-icons/react/GitBranch";
import { GitPullRequestIcon } from "@phosphor-icons/react/GitPullRequest";
import { LightningIcon } from "@phosphor-icons/react/Lightning";
import { PlusIcon } from "@phosphor-icons/react/Plus";
import {
  type FocusEvent,
  type KeyboardEvent,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";

import { focusWithRing } from "./focus-ring.ts";
import { folderStateOf } from "./folder-state.ts";
import { letterOf } from "./letter.ts";
import { type Place, PLACES } from "./places.ts";
import { type Busy, type Listed, send } from "./repositories.ts";

const ADD = "Add a repository";
const ADD_HELP = "A git repository on this Mac. Your repositories show here.";

/** The short progress line of a folder being added (decision 0004). */
const STEPS: Record<Busy["step"], string> = {
  adding: "Adding…",
  settingUp: "Setting up git…",
};

/**
 * An item's tooltip: its name, its folder's path when another repository has the same name, and its branch, whole
 * where the line under the name gives way (BD-007). In the narrow dock it says when the folder is gone or refused, in
 * the branch's place.
 */
function tooltipOf(
  repository: Listed,
  repositories: Listed[],
  narrow: boolean,
): string {
  const shared = repositories.some(
    (other) => other !== repository && other.name === repository.name,
  );
  const lines = shared ? [repository.name, repository.path] : [repository.name];
  const state = folderStateOf(repository);
  if (state) {
    if (narrow) lines.push(state.words);
  } else if (repository.branch !== null) {
    lines.push(repository.branch);
  }
  return lines.join("\n");
}

/**
 * An item's VoiceOver label: its name, then its branch, as design §8's "docs-site, on main" (BD-007). In the narrow
 * dock a folder that is gone or refused says so in the branch's place; in the full dock its words describe the item.
 */
function labelOf(repository: Listed, narrow: boolean): string {
  const state = folderStateOf(repository);
  if (state) {
    return narrow ? `${repository.name}, ${state.words}` : repository.name;
  }
  return repository.branch === null
    ? repository.name
    : `${repository.name}, on ${repository.branch}`;
}

/**
 * Marks the list as scrolling while its items are taller than its room. Only then does the style sheet make it a scroll
 * view, which cuts off what lies outside it: while every item fits, the open item's glass shadow shows whole.
 */
function markScrolling(list: HTMLElement) {
  list.toggleAttribute("data-scrolls", list.scrollHeight > list.clientHeight);
}

/** Each place's icon in the open card (decision 0007). */
const ICONS: Record<Place, typeof EyeIcon> = {
  overview: EyeIcon,
  "pull-requests": GitPullRequestIcon,
  code: CodeIcon,
  "agents-at-work": LightningIcon,
  branches: GitBranchIcon,
};

/** The rows ↑ and ↓ pass through, in the order they show: every row but a folder being added. */
const ROWS = '[role="treeitem"]:not([aria-disabled="true"])';

/** Names a row: a repository's by its place in the list, a place's by its name for the core. */
type RowKey = `repository:${number}` | `place:${Place}`;

/**
 * Where Tab enters the list: the row that last had focus, while the repository open as it took focus stays open and the
 * row shows.
 */
interface TabStop {
  key: RowKey;
  open: number | null;
}

/** Whether focus has left the page's controls: it is on the page itself, or nowhere. */
const focusLost = () =>
  document.activeElement === null || document.activeElement === document.body;

/**
 * The dock above its foot (BD-003): the Repositories label, the list, and the Add card on first run or the Add row
 * under the items. In the narrow dock each item is its glyph alone, named by its label and tooltip, and the Add
 * control is its icon. When the first repository is added, first run goes, and with it Choose folder… if it had
 * focus: focus then moves to the open repository.
 *
 * BD-004 makes the list a tree (decision 0007). The open repository is a glass card in its colour that holds its row
 * and, in the full dock, its five places under it, the current one marked; VoiceOver hears the open repository and the
 * current place as selected. The list is one Tab stop: ↑ and ↓ pass through the repositories and the places, moving
 * focus alone, and Return does what a click does: it opens a repository or chooses a place. When the focused place
 * goes, as the window narrows or another repository opens, focus moves to the open repository; so does focus on any
 * repository's row, as the Repository menu opens another.
 *
 * BD-006: an item whose folder is gone or refused says so under its name, with an icon, or in the narrow dock in its
 * label and tooltip. A right-click on an item, anywhere on the open card included, asks the core for the item's menu.
 * After each removal focus moves to the open item, or to the Add control when none is left.
 *
 * BD-007: every item, the open one too, shows its branch under its name, or the folder's words when it is gone or
 * refused; with neither, its name stands alone. VoiceOver hears the branch after the name, and in the narrow dock the
 * glyph's tooltip and label carry it.
 */
export function DockList({
  repositories,
  open,
  busy,
  narrow,
  place,
  removal,
  onOpen,
  onChoose,
}: {
  repositories: Listed[];
  open: number | null;
  busy: Busy | null;
  narrow: boolean;
  /** The place that shows, marked in the open card. */
  place: Place;
  /** The number of the last removal, which is new for each one. */
  removal: number | null;
  /** Called with its index as the user opens a repository, by a click or Return, the open one included. */
  onOpen: (index: number) => void;
  /** Called as the user chooses a place in the open card, by a click or Return. */
  onChoose: (place: Place) => void;
}) {
  const statusId = useId();
  const openAt = (index: number) => {
    send("open_repository", { index });
    onOpen(index);
  };
  const list = useRef<HTMLUListElement>(null);
  const placesShow = !narrow && open !== null;
  const shown: RowKey[] = repositories.flatMap((_, index) => [
    `repository:${index}` as const,
    ...(placesShow && index === open
      ? PLACES.map(({ id }) => `place:${id}` as const)
      : []),
  ]);
  const [moved, setMoved] = useState<TabStop | null>(null);
  // Once another repository opens, the row that had focus no longer stands for the Tab stop, even when the repository
  // open as it took focus opens again: as when that row opened its own repository with a click or Return, and the
  // Repository menu then went back.
  if (moved !== null && moved.open !== open) setMoved(null);
  const tabStop: RowKey =
    moved !== null && shown.includes(moved.key)
      ? moved.key
      : `repository:${open ?? 0}`;
  /** The row that last had focus, while focus stays in the list. */
  const focusedRow = useRef<HTMLElement | null>(null);
  const empty = repositories.length === 0;
  const wasEmpty = useRef(empty);

  /** Focuses the row Tab enters the list at, with the focus ring when `ring` is set. */
  const focusTabStop = (ring = false) => {
    const row = list.current?.querySelector<HTMLElement>(
      `${ROWS}[tabindex="0"]`,
    );
    if (ring) focusWithRing(row);
    else row?.focus();
  };

  useEffect(() => {
    if (wasEmpty.current && !empty && focusLost()) focusTabStop();
    wasEmpty.current = empty;
  }, [empty]);

  // Focus stays on the row Tab enters the list at, before the change is drawn: a focused row that no longer is it, as
  // when the core opens another repository, hands focus to it, and so does a focused place that goes as the window
  // narrows or another repository opens. When focus moves as another repository opens, as ⌃⌘↑ and ⌃⌘↓ open one, the
  // row shows the focus ring (focus-ring.ts). A removal's move doesn't (BD-006).
  const openPath = open === null ? null : (repositories[open]?.path ?? null);
  const drawn = useRef({ openPath, removal });
  useLayoutEffect(() => {
    const before = drawn.current;
    drawn.current = { openPath, removal };
    const byMenu = before.openPath !== openPath && before.removal === removal;
    const focused = document.activeElement;
    const row = focusedRow.current;
    if (
      focused instanceof HTMLElement &&
      focused.tabIndex !== 0 &&
      focused.matches(ROWS) &&
      list.current?.contains(focused)
    ) {
      focusTabStop(byMenu);
    } else if (row !== null && !row.isConnected && focusLost()) {
      focusTabStop(byMenu);
    }
  });

  // After a removal, the Tab stop and focus move to the open item, or focus to the Add control with none left. The
  // removal the dock first shows was made before, and moves nothing.
  const removalBefore = useRef(removal);
  useEffect(() => {
    if (removal === removalBefore.current) return;
    removalBefore.current = removal;
    setMoved(null);
    const target =
      open === null
        ? list.current?.parentElement?.querySelector<HTMLElement>(
            ".add-card, .add-row",
          )
        : list.current?.querySelectorAll<HTMLElement>(".repository").item(open);
    target?.focus();
  }, [removal, open]);

  // The items' height is checked against the list's room after each change to the list, before it is drawn, and
  // again each time the room changes, as when the window is resized.
  useLayoutEffect(() => {
    if (list.current) markScrolling(list.current);
  });
  useEffect(() => {
    const element = list.current;
    if (!element) return;
    const observer = new ResizeObserver(() => markScrolling(element));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  /** What the row named `key` takes: whether Tab enters the list at it, and, as it takes focus, that Tab enters there. */
  const rowProps = (key: RowKey) => ({
    tabIndex: key === tabStop ? 0 : -1,
    onFocus: (event: FocusEvent<HTMLElement>) => {
      focusedRow.current = event.currentTarget;
      setMoved({ key, open });
    },
  });

  // One key-down prop for the whole list: the scan in src-tauri/tests/menu.rs counts one here (decision 0007).
  function moveOrChoose(event: KeyboardEvent<HTMLUListElement>) {
    const rows = [...event.currentTarget.querySelectorAll<HTMLElement>(ROWS)];
    const at = rows.findIndex((row) => row === event.target);
    const row = rows[at];
    if (!row) return;
    const modified = event.metaKey || event.ctrlKey || event.altKey;
    if (event.key === "Enter") {
      // Return does what a click does. With ⌘, ⌃ or ⌥ held it does nothing, and its default is kept back all the same.
      event.preventDefault();
      if (!modified) row.click();
      return;
    }
    if (modified) return;
    const step =
      event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
    if (step === 0) return;
    event.preventDefault();
    rows[Math.min(Math.max(at + step, 0), rows.length - 1)]?.focus();
  }

  /** Focus that leaves the list for another control leaves no row behind to stand in for. */
  function leave(event: FocusEvent<HTMLUListElement>) {
    const to = event.relatedTarget;
    if (to instanceof Node && !event.currentTarget.contains(to)) {
      focusedRow.current = null;
    }
  }

  const rowsInSet = repositories.length + (busy ? 1 : 0);

  return (
    <>
      {!narrow && (
        <div className="dock-eyebrow" aria-hidden="true">
          Repositories
        </div>
      )}
      <ul
        className="repository-list"
        role="tree"
        aria-label="Repositories"
        ref={list}
        onKeyDown={moveOrChoose}
        onBlur={leave}
      >
        {repositories.map((repository, index) => {
          const state = folderStateOf(repository);
          const status = `${statusId}-${index}`;
          const name = (
            <span className="repository-name">{repository.name}</span>
          );
          // The line under the name: the folder's words, else the branch. The label says either, so VoiceOver skips it.
          const under = state ? (
            <span className="repository-status" id={status} aria-hidden="true">
              <state.Icon aria-hidden="true" size={12} />
              {state.words}
            </span>
          ) : repository.branch !== null ? (
            <span className="repository-branch" aria-hidden="true">
              {repository.branch}
            </span>
          ) : null;
          return (
            // The row and its places are side by side in the card, so a click on a place isn't one on the row, and the
            // row's name is its own; their levels and places in their sets are written out (decision 0007). A
            // right-click anywhere on the item, the open card's places included, asks for the item's menu (BD-006).
            <li
              key={repository.path}
              role="none"
              className={index === open ? "dock-card" : undefined}
              data-colour={index === open ? repository.colour : undefined}
              onContextMenu={(event) => {
                event.preventDefault();
                send("repository_menu", { index });
              }}
            >
              <div
                className="repository"
                role="treeitem"
                aria-label={labelOf(repository, narrow)}
                aria-describedby={!narrow && state ? status : undefined}
                aria-selected={index === open}
                aria-level={1}
                aria-posinset={index + 1}
                aria-setsize={rowsInSet}
                title={tooltipOf(repository, repositories, narrow)}
                onClick={() => openAt(index)}
                {...rowProps(`repository:${index}`)}
              >
                <span
                  className="glyph"
                  data-colour={repository.colour}
                  aria-hidden="true"
                >
                  {letterOf(repository.name)}
                </span>
                {!narrow &&
                  (under ? (
                    <span className="repository-words">
                      {name}
                      {under}
                    </span>
                  ) : (
                    name
                  ))}
              </div>
              {placesShow && index === open && (
                <ul className="dock-places" role="group">
                  {PLACES.map(({ id, name }, at) => {
                    const Icon = ICONS[id];
                    return (
                      <li
                        key={id}
                        className="dock-place"
                        role="treeitem"
                        aria-selected={id === place}
                        aria-level={2}
                        aria-posinset={at + 1}
                        aria-setsize={PLACES.length}
                        onClick={() => onChoose(id)}
                        {...rowProps(`place:${id}`)}
                      >
                        <Icon size={16} aria-hidden="true" />
                        {name}
                      </li>
                    );
                  })}
                </ul>
              )}
            </li>
          );
        })}
        {busy && (
          <li role="none">
            <div
              className="repository repository-busy"
              role="treeitem"
              aria-disabled="true"
              aria-level={1}
              aria-posinset={rowsInSet}
              aria-setsize={rowsInSet}
              title={busy.name}
            >
              <span className="glyph" aria-hidden="true">
                {letterOf(busy.name)}
              </span>
              <span
                className={narrow ? "busy-text visually-hidden" : "busy-text"}
              >
                <span className="busy-name">{busy.name}</span>
                <span className="busy-step">{STEPS[busy.step]}</span>
              </span>
            </div>
          </li>
        )}
      </ul>
      <AddButton firstRun={empty} narrow={narrow} />
    </>
  );
}

/**
 * The Add control, which opens the folder chooser: on first run a card that says what to add, with repositories
 * present a row under them; in the narrow dock either is its icon alone, named by its label and tooltip.
 */
function AddButton({
  firstRun,
  narrow,
}: {
  firstRun: boolean;
  narrow: boolean;
}) {
  const titleId = useId();
  const helpId = useId();
  const kind = firstRun ? "add-card" : "add-row";
  const add = () => send("add_repository");

  if (narrow) {
    return (
      <button
        type="button"
        className={kind}
        aria-label={ADD}
        title={ADD}
        onClick={add}
      >
        <PlusIcon className="add-icon" aria-hidden="true" />
      </button>
    );
  }
  if (firstRun) {
    return (
      <button
        type="button"
        className={kind}
        aria-labelledby={titleId}
        aria-describedby={helpId}
        onClick={add}
      >
        <PlusIcon className="add-icon" aria-hidden="true" />
        <span className="add-card-words">
          <span className="add-card-title" id={titleId}>
            {ADD}
          </span>
          <span className="add-card-help" id={helpId}>
            {ADD_HELP}
          </span>
        </span>
      </button>
    );
  }
  return (
    <button type="button" className={kind} onClick={add}>
      <PlusIcon className="add-icon" aria-hidden="true" />
      <span className="add-row-label">{ADD}</span>
    </button>
  );
}
