import type { Round } from "./verdict.ts";

/** What the page says, one per line of the app's output. */
export type Report =
  | { step: "hidden" | "visible" | "covered" | "mounted" }
  | { step: "ready"; at: number }
  | { step: "round"; round: Round };

/**
 * Measures from inside the page. It goes there as text, before the page's own code, so it
 * can use nothing from outside its body.
 */
export async function meter(rounds: number): Promise<void> {
  const { invoke } = (
    window as unknown as {
      __TAURI_INTERNALS__: {
        invoke: (command: string, args: object) => Promise<void>;
      };
    }
  ).__TAURI_INTERNALS__;

  let seen = false;
  let covered = false;
  const say = async (report: Report) => {
    // What was measured around a hidden moment is worth nothing.
    if (!covered) await invoke("report", { line: JSON.stringify(report) });
  };
  const look = () => {
    const { hidden } = document;
    // The page can start before its window shows, so only a later "hidden" is a cover.
    void say({ step: !hidden ? "visible" : seen ? "covered" : "hidden" });
    seen ||= !hidden;
    covered ||= hidden && seen;
  };
  look();
  document.addEventListener("visibilitychange", look);

  const frame = () =>
    new Promise<number>((resolve) => {
      requestAnimationFrame(resolve);
    });
  const watch = async (ms: number, act?: () => void) => {
    const frames: number[] = [];
    let last = await frame();
    const end = last + ms;
    while (last < end) {
      act?.();
      const now = await frame();
      frames.push(now - last);
      last = now;
    }
    return frames;
  };

  // The screen itself. A placeholder or an error can fill `#root` before it.
  while (!document.querySelector("#root main")) await frame();
  await say({ step: "mounted" });
  await frame();
  await frame();
  await new Promise((resolve) => setTimeout(resolve));
  await say({ step: "ready", at: performance.timeOrigin + performance.now() });

  for (let round = 0; round < rounds; round++) {
    const still = await watch(1_000);
    let asked = 0;
    let followed = 0;
    const follow = () => {
      followed++;
    };
    window.addEventListener("resize", follow);
    const frames = await watch(2_000, () => {
      asked++;
      // From 1180 to 1420 and back, never the same width twice in a row.
      const width = 1_180 + 8 * Math.abs(30 - (asked % 60));
      void invoke("resize", { width, height: 860 });
    });
    window.removeEventListener("resize", follow);
    await say({ step: "round", round: { still, frames, asked, followed } });
  }
}
