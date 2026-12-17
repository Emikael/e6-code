import { CaretLeftIcon } from "@phosphor-icons/react/CaretLeft";
import { KeyboardIcon } from "@phosphor-icons/react/Keyboard";
import { SunIcon } from "@phosphor-icons/react/Sun";
import { TerminalWindowIcon } from "@phosphor-icons/react/TerminalWindow";
import { UsersThreeIcon } from "@phosphor-icons/react/UsersThree";
import { invoke } from "@tauri-apps/api/core";
import {
  type ReactNode,
  type RefObject,
  useEffect,
  useId,
  useRef,
  useState,
  useSyncExternalStore,
} from "react";

import type { AgentsView } from "../agents.ts";
import {
  THEME_LABELS,
  type ThemeChoice,
  type ThemeStore,
} from "../theme/appearance.ts";
import { AgentsSection } from "./Agents.tsx";
import { CodingToolsSection } from "./CodingTools.tsx";
import type { OpenAt } from "./open-at.ts";

/** A shortcut from the app's own menu, as the core lists it (src-tauri/src/menu.rs, `shortcuts`). */
interface Shortcut {
  readonly name: string;
  readonly group: Group;
  readonly keys: readonly string[];
}

type Group = "app" | "repositories";

const GROUPS: readonly { readonly id: Group; readonly label: string }[] = [
  { id: "app", label: "App" },
  { id: "repositories", label: "Repositories" },
];

/** The one row that isn't from the menu: Esc closes Settings, as it closes a sheet. */
const CLOSE_ROW: Shortcut = {
  name: "Close settings",
  group: "app",
  keys: ["Esc"],
};

const MENU_BAR_LINE = "Shortcuts with a menu item are also in the menu bar";

const THEME_CHOICES: readonly ThemeChoice[] = ["system", "light", "dark"];

type Section = "appearance" | "agents" | "codingTools" | "shortcuts";

/** The section a request to open Settings marks. */
const sectionOf = (at: OpenAt): Section =>
  "section" in at ? at.section : "newAgent" in at ? "agents" : "codingTools";

/**
 * Marks the page as scrolling while its cards are taller than its room. Only then does the style sheet make it a scroll
 * view, which cuts off what lies outside it: while both cards fit, their glass shadows show whole.
 *
 * The cards fit while the last one ends inside the page's padding box; the bottom padding doesn't count. The test
 * measures where the last card ends, with the page's scroll added back, not the page's scroll height: WebKit counts the
 * bottom padding in that height only while the page is a scroll view, so the answer would depend on the mark itself.
 */
function markScrolling(page: HTMLElement) {
  const last = page.lastElementChild;
  const top = page.getBoundingClientRect().top + page.clientTop;
  const needed = last
    ? last.getBoundingClientRect().bottom - top + page.scrollTop
    : 0;
  const scrolls = Math.round(needed) > page.clientHeight;
  page.toggleAttribute("data-scrolls", scrolls);
}

/**
 * Settings (BD-005, screen 7): the heading, the list of the sections, and one scrolling page that holds them: Appearance,
 * Agents (BD-010), Coding tools (BD-009) and Keyboard shortcuts. Focus moves into it when it opens. It takes focus
 * itself, so a click on a blank part keeps focus inside the app, where the shell hears Esc. The back button carries
 * `back`: the open repository's name, or "Back" with none. With `at`, it opens at that place: a tool's row, a section's
 * heading, or a new agent's row with focus in its name field. It moves there again each time `at` changes.
 */
