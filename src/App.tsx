import { GearIcon } from "@phosphor-icons/react/Gear";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  type KeyboardEvent,
  type MouseEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from "react";

import loopOnDark from "../assets/loop/loop-mark-on-dark.svg";
import loopOnLight from "../assets/loop/loop-mark.svg";
import { type Start, useAgents } from "./agents.ts";
import { OPEN_SETTINGS_EVENT, type Tool, toolAsked } from "./coding-tools.ts";
import { DockList } from "./dock-list.tsx";
import { ThemeChip } from "./dock/ThemeChip.tsx";
import { FirstRun } from "./first-run.tsx";
import { focusWithRing } from "./focus-ring.ts";
import { FIRST_PLACE, listenForPlaces, type Place } from "./places.ts";
import { PromptView } from "./prompt.tsx";
import { type Shown, useRepositories } from "./repositories.ts";
import { type OpenAt, Settings } from "./settings/Settings.tsx";
import type { SpaceCrossfade } from "./space-crossfade.ts";
import { Space } from "./space.tsx";
import type { ThemeStore } from "./theme/appearance.ts";
import { WhoWorks } from "./who-works.tsx";

/** From this window width up, in points, the full dock shows; below it the dock is narrow (BD-002, narrow windows). */
export const FULL_DOCK_FROM = 1120;

type DockWidth = "full" | "narrow";

const dockWidth = (): DockWidth =>
  window.innerWidth < FULL_DOCK_FROM ? "narrow" : "full";

function followResize(changed: () => void): () => void {
  window.addEventListener("resize", changed);
  return () => window.removeEventListener("resize", changed);
}

/**
 * Pressing a drag strip moves the window, as pressing a title bar does. The second press of a double-click asks the
 * core to do what macOS's setting for a double-click on a title bar says. Other mouse buttons do nothing.
 */
function onDragStripPress(event: MouseEvent) {
  if (event.button !== 0) return;
  const move =
    event.detail === 2
      ? invoke("title_bar_double_click")
      : getCurrentWindow().startDragging();
  move.catch((error: unknown) => {
    console.error("Could not move the window.", error);
  });
}

/** What the Loop says in the narrow dock, where it stands without the name: its VoiceOver label and its tooltip. */
const NARROW_LOOP = { role: "img", "aria-label": "E6 Code", title: "E6 Code" };

/**
 * What the content says when the page couldn't get the repositories from the core: what happened, then what to do
 * (design §9). VoiceOver reads it out as it shows.
 */
function CouldNotShow() {
  return (
    <div className="could-not-show" role="alert">
      <h1 className="could-not-show-title">
        E6 Code couldn't show your repositories
      </h1>
      <p className="could-not-show-line">Quit E6 Code and open it again.</p>
    </div>
  );
}

/** Finds where focus returns as Settings closes, in the content column drawn again. */
type ReturnPoint = (content: HTMLElement | null) => HTMLElement | null;

/** The space's selected tab, which is its tab row's Tab stop. */
const selectedTab = (content: HTMLElement | null) =>
  content?.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]') ??
  null;

/**
 * Where focus returns when Settings closes (decision 0007). Settings takes the content's place, so the space's tabs and
 * place are drawn anew as it closes, and the Repository menu may change the place or the open repository while it is
 * open: focus returns to the selected tab, the place that shows, or the dock's Tab stop, whichever group it was opened
 * from. A choice in a menu returns to the control that opened the menu, since the menu closes once Settings takes
 * focus. Any other element returns to itself.
 */
function returnPoint(opener: Element | null): ReturnPoint {
  if (!(opener instanceof HTMLElement)) return () => null;
  if (opener.closest('[role="tablist"]')) return selectedTab;
  // 5b's options, drawn anew as Settings closes: the chosen one.
  if (opener.closest('[role="radiogroup"]')) {
    return (content) =>
      content?.querySelector<HTMLElement>(
        '[role="radio"][aria-checked="true"]',
      ) ?? null;
  }
  if (opener.closest('[role="tabpanel"]')) {
    return (content) =>
      content?.querySelector<HTMLElement>('[role="tabpanel"]') ?? null;
  }
  const tree = opener.closest('[role="tree"]');
  if (tree) {
    return () =>
      tree.querySelector<HTMLElement>('[role="treeitem"][tabindex="0"]');
  }
  const menu = opener.closest('[role="menu"]');
  if (menu) {
    const button =
      menu.parentElement?.querySelector<HTMLElement>(
        '[aria-haspopup="menu"]',
      ) ?? null;
    return () => button;
  }
  return () => opener;
}

