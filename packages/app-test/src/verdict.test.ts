import { expect, it } from "vitest";
import { budgets, onGitHub } from "./budgets.ts";
import { describe, judge, type Round, type Run, type Stop } from "./verdict.ts";

const every = (ms: number, count = 120) => Array<number>(count).fill(ms);

function round(changes: Partial<Round> = {}): Round {
  const smooth = every(1_000 / 60);
  return {
    still: smooth,
    frames: smooth,
    asked: 120,
    followed: 113,
    ...changes,
  };
}

/** Within every limit. The first opening is slower than both limits of the opening. */
function run(changes: Partial<Run> = {}): Run {
  return {
    openings: [2_100, 460, 452, 490, 455, 470],
    rounds: Array.from({ length: 5 }, () => round()),
    ...changes,
  };
}
const opening = (ms: number) => run({ openings: [2_100, ...every(ms, 5)] });
const rounds = (changes: Partial<Round>) =>
  run({ rounds: Array.from({ length: 5 }, () => round(changes)) });

/** The kind, then each limit that was passed. */
function outcome(measured: Run, limits = budgets): string[] {
  const verdict = judge(measured, limits);
  if (verdict.kind === "not measured") return [verdict.kind];
  const over = verdict.rows.filter((row) => !row.pass);
  return [verdict.kind, ...over.map((row) => `${row.id} ${row.unit}`)];
}

function text(measured: Run, limits = budgets): string {
  return describe(judge(measured, limits), measured);
}

it("RNF-PRF-01 RNF-PRF-02: shows every number and passes within the limits", () => {
  expect(text(run())).toMatchInlineSnapshot(`
    "| Median of 5 | Median | Smallest | Largest | Limit | Result |
    | --- | --- | --- | --- | --- | --- |
    | Opening again right away | 460 ms | 452 ms | 490 ms | up to 1000 ms | pass |
    | Resize, frames per second | 60 fps | 60 fps | 60 fps | at least 55 fps | pass |
    | Resize, 95% of the frames | 16.7 ms | 16.7 ms | 16.7 ms | up to 32 ms | pass |

    First opening, not judged: 2100 ms. The limit of a cold one is 2000 ms, checked by hand.
    Still page, the control: 60 fps."
  `);
});

it("RNF-PRF-01: judges the median of the last five openings", () => {
  const openings = [100, 900, 900, 1_001, 1_001, 1_001];
  expect(outcome(run({ openings }))).toEqual(["over", "RNF-PRF-01 ms"]);
  expect(outcome(run({ openings: [9_999, 1, 1, 1, 9_999, 9_999] }))).toEqual([
    "within",
  ]);
});

it("RNF-PRF-01: an opening of exactly 1000 ms passes", () => {
  expect(outcome(opening(1_000))).toEqual(["within"]);
  // Shown as 1000, so judged as 1000.
  expect(outcome(opening(1_000.04))).toEqual(["within"]);
  expect(outcome(opening(1_000.1))).toEqual(["over", "RNF-PRF-01 ms"]);
});

it("RNF-PRF-02: exactly 55 frames per second pass", () => {
  // 110 frames in 2000 ms, then in 2004 ms.
  const frames = every(2_000 / 110, 110);
  expect(outcome(rounds({ frames }))).toEqual(["within"]);
  expect(outcome(rounds({ frames: every(2_004 / 110, 110) }))).toEqual([
    "over",
    "RNF-PRF-02 fps",
  ]);
});

it("RNF-PRF-02: 95% of the frames in exactly 32 ms pass", () => {
  // The last 5 of 100 are free. The sixth slow one is not.
  const frames = (slow: number, ms: number, count = 100) => [
    ...every(10, count - slow),
    ...every(ms, slow),
  ];
  expect(outcome(rounds({ frames: frames(6, 32) }))).toEqual(["within"]);
  expect(outcome(rounds({ frames: frames(5, 40) }))).toEqual(["within"]);
  // 5 of 110 are free too, and 6 are more than 5%.
  expect(outcome(rounds({ frames: frames(5, 40, 110) }))).toEqual(["within"]);
  expect(outcome(rounds({ frames: frames(6, 40, 110) }))).toEqual([
    "over",
    "RNF-PRF-02 ms",
  ]);
  expect(outcome(rounds({ frames: frames(6, 32.1) }))).toEqual([
    "over",
    "RNF-PRF-02 ms",
  ]);
});

