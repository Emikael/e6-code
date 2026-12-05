import { Check } from "@phosphor-icons/react/dist/csr/Check";
import { Moon } from "@phosphor-icons/react/dist/csr/Moon";
import { Sun } from "@phosphor-icons/react/dist/csr/Sun";
import {
  type FocusEvent,
  type KeyboardEvent,
  type MouseEvent,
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

  /**
   * Focus moving to another control (Tab out of the menu) closes the menu, so it can't stay open behind the focus.
   * A blur with nowhere to go is a press, which the pointer listener handles; closing here too would let a press on the
   * chip close the menu and then open it again.
   */
  const closeOnFocusAway = (event: FocusEvent<HTMLDivElement>) => {
    const to = event.relatedTarget;
    if (to instanceof Node && !holder.current?.contains(to)) setOpen(false);
  };

  /**
   * While the menu is open, Esc closes the menu, and only the menu, from the chip or the menu; the arrow keys move
   * between the choices. Nothing with ⌘, ⌃ or ⌥ held, and nothing while the menu is closed.
   */
  const moveOrClose = (event: KeyboardEvent<HTMLDivElement>) => {
    if (!open || event.metaKey || event.ctrlKey || event.altKey) return;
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

  /**
   * In WebKit a press doesn't focus a button: it moves focus to the shell, which would close the menu through the blur
   * above, and the chip's click would open it again. A press inside the chip and its menu keeps focus where it is.
   */
  const keepFocusOnPress = (event: MouseEvent<HTMLDivElement>) => {
    event.preventDefault();
  };

  return (
    <div
      ref={holder}
      className="theme-chip-holder"
      onBlur={closeOnFocusAway}
      onKeyDown={moveOrClose}
      onMouseDown={keepFocusOnPress}
    >
      <button
        ref={chip}
        type="button"
        className="chip"
        aria-label={name}
        title={name}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => {
          if (open) closeMenu();
          else setOpen(true);
        }}
      >
        {state.shown === "dark" ? (
          <Moon aria-hidden="true" data-icon="moon" size={14} />
        ) : (
          <Sun aria-hidden="true" data-icon="sun" size={14} />
        )}
      </button>
      {open && (
        <div ref={menu} role="menu" aria-label="Theme" className="theme-menu">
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