/** The first control of the content column, where focus goes when the page has nothing better, as first run's button. */
const firstControl = (content: HTMLElement | null) =>
  content?.querySelector<HTMLElement>(
    'button:not([disabled]), a[href], input, select, textarea, [tabindex="0"]',
  ) ?? null;

/** Whether focus is on the page itself: nowhere, the body, or the shell, which takes it on a click on a blank part. */
const onPageItself = (element: Element | null) =>
  element === null || element === document.body || element.matches(".shell");

/** Where focus goes as Settings closes: see `closeSettings`. */
type FocusOnClose = "return" | "stay" | "fromSettings" | "afterDialog";

/**
 * What the content column shows from the core's view, for Settings to close when it changes: the open repository, a
 * folder being added, and the prompt's number. The folder chooser opening and closing leaves it as it is.
 */
function contentOf(shown: Shown | null): string | null {
  if (!shown) return null;
  return JSON.stringify([shown.open, shown.busy?.name, shown.promptSerial]);
}

/**
 * The number of the last removal (BD-006). A removal changes the open repository as the user's choice of one does;
 * Settings tells them apart by this number, which is new with each removal, and stays open for a removal.
 */
const removalOf = (shown: Shown | null): number | null =>
  shown?.removed?.serial ?? null;

/** The open repository, and whether it was just added rather than opened at a start or switched to (BD-010). */
interface Arrival {
  readonly shown: Shown | null;
  readonly path: string | null;
  readonly added: boolean;
  /** The repositories' folders in the view before, or null before the first view. */
  readonly paths: readonly string[] | null;
}

/**
 * Whether the open repository was just added: it opened in a view whose repositories, the view before, didn't hold it.
 * The first view a start shows says no: its repository opens after the choice. Each view keeps the last answer while
 * the open repository stays.
 */
function useArrival(shown: Shown | null, openPath: string | null): boolean {
  const [arrival, setArrival] = useState<Arrival>({
    shown,
    path: openPath,
    added: false,
    paths: shown?.repositories.map(({ path }) => path) ?? null,
  });
  if (arrival.shown !== shown) {
    const added =
      openPath === arrival.path
        ? arrival.added
        : openPath !== null &&
          arrival.paths !== null &&
          !arrival.paths.includes(openPath);
    setArrival({
      shown,
      path: openPath,
      added,
      paths: shown?.repositories.map(({ path }) => path) ?? arrival.paths,
    });
  }
  return arrival.added;
}

/** An announcement of a removal, with the number of that removal. */
interface News {
  serial: number;
  text: string;
}

/**
 * What VoiceOver announces of removals: "factory-app removed from E6 Code" for each new one. A removal made before the
 * page first drew isn't announced.
 */
function useRemovalNews(shown: Shown | null): News | null {
  const [news, setNews] = useState<News | null>(null);
  const seen = useRef<number | null | undefined>(undefined);
  const removed = shown?.removed ?? null;
  useEffect(() => {
    if (!shown) return;
    const serial = removed?.serial ?? null;
    if (seen.current !== undefined && serial !== seen.current && removed) {
      setNews({
        serial: removed.serial,
        text: `${removed.name} removed from E6 Code`,
      });
    }
    seen.current = serial;
  }, [shown, removed]);
  return news;
}

