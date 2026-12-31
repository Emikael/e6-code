// `just bench`: opens the measuring build, asks it for numbers and judges them
// (RNF-PRF-01, RNF-PRF-02).
import {
  type ChildProcessByStdio,
  execFileSync,
  spawn,
} from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdirSync, openSync, readFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { createInterface } from "node:readline";
import type { Readable, Writable } from "node:stream";
import { setTimeout as sleep } from "node:timers/promises";
import { MEASURES } from "./budgets.ts";
import { meter, type Report } from "./meter.ts";
import { describe, judge, type Run, type Stop } from "./verdict.ts";

const root = path.resolve(import.meta.dirname, "../../..");
const program = path.join(root, "target/release/e6-desktop");
const log = path.join(root, "test-results/app/bench.log");

/** With a locked screen, WebKit draws no frame. */
function locked(): boolean {
  const session = execFileSync("/usr/sbin/ioreg", ["-n", "Root", "-d1"], {
    encoding: "utf8",
  });
  return /"CGSSessionScreenIsLocked" ?= ?Yes/.test(session);
}

/** Opens the app once, adds what it measures to `run`, and closes it. */
async function open(
  run: Run,
  rounds: number,
  errors: number,
): Promise<Stop | undefined> {
  const env: NodeJS.ProcessEnv = {
    HOME: process.env["HOME"],
    TMPDIR: process.env["TMPDIR"],
    E6_BENCH_SCRIPT: `(${meter.toString()})(${String(rounds)})`,
  };
  const start = Date.now();
  // The app ends when this pipe closes, so it never outlives this process.
  const app = spawn(program, [], {
    env,
    stdio: ["pipe", "pipe", errors],
    // The types of Node do not know which pipes exist when one of the three is a file.
  }) as ChildProcessByStdio<Writable, Readable, null>;
  await once(app, "spawn");
  const exit = once(app, "exit");
  const lines = createInterface({ input: app.stdout })[Symbol.asyncIterator]();
  const patience = () => sleep(20_000, undefined, { ref: false });

  try {
    let last: Report["step"] | undefined;
    let limit = patience();
    for (;;) {
      const line = await Promise.race([lines.next(), limit]);
      if (!line) return { kind: "silent", last };
      if (line.done) {
        await exit;
        const how = app.signalCode ?? `exit code ${String(app.exitCode)}`;
        return { kind: "ended", how };
      }
      // Anything else that the app prints is not an answer.
      if (!line.value.startsWith('{"step":')) continue;
      const report = JSON.parse(line.value) as Report;
      last = report.step;
      limit = patience();
      if (report.step === "covered") return { kind: "silent", last };
      if (report.step === "ready") run.openings.push(report.at - start);
      if (report.step === "round") run.rounds.push(report.round);
      // Only now: a report still on its way is lost when the app closes.
      if (report.step === "ready" && rounds === 0) return undefined;
      if (report.step === "round" && run.rounds.length === rounds)
        return undefined;
    }
  } finally {
    app.stdin.end();
    const kill = setTimeout(() => app.kill("SIGKILL"), 5_000);
    await exit;
    clearTimeout(kill);
  }
}

async function measure(run: Run): Promise<Stop | undefined> {
  // Without the marker, this program is the app people use, with their data.
  if (
    !existsSync(program) ||
    !readFileSync(program).includes("E6_BENCH_SCRIPT")
  )
    return { kind: "wrong program" };
  if (locked()) return { kind: "locked" };
  mkdirSync(path.dirname(log), { recursive: true });
  const errors = openSync(log, "w");
  for (let opening = 0; opening <= MEASURES; opening++) {
    // The last window stays open for the gestures.
    const rounds = opening === MEASURES ? MEASURES : 0;
    const stopped = await open(run, rounds, errors);
    if (stopped) return stopped;
  }
  return undefined;
}

const run: Run = { openings: [], rounds: [] };
run.stopped = await measure(run);
// docs/05: a shared machine is not the MacBook Air M1 of the limits.
const tolerance = process.env["GITHUB_ACTIONS"] === "true" ? 0.1 : 0;
const verdict = judge(run, tolerance);
if (verdict.kind !== "not measured") {
  const macos = execFileSync("/usr/bin/sw_vers", ["-productVersion"], {
    encoding: "utf8",
  }).trim();
  const spare = tolerance > 0 ? ", limits with 10% of tolerance" : "";
  console.log(`${os.cpus()[0]?.model ?? "?"}, macOS ${macos}${spare}\n`);
}
console.log(describe(verdict, run));
process.exitCode = verdict.kind === "within" ? 0 : 1;
