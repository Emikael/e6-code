// Numbers in, verdict out: no clock and no process, so every answer has a unit test.
import { budgets, MEASURES } from "./budgets.ts";

/** Below this, the display or the page is the limit, and not the gesture. */
const STILL_FPS = 58;

/** A still page, then the resize: the time of each frame, in milliseconds. */
export interface Round {
  still: number[];
  frames: number[];
  /** Widths that the page asked for, and `resize` events that it got. */
  asked: number;
  followed: number;
}

export type Stop =
  | { kind: "wrong program" }
  | { kind: "locked" }
  | { kind: "ended"; how: string }
  | { kind: "silent"; last: string | undefined };

export interface Run {
  /** In milliseconds. The first one is shown and never judged. */
  openings: number[];
  rounds: Round[];
  /** Why the run ended before its last measure. */
  stopped?: Stop | undefined;
}

interface Row {
  id: string;
  what: string;
  unit: string;
  median: number;
  smallest: number;
  largest: number;
  limit: number;
  /** Whether the limit is the least that passes, and not the most. */
  least: boolean;
  pass: boolean;
}

type Verdict =
  | { kind: "within" | "over"; rows: Row[] }
  | { kind: "not measured"; why: string };

/**
 * One decimal, for the numbers and the limits. What is shown is what is judged, and
 * 1000 * 1.1 is not a little more than 1100.
 */
const round = (value: number) => Math.round(value * 10) / 10;
const sorted = (values: number[]) => values.toSorted((a, b) => a - b);
const median = (values: number[]) =>
  sorted(values)[Math.floor(values.length / 2)] ?? NaN;
const fps = (frames: number[]) =>
  round((1_000 * frames.length) / frames.reduce((sum, ms) => sum + ms, 0));
/** The time that 95% of the frames keep. */
const p95 = (frames: number[]) =>
  round(sorted(frames)[Math.ceil(frames.length * 0.95) - 1] ?? NaN);

function whyStopped(stop: Stop): string {
  switch (stop.kind) {
    case "wrong program":
      return "target/release/e6-desktop is missing, or is not the measuring build. `just bench` builds it";
    case "locked":
      return "the screen is locked. Unlock it and run again";
    case "ended":
      return `the app ended by itself (${stop.how}). Its errors are in test-results/app/bench.log`;
    case "silent":
      if (stop.last === "hidden" || stop.last === "covered")
        return "the page was hidden. Another window or a full-screen app covers it";
      return `the page gave no answer in 20 seconds. ${stop.last === undefined ? "It never said anything" : `The last thing it said was "${stop.last}"`}`;
  }
}

function whyNotMeasured({
  openings,
  rounds,
  stopped,
}: Run): string | undefined {
  if (stopped) return whyStopped(stopped);
  if (openings.length !== MEASURES + 1 || rounds.length !== MEASURES)
    return `it needs ${String(MEASURES + 1)} openings and ${String(MEASURES)} gestures, and got ${String(openings.length)} and ${String(rounds.length)}`;
  const numbers = rounds.flatMap(({ still, frames }) => [
    fps(still),
    fps(frames),
    p95(frames),
  ]);
  if (![...openings, ...numbers].every((n) => Number.isFinite(n) && n > 0))
    return "a measure has no usable number";
  const still = median(rounds.map((each) => fps(each.still)));
  if (still < STILL_FPS)
    return `the still page has ${String(still)} frames per second. This display does not show 60, or the page works while it is still`;
  const stuck = rounds.find(({ asked, followed }) => followed * 2 < asked);
  if (stuck)
    return `the window did not follow the resize: ${String(stuck.followed)} changes for ${String(stuck.asked)} requests`;
  return undefined;
}

/** `tolerance` is a fraction of each limit: 0.1 is 10%. */
export function judge(run: Run, tolerance: number): Verdict {
  const why = whyNotMeasured(run);
  if (why !== undefined) return { kind: "not measured", why };

  const row = (
    { id, what, unit }: Pick<Row, "id" | "what" | "unit">,
    values: number[],
    budget: number,
    least = false,
  ): Row => {
    const limit = round(budget * (least ? 1 - tolerance : 1 + tolerance));
    const middle = round(median(values));
    return {
      id,
      what,
      unit,
      median: middle,
      smallest: round(Math.min(...values)),
      largest: round(Math.max(...values)),
      limit,
      least,
      pass: least ? middle >= limit : middle <= limit,
    };
  };
  const { opening, frames } = budgets;
  const gestures = run.rounds.map((each) => each.frames);
  const rows = [
    row(
      { id: opening.id, what: "Opening again right away", unit: "ms" },
      run.openings.slice(1),
      opening.medianMs,
    ),
    row(
      { id: frames.id, what: "Resize, frames per second", unit: "fps" },
      gestures.map(fps),
      frames.minFps,
      true,
    ),
    row(
      { id: frames.id, what: "Resize, 95% of the frames", unit: "ms" },
      gestures.map(p95),
      frames.p95Ms,
    ),
  ];
  return { kind: rows.every(({ pass }) => pass) ? "within" : "over", rows };
}

/** The verdict in words, ready for a pull request. */
export function describe(verdict: Verdict, run: Run): string {
  if (verdict.kind === "not measured")
    return `could not measure: ${verdict.why}`;
  const rows = verdict.rows.map((row) => {
    const cells = [row.median, row.smallest, row.largest].map(
      (value) => `${String(value)} ${row.unit}`,
    );
    const limit = `${row.least ? "at least" : "up to"} ${String(row.limit)} ${row.unit}`;
    const result = row.pass ? "pass" : `OVER THE LIMIT (${row.id})`;
    return `| ${[row.what, ...cells, limit, result].join(" | ")} |`;
  });
  const still = median(run.rounds.map((each) => fps(each.still)));
  return `| Median of ${String(MEASURES)} | Median | Smallest | Largest | Limit | Result |
| --- | --- | --- | --- | --- | --- |
${rows.join("\n")}

First opening, not judged: ${String(round(run.openings[0] ?? NaN))} ms. The limit of a cold one is ${String(budgets.opening.coldMs)} ms, checked by hand.
Still page, the control: ${String(still)} fps.`;
}