/**
 * The app shell (BD-002): the dock, a navigation region, then the content, the main region. Behind them one Iris glow,
 * and over them the drag strips: the dock's top 56 px and the window's top 28 px. VoiceOver skips the glow and the
 * strips. The strips sit outside the dock and the content, so they still move the window while a dialog shows. The
 * dock's foot holds the Loop, "E6 Code", and the theme and settings chips (BD-005); in the narrow dock the Loop carries
 * the name and the chips stack under it. Both of the art's Loops are in the page, and the style sheet shows the one
 * for the current appearance.
 *
 * BD-003 fills it from the core's repositories once the core answers: the dock lists them above the foot, and while
 * there is none the content shows first run, whose hero glow takes the shell's place. With repositories present an
 * offer or message shows as a dialog, and the dock and the content are out of reach until it goes. When the page can't
 * get the repositories, the content says so.
 *
 * BD-004 fills the content with the open repository's space, and adds a second glow, beside the Iris glow, in the open
 * repository's colour; Settings shows without it, as design screen 7 draws it. A switch to another repository's space
 * goes through `crossfade`, which fades the content column; without it the switch is instant. The space opens on
 * Overview each time, the open repository's dock item clicked again included; while a folder is added it keeps its
 * place. A place is chosen in the dock's open card or in the space's tabs, which mirror each other. The Repository
 * menu's places and ⌘1 to ⌘5 reach the page from the core. Each of these closes Settings, as the dock's items do.
 *
 * Settings (BD-005) shows in the content column, in place of what it holds otherwise. It opens from the menu item, ⌘,
 * or the settings chip, but not while a dialog shows, which is answered first, as a modal one on the Mac. It also
 * closes whenever a dialog shows, the first view's included, so it never shows under one. It closes with the back
 * button or Esc; focus then returns to where it was opened from, as `returnPoint` finds it once the space is drawn
 * again, or to the selected tab when there is nowhere to return to. BD-003's repositories close it too: opening one
 * from the dock, a folder being added, another repository opening or a prompt showing; the folder chooser opening or
 * being cancelled keeps it. Removing a repository (BD-006) keeps it too. Its back button carries the open repository's
 * name, or "Back" with none. VoiceOver announces each removal. The shell hears Esc through its own key-down prop, so
 * Esc works wherever focus is in the window: a control that handles Esc itself, such as the theme menu, takes it first
 * and stops it. The shell takes focus itself, so a click on a blank part doesn't drop focus out of the page.
 */
