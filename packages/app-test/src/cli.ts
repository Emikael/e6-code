// `just app <command>`: the same driver, one command at a time (RNF-MAN-01).
import path from "node:path";
import { attach, open, READY, results, running } from "./driver.ts";

const USAGE =
  "usage: just app open | doctor | run <script> | click <selector> | type <selector> <text> | screenshot [file] | close";

/** How many words each command takes. Without it, a missing quote would run half a script. */
const WORDS = new Map([
  ["open", [0]],
  ["doctor", [0]],
  ["run", [1]],
  ["click", [1]],
  ["type", [2]],
  ["screenshot", [0, 1]],
  ["close", [0]],
]);

async function main([command = "", ...words]: string[]): Promise<void> {
  if (!WORDS.get(command)?.includes(words.length)) throw new Error(USAGE);
  const [first = "", second = ""] = words;
  const apps = running();
  const [found] = apps;

  if (command === "open") {
    if (found)
      throw new Error(
        "the app is already open: close it with `just app close`",
      );
    const app = await open({ log: path.join(results, "app.log") });
    const opened = running();
    if (opened.length === 0) {
      await app.close();
      throw new Error(
        "the list of processes does not show the name of this folder as it is, so no command would find the app: use a simpler name",
      );
    }
    for (const { pid, port } of opened)
      console.log(`open: process ${String(pid)}, port ${String(port)}`);
    return;
  }
  if (!found)
    throw new Error("the app is not open: open it with `just app open`");
  if (command === "close") {
    // More than one only when two `open` ran at the same time.
    for (const each of apps) {
      await attach(each)
        .then((app) => app.close())
        .catch(() => undefined);
      if (running().some(({ pid }) => pid === each.pid))
        process.kill(each.pid, "SIGKILL");
    }
    console.log("closed");
    return;
  }

  const app = await attach(found);
  switch (command) {
    case "doctor": {
      console.log(
        `process ${String(found.pid)} is alive and holds port ${String(found.port)}`,
      );
      const page = await app.run(READY);
      console.log(`page: ${page as string}`);
      if (page !== "ready") process.exitCode = 1;
      return;
    }
    case "run":
      console.log(JSON.stringify(await app.run(first)));
      return;
    case "click":
      await app.click(first);
      return;
    case "type":
      await app.type(first, second);
      return;
    case "screenshot": {
      const file = path.resolve(first || path.join(results, "screenshot.png"));
      await app.screenshot(file);
      console.log(file);
    }
  }
}

await main(process.argv.slice(2)).catch((error: unknown) => {
  console.error((error as Error).message);
  process.exitCode = 1;
});
