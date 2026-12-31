# Design

## Context

- The WebDriver build of M0-5 cannot measure speed: it never exists in a release build, and a timer in it wakes the app 20 times a second. `docs/adr/0001-real-app-test-on-macos.md` has the reasons.
- "Measured" below means with a prototype outside the repository, on 2026-12-31: the app of `main`, release profile, on a MacBook Air M1 with 8 GB, macOS 27.3, a 60 Hz display and the screen unlocked. The memory was full and other programs were open. "Read" means in the source of the pinned version, not tried.

| Opening the empty app (measured) | Runs | Time |
| --- | --- | --- |
| Right after another opening | 5 | median 460 ms (452 to 490) |
| After 15 to 20 s closed | 9 | 1007 to 2073 ms |
| First of a new build | 4 | 1741 to 1940 ms |

After 15 s closed, macOS read 200 to 420 MB back from the disk. Keeping the CPU busy in the pause changed nothing. So the limiter is memory, and our own part barely moves.

| Frames (measured) | Per second | 95% of frames |
| --- | --- | --- |
| Still page | 60 | 17 to 19 ms |
| Window resized on each frame | 60 | 17 to 18 ms |
| Page busy 20 ms per frame | 50.1 | 20 ms |
| Page busy 30 ms per frame | 33.6 | 30 ms |
| Page busy 40 ms per frame | 25.6 | 40 ms |

WebKit does not round a late frame up to the next refresh. That is why "95% in up to 32 ms" passes at 33 frames per second.

## Goals / Non-Goals

- **Goals:** a slower opening or a slower gesture turns the pull request red and is named; "could not measure" never looks like a pass; the app people use stays the same.
- **Non-Goals:** a profiler; a history of numbers; measuring the core, memory or CPU.

## Decisions

### 1. How the release app gives its numbers

| | A. No Rust change: a second Tauri config and a second front-end entry that reports to a local server | B. One Rust file behind the feature `bench`, applied at launch (chosen) |
| --- | --- | --- |
| The page that is measured | Another entry and another CSP, which must accept the server | The page and the CSP of the app. A script given at launch runs before them, and the CSP does not stop it (measured) |
| The keyboard | Taken from the person: only Rust can turn off the activation at launch (M0-5) | Left where it was (measured) |
| The way back | A port fixed when the app is built | The output of a process that is ours |
| Resizing the window | One more permission for the page | A command that only this build has |
| Code in the app's crate | None | An estimated 60 lines, which only this build compiles |

**B wins** on the first two lines: it measures the real page, and the person keeps typing.

Also considered:

- **The WebDriver build:** not in release, and its timer changes the numbers.
- **An observer outside the app, through macOS:** it needs the permission to record the screen, and cannot count the frames of the page.
- **A browser:** another engine than the one in the app.

### 2. What makes the measuring build different

```rust
// main.rs
#[cfg(any(feature = "webdriver", feature = "bench"))]
mod apart; // shared: identifier, no saved data, no focus, end with the standard input

#[cfg(feature = "bench")]
let (builder, context) = bench_build::prepare(builder, context)?;
```

- **From `apart.rs`, moved out of `test_build.rs`:** its own identifier, here `com.e6code.bench`; no saved data; opening without the keyboard; ending when the standard input closes. Saved data makes no measurable difference in the opening (measured).
- **Only here:** the window stays on top, because behind another one the page is "hidden" and gets no frame at all (measured); the script in `E6_BENCH_SCRIPT` runs before the page's code; the command `report` prints one line; the command `resize` sets the size of the window. Without the variable, the launch fails with an error.
- **Both features on at once must compile,** because clippy runs with `--all-features`. Nobody builds that app.
- **`just build` refuses it.** The script has the permissions of the page, so the search for the test server also looks for `E6_BENCH_SCRIPT`. The recipe removes the old app first, so the search never reads that one. The story that makes the release repeats it.
- **The permanent test of M0-5 skips a file that starts with `#![cfg(feature = "bench")]`.** `bench_build.rs` switches itself off, so no command of the real app can hide in it. The test reads every Rust file, and one with `invoke_handler` must have its commands declared in `build.rs` (read). Declaring ours would turn on Tauri's permission check for the app's own commands and write files into the source folder (read). The commands work with no permission today (measured).

