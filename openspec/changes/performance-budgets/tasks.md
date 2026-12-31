# Tasks

One local commit per task that changes a file. Nothing is pushed before 5.1. Every deliberate slowness and breakage happens in a temporary clone. The screen must be unlocked for every task that runs `just bench`.

## 1. The measuring build, the meter and the command

- [x] 1.1 (`rust-core`) The feature `bench`, `bench_build.rs`, `apart.rs` and the lines in `main.rs`, as in design section 2. Done when:
  - a release build with the feature runs a script given at launch, prints what it reports, and changes the size of its window;
  - it ends when its standard input closes, leaves nothing of the page in the person's Library, and the person's app keeps the keyboard. Without `E6_BENCH_SCRIPT`, the launch fails with an error that names it;
  - `just lint-rust` and `just test-rust` pass with both features on, and nothing of `apart.rs` is still written twice.
- [x] 1.2 (`qa`, after 1.1) The permanent test of M0-5 skips `bench_build.rs`, with the reason in the code. Changed after 4.2: by the line that switches the file off, not by name. Done when `just test-app` passes, and still fails in a temporary clone where `main.rs` has a command that `build.rs` does not declare.
- [x] 1.3 (`performance`, after 1.1) `budgets.ts`, `meter.ts`, `verdict.ts` with its unit tests, and `bench.ts`, as in design sections 3 to 5. Done when:
  - the unit tests cover each row of the table in design section 5, a value exactly at each limit, and the tolerance, and each test name has its RNF id;
  - `just types`, `just lint-ts` and `just test-ts` pass, and `just test-ts` opens no window.
- [x] 1.4 (`release`, after 1.3) `just bench`, the longer search in `just build`, the step in `check.yml`, and `Bash(just bench)` in `.claude/settings.json`, as in design section 6. Done when:
  - `just bench` prints the table and exits with zero, `just check` passes without running it, and `git status` is clean after both;
  - with `bench` turned on by default, `just build` exits with non-zero, says why and leaves no app;
  - the time with the window on the screen and the time of the build are noted for the PR.

## 2. Proof that the command notices

- [x] 2.1 (`performance`, after 1.4) Make the app slow, one way at a time. Done when `just bench` exits with non-zero and names what is below, and the original passes again:
  - a page that takes 1.2 s more to mount: the opening, RNF-PRF-01;
  - a `resize` handler that is busy for 30 ms, or a little less if the resize itself adds to it: only the frames per second, RNF-PRF-02, with the 95% inside its limit;
  - the same handler busy for 40 ms: both limits of RNF-PRF-02.
- [x] 2.2 (`performance`) Make it impossible to measure, one way at a time. Done when `just bench` exits with non-zero, says "could not measure" and the reason below, and shows no pass:
  - a window that is not on top, with another one over it: hidden;
  - a program that ends at launch: ended, with its exit code, without waiting for the time limit;
  - a `resize` that does nothing: the window did not follow;
  - a page that is busy for 30 ms in every frame from the start: the still page;
  - the screen locked by the maintainer after the command was started with a delay: locked, before any window opens.
- [x] 2.3 (`performance`) Run the original five times in a row. Done when the five pass, and the median, the smallest and the largest of each number are noted for the PR beside the ones in the design. A run that fails is explained, not repeated.
- [x] 2.4 (`performance`) Stop the command with Ctrl-C and with `kill -9`, while it opens and while it resizes. Done when the app is gone within 5 seconds each time.

## 3. Docs

- [x] 3.1 (`docs-i18n`) The guides. Done when the diff shows only these lines:
  - `AGENTS.md`, commands: `just bench` moves to the commands that exist, with the release build, the unlocked screen, the window on top and "not in `just check`". A line stays in the second table: Criterion, with the first story that has a latency limit;
  - `AGENTS.md`, other lines: the meter in the repository map; the rule of `main` names `just bench` too; in the validation, "budgets" leaves step 3, step 7 says when `just bench` runs and on which Mac, and step 9 says that GitHub runs it;
  - `.claude/agents/design-3d.md`: the launch scene joins `just bench` with the story that brings it. Today the line says that a scene is already there.
- [x] 3.2 (`docs-i18n`) The product docs. Done when the diff shows only these lines, and `just check` passes:
  - `docs/02`: RNF-PRF-01 says that `just bench` judges openings in a row, with a limit of 1 s, and that the 2 s are the real cold opening, checked by hand before each release. RNF-PRF-02 gets the 55 frames per second. `docs/03`: the meter in the tree;
  - `docs/05`: what `just bench` measures today, in the levels and in the gates; that it is a step of the same required check, outside `just check`; and the cold opening by hand in "Antes de cada release";
  - `docs/backlog.md`: M2-4 gets the click, memory, CPU and what "interactive" means with a core; M7 gets the six bots; the paragraph of M12 gets the size of the installer, the second search and the cold opening;
  - `docs/design/decisions.md`: the row of the limits says that M0-6 measures the opening and the frames of the app, and M2-4, M7 and M12 the rest.

## 4. Validation (`AGENTS.md`, "Validation of every story")

Steps 1 to 4 are the design and sections 1 and 2. Step 7 is 2.3: the app people use does not change, so there is no version before to compare.

- [x] 4.1 (main thread, step 5) Remove what no requirement needs. Done when `just check` and `just bench` pass, and every export of the new files has a caller.
- [x] 4.2 (`security`, step 6, mandatory) Review the feature, the script given from outside, the change in the test of M0-5 and the step on GitHub, and try to put the measuring code in an app that `just build` accepts. Done when there is no open finding, or the maintainer accepted it.
- [x] 4.3 (an independent agent, step 6) Try to get a pass from a slow app, or from a run that measured nothing. Done when each way it reproduced is fixed or accepted by the maintainer. The maintainer accepted one: the median hides two bad measures of five, and the table shows them.
- [x] 4.4 (main thread) `openspec validate performance-budgets --strict` passes, and the PR says which task proved each scenario.
- [x] 4.5 (`reviewer`, step 8) Score the diff with the evidence. Done with 11 of 14 or more and no zero.

## 5. GitHub

- [ ] 5.1 (main thread, **after the maintainer allows the push**) Push and open the PR. Done when both steps are green on GitHub, and the PR has the table of `just bench` from there, the time of the release build and the total time against 15 minutes. If a limit does not hold or no frame comes, follow design section 7 and stop.

## Workflow follow-up

- After the merge, archive the change and mark M0-6 done with the PR number in `docs/backlog.md`.
