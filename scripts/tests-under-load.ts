// Runs `vitest run` several times, optionally slowed down, on every test file vitest finds or on those the arguments
// after `--` pick, and prints how long each test file and each test took, and which failed. For finding tests that fail
// on a busy Mac; `pnpm test` and CI start it only from its own tests, on two small test files.
//
// Usage: node scripts/tests-under-load.ts [--paused=FRACTION] [--taskpolicy=ARGS] [--runs N] [--limit-minutes M]
//          [-- <vitest arguments>]
//
// Two ways to slow the tests down without adding load to the Mac:
// --paused stops vitest and every process it started for that fraction of each tenth of a second, and lets them go on
//   for the rest, so they run as on a slower processor: --paused=0.5 makes work that took 1 s take about 2 s. The
//   helper prints the fraction it reached, which a busy Mac can push above the one asked for.
// --taskpolicy runs vitest under macOS's `taskpolicy` with those arguments, which every process the tests start
//   inherits. `taskpolicy -b` (low priority, slower cores) needs setpriority(2), which a sandboxed shell may not call;
//   "-c utility" runs, but on a Mac other work keeps busy it slows the tests by 60 to 100 times.
//
// Everything the helper writes goes into a new folder under the system's temporary folder, whose path it prints:
// vitest's JSON report and its own output of each run, and a summary.json. It stops vitest and every process vitest
// started when a run passes --limit-minutes (default 30), and on Ctrl-C, SIGTERM, SIGHUP, SIGQUIT or SIGALRM.
//
// It exits 1 when a run had a failure: vitest exited with another code than 0, a test or a file failed, or a file
// vitest lists didn't report. Otherwise it exits 0.

