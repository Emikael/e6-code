import { Check } from "@phosphor-icons/react/dist/csr/Check";
import { Moon } from "@phosphor-icons/react/dist/csr/Moon";
import { Sun } from "@phosphor-icons/react/dist/csr/Sun";
import {
  type KeyboardEvent,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from "react";

import {
  THEME_LABELS,
  type ThemeChoice,
  type ThemeStore,
} from "../theme/appearance.ts";

const CHOICES: readonly ThemeChoice[] = ["system", "light", "dark"];

/**
 * The theme chip in the dock's foot (BD-005): a moon while the window is dark, a sun while it is light. It opens a small
 * solid menu with the three choices, the current one marked. Esc, or a click elsewhere, closes the menu and changes
 * nothing. The arrow keys move between the choices.
 */
export function ThemeChip({ theme }: { readonly theme: ThemeStore }) {
  const state = useSyncExternalStore(theme.subscribe, theme.get);
  const [open, setOpen] = useState(false);
  const holder = useRef<HTMLDivElement>(null);
  const chip = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);
  const name = `Theme: ${THEME_LABELS[state.choice]}`;

  useEffect(() => {
    if (!open) return;
    menu.current?.querySelector<HTMLElement>('[aria-checked="true"]')?.focus();
    // A press outside the chip and its menu closes the menu. Pointer presses only: keys reach the menu's own prop.
    const closeOnPressOutside = (event: PointerEvent) => {
      if (
        event.target instanceof Node &&
        holder.current?.contains(event.target)
      ) {
        return;
      }
      setOpen(false);
    };
    document.addEventListener("pointerdown", closeOnPressOutside);
    return () =>
      document.removeEventListener("pointerdown", closeOnPressOutside);
  }, [open]);

  const closeMenu = () => {
    setOpen(false);
    chip.current?.focus();
  };

  /** Esc closes the menu, and only the menu; the arrow keys move between the choices. Nothing with ⌘, ⌃ or ⌥ held. */
  const moveOrClose = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    const items = [
      ...(menu.current?.querySelectorAll<HTMLElement>(
        '[role="menuitemradio"]',
      ) ?? []),
    ];
    const at = items.findIndex((item) => item === document.activeElement);
    const step =
      event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      closeMenu();
    } else if (step !== 0 && items.length > 0) {
      event.preventDefault();
      event.stopPropagation();
      items[(at + step + items.length) % items.length]?.focus();
    }
  };

  return (
    <div ref={holder} className="theme-chip-holder">
      <button
        ref={chip}
        type="button"
        className="chip"
        aria-label={name}
        title={name}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen((was) => !was)}
      >
        {state.shown === "dark" ? (
          <Moon aria-hidden="true" data-icon="moon" size={14} />
        ) : (
          <Sun aria-hidden="true" data-icon="sun" size={14} />
        )}
      </button>
      {open && (
        <div
          ref={menu}
          role="menu"
          aria-label="Theme"
          className="theme-menu"
          onKeyDown={moveOrClose}
        >
          {CHOICES.map((choice) => (
            <button
              key={choice}
              type="button"
              role="menuitemradio"
              className="theme-menu-item"
              aria-checked={state.choice === choice}
              tabIndex={state.choice === choice ? 0 : -1}
              onClick={() => {
                theme.choose(choice);
                closeMenu();
              }}
            >
              <span className="theme-menu-check" aria-hidden="true">
                {state.choice === choice && <Check size={12} />}
              </span>
              {THEME_LABELS[choice]}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
