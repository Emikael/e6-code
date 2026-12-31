// The only file that speaks W3C WebDriver: https://www.w3.org/TR/webdriver2/
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import {
  closeSync,
  existsSync,
  mkdirSync,
  openSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import net from "node:net";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

export const results = path.resolve(
  import.meta.dirname,
  "../../../test-results/app",
);
const program = path.resolve(
  import.meta.dirname,
  "../../../target/debug/e6-desktop",
);
/** The argument of an app that stays open. The app ignores it. */
const MARK = "--just-app=";
const ELEMENT = "element-6066-11e4-a52e-4f735466cecf";

/** Says "ready" on the app's own page, loaded and drawn, and otherwise what is there. */
export const READY = `if (location.protocol !== "tauri:" || location.host !== "localhost") return "at " + location.href;
  if (document.readyState !== "complete") return "still loading";
  return document.querySelector("#root *") ? "ready" : "#root is empty"`;

/** Whether a person could act on it: the middle of the element is in the window, on top. */
const REACHABLE = `const element = document.querySelector(arguments[0]);
  element.scrollIntoView({ block: "nearest", inline: "nearest" });
  const { x, y, width, height } = element.getBoundingClientRect();
  return !element.closest(":disabled:not(fieldset)") && element.contains(document.elementFromPoint(x + width / 2, y + height / 2))`;

export type Json =
  null | boolean | number | string | Json[] | { [key: string]: Json };

export interface App {
  windows(): Promise<string[]>;
  /** The window that the calls below act on. */
  use(window: string): Promise<void>;
  /** Runs a function body in the page's own world. A promise that it returns is awaited. */
  run(script: string, ...args: Json[]): Promise<Json>;
  click(selector: string): Promise<void>;
  type(selector: string, text: string): Promise<void>;
  screenshot(file: string): Promise<void>;
  /** Closes every window and waits. The exit code is known only to who opened the app. */
  close(): Promise<number | null>;
}

/** An app that `just app open` left open. */
export interface Running {
  pid: number;
  port: number;
}

interface Child {
  alive(): boolean;
  stop(): void;
  code(): number | null;
}

export async function listen(server: net.Server): Promise<number> {
  await once(server.listen(0, "127.0.0.1"), "listening");
  return (server.address() as net.AddressInfo).port;
}

/**
 * macOS keeps the only record of the open apps, so none can be lost. The argument tells them
 * from the app of a test and of `just dev`, which run the same program.
 */
export function running(): Running[] {
  const ps = spawnSync("/bin/ps", ["-xww", "-o", "pid=,args="], {
    encoding: "utf8",
    // Any other locale writes the letters of a path in its own way.
    env: { LC_ALL: "en_US.UTF-8" },
    maxBuffer: 2 ** 26,
  });
  if (ps.error) throw ps.error;
  return ps.stdout.split("\n").flatMap((line) => {
    // Another program can carry these words too, but not right after its number.
    const [pid, port] = line.split(` ${program} ${MARK}`).map(Number);
    return pid && port ? [{ pid, port }] : [];
  });
}

/** Nothing is sent to a port before macOS says that only our process holds it. */
function holds(pid: number, port: number): boolean {
  const lsof = spawnSync(
    "/usr/sbin/lsof",
    ["-nP", `-iTCP:${String(port)}`, "-sTCP:LISTEN", "-Fp"],
    { encoding: "utf8" },
  );
  if (lsof.error) throw lsof.error;
  const holders = [...lsof.stdout.matchAll(/^p(\d+)$/gm)].map((match) =>
    Number(match[1]),
  );
  const other = holders.find((holder) => holder !== pid);
  if (other !== undefined)
    throw new Error(
      `port ${String(port)} belongs to process ${String(other)}, not to the app (process ${String(pid)})`,
    );
  return holders.length > 0;
}

async function call(
  port: number,
  method: string,
  route: string,
  body?: Json,
): Promise<Json> {
  const response = await fetch(`http://127.0.0.1:${String(port)}${route}`, {
    method,
    headers: { "content-type": "application/json" },
    body: body === undefined ? null : JSON.stringify(body),
    signal: AbortSignal.timeout(10_000),
  }).catch((cause: unknown) => {
    throw new Error(
      `the app did not answer ${method} ${route}: it ended, closed its window or hangs`,
      { cause },
    );
  });
  const { value } = (await response.json()) as { value: Json };
  if (!response.ok)
    throw new Error(`${method} ${route}: ${JSON.stringify(value)}`);
  return value;
}

async function newSession(port: number): Promise<string> {
  const value = await call(port, "POST", "/session", { capabilities: {} });
  const { sessionId } = value as { sessionId: string };
  // A script whose answer is lost in a navigation fails here, not after the default 30 s.
  await call(port, "POST", `/session/${sessionId}/timeouts`, { script: 5_000 });
  return sessionId;
}

function drive(port: number, session: string, child: Child): App {
  const send = (method: string, route: string, body?: Json) =>
    call(port, method, `/session/${session}${route}`, body);
  const run = (script: string, ...args: Json[]) =>
    send("POST", "/execute/sync", { script, args });
  const element = async (selector: string) => {
    const found = await send("POST", "/element", {
      using: "css selector",
      value: selector,
    });
    if ((await run(REACHABLE, selector)) !== true)
      throw new Error(
        `a person could not use "${selector}": it is hidden, disabled, covered or outside the window`,
      );
    return `/element/${(found as Record<typeof ELEMENT, string>)[ELEMENT]}`;
  };
  // The server lists them in a random order.
  const windows = async () =>
    ((await send("GET", "/window/handles")) as string[]).toSorted();
  const use = async (window: string) => {
    await send("POST", "/window", { handle: window });
  };
  return {
    windows,
    use,
    run,
    click: async (selector) => {
      await send("POST", `${await element(selector)}/click`, {});
    },
    type: async (selector, text) => {
      await send("POST", `${await element(selector)}/value`, { text });
    },
    screenshot: async (file) => {
      const png = (await send("GET", "/screenshot")) as string;
      mkdirSync(path.dirname(file), { recursive: true });
      writeFileSync(file, Buffer.from(png, "base64"));
    },
    close: async () => {
      // An app that no longer answers is still waited for, and then stopped.
      for (const window of await windows().catch(() => [])) {
        // The app ends with its last window, sometimes before it answers.
        await use(window)
          .then(() => send("DELETE", "/window"))
          .catch(() => undefined);
      }
      const deadline = Date.now() + 5_000;
      while (child.alive() && Date.now() < deadline) await sleep(20);
      if (!child.alive()) return child.code();
      child.stop();
      return null;
    },
  };
}

export async function attach({ pid, port }: Running): Promise<App> {
  if (!holds(pid, port))
    throw new Error(
      `process ${String(pid)} does not hold port ${String(port)}: run \`just app close\`, then open it again`,
    );
  return drive(port, await newSession(port), {
    alive: () => running().some((app) => app.pid === pid),
    stop: () => process.kill(pid, "SIGKILL"),
    code: () => null,
  });
}

/**
 * Opens the test build and waits until every window shows its page.
 *
 * With a `listener`, the dead proxy of each window points to that port and the app ends
 * with this process. Without one, the app stays open after this process ends, and `running`
 * finds it.
 */
export async function open(options: {
  log: string;
  listener?: number;
}): Promise<App> {
  const { log, listener } = options;
  // Without the feature, this program is the app people use, with their data.
  if (
    !existsSync(program) ||
    !readFileSync(program).includes("E6_TEST_LISTENER")
  )
    throw new Error(
      `${program} is not the test build: build it with \`just test-app\``,
    );
  const server = net.createServer();
  const port = await listen(server);
  server.close();

  mkdirSync(path.dirname(log), { recursive: true });
  const output = openSync(log, "w");
  const env: NodeJS.ProcessEnv = {
    HOME: process.env["HOME"],
    TMPDIR: process.env["TMPDIR"],
    TAURI_WEBDRIVER_PORT: String(port),
  };
  if (listener !== undefined) env["E6_TEST_LISTENER"] = String(listener);
  const args = listener === undefined ? [MARK + String(port)] : [];
  const spawned = spawn(program, args, {
    env,
    stdio: [listener === undefined ? "ignore" : "pipe", output, output],
    detached: listener === undefined,
  });
  closeSync(output);
  await once(spawned, "spawn");
  const pid = spawned.pid as number;
  if (listener === undefined) spawned.unref();
  const child: Child = {
    alive: () => spawned.exitCode === null && spawned.signalCode === null,
    stop: () => spawned.kill("SIGKILL"),
    code: () => spawned.exitCode,
  };

  let session: string | undefined;
  const state = async (): Promise<string> => {
    session ??= await newSession(port);
    const app = drive(port, session, child);
    const windows = await app.windows();
    // Reversed, so the first window stays current.
    for (const window of windows.toReversed()) {
      await app.use(window);
      const page = (await app.run(READY)) as string;
      if (page !== "ready") return `window "${window}": ${page}`;
    }
    return windows.length > 0 ? "ready" : "it has no window";
  };

  try {
    const deadline = Date.now() + 20_000;
    let last = "it does not answer";
    for (;;) {
      if (!child.alive()) {
        const how =
          spawned.signalCode ?? `exit code ${String(spawned.exitCode)}`;
        throw new Error(`the app ended at launch (${how})`);
      }
      if (holds(pid, port))
        last = await state().catch((error: unknown) => String(error));
      if (last === "ready" && session !== undefined)
        return drive(port, session, child);
      if (Date.now() > deadline)
        throw new Error(`the app did not show its page in 20 s: ${last}`);
      await sleep(50);
    }
  } catch (error) {
    let where = `its output is in ${log}`;
    if (child.alive() && session !== undefined) {
      const file = path.join(path.dirname(log), "launch.png");
      await drive(port, session, child)
        .screenshot(file)
        .then(
          () => (where += `, and a screenshot in ${file}`),
          () => undefined,
        );
    }
    child.stop();
    throw new Error(`${(error as Error).message}; ${where}`, { cause: error });
  }
}
