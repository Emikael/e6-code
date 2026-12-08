/** The part of a media query's answer that following the appearance needs. */
export interface MediaAnswer {
  readonly matches: boolean;
  addEventListener(type: "change", listener: () => void): void;
  removeEventListener(type: "change", listener: () => void): void;
}

/** Runs a change to the page as a crossfade from the old look to the new one. */
export type Crossfade = (update: () => void) => unknown;

/** The theme the user chose (BD-005). */
export type ThemeChoice = "system" | "light" | "dark";

/** Each choice's name, as the tiles, the theme chip and its menu show it. */
export const THEME_LABELS: Readonly<Record<ThemeChoice, string>> = {
  system: "System",
  light: "Light",
  dark: "Dark",
};

/** A theme as drawn: light or dark. */
export type Appearance = "light" | "dark";

/** The user's choice, macOS's own appearance, and the theme the page shows. */
export interface ThemeState {
  readonly choice: ThemeChoice;
  readonly macos: Appearance;
  readonly shown: Appearance;
}

/** The page's theme: what it shows now, who hears of a change, and the user's choice. */
export interface ThemeStore {
  get(): ThemeState;
  subscribe(listener: () => void): () => void;
  choose(choice: ThemeChoice): void;
  stop(): void;
}

export interface FollowThemeOptions {
  /** The page's root: the core marks it, and the page sets `data-appearance` on it. */
  readonly root: HTMLElement;
  /** Where the core's `e6-theme` event arrives: the window. */
  readonly events: Pick<
    EventTarget,
    "addEventListener" | "removeEventListener"
  >;
  readonly media: (query: string) => MediaAnswer;
  readonly crossfade: Crossfade | undefined;
  /** Asks the core to apply and keep a choice. */
  readonly save: (choice: ThemeChoice) => Promise<unknown>;
}

const DARK = "(prefers-color-scheme: dark)";
/** The media query for macOS's Reduce Motion, which makes the page's crossfades instant. */
export const REDUCED_MOTION = "(prefers-reduced-motion: reduce)";
const CHOICES: readonly string[] = ["system", "light", "dark"];
const APPEARANCES: readonly string[] = ["light", "dark"];

const isChoice = (value: string | undefined): value is ThemeChoice =>
  value !== undefined && CHOICES.includes(value);
const isAppearance = (value: string | undefined): value is Appearance =>
  value !== undefined && APPEARANCES.includes(value);

/**
 * Follows the theme (BD-005). The core marks `root` with the choice (`data-theme-choice`) and macOS's own appearance
 * (`data-macos-appearance`) before the page's scripts run, and again with an `e6-theme` event each time either changes:
 * once the app draws in a chosen theme, the web view's dark query follows that theme, not macOS. With System chosen, a
 * change of the dark query is a change of macOS's appearance, and the page marks it itself. Without the marks, as in a
 * browser, the choice is System and macOS's appearance is the web view's dark query.
 *
 * Sets `data-appearance` on `root` to the theme shown, at once, and again when it changes, through `crossfade` unless
 * Reduce Motion is on at that moment or there is no crossfade. A change that leaves the theme shown as it was doesn't
 * crossfade.
 */
export function followTheme({
  root,
  events,
  media,
  crossfade,
  save,
}: FollowThemeOptions): ThemeStore {
  const dark = media(DARK);
  const reducedMotion = media(REDUCED_MOTION);
  const listeners = new Set<() => void>();

  const read = (): ThemeState => {
    const marked = root.dataset.macosAppearance;
    const macos: Appearance = isAppearance(marked)
      ? marked
      : dark.matches
        ? "dark"
        : "light";
    const mark = root.dataset.themeChoice;
    const choice: ThemeChoice = isChoice(mark) ? mark : "system";
    return { choice, macos, shown: choice === "system" ? macos : choice };
  };

  let state = read();
  const show = () => {
    root.dataset.appearance = state.shown;
  };

  const update = () => {
    const next = read();
    if (
      next.choice === state.choice &&
      next.macos === state.macos &&
      next.shown === state.shown
    ) {
      return;
    }
    const shownChanged = next.shown !== state.shown;
    state = next;
    if (shownChanged) {
      if (crossfade === undefined || reducedMotion.matches) show();
      else crossfade(show);
    }
    for (const listener of [...listeners]) listener();
  };

  // With System chosen, the window draws in macOS's appearance, so the web view's dark query is macOS's appearance. It
  // changes at once, while the core hears of it only when the app is active again. With Light or Dark chosen, the
  // query follows the choice and says nothing about macOS. With no core mark, as in a browser, the query is read
  // directly, so the page writes no mark of its own.
  const darkChanged = () => {
    if (
      state.choice === "system" &&
      root.dataset.macosAppearance !== undefined
    ) {
      root.dataset.macosAppearance = dark.matches ? "dark" : "light";
    }
    update();
  };

  show();
  dark.addEventListener("change", darkChanged);
  events.addEventListener("e6-theme", update);

  return {
    get: () => state,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    choose(choice) {
      root.dataset.themeChoice = choice;
      update();
      save(choice).catch((error: unknown) => {
        console.error("Could not keep the theme choice.", error);
      });
    },
    stop() {
      dark.removeEventListener("change", darkChanged);
      events.removeEventListener("e6-theme", update);
      listeners.clear();
    },
  };
}