export function App({
  theme,
  crossfade,
}: {
  readonly theme: ThemeStore;
  readonly crossfade?: SpaceCrossfade | undefined;
}) {
  const dock = useSyncExternalStore(followResize, dockWidth);
  const narrow = dock === "narrow";
  const answer = useRepositories(crossfade);
  const shown = typeof answer === "string" ? null : answer;
  const firstRun = shown?.repositories.length === 0;
  const dialog = shown && !firstRun ? shown.prompt : null;
  const [settingsOpen, setSettingsOpen] = useState(false);
  /** The tool's row Settings was last asked to open at, or null to open at the top (BD-009). */
  const [settingsAt, setSettingsAt] = useState<OpenAt | null>(null);
  /** Where focus returns as Settings closes, set while it is open. */
  const openedFrom = useRef<ReturnPoint | null>(null);
  /** Where focus returns once Settings has gone, and whether it shows the focus ring there; set as it closes. */
  const returnTo = useRef<{ find: ReturnPoint; ring: boolean } | null>(null);
  /**
   * Where focus returns once the dialog that closed Settings goes, if what had focus then is gone or the page itself.
   */
  const afterDialog = useRef<ReturnPoint | null>(null);
  const contentColumn = useRef<HTMLElement>(null);
  const firstRunShows = firstRun && !settingsOpen;
  const space =
    shown && !firstRun && shown.open !== null
      ? (shown.repositories[shown.open] ?? null)
      : null;

  // The place shows for the repository it was chosen in: when another repository opens, it opens on Overview.
  const openPath = space?.path ?? null;
  const [placeOf, setPlaceOf] = useState<{
    path: string | null;
    place: Place;
  }>({ path: openPath, place: FIRST_PLACE });
  if (placeOf.path !== openPath) {
    setPlaceOf({ path: openPath, place: FIRST_PLACE });
  }
  const goTo = useCallback((place: Place) => {
    setPlaceOf((before) => ({ ...before, place }));
  }, []);

  // BD-010: until the choice is made, 5b stands in for the space. Until the core answers about the agents, neither
  // shows; when it gives no answer the page can read, the space shows, as if the choice were made.
  const agents = useAgents();
  const [started, setStarted] = useState(false);
  const [choice, setChoice] = useState<Start>("team");
  const agentsView = typeof agents === "string" ? null : agents;
  const chosen =
    started ||
    agents === "failed" ||
    (agentsView !== null &&
      (agentsView.chosen || agentsView.agents.length > 0));
  const added = useArrival(shown, openPath);
  /** 5b waits for the choice in place of the open repository's space. */
  const waits = space !== null && !chosen;
  const waiting = useRef(waits);
  useLayoutEffect(() => {
    waiting.current = waits;
  });
  const whoShows = waits && agentsView !== null && !settingsOpen;
  const whoShowed = useRef(false);

  /**
   * Opens Settings, at one tool's row when `tool` names one, unless a dialog shows: the dialog is answered first, as a
   * modal one on the Mac. Settings that is open stays as it is, but moves to the tool's row when one is named.
   */
  const openSettings = useCallback(
    (opener: Element | null, tool: Tool | null = null) => {
      if (dialog !== null) return;
      if (settingsOpen) {
        if (tool !== null) setSettingsAt({ tool });
        return;
      }
      openedFrom.current = returnPoint(opener);
      setSettingsAt(tool === null ? null : { tool });
      setSettingsOpen(true);
    },
    [settingsOpen, dialog],
  );

  /**
   * Closes Settings. With Esc and the back button focus returns to where Settings was opened from. A dock item the user
   * opened keeps focus. When the core's view or the Repository menu closes it, focus returns only if it was in
   * Settings, which goes, and shows the focus ring there, since the menu's keys don't reach the page (focus-ring.ts).
   * When a dialog closes it, the dialog takes focus, and focus returns once the dialog goes.
   */
  const closeSettings = useCallback((focus: FocusOnClose) => {
    const opener = openedFrom.current;
    openedFrom.current = null;
    const active = document.activeElement;
    const wasInSettings =
      onPageItself(active) || active?.closest(".settings") != null;
    setSettingsOpen(false);
    if (focus === "afterDialog") {
      afterDialog.current = opener;
      return;
    }
    const back =
      focus === "return" || (focus === "fromSettings" && wasInSettings);
    if (back && opener !== null) {
      returnTo.current = { find: opener, ring: focus === "fromSettings" };
    }
  }, []);

  // Focus returns once Settings has gone and what it stood in for is drawn again, before it is shown. With nowhere to
  // return to, or only the page itself (the shell included), it goes to the selected tab.
  useLayoutEffect(() => {
    const to = returnTo.current;
    if (settingsOpen || to === null) return;
    returnTo.current = null;
    // The page itself, the shell included, never takes the ring's mark: it isn't a control the menu moved focus to.
    const focus = (element: HTMLElement | null) => {
      if (to.ring && !onPageItself(element)) focusWithRing(element);
      else element?.focus();
    };
    focus(to.find(contentColumn.current));
    if (onPageItself(document.activeElement)) {
      focus(selectedTab(contentColumn.current));
    }
  });

  // The place a dialog returns to goes with it, whether focus went there or back to what had it as the dialog showed.
  // The dialog's own cleanup has run by now, as React runs an unmount's cleanups before the effects that follow.
  useEffect(() => {
    if (dialog === null) afterDialog.current = null;
  }, [dialog]);

  // Settings closes when what the content shows changes, but not by a removal, and whenever a dialog shows, the
  // first view's included.
  const content = contentOf(shown);
  const removal = removalOf(shown);
  const contentBefore = useRef({ content, removal });
  useEffect(() => {
    const before = contentBefore.current;
    contentBefore.current = { content, removal };
    const changed =
      before.content !== null &&
      before.content !== content &&
      before.removal === removal;
    if (settingsOpen && (changed || dialog !== null)) {
      closeSettings(dialog !== null ? "afterDialog" : "fromSettings");
    }
  }, [content, removal, dialog, settingsOpen, closeSettings]);
  const removalNews = useRemovalNews(shown);

  const back =
    shown && shown.open !== null
      ? (shown.repositories[shown.open]?.name ?? "Back")
      : "Back";

  // After a start, the space opens on Overview with focus on its tab, which stands where the page was.
  useLayoutEffect(() => {
    const was = whoShowed.current;
    whoShowed.current = whoShows;
    if (was && !whoShows && !settingsOpen && space !== null) {
      selectedTab(contentColumn.current)?.focus();
    }
  });

  // While 5b waits, the Repository menu's places and ⌘1 to ⌘5 do nothing.
  useEffect(
    () =>
      listenForPlaces((place) => {
        if (waiting.current) return;
        closeSettings("fromSettings");
        goTo(place);
      }),
    [closeSettings, goTo],
  );

  useEffect(() => {
    const openFromMenu = (event: Event) =>
      openSettings(document.activeElement, toolAsked(event));
    window.addEventListener(OPEN_SETTINGS_EVENT, openFromMenu);
    return () => window.removeEventListener(OPEN_SETTINGS_EVENT, openFromMenu);
  }, [openSettings]);

  /** Esc closes Settings while it is open: a plain Esc, not one a control inside took, and not with ⌘, ⌃ or ⌥. */
  const closeOnEscape = (event: KeyboardEvent<HTMLDivElement>) => {
    if (
      !settingsOpen ||
      event.key !== "Escape" ||
      event.metaKey ||
      event.ctrlKey ||
      event.altKey ||
      event.defaultPrevented
    ) {
      return;
    }
    event.preventDefault();
    closeSettings("return");
  };

  return (
    <div
      className="shell"
      data-dock={dock}
      tabIndex={-1}
      onKeyDown={closeOnEscape}
    >
      {!firstRunShows && <div className="glow" aria-hidden="true" />}
      {space && !settingsOpen && (
        <div
          className="glow repository-glow"
          data-colour={space.colour}
          aria-hidden="true"
        />
      )}
      <nav className="dock" aria-label="Dock" inert={dialog !== null}>
        {shown && (
          <DockList
            repositories={shown.repositories}
            open={shown.open}
            busy={shown.busy}
            narrow={narrow}
            place={placeOf.place}
            removal={removal}
            onOpen={(index) => {
              if (settingsOpen) closeSettings("stay");
              if (index === shown.open) goTo(FIRST_PLACE);
            }}
            onChoose={(place) => {
              if (waits) return;
              if (settingsOpen) closeSettings("stay");
              goTo(place);
            }}
          />
        )}
        <div className="dock-foot">
          <span className="loop-holder" {...(narrow ? NARROW_LOOP : {})}>
            <img
              className="loop loop-on-light"
              src={loopOnLight}
              alt=""
              draggable={false}
            />
            <img
              className="loop loop-on-dark"
              src={loopOnDark}
              alt=""
              draggable={false}
            />
          </span>
          {!narrow && <span className="dock-name">E6 Code</span>}
          <div className="dock-chips">
            <ThemeChip theme={theme} />
            <button
              type="button"
              className="chip"
              aria-label="Settings"
              title="Settings"
              aria-current={settingsOpen ? "page" : undefined}
              onClick={(event) => openSettings(event.currentTarget)}
            >
              <GearIcon aria-hidden="true" size={14} />
            </button>
          </div>
        </div>
      </nav>
      <div
        className="drag-strip drag-strip-dock"
        aria-hidden="true"
        onMouseDown={onDragStripPress}
      />
      <main className="content" inert={dialog !== null} ref={contentColumn}>
        {settingsOpen ? (
          <Settings
            theme={theme}
            back={back}
            at={settingsAt}
            onClose={() => closeSettings("return")}
          />
        ) : (
          <>
            {space && chosen && (
              <Space repository={space} place={placeOf.place} onChoose={goTo} />
            )}
            {space && !chosen && agentsView !== null && (
              <WhoWorks
                key={space.path}
                repository={space}
                added={added}
                view={agentsView}
                choice={choice}
                active={dialog === null}
                onChoose={setChoice}
                onStarted={() => setStarted(true)}
              />
            )}
            {shown && firstRun && (
              <FirstRun
                prompt={shown.prompt}
                promptSerial={shown.promptSerial}
              />
            )}
            {answer === "failed" && <CouldNotShow />}
          </>
        )}
      </main>
      <div className="visually-hidden" role="status">
        {/* A new node for each removal, so the same words are announced again. */}
        {removalNews && (
          <span key={removalNews.serial}>{removalNews.text}</span>
        )}
      </div>
      {shown && dialog && (
        <PromptView
          prompt={dialog}
          serial={shown.promptSerial}
          over="window"
          focusAfter={(before) => {
            const find = afterDialog.current;
            const content = contentColumn.current;
            const inPage =
              before instanceof HTMLElement && before.isConnected
                ? before
                : null;
            // After a dialog that closed Settings, the page itself (a click on a blank part of Settings) is no place
            // to land; neither is it when Settings was opened with focus on it.
            if (inPage !== null && (find === null || !onPageItself(inPage))) {
              return inPage;
            }
            const found = find?.(content) ?? null;
            if (!onPageItself(found)) return found;
            return selectedTab(content) ?? firstControl(content);
          }}
        />
      )}
      <div
        className="drag-strip drag-strip-top"
        aria-hidden="true"
        onMouseDown={onDragStripPress}
      />
    </div>
  );
}