it("RNF-PRF-02: 30 ms in every frame is over only in frames per second", () => {
  const slow = rounds({ frames: every(30) });
  expect(outcome(slow)).toEqual(["over", "RNF-PRF-02 fps"]);
  expect(outcome(rounds({ frames: every(40) }))).toEqual([
    "over",
    "RNF-PRF-02 fps",
    "RNF-PRF-02 ms",
  ]);
  // The other numbers stay on the table.
  expect(text(slow).match(/pass|OVER THE LIMIT \(.+?\)/g)).toEqual([
    "pass",
    "OVER THE LIMIT (RNF-PRF-02)",
    "pass",
  ]);
});

it("RNF-PRF-01 RNF-PRF-02: GitHub's machine has its own limits, and shows them", () => {
  const { openings } = opening(2_500);
  // 99 frames in 2000 ms are 49.5 per second.
  const fps = rounds({ frames: every(2_000 / 99, 99) }).rounds;
  const p95 = rounds({ frames: [...every(10, 94), ...every(35.2, 6)] }).rounds;
  expect(outcome(run({ openings, rounds: fps }), onGitHub)).toEqual(["within"]);
  expect(outcome(run({ openings, rounds: p95 }), onGitHub)).toEqual(["within"]);
  expect(outcome(run({ openings, rounds: fps }))).toEqual([
    "over",
    "RNF-PRF-01 ms",
    "RNF-PRF-02 fps",
  ]);
  expect(outcome(opening(2_500.1), onGitHub)).toEqual([
    "over",
    "RNF-PRF-01 ms",
  ]);
  expect(outcome(rounds({ frames: every(2_004 / 99, 99) }), onGitHub)).toEqual([
    "over",
    "RNF-PRF-02 fps",
  ]);
  expect(text(run(), onGitHub).match(/(at least|up to) [\d.]+/g)).toEqual([
    "up to 2500",
    "at least 49.5",
    "up to 35.2",
  ]);
});

const stopped = (stop: Stop) => run({ stopped: stop });

it.each<[string, Run, string]>([
  [
    "the wrong program",
    stopped({ kind: "wrong program" }),
    "not the measuring build",
  ],
  ["a locked screen", stopped({ kind: "locked" }), "the screen is locked"],
  [
    "a page that never showed",
    stopped({ kind: "silent", last: "hidden" }),
    "the page was hidden",
  ],
  [
    "a page covered later",
    stopped({ kind: "silent", last: "covered" }),
    "the page was hidden",
  ],
  [
    "a page with no frame",
    stopped({ kind: "silent", last: "visible" }),
    'the last thing it said was "visible"',
  ],
  [
    "an app that ended",
    stopped({ kind: "ended", how: "exit code 101" }),
    "(exit code 101)",
  ],
  [
    "a window that does not follow",
    rounds({ followed: 59 }),
    "59 changes for 120 requests",
  ],
  [
    "one gesture that did not happen",
    run({ rounds: [...rounds({}).rounds.slice(1), round({ followed: 0 })] }),
    "0 changes for 120 requests",
  ],
  [
    "a still page below 58",
    rounds({ still: every(1_000 / 57.9) }),
    "the still page has 57.9 frames per second",
  ],
  [
    "a still page below 58 in most of the measures",
    run({
      rounds: [round(), ...rounds({ still: every(20) }).rounds.slice(1)],
    }),
    "the still page has 50 frames per second",
  ],
  [
    "a missing opening",
    run({ openings: [2_100, 460, 452, 490, 455] }),
    "got 5 and 5",
  ],
  [
    "a missing gesture",
    run({ rounds: rounds({}).rounds.slice(1) }),
    "got 6 and 4",
  ],
  ["a gesture with no frame", rounds({ frames: [] }), "no usable number"],
  ["an opening that is not a number", opening(NaN), "no usable number"],
  ["an opening before its launch", opening(-1), "no usable number"],
])("RNF-PRF-01 RNF-PRF-02: %s is never a pass", (_, measured, why) => {
  expect(outcome(measured, onGitHub)).toEqual(["not measured"]);
  const said = text(measured);
  expect(said.toLowerCase()).toContain(why);
  expect(said).toMatch(/^could not measure: /);
  expect(said).not.toMatch(/\||pass/i);
});

it("RNF-PRF-02: half of the changes and 58 still frames are enough to measure", () => {
  const edge = rounds({ followed: 60, still: every(1_000 / 58) });
  expect(outcome(edge)).toEqual(["within"]);
});
