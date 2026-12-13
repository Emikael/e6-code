// Times the processes the script tests start, to tell how much of a slow test is starting processes and how much is
// their work. For finding why tests fail on a busy Mac; neither `pnpm test` nor CI runs it.
//
// Usage: node scripts/process-start-cost.ts [--runs N]
//
// It runs each command N times (default 3), one at a time, and prints the fastest, middle and slowest wall time, and
// the load average before and after, since on a busy Mac the times follow the load. The commands only read the
// repository; the one that writes (the notices command) writes into a new folder under the system's temporary
// folder, which the helper deletes at the end. Ctrl-C, SIGTERM, SIGHUP and SIGALRM stop the running command too.

import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { loadavg, tmpdir } from "node:os";
import { join } from "node:path";
import { parseArgs } from "node:util";

const repo = join(import.meta.dirname, "..");
const { values } = parseArgs({
  options: { runs: { type: "string", default: "3" } },
});
const runs = Number(values.runs);
if (!Number.isInteger(runs) || runs < 1) {
  console.error("Usage: node scripts/process-start-cost.ts [--runs N]");
  process.exit(2);
}

const scratch = mkdtempSync(join(tmpdir(), "e6-process-start-cost-"));
const node = process.execPath;
const offline = {
  CARGO_NET_OFFLINE: "true",
  npm_config_update_notifier: "false",
};

interface Command {
  label: string;
  command: string;
  args: string[];
}

const commands: Command[] = [
  { label: "node, nothing to run", command: node, args: ["-e", "0"] },
  {
    label: "node, loads scripts/notices.ts and stops at its options",
    command: node,
    args: ["scripts/notices.ts", "--no-such-option"],
  },
  {
    label: "node, loads scripts/check-bundle.ts and stops at its folders",
    command: node,
    args: ["scripts/check-bundle.ts"],
  },
  {
    label: "a stand-in tool (sh printing a file)",
    command: "/bin/sh",
    args: ["-c", "cat package.json > /dev/null"],
  },
  { label: "pnpm --version", command: "pnpm", args: ["--version"] },
  {
    label: "pnpm licenses list --json --prod",
    command: "pnpm",
    args: ["licenses", "list", "--json", "--prod"],
  },
  {
    label: "pnpm licenses list --json --dev",
    command: "pnpm",
    args: ["licenses", "list", "--json", "--dev"],
  },
  { label: "cargo --version", command: "cargo", args: ["--version"] },
  {
    label: "cargo tree (as scripts/notices.ts runs it)",
    command: "cargo",
    args: [
      "tree",
      "--frozen",
      "-p",
      "e6-code",
      "--target",
      "aarch64-apple-darwin",
      "--features",
      "tauri/custom-protocol",
      "-e",
      "normal,no-proc-macro",
      "--prefix",
      "none",
      "-f",
      "{p}",
    ],
  },
  {
    label: "cargo metadata (as scripts/notices.ts runs it)",
    command: "cargo",
    args: [
      "metadata",
      "--format-version",
      "1",
      "--frozen",
      "--filter-platform",
      "aarch64-apple-darwin",
    ],
  },
  {
    label: "rustc --print sysroot",
    command: "rustc",
    args: ["--print", "sysroot"],
  },
  {
    label: "the notices command on this repository",
    command: node,
    args: ["scripts/notices.ts", "--file", join(scratch, "notices.txt")],
  },
];

/** The process group of the running command, which it leads, and any process it started. */
let running: number | undefined;

/** Stops the running command and every process it started, then deletes the scratch folder. */
function cleanUp() {
  if (running !== undefined) {
    try {
      process.kill(-running, "SIGKILL");
    } catch {
      // The group is gone.
    }
  }
  rmSync(scratch, { recursive: true, force: true });
}

for (const signal of ["SIGINT", "SIGTERM", "SIGHUP", "SIGALRM"] as const) {
  process.on(signal, () => {
    cleanUp();
    process.exit(130);
  });
}

/** The processor seconds, user and system, that `time -p` printed last for the command and the processes it waited for. */
function cpuSeconds(timeOutput: string) {
  const field = (name: string) =>
    Number(
      [...timeOutput.matchAll(new RegExp(`^${name} ([\\d.]+)$`, "gm"))].at(
        -1,
      )?.[1] ?? NaN,
    );
  return field("user") + field("sys");
}

/**
 * Runs a command to its end under `time -p`; returns its wall time and processor time in seconds, and how it ended.
 * Wall time well above processor time is time spent waiting, on a busy Mac mostly for a processor.
 */
function time({ command, args }: Command) {
  const started = performance.now();
  const child = spawn("/usr/bin/time", ["-p", command, ...args], {
    cwd: repo,
    detached: true,
    env: { ...process.env, ...offline },
    stdio: ["ignore", "ignore", "pipe"],
  });
  running = child.pid;
  let stderr = "";
  child.stderr.setEncoding("utf8");
  child.stderr.on("data", (chunk: string) => (stderr += chunk));
  return new Promise<{ seconds: number; cpu: number; ended: string }>(
    (resolve, reject) => {
      const limit = setTimeout(() => cleanUpGroup(child.pid), 600_000);
      child.on("error", reject);
      child.on("close", (code, signal) => {
        clearTimeout(limit);
        cleanUpGroup(child.pid);
        running = undefined;
        resolve({
          seconds: (performance.now() - started) / 1000,
          cpu: cpuSeconds(stderr),
          ended: signal ?? `exit ${code}`,
        });
      });
    },
  );
}

/** Stops whatever is left of a command's process group. */
function cleanUpGroup(group: number | undefined) {
  if (group === undefined) return;
  try {
    process.kill(-group, "SIGKILL");
  } catch {
    // The group is gone.
  }
}

const fixed = (n: number) => n.toFixed(2);
console.log(
  `${runs} runs each; load ${loadavg()
    .map((n) => n.toFixed(1))
    .join(" ")}`,
);
console.log(
  "wall seconds: fastest, middle, slowest; processor seconds: middle; how it ended",
);
try {
  for (const command of commands) {
    const seconds: number[] = [];
    const cpu: number[] = [];
    const ended = new Set<string>();
    for (let i = 0; i < runs; i += 1) {
      const result = await time(command);
      seconds.push(result.seconds);
      cpu.push(result.cpu);
      ended.add(result.ended);
    }
    seconds.sort((a, b) => a - b);
    cpu.sort((a, b) => a - b);
    const middle = (values: number[]) =>
      values[Math.floor(values.length / 2)] ?? 0;
    console.log(
      `  ${command.label}: ${fixed(seconds[0] ?? 0)}, ${fixed(middle(seconds))}, ${fixed(seconds.at(-1) ?? 0)}; ` +
        `${fixed(middle(cpu))}; ${[...ended].join(", ")}`,
    );
  }
} finally {
  cleanUp();
}
console.log(
  `load ${loadavg()
    .map((n) => n.toFixed(1))
    .join(" ")}`,
);
