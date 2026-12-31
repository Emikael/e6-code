/** The limits of docs/02-requirements.md that `just bench` measures. */
export const budgets = {
  /** `coldMs` is only shown: a person checks it by hand before each release. */
  opening: { id: "RNF-PRF-01", medianMs: 1_000, coldMs: 2_000 },
  frames: { id: "RNF-PRF-02", minFps: 55, p95Ms: 32 },
} as const;

/** Each number that is judged is the median of this many measures. */
export const MEASURES = 5;
