# Tasks

One local commit per task that changes a file. Nothing is pushed before 6.1. Every deliberate breakage happens in a temporary clone.

## 1. The test build, the driver and the gate

- [ ] 1.1 (main thread) Commit the six OpenSpec skills in version 2.5.0, without the six new ones, and the version in `THIRD-PARTY-NOTICES.md`. Done when `git status` shows no skill, every link in `.claude/skills/` opens a file, and `openspec validate real-app-test --strict` passes.
- [ ] 1.2 (`rust-core`) The feature `webdriver`, `test_build.rs` and the line in `main.rs`, as in design section 1. Done when:
  - opened with the two settings, the app answers on its port, and a preconnect from the page arrives at a listener whose port was chosen at launch;
  - opened without them, it holds no port;
  - it ends when its standard input closes, and leaves nothing of the page in the person's Library;
  - a release build with the feature stops with our message, and one without it compiles.
- [ ] 1.3 (`qa`, after 1.2) `packages/app-test/` as in design sections 2 to 4, with `@types/node`. Done when the permanent test passes 10 times in a row, each test name has its RNF id, `just types` and `just lint-ts` read the package, and `process.env` in the page's code still fails `just types`.
- [ ] 1.4 (`release`, after 1.3) The `justfile`, as in design section 5, and one line per command in `.claude/settings.json`. Done when:
  - `just check` passes with `test-app` between `build` and `deps`, and `git status` is clean after it;
  - `just test-ts` passes in a clone where the app was never built;
  - `just app run "--command" "touch x"` creates no file, because `just` gives the text to our command;
  - the times of design section 5 are measured and noted for the PR.

## 2. Proof that the test notices

- [ ] 2.1 (`qa`, after 1.4) Remove each protection, one at a time. Done when `just test-app` exits with non-zero in 10 of 10 runs, names the case below, and the original passes again:
  - `keep_page_inside` off: address and link; its script off: WebRTC;
  - `csp: null`: image, `fetch`, beacon, WebSocket, style sheet, `eval` and the inline script;
  - the CSP and `keep_page_inside` off together: every other way out. One that still does not fail leaves the list;
  - no `macos-proxy`, and then no `proxyUrl`: the preconnect did not arrive;
  - a permission more (close the window, read the version), and the two we have removed;
  - a second window without `proxyUrl`: the message names it;
  - a page that draws nothing, and an app that ends at launch: the message says which, and the second does not wait for the time limit;
  - the feature turned on by default: `just build` exits with non-zero and leaves no app.
- [ ] 2.2 (`qa`) End the run in every way. Done when the app is gone within 5 seconds after a pass, a failure, Ctrl-C, and `kill -9` of the test, and the failure left a screenshot and the app's output where the message says.
- [ ] 2.3 (`qa`) Share the machine. Done when two clones pass at the same time; a port held by another program gives an error that names it; a request with an `Origin` is refused; and, with the screen unlocked, it is known whether the window takes the keyboard. If it does, the test build opens without focus and this is tried again.

## 3. The skill

- [ ] 3.1 (`qa`, after 1.4) `.agents/skills/verify-e6/` with the map, as in design section 6, and its link in `.claude/skills/`. Done when its own steps, followed once, open the app, read the name on the page, save a screenshot and close it, the screenshot is still there, and an open "E6 Code.app" was not touched.
- [ ] 3.2 (main thread) Give the skill to an agent with an empty context, with the request "show me the app's window". Done when it finishes with a screenshot, without another instruction and without reading `packages/app-test/`.

## 4. Docs

- [ ] 4.1 (`docs-i18n`) The guides. Done when the diff shows only these lines:
  - `AGENTS.md`: `packages/app-test` and `verify-e6` in the repository map, `just test-app` and `just app` in the commands, the new gate in step 3 of the validation, and the skill in step 4, with "a new screen joins its map";
  - `CLAUDE.md` and `.claude/agents/qa.md`: `verify-e6` exists, use it. `README.md`: `just check` opens the app for a few seconds.
- [ ] 4.2 (`docs-i18n`) The product docs. Done when the diff shows only these lines, and `just check` passes:
  - `docs/05`: a level "App real" in the table, the paragraph about macOS replaced by the decision and a link to the ADR, and `just test-app` in the gates;
  - `docs/03`: the package and the skill in the tree. `docs/backlog.md`: M2-4 says that the test build opens its own core, in its own folder. The ADR: "Accepted".

## 5. Validation (`AGENTS.md`, "Validation of every story")

Steps 1 to 4 are the design and sections 1 to 3. Step 7 does not apply: the app people use does not change, and 2.1 proves that the server is not in it.

- [ ] 5.1 (main thread, step 5) Remove what no requirement needs. Done when `just check` passes and every function of `driver.ts` has a caller.
- [ ] 5.2 (`security`, step 6, mandatory) Review the feature, the server and the two dependencies, and try to pass the test with a door open or to put the server in a build without the feature. Done when there is no open finding, or the maintainer accepted it.
- [ ] 5.3 (main thread) `openspec validate real-app-test --strict` passes, and the PR says which task proved each scenario.
- [ ] 5.4 (`reviewer`, step 8) Score the diff with the evidence. Done with 11 of 14 or more and no zero.

## 6. GitHub

- [ ] 6.1 (main thread, **after the maintainer allows the push**) Push and open the PR. Done when `just check` is green on GitHub, its log shows each case of the real app, and the PR has the total time against 15 minutes. If the window does not work there, follow design section 7 and stop.

## Workflow follow-up

- After the merge, archive the change and mark M0-5 done with the PR number in `docs/backlog.md`.
