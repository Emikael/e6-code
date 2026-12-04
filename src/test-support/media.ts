// A stand-in for the web view's media queries, for the tests that follow the macOS appearance. The app never imports
// this file.

const DARK = "(prefers-color-scheme: dark)";
const REDUCED_MOTION = "(prefers-reduced-motion: reduce)";

/** The web view's media queries on a Mac whose Dark Mode and Reduce Motion the test sets and changes. */
export function fakeSystem(dark: boolean, reducedMotion = false) {
  const listeners = new Set<() => void>();
  const answers = new Map([
    [DARK, dark],
    [REDUCED_MOTION, reducedMotion],
  ]);
  const media = (query: string) => {
    if (!answers.has(query)) throw new Error(`unexpected query ${query}`);
    return {
      get matches() {
        return answers.get(query) === true;
      },
      addEventListener: (_type: "change", listener: () => void) => {
        if (query === DARK) listeners.add(listener);
      },
      removeEventListener: (_type: "change", listener: () => void) => {
        listeners.delete(listener);
      },
    };
  };
  return {
    media,
    setDark(value: boolean) {
      answers.set(DARK, value);
      for (const listener of [...listeners]) listener();
    },
    setReducedMotion(value: boolean) {
      answers.set(REDUCED_MOTION, value);
    },
    listenerCount: () => listeners.size,
  };
}
