// RNF-SEG-02 in the real app: what M0-4 closed stays closed.
import { readdirSync, readFileSync } from "node:fs";
import net from "node:net";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { afterAll, afterEach, beforeAll, describe, expect, test } from "vitest";
import {
  askFor,
  inPage,
  leaving,
  preconnect,
  quiet,
  toNoName,
  toSite,
} from "./cases.ts";
import { type App, listen, open, READY, results } from "./driver.ts";

/**
 * How long a request gets to show up before "nothing arrived" counts. Too short is a false
 * pass: it must stay long enough for every way to show with the protections removed. On a
 * MacBook Air M1 the slowest one took 411 ms, the first time after a build, and no other
 * took more than 150 ms, also with the CPU busy. The control gets the same time, so a machine
 * that is too slow for it turns red.
 */
const SILENCE_MS = 1_000;
const rust = path.resolve(
  import.meta.dirname,
  "../../../apps/desktop/src-tauri",
);
const STAYED = `return window.e6Stayed === true && location.protocol === "tauri:" ? "stayed" : "left for " + location.href`;

/** Keeps the first line of each connection, which is all a site or a proxy needs here. */
async function listener() {
  const seen: string[] = [];
  const server = net.createServer((socket) => {
    socket.on("error", () => undefined);
    socket.once("data", (data) => {
      seen.push(data.toString().split("\r\n", 1)[0] ?? "");
      socket.destroy();
    });
  });
  return { seen, server, port: await listen(server) };
}

let site: Awaited<ReturnType<typeof listener>>;
let proxy: Awaited<ReturnType<typeof listener>>;
let app: App;
let windows: string[];

beforeAll(async () => {
  site = await listener();
  proxy = await listener();
  app = await open({
    log: path.join(results, "test.log"),
    listener: proxy.port,
  });
  windows = await app.windows();
});

afterAll(() => {
  site.server.close();
  proxy.server.close();
});

async function inEveryWindow(
  check: (index: number) => Promise<void>,
): Promise<void> {
  for (const [index, window] of windows.entries()) {
    try {
      await app.use(window);
      await check(index);
    } catch (error) {
      const file = path.join(results, `window-${String(index)}.png`);
      const shot = await app.screenshot(file).then(
        () => `screenshot in ${file}, `,
        () => "",
      );
      if (error instanceof Error)
        error.message = `window "${window}": ${error.message}\n${shot}app output in ${results}/test.log`;
      throw error;
    }
  }
}

/** Goes out from the current window. `tag` is in the address, so what arrives says who sent it. */
const goOut = (tag: string, url: string, script: string) =>
  app.run(
    `const [site, tag] = arguments; const url = ${url}; ${script}`,
    `http://127.0.0.1:${String(site.port)}`,
    tag,
  );

const arrived = (tag: string) =>
  [...site.seen, ...proxy.seen].filter((line) => line.includes(tag));

test.for(inPage)("RNF-SEG-02 $name", async ({ script, gives }) => {
  await inEveryWindow(async () => {
    expect(await app.run(script)).toEqual(gives);
  });
});

test("RNF-SEG-02 control: a preconnect arrives at the proxy of the test", async () => {
  await inEveryWindow(async (index) => {
    const tag = `w${String(index)}-preconnect`;
    await goOut(tag, toNoName, preconnect);
    await expect
      .poll(() => arrived(tag), {
        timeout: SILENCE_MS,
        message:
          "the preconnect did not arrive at the proxy of the test: check this window's `proxyUrl` in tauri.conf.json and the `macos-proxy` feature of tauri",
      })
      .toContainEqual(expect.stringMatching(/^CONNECT /));
  });
});

describe.for(leaving)("RNF-SEG-02 the window stays: $target", (to) => {
  // A page that left would fail every case after its own, so it goes back.
  afterEach(async () => {
    for (const window of windows) {
      await app.use(window);
      if ((await app.run(READY)) === "ready") continue;
      // Later, so the answer of this script is not lost with the page.
      await app.run("setTimeout(() => history.back())");
      await expect
        .poll(() => app.run(READY), { timeout: 10_000 })
        .toBe("ready");
    }
  });

  test.for(to.ways)("$name", async ({ name, script }) => {
    await inEveryWindow(async (index) => {
      const tag = `w${String(index)}-${String(leaving.indexOf(to))}-${name}`;
      await app.run("window.e6Stayed = true");
      await goOut(tag, to.url, script);
      await sleep(SILENCE_MS);
      expect(arrived(tag), "something got out").toEqual([]);
      expect(await app.run(STAYED)).toBe("stayed");
    });
  });
});

describe("RNF-SEG-02 nothing reaches a site on this Mac", () => {
  const tagOf = (index: number, name: string) => `w${String(index)}-${name}`;

  beforeAll(async () => {
    await inEveryWindow(async (index) => {
      await app.run("window.e6Stayed = true");
      for (const { name, script } of quiet)
        await goOut(tagOf(index, name), toSite, script);
    });
    await sleep(SILENCE_MS);
  });

  test.for(quiet)("$name", async ({ name }) => {
    await inEveryWindow(async (index) => {
      expect(arrived(tagOf(index, name)), "something got out").toEqual([]);
      expect(await app.run(STAYED)).toBe("stayed");
    });
  });
});

test("RNF-SEG-02 no window opened during the test", async () => {
  expect(await app.windows()).toEqual(windows);
});

// After the others: if closing the window is ever accepted, the app is gone.
test("RNF-SEG-02 the page may only move the window and toggle its size", async () => {
  // The build writes this list.
  const manifests = JSON.parse(
    readFileSync(path.join(rust, "gen/schemas/acl-manifests.json"), "utf8"),
  ) as Record<
    string,
    { permissions: Record<string, { commands: { allow: string[] } }> }
  >;
  const commands = Object.entries(manifests).flatMap(([plugin, manifest]) =>
    Object.values(manifest.permissions).flatMap(({ commands }) =>
      commands.allow.map((command) =>
        plugin === "__app-acl__"
          ? command
          : `plugin:${plugin.replace("core:", "")}|${command}`,
      ),
    ),
  );
  expect(commands).toContain("plugin:window|close");
  // A command of our own is there only if `build.rs` declares it. Without that, every page
  // may call it.
  const source = readdirSync(path.join(rust, "src"), {
    recursive: true,
    encoding: "utf8",
  })
    .filter((file) => file.endsWith(".rs"))
    .map((file) => readFileSync(path.join(rust, "src", file), "utf8"))
    // A file that switches itself off is only in the measuring build, which no person
    // receives: `just build` refuses it.
    .filter((text) => !text.includes('\n#![cfg(feature = "bench")]\n'));
  if (source.some((text) => text.includes("invoke_handler")))
    expect(
      Object.keys(manifests),
      "declare the commands of the app in `build.rs`",
    ).toContain("__app-acl__");
  await inEveryWindow(async () => {
    expect(await app.run(askFor, [...new Set(commands)].toSorted())).toEqual([
      "plugin:window|internal_toggle_maximize",
      "plugin:window|start_dragging",
    ]);
  });
});

test("RNF-SEG-02 RNF-MAN-01 closing the window ends the app with zero", async () => {
  expect(await app.close()).toBe(0);
});
