// The page's theme for tests that draw the app: the page's root marked as the core marks it, with no crossfade. The app
// never imports this file.
import { invoke } from "@tauri-apps/api/core";

import { followTheme, type ThemeStore } from "../theme/appearance.ts";
import { fakeSystem } from "./media.ts";

/** Marks the page's root with this choice and macOS appearance, and follows them; choices go to the core. */
export function testTheme(choice = "system", macos = "dark"): ThemeStore {
  const root = document.documentElement;
  root.dataset.themeChoice = choice;
  root.dataset.macosAppearance = macos;
  return followTheme({
    root,
    events: window,
    media: fakeSystem(macos === "dark").media,
    crossfade: undefined,
    save: (chosen) => invoke("choose_theme", { choice: chosen }),
  });
}

/** The core marks the page again and tells it, as its script does. */
export function coreMarks(choice: string, macos: string) {
  const root = document.documentElement;
  root.dataset.themeChoice = choice;
  root.dataset.macosAppearance = macos;
  window.dispatchEvent(new Event("e6-theme"));
}

/** Takes the marks off the page's root. */
export function clearMarks() {
  const root = document.documentElement;
  delete root.dataset.themeChoice;
  delete root.dataset.macosAppearance;
  delete root.dataset.appearance;
}
