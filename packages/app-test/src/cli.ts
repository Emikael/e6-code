// `just app <command>`: the same driver, one command at a time (RNF-MAN-01).
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import {
  type App,
  attach,
  isRunning,
  open,
  READY,
  results,
  type Running,
} from "./driver.ts";

const STATE = path.join(results, "state.json");
const USAGE =
  "usage: just app open | doctor | run <script> | click <selector> | type <selector> <text> | screenshot [file] | close";

function saved(): Running | undefined {
  try {
    return JSON.parse(readFileSync(STATE, "utf8")) as Running;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
    throw error;
  }
}

async function opened(): Promise<{ app: App; running: Running }> {
  const running = saved();
  if (!running)
    throw new Error("the app is not open: open it with `just app open`");
  try {
    return { app: await attach(running), running };
  } catch (error) {
    throw new Error(
      `${(error as Error).message}: run \`just app close\`, then open it again`,
      {
        cause: error,
      },
    );
  }
}

async function main([command, ...args]: string[]): Promise<void> {
  const [first, second] = args;
  switch (command) {
    case "open": {
      const before = saved();
      if (before && isRunning(before))
        throw new Error(
          "the app is already open: close it with `just app close`",
        );
      let who = "";
      await open({
        log: path.join(results, "app.log"),
        started: (running) => {
          writeFileSync(STATE, JSON.stringify(running));
          who = `process ${String(running.pid)}, port ${String(running.port)}`;
        },
      });
      console.log(`open: ${who}`);
      return;
    }
    case "doctor": {
      const { app, running } = await opened();
      console.log(
        `process ${String(running.pid)} is alive and holds port ${String(running.port)}`,
      );
      const page = await app.run(READY);
      console.log(`page: ${page as string}`);
      if (page !== "ready") process.exitCode = 1;
      return;
    }
    case "run": {
      if (first === undefined) break;
      console.log(JSON.stringify(await (await opened()).app.run(first)));
      return;
    }
    case "click": {
      if (first === undefined) break;
      await (await opened()).app.click(first);
      return;
    }
    case "type": {
      if (first === undefined || second === undefined) break;
      await (await opened()).app.type(first, second);
      return;
    }
    case "screenshot": {
      const file = path.resolve(first ?? path.join(results, "screenshot.png"));
      await (await opened()).app.screenshot(file);
      console.log(file);
      return;
    }
    case "close": {
      const running = saved();
      if (!running) throw new Error("the app is not open");
      if (!isRunning(running)) {
        rmSync(STATE);
        throw new Error("the app had already ended");
      }
      try {
        await (await attach(running)).close();
      } catch {
        // It is still the process that `open` started, so it can be stopped.
        process.kill(running.pid, "SIGKILL");
      }
      rmSync(STATE);
      console.log("closed");
      return;
    }
  }
  throw new Error(USAGE);
}

await main(process.argv.slice(2)).catch((error: unknown) => {
  console.error((error as Error).message);
  process.exitCode = 1;
});