### 3. The pieces

```text
packages/app-test/src/
├─ budgets.ts        the limits, as data. M12-1 counts on it
├─ meter.ts          runs in the page: opening, frames, gesture
├─ verdict.ts        numbers in, verdict out. No clock, no process
├─ verdict.test.ts   unit tests, in `just test-ts`
└─ bench.ts          opens, closes, prints, exits
```

```ts
export const budgets = {
  opening: { id: "RNF-PRF-01", medianMs: 1_000, coldMs: 2_000 }, // coldMs is only shown
  frames: { id: "RNF-PRF-02", minFps: 55, p95Ms: 32 },
};
export const onGitHub: typeof budgets; // the same shape, with the limits of that machine (section 7)

type Verdict =
  | { kind: "within" | "over"; rows: Row[] }
  | { kind: "not measured"; why: string };
export function judge(run: Run, limits: typeof budgets): Verdict;
```

- **`packages/app-test/`, not a new package.** Both open the real app and ask it something. The types of Node may only be there (`pnpm-workspace.yaml`), and a new package repeats its three config files for five files of code. The two share the package, not the driver: nothing of WebDriver enters here.
- **`meter.ts` is a function that goes to the page as text.** It works because Node has already removed the types (measured). It needs the types of the page, so the `tsconfig.json` of the package gets `dom`.
- **A verdict is one of three things,** so no code can read "not measured" as a pass.

### 4. What is measured

- **The program is opened directly, not by its icon.** It is about 25 ms faster (measured), and the process, its output and its end are ours.
- **The clock** starts just before the process is created. It stops after the `main` of the screen is there, two frames were drawn and the page's loop had one free turn. A placeholder in `#root` does not count. Both sides read the same clock of the system. When there is a core, M2-4 decides what "interactive" means.
- **Opening:** six in a row, each one closed before the next. The first is shown apart, beside the 2 s. The median of the other five is judged.
- **Frames:** the last window stays open. A still page for 1 s, then the resize for 2 s, five times. Each number is the median of the five, as RNF-PRF-02 asks.
- **The gesture:** on each frame the page asks Rust for another width, around 1300. In 2 s, 121 requests gave 113 `resize` events in the page (measured once), so the window really moved.
- **The still page is the control.** It says what this display can show before any gesture is judged.

### 5. Pass, over the limit, could not measure

| What happened | What the command says |
| --- | --- |
| Every median within its limit | A row per number: median, smallest, largest, limit, pass |
| One or more over | The same table. Each row over the limit has its RNF id and fails |
| The screen is locked | Could not measure: unlock the screen. Read from macOS before opening |
| The page is hidden | Could not measure: another window or a full-screen app covers it |
| No frame, or no report in 20 s | Could not measure: the page gave no answer, and the last thing it said |
| The app ended by itself | Could not measure: the app ended, with its exit code |
| `resize` events are less than half of the requests | Could not measure: the window did not follow the resize |
| The still page is below 58 frames per second | Could not measure: this display does not show 60, or the page works while it is still |

Only the first row exits with zero. "Half" and "58" are chosen, not measured: a resize that does nothing gives no event, and the still page gave 60. Nothing is saved: the table goes into the PR by hand.

### 6. The command, the step and the cost

```just
# Measure the opening and the frames of a release build; needs the screen unlocked
bench:
    @rm -f target/release/e6-desktop
    pnpm --filter @e6-code/desktop exec tauri build --no-bundle --features bench -- --frozen
    pnpm exec node packages/app-test/src/bench.ts
```

- `check.yml` gets one line, `- run: just bench`, after `just check` and in the same job.
- The first line of the recipe has the reason of `build-test-app`: with another build target, the command would measure the old program. `bench.ts` also refuses a program without `E6_BENCH_SCRIPT` in it, because that is the app people use, with their data.
- GitHub has its own limits, used when `GITHUB_ACTIONS` is `true`, which GitHub always sets: 2.5 s for the opening (section 7), and 10% of tolerance for the frames, 49.5 per second and 35.2 ms. The table shows these numbers.