export function Settings({
  theme,
  back,
  at = null,
  agents = "asking",
  onClose,
}: {
  readonly theme: ThemeStore;
  readonly back: string;
  readonly at?: OpenAt | null;
  readonly agents?: AgentsView | "asking" | "failed";
  readonly onClose: () => void;
}) {
  const root = useRef<HTMLElement>(null);
  const appearance = useRef<HTMLElement>(null);
  const agentsSection = useRef<HTMLElement>(null);
  const codingTools = useRef<HTMLElement>(null);
  const shortcuts = useRef<HTMLElement>(null);
  const page = useRef<HTMLDivElement>(null);
  const [marked, setMarked] = useState<Section>(
    at === null ? "appearance" : sectionOf(at),
  );
  const titleId = useId();
  // Each request to open at a place marks its section in the list, as React's derived state is kept.
  const [cancelled, setCancelled] = useState<OpenAt | null>(null);
  const [markedFor, setMarkedFor] = useState(at);
  if (at !== markedFor) {
    setMarkedFor(at);
    if (at !== null) setMarked(sectionOf(at));
  }

  // The cards' height is checked against the page's room when Settings opens, and again each time the room or a card
  // changes size, as when the window is resized or the shortcut list arrives.
  useEffect(() => {
    const element = page.current;
    if (!element) return;
    markScrolling(element);
    const observer = new ResizeObserver(() => markScrolling(element));
    observer.observe(element);
    for (const card of element.children) observer.observe(card);
    return () => observer.disconnect();
  }, []);

  // Focus moves to the root as Settings opens, or to the place it was opened at, which is brought into view: a tool's
  // row, a new agent's name field, which Agents shows in the same render, or else the section's heading. This runs
  // after the sections' own effects, so nothing takes focus back.
  useEffect(() => {
    if (at === null) {
      root.current?.focus();
      return;
    }
    const section =
      sectionOf(at) === "agents" ? agentsSection.current : codingTools.current;
    const place =
      "tool" in at
        ? section?.querySelector<HTMLElement>(`[data-tool="${at.tool}"]`)
        : "newAgent" in at
          ? section?.querySelector<HTMLElement>("[data-new-name]")
          : null;
    section?.scrollIntoView({ block: "start" });
    place?.scrollIntoView({ block: "nearest" });
    (place ?? section?.querySelector("h2"))?.focus({ preventScroll: true });
  }, [at]);

  const choose = (section: Section, target: RefObject<HTMLElement | null>) => {
    if (section !== "agents") setCancelled(at);
    setMarked(section);
    target.current?.scrollIntoView({ block: "start" });
  };

  return (
    <section
      ref={root}
      className="settings"
      tabIndex={-1}
      aria-labelledby={titleId}
    >
      <header className="settings-head">
        <button type="button" className="back-button" onClick={onClose}>
          <CaretLeftIcon aria-hidden="true" data-icon="back" size={13} />
          <span className="back-name">{back}</span>
        </button>
        <div>
          <h1 id={titleId} className="settings-title">
            Settings
          </h1>
          <p className="settings-subtitle">E6 Code on this Mac</p>
        </div>
      </header>
      <div className="settings-body">
        <nav aria-label="Settings sections" className="glass-card section-list">
          <SectionEntry
            icon={<SunIcon aria-hidden="true" size={16} />}
            marked={marked === "appearance"}
            onChoose={() => choose("appearance", appearance)}
          >
            Appearance
          </SectionEntry>
          <SectionEntry
            icon={<UsersThreeIcon aria-hidden="true" size={16} />}
            marked={marked === "agents"}
            onChoose={() => choose("agents", agentsSection)}
          >
            Agents
          </SectionEntry>
          <SectionEntry
            icon={<TerminalWindowIcon aria-hidden="true" size={16} />}
            marked={marked === "codingTools"}
            onChoose={() => choose("codingTools", codingTools)}
          >
            Coding tools
          </SectionEntry>
          <SectionEntry
            icon={<KeyboardIcon aria-hidden="true" size={16} />}
            marked={marked === "shortcuts"}
            onChoose={() => choose("shortcuts", shortcuts)}
          >
            Keyboard shortcuts
          </SectionEntry>
        </nav>
        <div ref={page} className="settings-page">
          <AppearanceSection theme={theme} sectionRef={appearance} />
          <AgentsSection
            agents={agents}
            sectionRef={agentsSection}
            addRequest={
              at !== cancelled && at !== null && "newAgent" in at ? at : null
            }
          />
          <CodingToolsSection sectionRef={codingTools} />
          <ShortcutsSection sectionRef={shortcuts} />
        </div>
      </div>
    </section>
  );
}

