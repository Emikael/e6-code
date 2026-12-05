import { Gear } from "@phosphor-icons/react/dist/csr/Gear";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  type KeyboardEvent,
  type MouseEvent,
  useCallback,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from "react";

import loopOnDark from "../assets/loop/loop-mark-on-dark.svg";
import loopOnLight from "../assets/loop/loop-mark.svg";
import { ThemeChip } from "./dock/ThemeChip.tsx";
import { Settings } from "./settings/Settings.tsx";
import type { ThemeStore } from "./theme/appearance.ts";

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

/** The menu item "Settings…" and its shortcut ⌘, send this event to the page (src-tauri/src/menu.rs). */
const OPEN_SETTINGS_EVENT = "e6-open-settings";

/**
 * Where focus returns when Settings closes: the element it was opened from, or, for a choice in a menu, the control
 * that opened the menu, since the menu closes once Settings takes focus.
 */
function returnPoint(opener: Element | null): HTMLElement | null {
  if (!(opener instanceof HTMLElement)) return null;
  const menu = opener.closest('[role="menu"]');
  if (!menu) return opener;
  return (
    menu.parentElement?.querySelector<HTMLElement>('[aria-haspopup="menu"]') ??
    null
  );
}

/**
 * The app shell (BD-002): the dock, a navigation region, then the content, the main region. Behind them one Iris glow,
 * and over them the drag strips: the dock's top 56 px and the window's top 28 px. VoiceOver skips the glow and the
 * strips. The dock's foot holds the Loop, "E6 Code", and the theme and settings chips (BD-005); in the narrow dock the
 * Loop carries the name and the chips stack under it. Both of the art's Loops are in the page, and the style sheet
 * shows the one for the current appearance.
 *
 * Settings (BD-005) shows in the content column. It opens from the menu item, ⌘, or the settings chip, and closes with
 * the back button or Esc; focus then returns to where it was opened from. The shell hears Esc through its own key-down
 * prop, so Esc works wherever focus is in the window: a control that handles Esc itself, such as the theme menu, takes
 * it first and stops it. The shell takes focus itself, so a click on a blank part doesn't drop focus out of the page.
 */
export function App({ theme }: { readonly theme: ThemeStore }) {
  const dock = useSyncExternalStore(followResize, dockWidth);
  const narrow = dock === "narrow";
  const [settingsOpen, setSettingsOpen] = useState(false);
  const openedFrom = useRef<HTMLElement | null>(null);

  const openSettings = useCallback(
    (opener: Element | null) => {
      if (settingsOpen) return;
      openedFrom.current = returnPoint(opener);
      setSettingsOpen(true);
    },
    [settingsOpen],
  );

  const closeSettings = () => {
    const opener = openedFrom.current;
    openedFrom.current = null;
    setSettingsOpen(false);
    if (opener?.isConnected) opener.focus();
  };

  useEffect(() => {
    const openFromMenu = () => openSettings(document.activeElement);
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
    closeSettings();
  };

  return (
    <div
      className="shell"
      data-dock={dock}
      tabIndex={-1}
      onKeyDown={closeOnEscape}
    >
      <div className="glow" aria-hidden="true" />
      <nav className="dock" aria-label="Dock">
        <div
          className="drag-strip drag-strip-dock"
          aria-hidden="true"
          onMouseDown={onDragStripPress}
        />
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
              <Gear aria-hidden="true" size={14} />
            </button>
          </div>
        </div>
      </nav>
      <main className="content">
        {settingsOpen && <Settings theme={theme} onClose={closeSettings} />}
      </main>
      <div
        className="drag-strip drag-strip-top"
        aria-hidden="true"
        onMouseDown={onDragStripPress}
      />
    </div>
  );
}