| | Time |
| --- | --- |
| MacBook Air M1, release build | 73 s from zero, 14 to 22 s after a change in Rust (measured) |
| MacBook Air M1, window on top | 20 to 25 s (estimated) |
| GitHub today, whole job | 5 min 55 s of 15 (measured) |
| GitHub after, whole job | 8 to 10 min of 15 (estimated: neither the release build nor the speed there was measured) |

### 7. If GitHub does not hold the limits

This is only known at the first push. If the empty app is over a limit there, or gives no frame, I stop. The options:

1. **Keep on GitHub only what holds there,** such as the opening. The rest becomes a written step on a MacBook Air M1 before each PR that touches `apps/` or Tauri, Dependabot included.
2. **Give that machine its own limits,** in `budgets.ts`, from what the empty app does there, approved by you. They catch a change that makes the app slower, not the promise to the person.
3. **Take the step out of GitHub.** Everything becomes the written step of option 1.
4. **Another kind of machine.** It may cost money. A machine of our own would run the code of any pull request in a public repository, so I advise against it.

Not options: a limit loosened without your decision, or a run repeated until it passes.

**What happened, and the decision (2026-12-31).** The first run held both limits of the frames: 58.5 per second, and 95% in 20 ms. It did not hold the opening: 1856 ms (1758 to 1918) against 1100. The maintainer chose option 2, for the opening only: **2.5 s on GitHub**. It is the 1.86 s of the empty app there, plus the room of about 0.5 s that the same app has on a MacBook Air M1, rounded up. The 1 s stays on a person's Mac, and only `just bench` on a MacBook Air M1 proves it. One run gave the 1.86 s: how much it changes between runs, and which part of the opening is slow there, was not measured.

### 8. How the next stories add their number

| A story that | Adds |
| --- | --- |
| Brings a screen or a gesture (M2-4, the launch scene of M8) | The first screen needs a `main`, which ends the opening. What to do on each frame in `meter.ts`, and its two rows in `verdict.ts`. The limits are the same |
| Brings a second screen (M2-4) | The response to a click, 100 ms, in `budgets.ts`. The same story adds memory and CPU at rest |
| Has a latency limit in Rust (M1-3 or M1-6) | Criterion, as part of `just bench` |
| Gives the page its first Rust command | Two lines for this build. Declaring the command turns on the permission check for ours too, and a second `invoke_handler` replaces the first (read). Until then `just bench` says that it could not measure |
| Has six bots at work (M7) | The same gestures and memory, with the six on the screen |
| Makes the release (M12) | The size of the installer, the search for `E6_BENCH_SCRIPT` in the finished program, and the real cold opening by hand |

## Risks / Trade-offs

Budgets: RNF-PRF-01 and RNF-PRF-02, measured here for the first time. The app people use is the same program. Threats of `docs/05`: "XSS na interface" and "Outro processo local".

- [The measuring build reaches a person, and a script from outside runs in the page] → `just build` refuses it, and the release repeats the search. Even then, only who starts the program can give the script, and that build has another identifier and no saved data.
- [The opening is up to twice slower and still passes] → True: 0.46 s against a limit of 1 s. The room is for the core and the real interface. Step 7 of the validation compares two versions, and sees less than that.
- [The person's memory is full in the middle of a run] → The first opening brings WebKit back, and the other five follow at once. The proof has five runs in a row with the spread noted.
- [The real interface holds 1 s on an M1 and is over 2.5 s on GitHub] → Possible in M2-4. The room of 0.5 s was taken from the M1, and GitHub opens the empty app 3.4 to 4 times slower. If the rest slows down as much (a guess), 2.5 s there is about 0.7 s on an M1, and the prototype with the whole interface took 0.73 s. Then the maintainer decides the limit again.
- [GitHub's machine is slow by chance, and a good change turns red] → Possible, not measured. The median of five and the limits of that machine are what we have. A red run is looked at before it is started again.
- [macOS only] → The check of the locked screen is one function. The rest is Tauri and Node, for phase 3 to try.

## Migration Plan

Nothing to migrate. To undo: revert the PR. No GitHub setting changes.