function SectionEntry({
  icon,
  marked,
  onChoose,
  children,
}: {
  readonly icon: ReactNode;
  readonly marked: boolean;
  readonly onChoose: () => void;
  readonly children: string;
}) {
  return (
    <button
      type="button"
      className="section-entry"
      aria-current={marked ? "true" : undefined}
      onClick={onChoose}
    >
      {icon}
      {children}
    </button>
  );
}

function AppearanceSection({
  theme,
  sectionRef,
}: {
  readonly theme: ThemeStore;
  readonly sectionRef: RefObject<HTMLElement | null>;
}) {
  const state = useSyncExternalStore(theme.subscribe, theme.get);
  const titleId = useId();
  const name = useId();

  return (
    <section
      ref={sectionRef}
      className="glass-card settings-card"
      aria-labelledby={titleId}
    >
      <h2 id={titleId} className="settings-card-title">
        Appearance
      </h2>
      <fieldset className="theme-tiles">
        <legend className="settings-card-subtitle">Theme</legend>
        <div className="theme-tile-row">
          {THEME_CHOICES.map((choice) => (
            <label key={choice} className="theme-tile">
              <ThemePreview choice={choice} />
              <span className="theme-tile-label">
                <input
                  type="radio"
                  className="theme-radio"
                  name={name}
                  value={choice}
                  checked={state.choice === choice}
                  onChange={() => theme.choose(choice)}
                  aria-label={
                    choice === "system"
                      ? `System, follows macOS, now ${state.macos}`
                      : undefined
                  }
                />
                {THEME_LABELS[choice]}
              </span>
            </label>
          ))}
        </div>
      </fieldset>
      <p className="theme-line">Follows macOS. Now {state.macos}.</p>
    </section>
  );
}

/**
 * A small window in a theme: its background, a sidebar and a card, drawn from the shared set for that theme. System
 * shows half light and half dark.
 */
function ThemePreview({ choice }: { readonly choice: ThemeChoice }) {
  const halves = choice === "system" ? (["light", "dark"] as const) : [choice];
  return (
    <span className="theme-preview" aria-hidden="true">
      {halves.map((appearance) => (
        <span
          key={appearance}
          className="theme-preview-half"
          data-appearance={appearance}
        >
          <span className="theme-preview-sidebar" />
          {choice !== "system" && <span className="theme-preview-card" />}
        </span>
      ))}
    </span>
  );
}

function ShortcutsSection({
  sectionRef,
}: {
  readonly sectionRef: RefObject<HTMLElement | null>;
}) {
  const [menu, setMenu] = useState<readonly Shortcut[]>([]);
  const titleId = useId();
  const groupId = useId();

  useEffect(() => {
    let current = true;
    invoke<Shortcut[]>("shortcuts")
      .then((list) => {
        if (current) setMenu(list);
      })
      .catch((error: unknown) => {
        console.error("Could not read the menu's shortcuts.", error);
      });
    return () => {
      current = false;
    };
  }, []);

  const rows = [...menu, CLOSE_ROW];
  return (
    <section
      ref={sectionRef}
      className="glass-card settings-card"
      aria-labelledby={titleId}
    >
      <div className="settings-card-head">
        <h2 id={titleId} className="settings-card-title">
          Keyboard shortcuts
        </h2>
        <p className="settings-card-note">{MENU_BAR_LINE}</p>
      </div>
      {GROUPS.map(({ id, label }) => {
        const inGroup = rows.filter((row) => row.group === id);
        if (inGroup.length === 0) return null;
        const headingId = `${groupId}-${id}`;
        return (
          <div key={id} className="shortcut-group">
            <h3 id={headingId} className="eyebrow">
              {label}
            </h3>
            <ul className="shortcut-rows" aria-labelledby={headingId}>
              {inGroup.map((row) => (
                <li key={row.name} className="shortcut-row">
                  <span className="shortcut-name">{row.name}</span>
                  <span className="keycaps">
                    {row.keys.map((key) => (
                      <kbd key={key} className="keycap">
                        {key}
                      </kbd>
                    ))}
                  </span>
                </li>
              ))}
            </ul>
          </div>
        );
      })}
    </section>
  );
}