import { execFileSync, spawn } from "node:child_process";
import {
  closeSync,
  existsSync,
  mkdtempSync,
  openSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { loadavg, tmpdir } from "node:os";
import { join, relative } from "node:path";
import { parseArgs } from "node:util";

import { onStopSignal } from "./stop-signals.ts";

interface TestResult {
  fullName: string;
  status: string;
  duration?: number;
  failureMessages: string[];
}

interface FileResult {
  name: string;
  status: string;
  message: string;
  startTime: number;
  endTime: number;
  assertionResults: TestResult[];
}

interface Report {
  numTotalTests: number;
  numFailedTests: number;
  numPendingTests: number;
  testResults: FileResult[];
}

interface Run {
  wallSeconds: number;
  /** The fraction of the run vitest's processes were stopped by --paused. */
  pausedFraction: number;
  exitCode: number | null;
  loadBefore: number[];
  loadAfter: number[];
  tests: number;
  failed: number;
  timedOut: number;
  /** Tests that didn't run, as when a hook before them failed. */
  skipped: number;
  /** Test files vitest lists that the report doesn't hold. */
  absentFiles: string[];
  /** Failures that aren't a test's time limit, and files that failed outside any test (a hook's time limit, say). */
  otherFailures: string[];
  /** Seconds each file took, by its path in the repository. */
  files: Record<string, number>;
  /** Seconds each test took, by "file > full name". */
  testSeconds: Record<string, number>;
  /** The most test files that ran at the same time: all of them, and those in scripts/. */
  mostAtOnce: { all: number; scripts: number };
}

/** The most of these time spans that overlap at one moment. */
function mostAtOnce(spans: { start: number; end: number }[]) {
  const moments = spans
    .flatMap(({ start, end }) => [
      { at: start, step: 1 },
      { at: end, step: -1 },
    ])
    .sort((a, b) => a.at - b.at || a.step - b.step);
  let now = 0;
  let most = 0;
  for (const { step } of moments) {
    now += step;
    most = Math.max(most, now);
  }
  return most;
}

const usage =
  "Usage: node scripts/tests-under-load.ts [--paused=FRACTION] [--taskpolicy=ARGS] [--runs N] [--limit-minutes M] " +
  "[-- <vitest arguments>]";
const repo = join(import.meta.dirname, "..");
const vitest = join(repo, "node_modules", ".bin", "vitest");
const { values, positionals } = parseArgs({
  options: {
    paused: { type: "string", default: "0" },
    taskpolicy: { type: "string" },
    runs: { type: "string", default: "1" },
    "limit-minutes": { type: "string", default: "30" },
  },
  allowPositionals: true,
});
const runs = Number(values.runs);
const limitMs = Number(values["limit-minutes"]) * 60_000;
const paused = Number(values.paused);
if (
  !Number.isInteger(runs) ||
  runs < 1 ||
  !(limitMs > 0) ||
  !(paused >= 0 && paused < 1)
) {
  console.error(usage);
  process.exit(2);
}
const policy = values.taskpolicy?.split(" ").filter((arg) => arg !== "");
/** The length of one stop-and-go step of --paused, in milliseconds. */
const step = 100;

const out = mkdtempSync(join(tmpdir(), "e6-tests-under-load-"));
console.log(`Reports in ${out}`);

// The files a run should report on, as vitest finds them with these arguments.
const listed = join(out, "files.json");
execFileSync(
  vitest,
  ["list", "--filesOnly", `--json=${listed}`, ...positionals],
  {
    cwd: repo,
    stdio: "ignore",
  },
);
const expectedFiles = (
  JSON.parse(readFileSync(listed, "utf8")) as { file: string }[]
).map(({ file }) => relative(repo, file));
console.log(
  `${expectedFiles.length} test files; paused ${paused}; ${policy ? `taskpolicy ${policy.join(" ")}` : "no taskpolicy"}`,
);

let running: number | undefined;
let pausing: NodeJS.Timeout | undefined;

const pause = new Int32Array(new SharedArrayBuffer(4));

/** Sends the signal to every process of the group, and says whether any process of the group was left to get it. */
function signalGroup(group: number, signal: NodeJS.Signals | 0) {
  try {
    process.kill(-group, signal);
    return true;
  } catch {
    return false;
  }
}

const groupLeft = (group: number) => signalGroup(group, 0);

/**
 * Stops vitest and everything it started: they share the process group vitest leads. Waits without the event loop,
 * so that it also works while the helper exits.
 */
function stopRunning() {
  clearTimeout(pausing);
  pausing = undefined;
  if (running === undefined) return;
  const group = running;
  // A stopped process acts on SIGTERM only once it goes on.
  if (!signalGroup(group, "SIGCONT")) return;
  signalGroup(group, "SIGTERM");
  for (let waited = 0; waited < 5_000 && groupLeft(group); waited += 100) {
    Atomics.wait(pause, 0, 0, 100);
  }
  signalGroup(group, "SIGKILL");
}

/**
 * Stops the group for `paused` of each step and lets it go on for the rest, until stopRunning. Returns the
 * milliseconds it has kept the group stopped so far.
 */
function pauseInSteps(group: number) {
  const stopped = { ms: 0 };
  const stop = () => {
    if (!signalGroup(group, "SIGSTOP")) return;
    const since = performance.now();
    pausing = setTimeout(() => {
      signalGroup(group, "SIGCONT");
      stopped.ms += performance.now() - since;
      pausing = setTimeout(stop, step * (1 - paused));
    }, step * paused);
  };
  if (paused > 0) stop();
  return stopped;
}

onStopSignal(stopRunning);
process.on("exit", stopRunning);

const isTimeLimit = (message: string) => /timed out in \d+ms/i.test(message);
const firstLine = (text: string | undefined) => text?.split("\n")[0] ?? "";

async function runOnce(index: number): Promise<Run> {
  const report = join(out, `run-${index}.json`);
  const log = join(out, `run-${index}.log`);
  const args = [
    "run",
    "--reporter=default",
    "--reporter=json",
    `--outputFile.json=${report}`,
    ...positionals,
  ];
  const [command, commandArgs] = policy
    ? ["taskpolicy", [...policy, vitest, ...args]]
    : [vitest, args];
  const loadBefore = loadavg();
  const started = performance.now();
  const output = openSync(log, "w");
  const child = spawn(command, commandArgs, {
    cwd: repo,
    detached: true,
    stdio: ["ignore", output, output],
  });
  // vitest has its own copy of the log file's descriptor.
  closeSync(output);
  running = child.pid;
  console.log(`run ${index} started: process group ${child.pid}`);
  const stopped = child.pid === undefined ? { ms: 0 } : pauseInSteps(child.pid);
  const limit = setTimeout(() => {
    console.error(`run ${index} passed ${values["limit-minutes"]} minutes`);
    stopRunning();
  }, limitMs);
  const exitCode = await new Promise<number | null>((resolve, reject) => {
    child.on("error", reject);
    child.on("exit", (code) => resolve(code));
  });
  clearTimeout(limit);
  stopRunning();
  running = undefined;
  const wallSeconds = (performance.now() - started) / 1000;
  const pausedFraction = stopped.ms / 1000 / wallSeconds;
  const loadAfter = loadavg();

  const parsed: Report = existsSync(report)
    ? (JSON.parse(readFileSync(report, "utf8")) as Report)
    : {
        numTotalTests: 0,
        numFailedTests: 0,
        numPendingTests: 0,
        testResults: [],
      };
  const files: Record<string, number> = {};
  const tests: Record<string, number> = {};
  const otherFailures: string[] = [];
  if (!existsSync(report)) otherFailures.push("vitest wrote no report");
  let timedOut = 0;
  for (const file of parsed.testResults) {
    const path = relative(repo, file.name);
    files[path] = (file.endTime - file.startTime) / 1000;
    const testsFailed = file.assertionResults.some(
      (t) => t.status === "failed",
    );
    if (file.status === "failed" && (file.message !== "" || !testsFailed)) {
      otherFailures.push(
        `${path}: failed outside its tests: ${firstLine(file.message) || `no message, see ${log}`}`,
      );
    }
    for (const test of file.assertionResults) {
      tests[`${path} > ${test.fullName}`] = (test.duration ?? 0) / 1000;
      if (test.status !== "failed") continue;
      if (test.failureMessages.some(isTimeLimit)) timedOut += 1;
      else {
        otherFailures.push(
          `${path} > ${test.fullName}: ${firstLine(test.failureMessages[0])}`,
        );
      }
    }
  }
  const spans = (keep: (path: string) => boolean) =>
    parsed.testResults
      .filter((f) => keep(relative(repo, f.name)))
      .map((f) => ({ start: f.startTime, end: f.endTime }));
  return {
    wallSeconds,
    pausedFraction,
    exitCode,
    loadBefore,
    loadAfter,
    tests: parsed.numTotalTests,
    failed: parsed.numFailedTests,
    timedOut,
    skipped: parsed.numPendingTests,
    absentFiles: expectedFiles.filter((path) => !(path in files)),
    otherFailures,
    files,
    testSeconds: tests,
    mostAtOnce: {
      all: mostAtOnce(spans(() => true)),
      scripts: mostAtOnce(spans((path) => path.startsWith("scripts/"))),
    },
  };
}

const fixed = (n: number) => n.toFixed(1);
const done: Run[] = [];
for (let i = 1; i <= runs; i += 1) {
  const run = await runOnce(i);
  done.push(run);
  console.log(
    `run ${i}: ${run.failed} of ${run.tests} failed (${run.timedOut} by a test's time limit), ` +
      `${run.skipped} skipped, ${run.absentFiles.length} files absent, ` +
      `${fixed(run.wallSeconds)} s, paused ${run.pausedFraction.toFixed(2)}, exit ${run.exitCode}, ` +
      `at most ${run.mostAtOnce.all} files at once (${run.mostAtOnce.scripts} from scripts/), ` +
      `load ${run.loadBefore.map(fixed).join(" ")} -> ${run.loadAfter.map(fixed).join(" ")}`,
  );
  for (const failure of run.otherFailures) console.log(`  ${failure}`);
  for (const path of run.absentFiles) console.log(`  absent: ${path}`);
}

/** The largest and the middle value of each key's seconds across the runs, largest first. */
function spread(pick: (run: Run) => Record<string, number>) {
  const keys = new Set(done.flatMap((run) => Object.keys(pick(run))));
  return [...keys]
    .map((key) => {
      const seconds = done
        .map((run) => pick(run)[key])
        .filter((s) => s !== undefined)
        .sort((a, b) => a - b);
      return {
        key,
        max: seconds.at(-1) ?? 0,
        median: seconds[Math.floor(seconds.length / 2)] ?? 0,
      };
    })
    .sort((a, b) => b.max - a.max);
}

const files = spread((run) => run.files);
const tests = spread((run) => run.testSeconds);
writeFileSync(
  join(out, "summary.json"),
  JSON.stringify(
    { paused, taskpolicy: policy ?? null, args: positionals, runs: done },
    null,
    2,
  ),
);
console.log("\nfile: max s, median s");
for (const { key, max, median } of files) {
  console.log(`  ${key}: ${fixed(max)}, ${fixed(median)}`);
}
console.log("\nslowest 25 tests: max s, median s");
for (const { key, max, median } of tests.slice(0, 25)) {
  console.log(`  ${key}: ${fixed(max)}, ${fixed(median)}`);
}

const hadFailure = (run: Run) =>
  run.exitCode !== 0 ||
  run.failed > 0 ||
  run.otherFailures.length > 0 ||
  run.absentFiles.length > 0;
process.exitCode = done.some(hadFailure) ? 1 : 0;
