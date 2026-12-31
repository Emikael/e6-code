// RNF-SEG-02 in the real app: what M0-4 closed stays closed.
import net from "node:net";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { afterAll, afterEach, beforeAll, describe, expect, test } from "vitest";
import {
  closing,
  inPage,
  leaving,
  preconnect,
  quiet,
  targets,
} from "./cases.ts";
import { type App, listen, open, READY, results } from "./driver.ts";

/**
 * How long a request gets to show up before "nothing arrived" counts. Too short is a false
 * pass: it must stay long enough for every way to show with the protections removed. On a
 * MacBook Air M1 the slowest one took 411 ms, the first time after a build, and no other
 * took more than 150 ms, also with the CPU busy.
 */
const SILENCE_MS = 1_000;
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
  ({ app } = await open({
    log: path.join(results, "test.log"),
    listener: proxy.port,
  }));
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

const siteUrl = (index: number, way: string) =>
  `http://127.0.0.1:${String(site.port)}/${String(index)}/${way}`;

const requestsFor = (index: number, way: string) =>
  site.seen.filter(
    (line) =>
      line.split(" ")[1]?.split("?")[0] ===
      new URL(siteUrl(index, way)).pathname,
  );

const hostFor = (index: number, way: string) =>
  `${way}-${String(index)}.e6-probe.invalid`;

/** The address that `leaving` is given, and what was received from it. */
const hearers = {
  site: {
    address: siteUrl,
    received: requestsFor,
    says: "the site got a request",
  },
  proxy: {
    address: (index: number, way: string) => `https://${hostFor(index, way)}`,
    received: (index: number, way: string) =>
      proxy.seen.filter((line) =>
        line.startsWith(`CONNECT ${hostFor(index, way)}:443 `),
      ),
    says: "the proxy got a connection",
  },
  nobody: { address: () => "", received: () => [], says: "" },
};

test.for(inPage)("RNF-SEG-02 $name", async ({ script, gives }) => {
  await inEveryWindow(async () => {
    expect(await app.run(script)).toBe(gives);
  });
});

test("RNF-SEG-02 control: a preconnect arrives at the proxy of the test", async () => {
  await inEveryWindow(async (index) => {
    const host = `preconnect-${String(index)}.e6-probe.invalid`;
    await app.run(preconnect, `https://${host}`);
    await expect
      .poll(() => proxy.seen, {
        timeout: 5_000,
        message:
          "the preconnect did not arrive at the proxy of the test: check this window's `proxyUrl` in tauri.conf.json and the `macos-proxy` feature of tauri",
      })
      .toContainEqual(expect.stringMatching(`^CONNECT ${host}:443 `));
  });
});

describe.for(targets)("RNF-SEG-02 the window stays: $name", (target) => {
  const { address, received, says } = hearers[target.heardBy];
  const skips: readonly string[] = target.skips;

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

  test.for(leaving.filter((way) => !skips.includes(way.name)))(
    "RNF-SEG-02 $name",
    async (way) => {
      await inEveryWindow(async (index) => {
        await app.run("window.e6Stayed = true");
        await app.run(
          `const url = ${target.url}; ${way.script}`,
          address(index, way.name),
        );
        await sleep(SILENCE_MS);
        expect(received(index, way.name), says).toEqual([]);
        expect(await app.run(STAYED)).toBe("stayed");
      });
    },
  );
});

describe("RNF-SEG-02 nothing reaches a site on this Mac", () => {
  beforeAll(async () => {
    await inEveryWindow(async (index) => {
      await app.run("window.e6Stayed = true");
      for (const way of quiet)
        await app.run(
          `const url = arguments[0]; ${way.script}`,
          siteUrl(index, way.name),
        );
    });
    await sleep(SILENCE_MS);
  });

  test.for(quiet)("RNF-SEG-02 $name", async ({ name }) => {
    await inEveryWindow(async (index) => {
      expect(requestsFor(index, name), "the site got a request").toEqual([]);
      expect(await app.run(STAYED)).toBe("stayed");
      expect(await app.windows()).toEqual(windows);
    });
  });
});

test("RNF-SEG-02 closing the window is refused", async () => {
  await inEveryWindow(async () => {
    const got = await app
      .run(closing)
      .catch((error: unknown) => `no answer, so it closed: ${String(error)}`);
    expect(got).toBe("refused");
  });
});

test("RNF-SEG-02 RNF-MAN-01 closing the window ends the app with zero", async () => {
  expect(await app.close()).toBe(0);
});
