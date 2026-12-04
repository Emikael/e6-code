/** The part of a media query's answer that following the appearance needs. */
export interface MediaAnswer {
  readonly matches: boolean;
  addEventListener(type: "change", listener: () => void): void;
  removeEventListener(type: "change", listener: () => void): void;
}

/** Runs a change to the page as a crossfade from the old look to the new one. */
export type Crossfade = (update: () => void) => unknown;

const DARK = "(prefers-color-scheme: dark)";
const REDUCED_MOTION = "(prefers-reduced-motion: reduce)";

/**
 * Sets `data-appearance` on `root` to "dark" or "light" from the macOS appearance, at once, and again each time macOS
 * changes it while the app runs. A change crossfades through `crossfade`, unless Reduce Motion is on at that moment or
 * there is no crossfade; then it is instant. Returns a function that stops following.
 */
export function followAppearance(
  root: HTMLElement,
  media: (query: string) => MediaAnswer,
  crossfade: Crossfade | undefined,
): () => void {
  const dark = media(DARK);
  const reducedMotion = media(REDUCED_MOTION);
  const apply = () => {
    root.dataset.appearance = dark.matches ? "dark" : "light";
  };
  const onChange = () => {
    if (crossfade === undefined || reducedMotion.matches) apply();
    else crossfade(apply);
  };

  apply();
  dark.addEventListener("change", onChange);
  return () => dark.removeEventListener("change", onChange);
}
