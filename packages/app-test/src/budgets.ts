/** The limits of docs/02-requirements.md that `just bench` measures. */
export const budgets = {
  /** `coldMs` is only shown: a person checks it by hand before each release. */
  opening: { id: "RNF-PRF-01", medianMs: 1_000, coldMs: 2_000 },
  frames: { id: "RNF-PRF-02", minFps: 55, p95Ms: 32 },
};

/**
 * GitHub's virtual Mac, where the empty app opens in 1.86 s. This limit catches an app that
 * gets much slower. It does not prove the 1 s of a person's Mac. The frames have 10% of
 * tolerance.
 */
export const onGitHub: typeof budgets = {
  opening: { ...budgets.opening, medianMs: 2_500 },
  frames: { ...budgets.frames, minFps: 49.5, p95Ms: 35.2 },
};

/** Each number that is judged is the median of this many measures. */
export const MEASURES = 5;
