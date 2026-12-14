# Direction A · Repository spaces: full high-fidelity set (ENG-403)

Status: draft 4 by Designer, 2026-12-03. The maintainer picked direction A on 2026-12-01. Open `index.html`; the
specification is `../../DIRECTION.md`. All screens are 1440×900, dark unless named, with example data. Static HTML and
CSS, rendered to PNG, with no scripts or network loads.

| Screen | File | What it shows |
|---|---|---|
| 0 · Overview | `0-overview-dark.png` | The repository space: the badge row in the header, E6's review pick, agents at work (one asking you), PRs also waiting, code, the dispatch bar. The dock shows the pinned Needs you and Review queue lists and every repository's status badges |
| 1 · Pull request review | `1-pr-review.png` | Files with Viewed marks, the diff with the review agent's notes already posted at their lines (Apply fix / Send to Builder / Reply / Resolve), your draft note, checks, merge readiness; on this task's pull request, which is yours: Send notes to Builder, Approve off, Merge |
| 2 · Agent at work | `2-agent-at-work.png` | One agent's task: checkpoints with "Go back" open (files and conversation), the current turn's steps, earlier turns, changed files, your own shell with Open in Terminal, the steer box |
| 3 · Code | `3-code.png` | File tree with a dot for each file an agent touched, a file with the agent's lines marked, the agents in the file, history |
| 4 · Dispatch | `4-dispatch.png` | The dispatch bar opened into the task form: what, agent, where it runs (asked every time, nothing preselected), branch, setup, the push line, the parallel limit |
| 5 · First run | `5-first-run.png` | No repository yet: add a local folder (drop or Choose folder…, ⌘O). The same screen ships in the phase 2 build |
| 5b · Who works for you? | `5b-choose-agents.png` | Release 1, after the first folder: start with a ready-made developer team or with one agent; the coding tools found on this Mac |
| 6 · Overview, light | `6-overview-light.png` | Screen 0 in the light theme |
| 7 · Settings | `7-settings.png` | Phase 2 build: Appearance (System, Light, Dark) and the keyboard shortcuts list. The dock shows the phase 2 state: branches instead of badges, places without counts |
| 8 · Task list | `8-task-list.png` | Phase 3, while rows open nothing yet: Agents at work lists the repository's tasks, the Queued ones in dispatch order, then the Stopped ones. A Queued row has Stop, and its tooltip names the task. A long title ends in an ellipsis. The dock is phase 2's, and the header has no badges yet |
| Components | `components-dark.png`, `components-light.png` | The component inventory (`DIRECTION.md` §6), with the dock items' four statuses, the narrow-window corner badges and the approval card |

## Decided
- **Icons: Phosphor 2.1.1, regular weight** (maintainer, 2026-12-03).
  - MIT licence (© 2023 Phosphor Icons); the full text is in `PHOSPHOR-LICENSE.txt`.
  - The pages inline only the icon shapes they use.
  - The factory ships Phosphor's MIT notice in the app's third-party notices.

- **A task's pull request is yours, labelled with the agent's name** (maintainer, 2026-12-13).
  - On screen: the agent's avatar with a small Loop badge, "You want to merge…" and "Builder's task".
  - Approve is off on every pull request that is yours, with its reason, and Merge leads.
- **Also decided by the maintainer on 2026-12-03:**
  - A folder that is not a git repository gets "Initialize git" (screen 5).
  - A status whose count is zero is hidden in the dock.
  - Remove from E6 Code is in phase 2 (the folder stays on the Mac); it is specified in `DIRECTION.md` §4, not drawn.
    Its details (menu bar entry, alert, what opens next, states) were decided by the Manager on 2026-12-04.
- **Repository colours:** the 8 colours in `DIRECTION.md` §5.2 and `../../colour/`. The renders use the first four in
  order (Ocean, Copper, Olive, Orchid); the components sheet shows all 8.

## Example data
Repositories, people, pull requests, code and timings are invented. `jlee` stands for a human contributor. The team on
5b (names, roles, tools) is a proposal.

## Not checked
- These are pictures: no interaction, focus states, hover states or real text wrapping were built or tested.
- The light theme exists only for the overview and the components sheet.
- **Contrast on glass:**
  - Measured from the renders for the header text that sits on the glows: at least 4.93:1.
  - Text inside panels was not sampled; it relies on panels at least 66% opaque and the palette roles from
    `../../colour/`.
  - Status badges are solid fills; their ratios are in `DIRECTION.md` §5.2.
  - Repository tiles: the letter holds 4.60:1 or more (solid fill). The tile edge was checked against solid
    surfaces only, not on glass over a glow.
