# Proposal

Story: **M0-6 Performance budgets**. Covers RNF-PRF-01 (opening) and RNF-PRF-02 (frames). The measuring build also touches RNF-SEG-02, and the new step on GitHub RNF-MAN-01.

## Why

The limits for opening and frames exist only on paper. They were measured once, by hand, on the prototype. If a change makes the app slow, nothing notices until a person feels it. This change adds one command that measures the real app and fails above the limit, and GitHub runs it on every pull request.

## What Changes

- A measuring build: the release app with one more Rust file, behind the Cargo feature `bench`. `just build` refuses an app that carries it.
- `just bench`: opens that build six times, resizes its window, prints a short table and exits with non-zero above a limit, or when it could not measure.
- The limits, in one typed file of `packages/app-test/`, beside the code that measures.
- One more step in the job that GitHub already requires, after `just check`.
- RNF-PRF-01 and RNF-PRF-02 say how each limit is measured, and RNF-PRF-02 gets a second limit.
- A few lines each in `AGENTS.md`, `.claude/settings.json`, the `design-3d` sub-agent, `docs/02`, `docs/03`, `docs/05`, `docs/backlog.md` and `docs/design/decisions.md`.

An estimated 500 written lines, a quarter of them unit tests. It fits one PR. No new dependency.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-app`: adds how fast the app opens, how smooth it stays, and that the app a person receives runs no script from outside.
- `developer-workflow`: adds the command that measures, what counts as "could not measure", and what a measuring run leaves behind. "Every pull request to main is checked on a clean machine" changes.

## Impact

The app that people receive does not change: without the feature, the new file is not compiled. `Cargo.lock` and `pnpm-lock.yaml` stay as they are. On a person's machine, `target/release` takes about 760 MB more (measured).

## Out of scope

- The core in Rust, which does not exist yet: its time and memory join in M2-4.
- Making anything faster. The empty app is inside both limits of this check.
- Keeping a history, or a tool that compares two versions. Comparing is running the command in two clones, five times, alternating.
- Windows and Linux (phase 3), and the iPhone (phase 2).

## Assumptions

Answer "all" or by number. The first four change what blocks a merge or how you work.

1. **For this check, "cold" means closed and opened again right away, and the limit is 1 s.** The command opens the app six times in a row, shows the first one apart, and judges the median of the other five. Reason: the same empty app takes 0.46 s right after another opening, and 1.0 to 2.1 s after 15 to 20 s closed. The memory of this Mac was full, and macOS had to read WebKit back from the disk. That part is not our code, so it cannot decide a merge. With a limit of 2 s, the app could become four times slower and still pass. The prototype with the whole interface took 0.73 s (0.71 to 1.00) in P0-3, so 1 s is tight and possible. Cost: the check does not prove the 2 s of RNF-PRF-01. They stay for the real cold opening: the command shows the first opening beside them without judging it, and a person checks them before each release (M12), on a MacBook Air M1. **An empty app already took 2.07 s once, with the memory full,** so the real app has less room than the number suggests. Alternative: 2 s here too.
2. **Frames get a second limit: at least 55 per second in every gesture,** beside "95% in up to 32 ms". Reason: a page that is busy for 30 ms in every frame runs at 33 frames per second, and passes today's rule. Cost: less room. The prototype ran at 57 to 59 while changing screens without stopping. Alternative: keep only the 32 ms, and accept 33 frames per second as smooth.
3. **`just bench` stays out of `just check`.** It is one more step of the same job on GitHub, so a limit that is exceeded blocks the merge, and no GitHub setting changes. On your machine it runs when the interface, the startup, Tauri or a dependency of the app changed, on a MacBook Air M1. Reason: it needs the screen unlocked, and a window on top of your work for an estimated 20 to 25 s. `just check` works with the screen locked today, and would stop working. The release build also takes 14 to 22 s after each change in Rust. Cost: a slow change can pass on your machine and fail only on GitHub. Alternative: inside `just check`, with those costs every time.
4. **On GitHub every limit gets 10% of tolerance, as `docs/05` says.** Reason: we have never seen the speed of that machine, and it is not a MacBook Air M1. Cost: this story may stop at the first push. If the empty app does not hold the limits there, or no frame comes, I stop and bring you the options in design section 7. No limit is loosened in silence, and nothing is repeated until it passes. Alternative: only show the numbers on GitHub, and block nothing. **Changed on 2026-12-31:** the opening did not hold there, and the maintainer gave it a limit of its own on GitHub, 2.5 s (design section 7).
5. **Criterion does not enter now.** Reason: it measures Rust code that runs many times, and there is none yet. Cost: `just bench` does less than `AGENTS.md` promises today, so that line changes. Criterion enters with the first story that has a latency limit, M1-3 or M1-6. Alternative: add it now, measuring nothing.
6. **Not measured now: the response to a click (100 ms), the six bots, memory, CPU and the size of the installer.** Each one goes to the backlog, with the story that can measure it: the click, memory and CPU to M2-4, the six bots to M7, the installer to M12. Reason: the app has one empty screen, with nothing to click and no second screen to open. The only gesture today is resizing the window. Cost: until then, those limits have only the numbers of the prototype. Alternative: measure memory and CPU of the empty app now, which would say little about the real one.

Detail:

7. **The permanent test of M0-5 skips one file, by name: the new Rust file.** Reason: that test asks every Rust command to be declared, and the two commands of the measuring build are not. No person receives them, and `just build` checks that. Alternative: declare them, which makes Tauri write permission files into the source folder for commands that the real app does not have.
