# E6 Code (software factory): design direction A · Repository spaces

Status: draft 4 by Designer, 2026-12-03 (ENG-403), edited for release on 2026-12-04.
- The maintainer picked direction A on 2026-12-01.
- Draft 4 follows the maintainer's feature decisions of 2026-12-02 and adds the phase 2 build scope and a Settings
  screen. Every decision this file relies on is written out here in plain words.
- Amended 2026-12-07: the first-run hero's title and subtitle may sit on its glow without a panel (§1, screen 5, §6
  Window, §8, §12).
- 2026-12-13: a compact first run for windows at most 600 px tall (screen 5, §10, §12), decided by the maintainer
  that day.
- Proposed 2026-12-13: how an agent's Visor look is picked, saved and drawn (§5.1, §6, §10, §12).
- 2026-12-13: the phase 3 build, what of screens 2, 4, 5b and 7 ships and the states each part draws (§3, §4, §5.1,
  §6, §10, §12). The maintainer decided its scope and five of its rules (below). The Designer decided three details
  under those decisions, marked "decided by the Designer": the order of the Settings sections, the coding tools'
  words, and the layout and words of the file filter question. The rest are proposals.
- 2026-12-13: the phase 4 build, what of screens 1 and 3 ships, first with no GitHub and then with it, and the words of
  the parts with no drawing: a task's changes, the Code place, Review queue and two Settings sections (§2, §3, §4, §6,
  §8, §10, §12). The maintainer decided its scope and seven of its rules (below); one replaces the rule of 2026-12-02 on
  task pull requests. The Designer decided how a task's changes pick a turn and the order of the Settings sections,
  marked "decided by the Designer". The rest are proposals.
- 2026-12-13, later: Open PR's words, the push of a later turn and their errors (§4, §8, §10, §12), proposals inside the
  maintainer's phase 4 rules. The points that depend on how E6 Code talks to GitHub are marked. `1-pr-review` and the
  Overview drawings now show a task's pull request as yours, with Approve off.

It goes with:
- `directions/a/`: the high-fidelity set, 1440×900. Start with `index.html`.
- `colour/`: palette values, every checked contrast pair, a preview page
- `art/`: E6's art files, each with its SHA-256

**Release:** this file, `directions/a/`, `colour/` and `art/` are written so the sanitiser can release them. They name
no earlier app, file, token or component, and they point to no file outside themselves except `SPEC.md` and the
behaviour descriptions.

**Decided:**
- **Icons (maintainer, 2026-12-03):** Phosphor icons, regular weight (MIT).
- **Task pull requests (maintainer, 2026-12-02; changed 2026-12-13):** you sign in to GitHub through E6's GitHub app, so
  a task's pull request is yours: you are its author, and its commits keep you as their author. It is labelled with the
  agent's name. This replaces the rule that E6 Code's GitHub app authors it, so Approve is off on a task's pull request
  (screen 1).
- **Folders without git (maintainer, 2026-12-03):** a folder that is not a git repository gets "Initialize git"
  (screen 5).
- **Dock (maintainer, 2026-12-03):** a status whose count is zero is hidden (§3).
- **Remove a repository (maintainer, 2026-12-03):** "Remove from E6 Code" is in phase 2; the folder stays on the Mac
  (§3, phase 2 build). Its details were decided by the Manager on 2026-12-04 (§4).
- **Phase 3 (maintainer, 2026-12-13):** Claude Code and Codex run; Gemini, Grok and OpenCode are found and listed
  only. Agents are edited in an Agents section in Settings. "Always for <agent>" waits, so every approval is Allow
  once. Agents use their coding tool's default model. Worktrees live in a folder of E6 Code's own in the home folder,
  with no space in its path. A repository's own file filters are asked about in the dispatch form, once for each
  repository, before its worktrees are made; without a yes it gets no worktree (§4, phase 3 build).
- **First run in short windows (maintainer, 2026-12-13):** a window at most 600 px tall gets a compact hero, so first
  run needs no scrolling at the minimum size, 600 × 400 (screen 5). It replaces the rule that first run scrolls there.
- **Agents' requests (maintainer, 2026-12-13):** a request waits until the user answers it, up to the run's 24 hours,
  and its card shows when the agent asked. E6 Code refuses a Codex request to go beyond the tool's limits, with no
  card. Codex can read files outside the task's folder (§2). A waiting message has Take back (§4, phase 3 build).
- **One coding tool at a time (maintainer, 2026-12-13):** a Claude Code run and a Codex run are never up at the same
  time. A task of the other tool waits in the queue and says why, up to the 24 hours that a run can wait for the
  user's answer (§2, §4, phase 3 build).
- **Phase 4 (maintainer, 2026-12-13):** a task's changes and the Code place come first and need no GitHub. Then:
  - E6 Code commits and pushes only after you press Open PR or say yes to the agent.
  - Approve is off on every pull request that is yours, and agent reviews post as you.
  - The review agent comments by itself on your task pull requests only, and on any other pull request only when you
    press.
  - A failing check or a review note goes back to the task's agent only when you press, and so does the next push.
  - Merge turns on once checks pass and any approval the repository requires is in. Squash is the default, chosen per
    repository.
  - A pull request's description is one line that names the task, with no local paths and no agent memory.
  - The CI failing and PRs waiting badges, the Overview, Branches and ⌘K stay out of phase 4 (§4, phase 4 build).

Contents: 0 Sources · 1 Concept · 2 Objects and states · 3 Window and navigation · 4 Screens and flows · 5 Visual
system · 6 Component inventory · 7 Motion · 8 Accessibility · 9 Copy · 10 Notes for implementers and QA · 11 Finish
gate · 12 Not verified

## 0. Sources

- `SPEC.md` (E6 Code's product decisions) and the maintainer's pick of direction A.
- The maintainer's feature decisions of 2026-12-02. This file states each one where it applies.
- `behaviour/BD-001-local-data.md`: the window keeps its size and place; the minimum and default sizes are the
  implementer's choice.
- E6's own art (the Loop mark, the Visor avatars) and the E6 Iris colour.
- Raycast and Arc were references for feel only: glassy layers, bold colour, rounded and precise. No layout, asset or
  icon was taken from them.

## 1. Concept

1. **Each repository is a space with its own colour.** Inside a space are its pull requests, the agents working in
   it, and its code. You pick where to work first, then what to do there.
2. **E6's review suggestion leads the space.** The pull request E6 suggests you review first is the hero card, with
   its reasons as chips. Everything else in the space is one click away.
3. **Work is handed out from the space.** A dispatch bar at the bottom of every space opens into the task form, and
   the agents' progress shows in the space they work in.

**Principles:**
1. **One space, one repository.** The dock always shows every repository and what waits in each, so attention never
   depends on which space is open.
2. **Every suggestion shows its reason.** The review pick, the PR order, the worktree recommendation and every agent
   note say why, in words on screen.
3. **Agents are visible colleagues.** Each agent keeps its colour and Visor face everywhere: in the space, on its
   pull requests, in the code it touched, and in the steps of its log.
4. **One filled action per area.** It is Iris for go, red for Stop, and nothing else is filled.
5. **Code is text.** Paths, branches, commands and diffs are monospace. Paths shorten in the middle.
6. **Glass, but readable.** Panels are layered glass over soft colour glows.
   - Text inside a panel sits on glass at least 66% opaque.
   - Text outside panels (the space header, the dock) uses only the primary and secondary text roles, or sits on a
     solid status badge (§6). In the headers these roles measure at least 4.93:1 on the glows in both themes.
   - The first-run hero's title and subtitle sit on its Iris glow without a panel, the one exception to the Window
     rule (§6). Each keeps at least 4.5:1 against the glow at its worst point (§8).
7. **The keyboard reaches everything.** ⌘K jumps to any repository, PR, file, agent or command.

## 2. Objects and states

| Object | What it is | Belongs to |
|---|---|---|
| Repository | A local git folder the user added. Adding a local folder is the only way in release 1; cloning comes later. It may have a GitHub remote. Shown as a space with a colour and a letter glyph. | The user |
| Task | One piece of work: a written request, one agent, one place to run (a new worktree with its own branch, or the repository folder, chosen every time), turns, changes, at most one pull request. Several agents on one shared task (channels) are decided but not designed. | A repository |
| Turn | One instruction and the agent's work on it. It ends with a checkpoint. | A task |
| Change set | The diff of one turn, of the whole task, or of a pull request | A turn, task or PR |
| Pull request | A GitHub PR. It comes from an E6 task (yours on GitHub, labelled with the agent's name; decided) or from elsewhere: you, another person or a bot. | A repository |
| Agent | A persistent worker: name, role, coding tool and model (Claude Code, Codex, Gemini or Antigravity, Grok, OpenCode), memory in two layers (preferences shared across repositories, notes per repository), skills, MCP servers, permissions, colour, Visor avatar | The user |

**Agent permissions.** By default an agent changes files only in its task's folder or worktree, and never git data.
Its coding tool decides which commands it asks about; E6 Code judges no command as safe or risky. A Claude Code agent
asks before each use of the network. A Codex agent never goes beyond its tool's limits, so its commands get no network
(decided by the maintainer, 2026-12-13). Reading isn't held to the folder: Codex reads the user's other files without
asking (decided by the maintainer, 2026-12-13). The user can widen this per agent once "Always for <agent>" comes.
Adding or changing an MCP server always asks.

**Task status has two fields.**
- A task keeps working after its PR opens: when you press, a failing check or a review note goes back to the agent
  (decided by the maintainer, 2026-12-13). So the **run state** (what the agent does) and the **PR state** (what its
  pull request is) are separate.
- A row shows the run state word and, when there is one, the PR number with its checks ("Running · #214 · ✕ 1 check
  fails").
- Each state has a glyph **and** a word, so it never depends on colour.

| Run state | Means | Avatar mood | Glyph (proposal) |
|---|---|---|---|
| Queued | Waits for a free place under the parallel limit (1–10, 4 to start), for a busy folder, or for a run of the other coding tool to end (one tool at a time, decided by the maintainer, 2026-12-13) | resting | `hourglass`, text-secondary |
| Setting up | Making the worktree, running the setup script | running | `wrench`, text-secondary |
| Running | The agent is working on a turn | running | `circle-notch`, turning, iris-text |
| Waiting for you | The agent asks a question or for an approval (a command, the network, a file outside its folder, an MCP server), or E6 Code needs your yes before the coding tool starts (file filters, repository files) | asking | ◆, attention-fg |
| Failed | The run stopped with an error | blocked | `x-circle`, danger-fg |
| Stopped | The user stopped it; the changes so far stay | resting | `stop` (a square), text-secondary |
| Finished | The last turn ended | finished | `check-circle`, success-fg |

The parallel limit counts tasks that are Setting up, Running or Waiting for you, and a task that reads "Stopping…"
until its processes end. A task that waits for your yes before the coding tool starts is the exception (decided by
the maintainer, 2026-12-13): it holds no place and no repository folder. After the yes it starts, or it is Queued
ahead of the tasks dispatched after it.

While Stop ends a task's processes, the state reads "Stopping…", with `circle-notch` turning, in text-secondary, and
Stop is off. Stopping is not a run state: the task reads Stopped once the processes end.

While a task goes back to a checkpoint, the state reads "Going back…" in the same way. It holds no place under the
limit. A task that went back to Start reads Stopped, though its turns and their changes have left
(Checkpoints, phase 3 words, §4).

**Glyphs** (a proposal, 2026-12-13): Phosphor, regular, 14 px, before the word; the word takes the glyph's colour.
Running, Failed and Finished reuse screen 2's Running chip and step glyphs (§6), and Waiting for you takes the ◆ of
Needs you. Queued's `hourglass` and Stopped's `stop` are new and drawn in `8-task-list`; Setting up's `wrench` is new
and not drawn. Running's glyph turns only while the state lasts, and is still under Reduce Motion (§7). Stopped's
square is not the Stop button's `stop-circle`.

| PR state | Means |
|---|---|
| None | No pull request yet |
| Open | With its checks: pass, running or failing |
| Merged, Closed | Final |

**The four repository statuses** (decided), most urgent first:

| Status | Means | Badge |
|---|---|---|
| Needs you | Agent questions and approvals, the questions before a task starts, and failures in this repository | ◆ and the count, attention colours |
| CI failing | The latest checks on the default branch fail. A PR's own failing checks show on its row, not here. | ✕ CI, danger colours |
| PRs waiting | Open pull requests, not drafts, that wait for you: someone else's, a person's or a bot's, that you have not approved since its last push; and yours, from a task or not, until it merges or closes (a proposal, since you can't approve your own). Drafts sit behind a filter. | PR icon and the count, neutral |
| Agents at work | Tasks that are Setting up or Running. A task waiting for you counts under Needs you instead. | lightning and the count, neutral |

No item is counted twice. A finished task is not a "needs you" item; its pull request counts as waiting once it opens.

**"Needs you"** shows in these places:
- the repository's badge in the dock
- the pinned "Needs you" list in the dock, across repositories
- the space's cards (an amber row with the question and Answer)
- the alerts the user keeps on: the macOS notification (the task's title and "Needs you", nothing more), the Dock
  icon badge with the total, and a sound

## 3. Window and navigation

**Stack (decided in `SPEC.md`): Tauri, with the system WebView.**
- The title bar is an overlay that keeps the macOS window controls.
- Every shortcut is also a native menu item.
- No meaning depends on translucency.

**Regions:**

| Region | Contents | Size |
|---|---|---|
| Dock (left) | Once a repository exists: the jump field (⌘K) and two pinned lists, Needs you and Review queue. Then "Repositories" with one item per repository; the open repository expanded into its places; "Add a repository". At the bottom: the Loop with E6 Code, Update when one is available, the theme chip and settings. | 264 px, glass items on the window background |
| Space header | Repository glyph (52 px), name, remote and the status badges; place tabs; New task (⌘N) | 58 px high, 28 px from the top |
| Space content | The place's cards | Fills the rest; 26 px right margin |
| Dispatch bar | "Hand work to an agent in <repository>…", agent chips, Dispatch (⌘↵). Opens into the task form | 54 px, 18 px from the bottom, full content width |

**Places inside a space** (⌘1 to ⌘5). The dock is canonical; the header tabs mirror its five places:

| Place | What it holds | Screen |
|---|---|---|
| Overview | E6's review pick (hero), agents at work, PRs also waiting, recently changed code | `0-overview-dark`, `6-overview-light` |
| Pull requests | The queue in suggested order; one PR opens the review screen | list as on Overview; `1-pr-review` |
| Code | The repository's files, with the agents' changes marked | `3-code` |
| Agents at work | The agents with tasks in this repository; one opens the agent screen | `2-agent-at-work` |
| Branches | Branches and worktrees, each with its owner task and PR. Switch, create, and delete merged branches locally and on GitHub. | not drawn |

**Dock items:**
- **A repository item** shows its glyph, its name, and a row of status badges: up to four, in the order of §2, most
  urgent first. A status whose count is zero is hidden (decided). With no status, the row shows the current branch
  (monospace, secondary text).
- **Repositories keep the user's order** (the order they were added, then dragged). "Most urgent first" orders the
  badges inside an item, not the items.
- **The whole item is one target.** The badges are not separate buttons. A click opens the space at the most urgent
  item: the question or approval, the failing run, the review queue, then Agents at work.
- **The open repository** is a glass card with a glow in its colour. It shows the same badge row and holds its places
  with their counts.
- **Right-click** on a repository item (phase 2): Show in Finder; Remove from E6 Code… (the folder stays on the Mac).
  The menu bar's Repository menu has the same two items for the open repository, so both have a keyboard path
  (decided by the Manager, 2026-12-04). Change colour comes later. Removing is specified under the phase 2 build (§4).
- **Repository colours:** one of the 8 in §5.2, given automatically when the repository is added (phase 2, ENG-414)
  and saved with it, so it never changes when other repositories come or go.
  - Rule (proposal): the first colour in the §5.2 order that no repository uses. With all 8 in use, the least-used
    colour, first in order.
  - Removing a repository frees its colour (decided).
  - The user cannot pick or change a colour in phase 2 (Change colour comes later).

**Pinned lists** (under the jump field, once a repository exists):
- **Needs you:** every question, approval and failure across repositories, with the total.
- **Review queue:** pull requests across repositories in E6's suggested order, with the total. The order
  weighs, in this order: blocks other work, ready to merge, waiting longest, small first.
- The counts hide at zero (decided, as for the status badges). Needs you has a proposal under the phase 3 build,
  and Review queue under the phase 4 build (§4).

**Across repositories:** ⌘K finds anything in any repository; the pinned lists gather what waits; the badge rows show
where it waits.

**Keyboard** (proposal):

| Where | Keys |
|---|---|
| Everywhere | ⌘K jump · ⌘N new task (focuses the dispatch bar) · ⌘O add a repository folder · ⌘1–⌘5 places · ⌃⌘↑/↓ previous/next repository · ⌘, settings |
| Lists | ↑ ↓ move · ↵ open · Space preview |
| Pull request | J K next/previous change · N P next/previous file · V viewed · C comment · ⌘↵ approve · ⌘⇧↵ request changes. On a pull request that is yours, ⌘↵ presses its first button (Send notes to <agent>, or Comment) and ⌘⇧↵ does nothing (a proposal) |
| A task's changes | ↑ ↓ line · J K, N P, V and C as in a pull request · ⌘↵ send notes to the agent · Esc close a field, a menu or the question before a send, or back to the task (a proposal, §4) |
| Agent at work | ⌘. stop · ↵ send after this step · ⇧↵ new line · ⌘↵ stop and send · ⌘⇧R review changes. ⌘↵ and Esc never answer an approval or a question card; ↵ answers only a button that has the focus. Inside Your shell, Tab and Esc go to the shell, ⌃Tab and ⌃⇧Tab leave it, and ⌘. does nothing (a proposal, §4) |
| Code | ⌘P go to file · in the tree, ↑ ↓ move, → ← open and close a folder, ↵ open a file (a proposal) |
| Settings | Esc close |

**Narrow windows** (structural):
- Below 1280 px, the right-hand column of the PR review, a task's changes and the Code screen becomes a drawer. The
  header's buttons stay in the header.
- Below 1120 px, the dock collapses to glyphs only, and the open space's places move into the header tabs. Each glyph
  carries one corner badge: the most urgent status present (◆, ✕, or the PR or work count). Its tooltip and its
  VoiceOver label give all four.
- Minimum window: the implementer's choice (BD-001). The layout and the rules above must hold down to it.
- Screen 2 in phase 3: when its right column is too narrow for the shell card's header, the column moves below the
  turn, and the screen scrolls as one page (a proposal, §4, Your shell).

## 4. Screens and flows

How the seven SPEC flows map to direction A:

| # | Flow | Screen | Primary action |
|---|---|---|---|
| 1 | Pick a repository | `5-first-run`; then "Add a repository" in the dock (⌘O). Adding a local folder is the only way in release 1; cloning comes later. | Choose folder… |
| 2 | Dispatch work | `4-dispatch` | Choose where it runs, then Dispatch ⌘↵ |
| 3 | Watch and steer | `2-agent-at-work` | Stop (while running); Send in the steer box |
| 4 | Review the code | `1-pr-review`; `3-code`; a task's changes open the same review layout, without its pull request parts | Approve, or Merge on a pull request that is yours; for a task: Send notes to <agent> |
| 5 | Open a PR | The user decides per task: Open PR on the agent screen once finished, or ask the agent. Nothing is pushed without the user. | Open PR |
| 6 | PR queue | Overview hero and "Also waiting"; the Pull requests place; the pinned Review queue across repositories | Review changes ↵ |
| 7 | Persistent agents | First run step "Who works for you?" (`5b-choose-agents`); avatars everywhere; an agent page (not drawn) from any avatar | Start with this team |

### Screen 0 · Overview (`0-overview-dark.png`, `6-overview-light.png`)
- **Header:** the remote (`acme/factory-app`) and the repository's badge row, as in the dock.
- **Hero card:** "E6 suggests you review this first", with "1 of 5 waiting".
  - The PR's author (for a task's PR, its agent with the Loop badge, §6), title, number, time and branch.
  - Reason chips: what builds on it, checks, the agent review, the size.
  - The 4 largest files, with +/− bars.
  - Buttons: Review changes (↵), Merge when green, Skip for now.
- **At work:** one row per agent working here: Visor in its mood, task, live step, a progress bar in the agent's
  colour. An agent waiting for you gets an amber row with its question and Answer ("Fixer asks you").
- **Also waiting for you:** the rest of the queue in suggested order. Each row has its reason line ("jlee · one file
  · waiting 2 days", "1 check failing · Fixer asks you about it") and a checks chip.
- **Code:** recently changed files as chips, and a code block of the latest change.
- **States:**
  - nothing waits: the hero becomes "Nothing waits for you", with the Loop
  - no agent at work: "No agent is working here", with the dispatch bar highlighted
  - E6's GitHub app is not installed on this repository: the hero and the PR list say so and offer Install
  - no GitHub remote: the PR cards say pull requests need a GitHub remote; agents and code work as usual
  - loading: placeholder rows
  - offline: the cached cards with "Updated 6 min ago · Retry"

### Screen 1 · Pull request review (`1-pr-review.png`)
- **Header:**
  - A link to the list of pull requests.
  - Title, number, Open state.
  - "You want to merge 7 files into main from e6/add-audit-log", then "Builder's task", a link to the task (screen 2).
    On someone else's pull request the line starts with their name: "jlee wants to merge…".
  - On someone else's pull request: Request changes, Approve (⌘↵), and Merge.
  - On a pull request that is yours: Send notes to Builder (⌘↵) on a task's pull request, or Comment on one you opened
    yourself; then Approve, off, and Merge, which leads (that Approve is off is decided by the maintainer, 2026-12-13).
    Approve's tooltip and VoiceOver description: "This pull request is yours. GitHub doesn't let its author approve it."
  - Merge shows its method: Squash, unless Settings › GitHub app sets another for the repository. It is off until checks
    pass and any approval the repository requires is in (decided by the maintainer, 2026-12-13).
- **Files (left):** a Viewed checkbox, name, notes count in the reviewer's colour, size. "With notes" filter.
  Viewed progress at the bottom. The lockfile is folded.
- **Diff (centre):** unified or split, with a hunk header and line numbers. Signs and tints mark changes.
  - **E6 review notes:** the chosen review agent comments by itself on your task pull requests when they open, and on
    any other pull request only when you press (decided by the maintainer, 2026-12-13). Its notes post on GitHub as you.
    Each sits at its line: reviewer avatar, "E6 review" chip, kind (Suggestion or Risk), "line 49 · on GitHub", text,
    and Apply fix / Reply / Resolve. On a task's pull request it also has Send to Builder, which adds it to Your
    notes (§4).
  - **Your comments** are drafts until you submit. On a task's pull request they are notes for its agent, as in a task's
    changes (§4, phase 4 build).
- **Right column:**
  - E6 review summary: notes, blocking or not, and why the PR was suggested first ("Posted on the PR as you when it
    opened. Suggested first: #215 builds on it, and it is ready to merge.").
  - Checks, with durations.
  - "Ready to merge?": approval, checks, conflicts, merge method. On a pull request that is yours, the approval row says
    "It's yours, so GitHub doesn't let you approve it."
- **A pull request that is yours** (from a task, or opened by you): Approve is off with the reason, because GitHub does
  not let an author approve their own pull request, and Merge leads. With a branch rule that asks for one approval, it
  can't merge until someone else approves it.
- **States:**
  - checks running or failing (the failing check opens its log)
  - the review agent still reviewing ("Reviewer is reading 7 files")
  - conflicts with the base
  - PR merged or closed elsewhere (read-only banner)
  - submit failed (drafts kept, Retry)
  - a very large diff (files load as you reach them)
  - Merge off, with the first reason that holds, and a repository with no checks (phase 4 words, §4)
  - not signed in to GitHub, and the review agent queued (phase 4 words, §4)

### Screen 2 · Agent at work (`2-agent-at-work.png`)
- **Header:**
  - The agent's Visor at 96 px with a glow in its colour.
  - Task title, agent name and coding tool.
  - Branch, worktree, and live state.
  - ⋯, Review changes, and Stop (red, ⌘.).
- **Checkpoints:** a horizontal track, Start → Turn 1 → Turn 2 → Turn 3 (now). Selecting a past checkpoint opens
  "Go back to after Turn N?": the worktree's files and the agent's conversation return to that point, and later turns
  leave the task. Go back is off while the agent runs. If the coding tool can't undo its conversation, the
  popover says so and Go back changes nothing.
- **Current turn:** steps, one line each, with a result glyph and duration; the live step last. Every command the
  agent runs is a step here. Then the agent's latest message, then earlier turns collapsed (name, step count,
  size).
- **Changed files:** with sizes, and Review changes.
- **Your shell:** the user's own shell in the task's folder or worktree, with Open in Terminal. Agent commands never
  run in it. In phase 3 it starts when the user first goes into it (a proposal, §4).
- **Steer box:** the agent's face; your message; "Sent after this step" and Take back; Stop and send; Send (↵).
- **States:**
  - Setting up
  - Waiting for you, a question: the question card (§6) takes the steer box's place, with answer chips
  - Waiting for you, an approval: the approval card (§6) with Allow once, Always for <agent> and Deny. An MCP
    server change has no "Always". The phase 3 build has Allow once and Deny only (§4).
  - Failed: the failing step expanded with its output, and Retry turn. A Failed task goes back from the track.
  - Finished: Open PR, or the PR's state once it is open, with Push changes when files aren't pushed (Open PR, phase 4
    words, §4)
  - Stopped

### Screen 3 · Code (`3-code.png`)
- **Header:** "Code", the legend of agents who touched files in the last 7 days (each a toggle), and Go to file (⌘P).
- **Tree:** branch picker, file count. Each touched file has a dot in the agent's colour.
- **File:** breadcrumb path, language and line count, Copy path, and Open in editor, which names the Mac's text editor:
  "Open in TextEdit" (§4, Code). The name takes the room that the path had, so the drawing cuts the path in the middle,
  "src / … / csv.ts", as §4 orders. When the name isn't known, the button reads "Open in editor".
  - Lines an agent changed have a 3 px bar in its colour and a faint tint.
  - The change header names the agent, the line range, the task and its PR, and the time, with "Show change".
- **Right column:**
  - Agents in this file: what each changed or noted.
  - History: commit, its PR, time.
  - "Hand this file to an agent".
- **States:**
  - binary or large file (summary and "Show anyway")
  - file deleted on this branch
  - no agent changes (no legend)
  - search with no result

### Screen 4 · Dispatch (`4-dispatch.png`)
The dispatch bar rises into a form over the dimmed space. Esc closes it and keeps the draft.
- **What:** multi-line text. @ mentions a file; Attach adds a file or screenshot.
- **Agent:** one card per agent, with its load ("Free", "1 task running", "Waiting for you"). Below: the agent's coding
  tool and model, with "Change for this task".
  - **The load line** is on the agent cards only. "Waiting for you" when one of the agent's tasks waits for you.
    Otherwise the number of its tasks that are Setting up or Running, in every repository: "1 task running", "2 tasks
    running"; at zero, "Free". Queued, Failed, Stopped and Finished tasks don't count. VoiceOver reads the card as
    "Builder, 2 tasks running".
- **Where it runs** (asked every time; neither option is preselected):
  - A new worktree, tagged Recommended, with the reason. When the chosen agent has a task in this repository that is
    Setting up, Running or Waiting for you: "Builder already runs a task here. A worktree keeps the two apart, on its
    own branch." Otherwise, or with no agent chosen: "A worktree keeps the task apart from the folder, on its own
    branch."
  - The repository folder, with its current branch and uncommitted files
- **Branch:** new branch name, editable, "from" base branch.
- **Option:** run the setup script first (on).
- **Pushing:** no toggle. One line: "Nothing is pushed until you say so. When the task is done, press Open PR or ask
  Builder to open one."
- **Footer:** what happens on start ("Starts at once. Then 4 of your 4 parallel tasks run."; its other forms are
  under Dispatch, phase 3 words), Dispatch and write another, and the primary button. The primary reads "Choose
  where it runs" and stays off until a choice is made; then it reads "Dispatch ⌘↵". Dispatch from the collapsed bar
  opens the form at this question.
- **Small windows (proposal, 2026-12-13):** the form scrolls; nothing in it shrinks.
  - The form is 596 px tall, as drawn, or the window's height less 36 px when that is smaller. It keeps 18 px from
    the bottom.
  - The form's heading and its footer stay in view. The fields between them scroll, vertically only.
  - When the form is narrower than 760 px, its two columns stack, the left one first.
  - Opening the form at Where it runs scrolls that question into view and focuses its first option. A field that
    gets focus scrolls into view clear of the footer.
  - **Checks:**
    - At 600 × 400, in dark and in light: the primary button and the footer's line are in view without scrolling;
      every field can be reached by scrolling and by Tab; nothing scrolls sideways.
    - At 1000 × 700 and 1440 × 900: the form is as drawn, in two columns.
- **States:**
  - parallel limit reached: the footer says "Starts when one finishes", or why the task waits (Dispatch, phase 3
    words), and the task is Queued
  - folder busy: the folder option says which task uses it; Start when it finishes, or Use a worktree. The footer
    says "Waits in the queue for the repository folder".
  - agent's tool signed out: the card is off, with Set up
  - no agent: "Add an agent" from the installed tools

### Screen 5 · First run (`5-first-run.png`)
The same screen ships in the phase 2 build and in release 1.
- **Dock:** no repositories, so no jump field and no pinned lists; a highlighted "Add a repository" card ("A git
  repository on this Mac. Your repositories show here."); the footer.
- **Hero:** the Loop at 132 px with an Iris glow, "Bring your first repository", and "Agents work in your own folders.
  Nothing is pushed without you." The title and subtitle sit on the glow without a panel, the one exception to the
  Window rule (§6, §8). Short windows use a compact hero (below).
- **Add a local folder** (the only card): drop zone ("Drop a folder here · Any git repository on this Mac"), Choose
  folder… (⌘O), and "Not a git repository yet? E6 Code offers to set one up."
- **Short windows (decided by the maintainer, 2026-12-13):** when the window is at most 600 px tall, first run uses
  a compact hero, so the minimum size, 600 × 400, needs no scrolling. Taller windows keep the layout above.
  - The Loop is 48 px and sits left of the title, 12 px apart; the pair is centred in the column. The title uses the
    space title type (28/750, −0.025em) on one line.
  - The subtitle and the folder card sit below the pair at full width. The gaps stay as in the full layout: 8 px
    under the pair, 28 px above the card.
  - The hero has 24 px of space above the Loop and title, and 24 px under the card (40 px in the full layout).
  - The card, its drop zone and its text keep their full size.
  - The glow keeps its place relative to the title: its centre is 42 px above the top of the title, as in the full
    layout.
  - The switch between the layouts is immediate while the window is resized; nothing animates.
  - First run still scrolls when it is taller than the window: with an offer or message under the card, or at a
    larger text size. When an offer or message appears, first run scrolls only as far as needed to show all of it.
  - **It replaces an earlier rule.** First run used to scroll at the minimum size, and shrinking it to fit 400 px
    had been turned down because the Loop and the card would be too small to read. Here the card keeps its full
    size, and the Loop is 48 px, twice its size in the dock's footer. The title shrinks from 34 to 28 px.
  - **Checks:**
    - At 600 × 400, in dark and in light, with no offer showing: first run does not scroll; the title is on one line;
      the whole card, with Choose folder… and its note, is inside the window; nothing overlaps.
    - At 600 × 400 in both themes: the title and the subtitle are each at least 4.5:1 against the glow at the worst
      point (§8).
    - At 601 px tall and above, the full layout shows. At 1000 × 700 and 1440 × 900, every element is where it was
      before this change.
    - At 600 × 400, an offer under the card (for example "Initialize git") is fully in view once it appears.
- **After adding:** from the phase 3 build on, the first repository goes to "Who works for you?" (5b); the phase 2
  build opens the repository's space.
- **States:**
  - not a git repository: "Initialize git" with the reason: worktrees, checkpoints and diffs need git (decided)
  - already added: "factory-app is already in E6 Code", with Open it
  - can't read the folder: says that macOS denied access, with Choose another folder
  - a file was dropped: "Drop a folder, not a file"
  - adding: the dock item appears at once with a short progress line

### Screen 5b · Who works for you? (`5b-choose-agents.png`, release 1, ships in phase 3)
Shown after the first repository is added. Until the user chooses, it also shows at each start; once they choose,
it never shows again (phase 3 build, States).
- **Top:** the repository glyph and a chip with the repository's name, then the title "Who works for you?" and
  "Start with a team or with one agent. You can add, change or remove agents at any time." The chip says what just
  happened or what opens next:
  - right after a repository is added, the first one or another added while 5b waits: "factory-app is added"
    (`check`, ok), as drawn
  - at a later start, and after the user switches repository (the dock, ⌃⌘↑ or ⌃⌘↓, or **Open it** when ⌘O picks
    one already added): "factory-app opens after you choose" (neutral, no icon)
  - the glyph and the name are always those of the repository that is open; its space shows after the choice
- **Start with a developer team** (Ready-made, selected): five agents, one role each, each with its coding tool:
  Builder (builds features), Reviewer (reviews pull requests), Fixer (fixes bugs), Ops (dependencies and CI), Scout
  (explores and plans). "Rename, remove or change any of them now or later." The members and their tools are a
  proposal; the Reviewer uses a different tool from the Builder.
- **Start with one agent:** Builder, "Builds, fixes and reviews". Others are added when needed.
- **Coding tools on this Mac:** found (✓ Claude Code, ✓ Codex) and not found (Gemini, Grok, OpenCode). Agents only use
  found tools.
- **Action:** "Start with this team ↵", or "Start with Builder ↵" when one agent is chosen.
- **Small windows (proposal, 2026-12-13):** the page scrolls; nothing on it shrinks.
  - When the content area is narrower than the drawn 860 px column, the column fills it and the two options stack,
    the team first.
  - When the page is taller than the window, it scrolls vertically, and the action row stays pinned at the bottom
    of the content area, on glass at least 66% opaque. ↵ starts from anywhere on the page.
  - An option that gets focus scrolls into view clear of the action row.
  - **Checks:**
    - At 600 × 400, in dark and in light: the action button and its key are in view without scrolling; both options
      and the tools row can be reached by scrolling and by Tab; nothing scrolls sideways.
    - At 1440 × 900: the page is as drawn.
- **States:**
  - only one tool found: the team uses it for every role
  - no tool found: the options are off; "Install a coding tool" with links to the pages of Claude Code and Codex
  - a tool is found but signed out: its chip says "sign in", with the tool's own sign-in

### Screen 7 · Settings (`7-settings.png`, phase 2 build)
Opens in the window (⌘, or the gear in the dock footer); Esc or the back button ("← factory-app") returns.
- **Sections** (a list card on the left, one scrolling page on the right): Appearance, Keyboard shortcuts.
- **Appearance · Theme:** three tiles, System, Light, Dark. System is the default and reads "Follows macOS. Now dark."
  The choice applies at once and is kept between runs. The theme chip in the dock footer opens the same three choices.
- **Keyboard shortcuts:** grouped (App, Repositories), each row a name and its keys, with "Also in the menu bar".
  The list is built from the app's menu, so it shows only shortcuts that work in the build. In phase 2: ⌘O add a
  repository folder, ⌘, open settings, Esc close settings; ⌘1–⌘5 go to a place; ⌃⌘↑ / ⌃⌘↓ previous and next
  repository.
- **States:**
  - no repository yet (Settings opened from first run): the back button reads "← Back" and returns to first run; the
    dock shows the Add a repository card
  - macOS switches between light and dark while System is selected: the window follows at once, and the line under
    the tiles updates ("Now light")
  - the saved theme can't be read: System is used (BD-001 keeps the unreadable data)
- **Phase 3 adds** (not drawn; proposals under the phase 3 build, which also sets their order): General (the
  parallel limit, 1–10, 4 to start), Agents (rename, change the coding tool, remove, add; the maintainer decided the
  section, the Designer its place in the list), Coding tools (found, signed in), Alerts (four switches: Needs you
  list, macOS notifications, Dock icon badge, Sound; on, on, on, off at the start, decided by the maintainer,
  2026-12-13).
- **Phase 4 adds** (not drawn; proposals under the phase 4 build, which also sets their order): Review agent (which
  agent reviews pull requests), GitHub app (your sign-in, where E6's GitHub app is installed, and each repository's
  merge method).
- **Release 1 adds** (not drawn): Updates (E6 Code checks for a new version, shows "Update available", and installs only
  when the user clicks).

### Phase 2 build
Phase 2 builds the app shell, first run with the folder card only, adding and removing a local repository, the dock
with empty places, and Settings. What is not built is left out, never shown disabled.

| Part | In phase 2 | Left out until later |
|---|---|---|
| Window | Overlay title bar, background, glows, a minimum size (the implementer's choice, BD-001) | — |
| Dock | Repository items with the branch line; the open space with its five places (no counts); Add a repository; footer with the Loop, E6 Code, theme chip, settings | Jump field and ⌘K, pinned lists, status badges, Update |
| First run | `5-first-run` as drawn | "Who works for you?" (5b, phase 3) |
| Add a repository | Choose folder…, drop, ⌘O, Initialize git, and the states of screen 5 | Clone, Change colour |
| Remove a repository | The dock item's right-click menu and the menu bar's Repository menu: Show in Finder, Remove from E6 Code…; the confirm alert; the states below | — |
| Space header | Glyph, name, remote or folder path, place tabs | Status badges, New task and ⌘N |
| Places | Each place shows an internal placeholder saying it comes in a later build (not reviewed copy) | Place content, the dispatch bar |
| Settings | `7-settings`: Appearance, Keyboard shortcuts | The phase 3, phase 4 and release 1 sections above |

**Remove a repository** (phase 2):
- **Decided by the maintainer (2026-12-03):** removing is in phase 2; the folder stays on the Mac; the entry point is
  the dock item's right-click menu, with Show in Finder beside it if it costs little; removing frees the colour.
- **Decided by the Manager (2026-12-04)** as phase 2 defaults: the menu bar entry, the alert, what opens next and the
  states. The maintainer can still change them in the review of the behaviour description BD-003.
- **Entry points:** right-click a repository item in the dock, or, for the open repository, the menu bar's Repository
  menu (the keyboard path that §8 asks for). Both menus hold "Show in Finder" and "Remove from E6 Code…". Neither
  item has a shortcut.
- **Confirm:** a native macOS alert.
  - Title: "Remove factory-app from E6 Code?"
  - Text: "The folder stays on your Mac, with its files and git history. You can add it again at any time."
  - Buttons: Remove, Cancel. Cancel is the default (Return and Esc).
  - From phase 3 the text ends with a third sentence: "Its tasks are removed from E6 Code." (Removing takes the
    tasks, and the alert says so: decided by the maintainer, 2026-12-13.)
- **After Remove:**
  - From phase 3, the repository's tasks and its dispatch draft are removed too. Their branches and worktrees stay.
  - The dock item goes, and its colour is free for the next repository added.
  - If it was the open repository, the next item in the dock opens (or the one above, if it was last). Focus moves
    to that item.
  - If it was the only repository, first run (screen 5) shows.
  - VoiceOver announces "factory-app removed from E6 Code".
  - Nothing in the folder, its git data or on GitHub changes.
- **Show in Finder** opens a Finder window with the folder selected.
- **States:**
  - folder moved or deleted since it was added: Show in Finder is off, with "Folder not found"; Remove still works
  - removing fails (E6 Code can't save its list): an alert "factory-app couldn't be removed. Try again." with OK;
    the item stays
  - from phase 3, a task of the repository is Setting up, Running or Waiting for you: Remove from E6 Code… is off
    in both menus, with "Stop factory-app's tasks first"
  - from phase 3, a program runs in the shell of one of its tasks (a proposal): Remove from E6 Code… is off too,
    with "Stop the programs in factory-app's shells first". When both hold: "Stop factory-app's tasks and the
    programs in its shells first"
- **Later** (not designed yet): deleting the worktrees and branches E6 made for the repository's tasks; it comes
  with Branches.

### Phase 3 build
Written 2026-12-13, inside the phase 3 scope the maintainer approved that day. The rules marked "decided" are the
maintainer's, from the same day. Those marked "decided by the Designer" fill in details within the maintainer's
decisions. The rest are proposals. Phase 3 builds agents and tasks: a
user with Claude Code or Codex picks agents after adding the first repository, hands one a task in the repository
folder or a new worktree, watches and steers it, answers it when it asks something or needs an approval, and sees it
finish. Several tasks run at once, with a queue. Code, diffs and pull requests come in a later phase.
- **The phase 2 rule holds:** what is not built is left out, never shown disabled. The one exception: Gemini, Grok
  and OpenCode are found and listed when they are on the Mac, marked "can't run yet" (decided). They show no
  version, and no agent can use them in phase 3.
- **Agents use their coding tool's default model** (decided). The dispatch form shows "default model" without
  "Change for this task".
- **Avatars open nothing yet:** the agent page comes later.
- **The drawings show more than phase 3 builds.** `4-dispatch` draws the form over Overview, and `2-agent-at-work`,
  `4-dispatch` and `5b-choose-agents` draw the jump field and Review queue in the dock. In phase 3 the form opens
  over the place that is open, and the dock shows only what the Dock row below lists.

| Part | In phase 3 | Left out until later |
|---|---|---|
| Coding tools on this Mac | Find the five tools, signed in or not; Settings › Coding tools; the tools row in 5b | Running Gemini, Grok and OpenCode |
| Agents and "Who works for you?" | `5b-choose-agents` as drawn; looks by the Visor rule (§5.1); a team or one agent; Settings › Agents (decided): rename, change the coding tool, remove, add | The agent page; choosing a model; changing a role or a look |
| Dispatch and tasks | The dispatch bar in every place; New task ⌘N; the form (`4-dispatch`): What, Agent with its load, Where it runs, the file filter question (decided), Branch, the setup script option, the footer, Dispatch and write another; the task list | @ file mentions, Attach, Change for this task; the second sentence of the Pushing line |
| A worktree per task | Making the worktree in E6 Code's own folder in the home folder (decided) and running the repository's setup script, shown as Setting up | Deleting a task's worktree or branch (it comes with Branches) |
| Agent at work | `2-agent-at-work`: the header with Stop ⌘., the current turn with its steps, the agent's messages, earlier turns, Changed files as a list with sizes; the questions before a start and the failure block (Agent at work, phase 3 words) | Review changes and ⌘⇧R, Open PR, the PR's state, ⋯, opening a changed file |
| Needs you | An agent's question or approval on screen 2, under the default permissions (§2): approvals for Claude Code only, questions for both tools; the questions before a task starts; the Needs you badge; the pinned Needs you list | Always for <agent>, widening an agent's permissions (decided: it waits, which postpones the maintainer's decision of 2026-12-02); approvals for MCP servers |
| Steer while running | The steer box: Send (↵), ⇧↵ for a new line, "Sent after this step", Take back (decided by the maintainer, 2026-12-13), Stop and send (⌘↵); a message to a task that ended starts a new turn | — |
| Parallel limit and queue | The Queued state, also for a wait on the other coding tool; the dispatch footer's line; Settings › General | — |
| Checkpoints | The checkpoint track and "Go back to after Turn N?", as drawn, with the words under Checkpoints, phase 3 words | — |
| Your shell | The shell card with Open in Terminal; the question before a paste or a drop | — |
| Alerts | Settings › Alerts: Needs you list, macOS notifications, Dock icon badge, Sound | — |
| Dock | Phase 2's dock, plus the pinned Needs you item, the Needs you and Agents at work badges, and the count on Agents at work | Jump field and ⌘K, Review queue, the CI failing and PRs waiting badges, Update |
| Space header and places | New task ⌘N and the two badges above; Agents at work holds the task list and screen 2 | Overview, Pull requests, Code and Branches keep the phase 2 placeholder |
| Settings | Appearance, General, Agents, Coding tools, Alerts, Keyboard shortcuts, in this order (decided by the Designer) | Review agent, Updates, GitHub app |
| Keyboard shortcuts | Phase 2's, plus ⌘N new task, ⌘↵ dispatch, ⌘. stop, ↵ send after this step, ⇧↵ new line, ⌘↵ stop and send | ⌘K, ⌘⇧R and the pull request keys |

**Copy in phase 3:**
- The dispatch form's Pushing line reads only "Nothing is pushed until you say so." The drawing's second sentence
  names Open PR, which comes in a later phase.
- 5b's team line reads "Five agents, one role each. Rename, remove or change any of them later in Settings." The
  drawing's "now or later" promised edits on 5b itself, which phase 3 doesn't build.

**Parts with no drawing** (proposals):
- **Where a space opens:** on Agents at work while Overview is a placeholder (decided by the maintainer,
  2026-12-13). A click on a dock item still goes to the most urgent item first (§3). In phase 3 that is the oldest
  request or question in the Needs you list, on its task; then the oldest failed task; with neither, Agents at work.
- **Task list** (the Agents at work place):
  - One row per task in this repository; an agent with two tasks has two rows. Each row shows the agent's Visor in
    its mood, the task title (the first line of What), the agent's name, the run state's glyph and word, the live
    step (the agent's last message line once the turn ended), and where it runs (the worktree's branch, or
    "Repository folder").
  - Order: Waiting for you and Failed first, then Setting up and Running, then Queued in queue order, then Finished
    and Stopped, newest first.
  - A row opens the task (screen 2). A row waiting for you has Answer, which opens the task at the card, and says
    what it waits for in place of the live step. A task that waits for a yes before its start shows the card's line:
    "File filters need your yes" or "Repository files need your yes". A task whose agent asks shows the request
    line without the agent's name ("Asks to run a command"), or "Asks you:" and the question's first line. No
    progress bar: nothing measures progress yet.
  - A Queued row says why it waits in place of the live step, in its header's words after "Queued ·": "Codex waits while
    a Claude Code task is running" (a proposal). If the row lacks space, the line ends in an ellipsis, and its tooltip
    shows it in full.
  - Empty: "No tasks yet", with the dispatch bar highlighted.
  - The row's parts are in §6, "List row · task", and drawn in `8-task-list`. It draws phase 3's first slice: rows
    open nothing and have no live step yet, tasks are only Queued or Stopped, and the dock and header have no
    badges yet.
- **Stop on a Queued row.** A dispatched task is Queued, with Stop on its row (decided by the maintainer,
  2026-12-13). The details below are decided by the Designer and hold while rows open nothing.
  - A small default button at the row's right end: `stop-circle` (14 px) and "Stop". It is not red: a list can
    hold many, and an area has one filled button.
  - Its tooltip and its VoiceOver name carry the full title in curly quotes: Stop “Add a CSV download to the audit
    log page”. This names the scope, so there is no confirmation, as with Stop on screen 2.
  - Stop makes the task Stopped at once. The row moves to the Stopped rows and has no Stop. A Stopped task can't
    start again. VoiceOver announces "Stopped: Add a CSV download to the audit log page".
  - Keyboard (a proposal; the implementer chooses the path): with a Queued row selected in the list, ⌘. stops it,
    as on screen 2. The selection stays on that task in its new place, so a second ⌘. stops nothing.
  - Once a row opens its task, Stop is in the task's header (screen 2), and rows have no Stop.
- **Dispatch, phase 3 words** (decided by the Designer):
  - Dispatch, and Dispatch and write another: VoiceOver announces "Queued for Builder: Add a CSV download to the
    audit log page", once, politely.
  - The task can't be saved: an alert "The task couldn't be saved. Try again." with OK. The form stays as it was,
    and focus goes back to where it was.
  - A branch name that a Queued task holds: a line under the Branch row, "A queued task will use this name", built
    like the line for a name that exists (below). The primary button stays off.
  - The footer's line says what happens if the task is dispatched now. The first case that holds gives the line:
    1. A run of the other coding tool is up: the Queued header's line for it (Agent at work, phase 3 words), with
       "Waits in the queue" in place of "Codex waits". It reads "Waits in the queue while a Claude Code task is
       running", "Waits in the queue while a Claude Code task is waiting for you" or "Waits in the queue for a
       program that a Claude Code task left running". The names follow the chosen agent's tool: for a Claude Code
       agent, "while a Codex task is running" or "while a Codex task is going back".
    2. The chosen folder is busy, also with a free place: "Waits in the queue for the repository folder".
    3. A place is free: "Starts at once. Then 2 of your 4 parallel tasks run." The first number is the places in use
       plus this task, and the second is the limit ("Then 1 of your 4 parallel tasks runs." for the only one). When
       some of those tasks wait for your answer: "Then 3 of your 4 parallel tasks run or wait for you." With a limit
       of 1: "Starts at once. Your limit is 1 task."
    4. More places are in use than the limit: "Waits in the queue. Your limit is 2 tasks." ("Your limit is 1 task."
       for a limit of 1).
    5. Queued tasks wait for a place: "Waits in the queue behind 2 tasks" ("behind 1 task"). It counts only the
       Queued tasks whose header gives the limit; a task that waits for its folder or for the other coding tool
       doesn't count.
    6. Otherwise: "Starts when one finishes".
  - Tasks that are Setting up or read "Stopping…" count as running in the line. Before you choose where the task
    runs, the busy folder's case doesn't apply. The line follows while the form is open: when a task starts or
    ends, when a program that a task left running ends, and when you choose another agent or another place to run.
    After Dispatch and write another it is right for the next task.
  - A long line wraps and is never cut, and the buttons keep their size (a proposal). VoiceOver reads the line as
    part of the form and doesn't announce its changes.
- **Pinned Needs you item:** ◆, "Needs you" and the total across repositories, at the top of the dock. The total
  hides at zero. The item opens a list in the content area: every question, approval and failed task, oldest first,
  by when it began to need you. Each row has the repository glyph, the agent's Visor, the task title, the agent's name
  and the place ("List row · needs you", §6). A task with several open requests has one row for each.
  - An approval shows its approval card (§6), with Allow once and Deny, so it can be answered in the list.
  - A question shows "Asks you:" and its first line, and Answer, which opens the task (screen 2) at the question.
  - A question before a start shows its line, "File filters need your yes" or "Repository files need your yes", and
    Answer, which opens the task at its card.
  - A failed task shows its failure line and Open.
  - After an answer in the list, the row leaves and the focus moves to the next row, never to its buttons; with no
    row left, to the list's heading.
  - Empty: "Nothing needs you".
- **Settings › General:** "Tasks that run at once", a stepper from 1 to 10, 4 to start, with "More tasks wait in the
  queue." A change applies at once. At 1 the button that lowers it is off, and at 10 the one that raises it. Each
  button is at least 24×24 px. VoiceOver reads "Tasks that run at once, 4" and the new number after a change. The
  buttons read "Fewer tasks at once" and "More tasks at once" (decided by the Designer).
- **Settings › Alerts:** the four switches, each with a short line (words under Settings › Alerts, below). At the
  start they are on, on, on, off (decided by the maintainer, 2026-12-13).
  - The macOS notification and the sound come only while E6 Code is in the background, and a finished task gives
    neither (decided by the maintainer, 2026-12-13). A notification opens its task.
  - A notification shows only the task's title and "Needs you". It never shows the command, the question, a path or
    the agent's words, because a notification can show on a locked screen.
  - The Needs you list switch shows or hides the pinned item. The dock badges stay.
- **The setup script:** where a repository's setup command is set is for the behaviour description. With no command,
  the dispatch form has no setup option.

**Settings sections** (decided by the Designer). The list card and the page hold the sections in this order:
Appearance, General, Agents, Coding tools, Alerts, Keyboard shortcuts.
- App-wide choices come first. Agents comes before Coding tools because an agent uses one of the tools, and the
  team is the part a user changes most. Keyboard shortcuts stays last, as a reference.
- Row icons (Phosphor, regular, 16 px): Appearance and Keyboard shortcuts as drawn; General `sliders-horizontal`,
  Agents `users-three`, Coding tools `terminal-window`, Alerts `bell`.
- A section shows only in a build that ships it, and the ones that show keep this order. For example, a build with
  only Coding tools added shows Appearance, Coding tools, Keyboard shortcuts.
- Opening Settings at a section selects it in the list, brings it to the top of the page and moves focus to its
  heading, or to the row it was opened for. Add an agent, from the dispatch form, opens Agents with a new row in edit
  mode and focus in its name field. Set up opens Coding tools at that tool's row.

**Settings › Coding tools** (the words are decided by the Designer). One row per tool, in the order Claude Code,
Codex, Gemini, Grok, OpenCode, then Check again. Each row has a status chip and at most one action. 5b's tools row
uses the same states in its tool chips.

| The tool is | Chip in Settings | Line under the name | Action | Chip in 5b |
|---|---|---|---|---|
| Claude Code or Codex: found and signed in | "Ready" (`check`, ok) | — | — | check icon and "Codex" (ok) |
| Claude Code or Codex: found, signed out | "Signed out" (`warning`, warn) | "E6 Code doesn't use keys set in a Terminal." | Sign in | "Codex · sign in" (warn) |
| Claude Code or Codex: found, sign-in can't be read | "Found" (`info`, neutral) | "E6 Code can't tell if you're signed in. Agents can still use it." | — | check icon and "Codex" (ok) |
| Claude Code or Codex: found, but another account on this Mac can change the program | "Found" (`info`, neutral) | "E6 Code won't run it: another account on this Mac can change it." | — | "Codex · can't run" (neutral) |
| Gemini, Grok or OpenCode: found | "Found · can't run yet" (`clock`, neutral) | — | — | "Gemini · can't run yet" (neutral) |
| Any tool: not found | "Not found" (`minus-circle`, neutral) | — | Get Codex | "Codex · not found" (neutral) |
| Any tool: being looked for | "Checking…" (`circle-notch`, neutral) | — | — | the last result; before the first, "Codex · checking…" (neutral) |

- **Found** means E6 Code found the tool's program on this Mac. It says nothing of how it was installed, so the
  chip never says "Installed".
- **Case:** a chip starts with a capital. After a tool's name and "·", the words are lowercase. Icons are Phosphor,
  regular; a state is never shown by colour alone.
- **Version:** Claude Code and Codex show it, when known, after the name in secondary monospace text. The other
  three show none.
- **Get <tool>**, for example "Get Codex", is a small default button with `arrow-square-out` (14 px) after the
  label. It opens the tool's own page in the default browser and changes nothing in E6 Code; the row changes at the
  next look. VoiceOver reads "Get Codex, opens in your browser". Only a "Not found" row has it.
- **Sign in** opens the tool's own sign-in. VoiceOver reads "Sign in to Codex".
- **Check again** looks for the tools again. E6 Code also looks at each start.
- **Which tools an agent can use:** a tool that reads "Ready", or "Found" with "Agents can still use it". A signed out
  tool can be given to an agent, but its dispatch card is off, with Set up, until it is signed in. No agent is given
  a tool that E6 Code won't run, that can't run yet, or that is not found.

**Settings › Alerts** (the words are decided by the Designer; which switches are on at the start, that the
notification and the sound come only in the background, and that a build that can't read macOS's setting still
ships are decided by the maintainer, 2026-12-13). A glass card with the heading "Alerts" holds four rows in this
order, with a 1 px border-subtle line between them.

| Switch | Line under it | On at the start |
|---|---|---|
| Needs you list | "Pins Needs you in the dock, across repositories. Repository badges stay when it's off." | yes |
| macOS notifications | "Tells you when a task needs you while E6 Code is in the background. It shows the task's title, and nothing else from the task." | yes |
| Dock icon badge | "Shows the Needs you number on E6 Code's icon in the macOS Dock." | yes |
| Sound | "Plays a short sound when a task needs you while E6 Code is in the background." | no |

- **Labels:** three are the alerts' names. "macOS notifications" is plural because the switch turns on a kind of
  message; one message is still "a macOS notification".
- **A row:** the label (13, text-primary) with its line under it (12.5, text-secondary, as the line under the theme
  tiles), and the switch (toggle 34 × 20, §6) at the right, level with the label. A click on the label or the
  switch flips it, and its target is at least 24 px high. A change applies at once. A line wraps and is never cut.
- **Notifications off in macOS:** a second line under the macOS notifications line, with `warning` (14 px,
  attention-fg): "Notifications are off for E6 Code in macOS." Open System Settings (small default, with
  `arrow-square-out`, 14 px, after the label, as Get Codex has) sits at the row's right, under the switch. The
  switch stays where the user put it, and the line shows with the switch on or off.
- **When E6 Code can't tell** (a build that can't read macOS's setting): the same place, with `info` (14 px,
  text-secondary): "E6 Code can't tell if its notifications are on in macOS. If none come, turn them on in
  System Settings." In that build the row always has the line and Open System Settings.
- **Before E6 Code has asked macOS,** the row has no second line and no button, except in the build that can't tell.
- **The Dock icon badge** (only if macOS's notification setting also holds the badge): its row gets the same
  second line and button, with "Badges are off for E6 Code in macOS." or "E6 Code can't tell if its badge is on in
  macOS. If none shows, turn badges on in System Settings."
- **Open System Settings** opens macOS's Notifications settings, at E6 Code where macOS allows it, and changes
  nothing in E6 Code. E6 Code looks again when Settings opens and when it comes to the front; the line comes or
  goes then, with no announcement.
- **Keyboard and VoiceOver:** Tab goes from a switch to its Open System Settings, then to the next switch; Space
  flips a switch. A switch reads its label, "on" or "off", and its line as its description, then the second line:
  "macOS notifications, on. Tells you when a task needs you… Notifications are off for E6 Code in macOS." The
  button reads "Open System Settings", with "Opens Notifications in System Settings" as its description.
- **Narrow windows:** the lines wrap, and Open System Settings moves under its line. Nothing is cut off.

**The file filter question** (the maintainer decided where it is asked, that it is asked once for each repository,
and that a no gives no worktree; the layout and words are decided by the Designer). A file filter is a program that
git runs on a repository's files when it writes them into a worktree. A filter that the repository's own git
settings define runs only after the user's yes.
- **When:** the question shows when A new worktree is chosen and the repository has filters of its own with no yes,
  or with a command that changed since the yes. It is never asked for the repository folder, and never before Where
  it runs is answered. Use a worktree, on a busy folder, chooses the worktree, so it shows the question too.
- **Where:** an attention card (§6) right under the two Where it runs options, before Branch. It is built like the
  approval card, but it is not an agent's approval: it has no Allow once or Always. In the form it never counts in
  Needs you or the dock badges. A task can show it too (Agent at work, phase 3 words). It holds:
  - the eyebrow "File filters"; the repository glyph (24 px) and "factory-app has its own file filters"
  - "Git runs these programs on the files when E6 Code makes a worktree. They run as you."
  - each filter's name (13/600), and its command in a mono field as plain text: wrapped, never cut off, never a link
  - "Allow them for new worktrees of factory-app?"
  - Allow for factory-app (small primary) and Deny (small ghost). Neither is the default button.
  - After a change, the title reads "factory-app's file filters changed since you allowed them", and only the new
    and changed filters are listed.
- **The primary button** stays off while the question is open and reads "Answer the file filter question". ⌘↵
  brings the card into view and moves focus to its heading, never to a button.
- **Allow:** the yes is kept for these commands. The card gives way to one line under the worktree option, with a
  check icon: "File filters allowed for factory-app". The primary reads "Dispatch ⌘↵". Later forms for this
  repository don't ask again until a command changes; Dispatch and write another keeps the yes.
- **Deny:** nothing is kept. The worktree option is unselected and off, with "Needs your yes for its file filters"
  and Ask again (small ghost), which chooses it and shows the question again. The repository folder can still be
  chosen, and the primary reads "Choose where it runs". The next form asks again.
- **Keeping the yes fails:** an alert "The answer couldn't be saved. Try again." with OK, and the question stays.
- **Keyboard and VoiceOver:** when the card appears, VoiceOver says "factory-app has file filters that need your
  yes", and focus stays on the option. Tab goes from the options to the card's buttons, then to Branch. The buttons
  read "Allow file filters for factory-app" and "Deny file filters for factory-app". Commands are read as text.
- **Small windows:** the card scrolls with the other fields. When it appears, the form scrolls only as far as needed
  to show all of it, or its top when it is taller than the space.
- A yes can't be taken back in phase 3, except by removing the repository, which forgets it.

**Agent at work, phase 3 words** (decided by the Designer; that a task waits for a yes before its start, also when it
started by itself, is decided by the maintainer, 2026-12-13). The examples use Builder on Codex in factory-app.
- **Header state:** the run state's glyph and word (§2), and a detail after "·".
  - Running: the live step and its time, "Running bun test · 18 s". A tool that reports no steps: "Running · 2 min".
    While Stop and send stops the turn: "Running · stopping the turn".
  - Queued: why it waits, "Queued · 4 tasks are running, the most at once" ("1 task is running" with a limit of 1)
    or "Queued · Fixer's task is using the repository folder". When tasks wait for the agent's answer among them:
    "Queued · 3 tasks are running and 1 is waiting for you, the most at once", or with none running, "Queued · 4
    tasks are waiting for you, the most at once" ("1 task is waiting for you" with a limit of 1).
    - More places in use than the limit, after you lower it: "Queued · 6 tasks are running, more than your limit of
      2", "Queued · 5 tasks are running and 1 is waiting for you, more than your limit of 2", or "Queued · 3 tasks are
      waiting for you, more than your limit of 2".
    - Tasks that are Setting up or read "Stopping…" count as running, so the numbers add up to the places in use.
      Each number takes "task is" or "tasks are", and "is" or "are", by its count.
    - The other coding tool comes first, since neither a free folder nor a higher limit starts the task (one tool
      at a time, decided by the maintainer, 2026-12-13). The first case that holds gives the line. For a Claude
      Code task, the two names swap.
      1. A Claude Code task is Setting up, Running or reads "Stopping…": "Queued · Codex waits while a Claude Code
         task is running".
      2. A Claude Code task waits for you: "Queued · Codex waits while a Claude Code task is waiting for you".
      3. A program that a Claude Code task left running, also when E6 Code can't tell whether it has ended:
         "Queued · Codex waits for a program that a Claude Code task left running". Its tooltip and VoiceOver
         description (a proposal): "Codex starts by itself when that program ends, or after you restart your Mac."
      - A Claude Code task also waits while Codex runs to take turns out of a Codex task's conversation, after the
        first case: "Queued · Claude Code waits while a Codex task is going back" (a proposal).
    - A busy folder comes next: the line names the folder also when no place is free, since a higher limit
      wouldn't start the task.
  - Waiting for a yes before its start: "Waiting for you · file filters" or "Waiting for you · repository files".
  - Held for the tool's request or question: "Waiting for you · asks to run a command" or "Waiting for you · asks
    you a question", with the request lines of the approval card (Needs you and steer, below).
  - "Stopping…" while Stop ends the processes (§2).
  - "Going back to after Turn 1…" while the task goes back, and "Stopped · went back to Start" after it went back to
    Start (Checkpoints, below).
- **Questions before a start.** Two cards ask for a yes before the coding tool starts: the file filter card and the
  repository files card. They can come before any turn, Retry turn included.
  - **Where:** in the turn, below the request and any setup steps, where the next step would come. They scroll with
    the turn, and screen 2 follows the newest line, so they come into view. They are not in the steer area, as an
    agent's approval is: a card can be long, and nothing runs yet that a message could steer.
  - E6 Code asks, not the agent: the cards have the repository glyph (24 px), never the agent's Visor or "Builder
    asks".
  - The task reads Waiting for you, and its rows show the agent's asking mood, as for that state (§2). It holds no
    place and no repository folder, and counts in Needs you.
  - **Allow** keeps the yes. The card gives way to one line with a check icon, "File filters allowed for factory-app"
    or "Repository files allowed for factory-app", and the task goes on. A worktree is not made again.
  - **Deny** keeps nothing. The task is Failed with its line (the failure table below), and Retry shows the card again.
  - Keeping the yes fails: the alert "The answer couldn't be saved. Try again." with OK, and the card stays.
  - VoiceOver announces "Waiting for you: <title>", politely once. Focus doesn't move. Tab reaches the card's buttons
    after the turn's steps.
- **The file filter card on a task:** the dispatch form's card (above), with its buttons and VoiceOver names. It shows
  in two places:
  - Before the worktree is made, also when the filters changed after the task was dispatched: a question before a
    start, with the form's words.
  - In place of the Changed files list, when listing the files would run a filter that has no yes. The sentence reads
    "Git runs these programs on the files when E6 Code lists the changed files. They run as you.", and the question
    "Allow them for factory-app?". The task's state doesn't change and a run goes on, so it doesn't count in Needs
    you. Allow shows the list. Deny leaves the line "The list needs your yes for factory-app's file filters" with Ask
    again (small ghost), which shows the card again.
- **The repository files card:** an attention card (§6) built like the file filter card. It shows for both coding
  tools, because the yes is kept for the repository.
  - the eyebrow "Repository files"; the repository glyph and "factory-app has instructions and settings for coding
    tools"
  - what each tool reads: "Codex reads the instruction files and skills among them. Claude Code doesn't read them
    when E6 Code runs it." Then "Read them first if someone else wrote them."
  - one row per file: its path inside the task's folder (mono 11.5, for example `AGENTS.md`), wrapped and never cut
    off, and Show in Finder (small ghost). A deleted file has no Show in Finder.
  - "Allow them for factory-app?"; Allow for factory-app (small primary) and Deny (small ghost). Neither is the
    default button.
  - After a change, the title reads "factory-app's files for coding tools changed since you allowed them". Every
    file is listed, the new, changed and deleted ones first, each with its mark ("new", "changed" or "deleted") as a
    neutral chip.
  - VoiceOver: "Show AGENTS.md in Finder", "Allow repository files for factory-app" and "Deny repository files for
    factory-app". Paths are read as text.
- **Steps:**
  - A step that E6 Code refused shows the failed glyph, its text, and "E6 Code said no" in place of the time. Opened,
    it shows what the tool asked for and one line on why:
    - git data or a repository file: "Agents can't change git data or the repository files that need your yes."
    - a file outside the folder: "Agents change files only in their task's folder."
    - a wider permission, another add-on, or a Claude Code request beyond its limits: "Agents can't widen their
      permissions or use other add-ons in E6 Code."
    - a command or the network that Codex asks for (decided by the maintainer, 2026-12-13): "In E6 Code, Codex
      runs only the commands it doesn't ask about. They get no network and change files only in this task's
      folder."
    - in a build with no approval card or question card, a command or the network that Claude Code asks for, or a
      question from either tool: "E6 Code can't ask you about this yet, so it said no". The build that brings
      those cards removes this line.
    - a wait that E6 Code ended: "You stopped the task.", "The run ended." or "The run reached its 24-hour limit."
  - A step that the user answered, and a step whose tool stopped waiting: Needs you and steer (below).
  - Updates that E6 Code couldn't read: at the end of the turn, `info` (14 px) and "E6 Code couldn't read 3 updates
    from Codex, so some steps or messages may be missing." For one: "couldn't read 1 update". The count follows them
    as they come.
  - A tool that reports no steps: "Working · 2 min" under its messages.
  - After a restart, an opened step or setup step shows its command and "The output isn't kept once E6 Code closes."
  - A tool newer than the versions E6 Code was checked with: at the top of the turn, `info` and "Codex <version> is
    newer than the versions E6 Code was checked with."
  - Each turn ends with "Codex keeps its own record of this session in <path>. E6 Code doesn't copy it into the
    repository." and Show in Finder (small ghost). The path is shown from `~`, shortened in the middle. The behaviour
    description names the folder. When the path isn't known, the line reads "in your home folder" and has no Show in
    Finder.
- **The failure block** ends a Failed task's turns: `x-circle` (17 px, danger-fg) and the line (13/600); the tool's
  own text, when there is one, in a mono field as plain text, with keys shown as "[key hidden]"; then the buttons,
  small, with Retry or Retry turn as the one primary. A turn that failed on a step keeps that step open above it.
  Stop stays in the header. VoiceOver announces "Failed: <title>", politely once.

| What happened | The line | Buttons |
|---|---|---|
| Codex is signed out | "Codex is signed out. Sign in, then retry." | Set up Codex, Retry |
| Codex is not found | "E6 Code can't find Codex on this Mac. Install it, then retry." | Set up Codex, Retry |
| Codex can't run | "Codex couldn't start. Its message is below." | Set up Codex, Retry |
| Another account on this Mac can change Codex | "E6 Code won't run Codex: another account on this Mac can change it." | Set up Codex, Retry |
| Codex is older than E6 Code accepts | "Codex <version> is too old for E6 Code. Update it to <oldest> or later, then retry." | Retry |
| The worktree can't be made, or the branch name is taken | "The worktree couldn't be made: <reason>.", with the worktree's reason, for example "a branch with this name exists" | Retry |
| The setup script failed | "The setup script failed. Its output is above." | Retry, Start without it |
| Deny on the file filter card | "No worktree was made: you denied factory-app's file filters. Retry asks again." | Retry |
| Deny on the repository files card | "Codex didn't start: you denied factory-app's repository files. Retry asks again." | Retry |
| The repository folder is missing | "factory-app's folder wasn't found where it was added. Move it back, then retry." | Retry |
| The repository folder can't be read | "E6 Code can't read factory-app's folder. Check that your account can open it, then retry." | Retry |
| Too many files to check | "factory-app has more than 100,000 files, too many for E6 Code to check before a run." | Retry |
| Codex can't take the folder's path | "Codex can't work in a folder with this path." | Retry |
| Codex's own protection for commands can't start | "Codex couldn't start its sandbox for commands, so nothing ran." | Retry |
| The turn: the tool's error | "Codex ended the turn on an error. Its message is below." | Retry turn |
| The turn: a failed sign-in | "Codex couldn't sign in. Sign in from Settings › Coding tools, then retry the turn." | Retry turn |
| The turn: the tool ended without a report of success | "Codex ended the turn without reporting success." | Retry turn |
| The turn: a line over 8 MiB | "Codex sent a line over 8 MiB, so E6 Code ended the turn." | Retry turn |
| The turn: over 1 GiB of output | "The turn's output passed 1 GiB, so E6 Code ended it." | Retry turn |
| The turn: over 24 hours | "The turn ran for 24 hours, so E6 Code ended it." | Retry turn |
| E6 Code closed while the task ran | "E6 Code closed while this task was running." | Retry turn; Retry if it was Setting up |
| The turn: E6 Code can't send the user's answer to the tool | "E6 Code couldn't send your answer to Codex, so it ended the run." | Retry turn |
| A later turn: the tool no longer has the task's session | after Send, "Codex no longer has this task's session. Your message is back in the box."; after Retry turn, "Codex no longer has this task's session. Retry turn starts a new one." | after Send, none: the box's Send starts over (Needs you and steer, below); after Retry turn, Retry turn |

- **A later turn that can't start** shows the line of its cause from the table, with no Retry: the message is back in
  the steer box, and Send tries again. Set up Codex stays.

- **Set up Codex** opens Settings › Coding tools at Codex, as Set up does in the dispatch form. In a Claude Code
  task, the table's lines and buttons, A later turn that can't start, and the step lines (updates it couldn't read, a
  newer version, the tool's own record) read "Claude Code" where they read "Codex". **Set up Claude Code** opens the
  same page at Claude Code (decided by the Designer). VoiceOver reads each button's label. Only the row on the
  folder's path is Codex's alone.
- **Retry turn:** its tooltip and VoiceOver description read "Runs the same request again in a new session. The
  changes so far stay." On a turn that a message started, they read "Sends this turn's message again in the same
  session. The changes so far stay." ("this turn's messages" for several). With no session for the task: "Starts a
  new session with the request and this turn's message. The changes so far stay." After the task went back to Start:
  "Starts a new session with the request." (Checkpoints, below).
- **Retry** and **Start without it** read "Retry the setup script" and "Start without the setup script" when the setup
  failed.
- A removed agent's task shows its line, then "Fixer was removed, so this task can't run again.", and no buttons.
- **Changed files:**
  - With no change: "No files changed yet" while a turn runs, and "No files changed" after it.
  - With no folder: "Folder not found".
  - A repository folder task has a line under the heading: "This task works in the repository folder, so every
    change there since its first turn shows here, also your own."
- **Stopped before its first turn:** "This task stopped before Builder started." The steer box reads it in place of
  its field (Steer, below). A build with no steer box shows it where the turn would be. A task that went back to
  Start reads otherwise (Checkpoints, below).
- **Quit:** while tasks are Setting up or Running, or Waiting for you on the agent's request or question, quitting or
  closing the window opens a native alert.
  - "1 task is running. Quit and stop it?" or "2 tasks are running. Quit and stop them?"
  - With tasks that wait for the agent's answer: "1 task is running and 1 is waiting for you. Quit and stop them?",
    or with none running, "1 task is waiting for you. Quit and stop it?" ("2 tasks are waiting for you").
  - "Its changes so far stay." or "Their changes so far stay." When tasks are Queued, it adds "Queued tasks start the
    next time you open E6 Code."
  - Stop and quit, and Cancel. Cancel is the default: Return and Esc choose it.
  - Queued tasks and tasks that wait for a yes before their start don't ask; they are still there at the next start.
    A task that waits for the agent's answer is Stopped after Stop and quit: its run ends, and the answer is no.
  - **A program running in a task's shell** asks too (a proposal); a shell that only waits for a command doesn't.
    - The title names, in this order, running tasks, tasks that wait for you, and shells with a program: "1 shell is
      running a program" or "2 shells are running programs". Two parts join with "and", three with commas and
      ", and". It ends "Quit and stop it?" for one thing in all, and "Quit and stop them?" for more.
    - "1 shell is running a program. Quit and stop it?"; "2 tasks are running and 1 shell is running a program.
      Quit and stop them?"; "1 task is running, 1 is waiting for you, and 2 shells are running programs. Quit and
      stop them?"
    - The body: the tasks' line, then "The shell's output in E6 Code is lost." ("The shells' output"), then the
      Queued line. With shells in the title, the tasks' line starts "The task's" or "The tasks'" in place of "Its"
      or "Their": "The task's changes so far stay."
    - The program is never named: its name is the program's own text. Stop and quit ends the programs and their
      shells too. The buttons and keys stay as above.

**Needs you and steer, phase 3 words** (decided by the Designer; the rules marked "decided by the maintainer,
2026-12-13" are the maintainer's). The examples use Builder on Claude Code in factory-app.
- **What asks** (decided by the maintainer, 2026-12-13): the coding tool decides what it asks about. Only Claude
  Code's requests reach an approval card. Each Codex request to run a command, use the network or change a file
  outside its folder is a refused step, with no card and no Needs you row (Steps, above). That holds also for a
  command that a rule of the user's own sends for approval. The questions of both tools reach a question card. A
  request waits until the user answers it, up to the run's 24 hours.
- **The approval card** (§6) takes the steer box's place at the bottom of screen 2, and shows in the Needs you list.
  It has Allow once and Deny only. From the top:
  - The agent's Visor (24 px) in its asking mood, and the request line:
    - "Builder asks to run a command"
    - "Builder asks to use the network", for a host that a command wants to reach or a page that the tool fetches
    - "Builder asks to search the web"
    - "Builder asks to read a file outside its folder"
  - The time, at the right of the request line (12, text-secondary): "Asked at 14:05", or "Asked yesterday at
    23:40". It follows the Mac's 12- or 24-hour setting, and never counts up.
  - Warnings, each with `warning` (14 px, attention-fg):
    - a command that names the .git folder or git's settings: "This command mentions the .git folder or git's
      settings."
    - characters that hide text or change its direction: each shows in its place as its code in a chip, "U+202E",
      in attention-fg on attention-soft, and the warning reads "This request has hidden characters, shown as their
      codes."
  - What the request names, in a mono field as plain text, wrapped, never cut off and never a link: the command in
    full, the address, the search words, the host when that is all the tool gives, or the file's full path.
  - For a command, the folder that it runs in: `folder` (12 px) and "Runs in ~/E6CodeWorktrees/factory-app-csv-export",
    from `~` and shortened in the middle when it doesn't fit.
  - The tool's reason, when it gives one: the label "Builder's reason, not checked by E6 Code" (11.5/600,
    text-secondary), then the reason as plain text (12.5), set off by a 2 px line on its left.
  - What Allow once lets through (12.5, text-secondary):
    - a command: "Allow once runs this command once in Claude Code's sandbox. It can change files only in this
      task's folder, and never git data. It can read most of your files."
    - a host: "Allow once lets this command reach registry.npmjs.org. It still runs in Claude Code's sandbox."
    - a fetch, a search or a read: "Allow once lets Builder open this address once.", "Allow once lets Builder run
      this search once." or "Allow once lets Builder read this file once."
  - Allow once (small primary) and Deny (small ghost). Neither is the default button. VoiceOver reads "Allow
    Builder's request once" and "Deny Builder's request".
  - It has no line on what a command does: E6 Code judges no command.
- **More than one:** the task shows the oldest card, and under it "2 more wait after this one" ("1 more waits after
  this one"). Questions count too.
- **The question card** (§6) sits where the approval card sits:
  - the eyebrow "Question", the Visor (24 px) in its asking mood, "Builder asks you", and the time as above
  - each question as plain text (13/600), then its choices as chips, with "Choose one" or "Choose any" (12,
    text-secondary), as the tool says
  - when the tool allows it, a field under the chips: "Or answer in your own words". A question with no choices has
    only the field: "Your answer".
  - Send (small primary), off until each question has an answer, with the tooltip "Answer each question first".
    VoiceOver reads "Send answers to Builder".
- **Keys and focus:** a new card doesn't take the focus, and the text typed in the steer box stays. ⌘↵ and Esc never
  answer a card, and ↵ answers only a button that the user moved the focus to. When the last card has gone, the
  cursor returns to the field if it was there and the user hasn't moved the focus since.
- **Steps after an answer** (List row · step, §6):
  - Allow once: the step runs, with "You allowed it" before its time: "You allowed it · 4 s".
  - Deny: the failed glyph and "You said no" in place of the time, as for "E6 Code said no". VoiceOver reads "bun
    add zod, failed, you said no".
  - Send: "You answered" in place of the time. Opened, the step shows each question and its answer.
  - The tool stopped waiting: the failed glyph and "Claude Code stopped waiting at 14:20" in place of the time, in
    the card's time format ("stopped waiting yesterday at 23:40"). Opened:
    "Claude Code gave up on your reply, so nothing ran.", or for a question, "Claude Code gave up on your reply, so
    no answer was sent."
- **A click that comes too late:** where the card was, `info` (14 px) and "This request no longer waits. Your answer
  wasn't sent." ("This question no longer waits." for a question). It stays until the next step, and VoiceOver reads
  it once.
- **The announcement** of a new request or question, politely once, with no focus move: "Builder asks to run a
  command: Add a CSV download to the audit log page", or "Builder asks you a question: <title>". For the agent's
  requests it replaces "Waiting for you: <title>" (§8).
- **The steer box** (§6):
  - The empty field reads "Message Builder". VoiceOver names it "Message to Builder".
  - A sent message waits in the turn, under the live step, as plain text with its label and Take back (small
    ghost). The labels:
    - "Sent after this step"
    - "Sent after this turn", when the tool can't take a message during a turn. Send then reads "Send after this
      turn".
    - "Sent when the next turn starts", while the task is Queued or waits for a yes before that turn
  - Take back returns the message to the field, before anything typed since. Its tooltip reads "Put this message
    back in the field". VoiceOver reads "Take back: Also limit by API key", with the message's first words.
  - Once the tool has a message, it shows in the turn where it went in, marked as the user's as the turn's request
    is, and Take back is gone.
  - VoiceOver announces once "Your message waits until this step ends" ("this turn ends", "the next turn starts"),
    and once "Builder has your message".
  - A message back in the field after a crash: under the field, `info` and "E6 Code closed before it could tell
    whether Builder got this message."
  - A message whose turn the tool started by itself stays in the ended turn, with `info` and the label "Not sent"
    in place of its waiting label, then "Claude Code started a turn for this message by itself, so E6 Code ended
    it." (12.5, text-secondary) and Send again (small ghost). Its tooltip reads "Send this message in a new turn";
    VoiceOver reads "Send again: Also limit by API key", and announces once "Your message wasn't sent: Also limit
    by API key". After Send again, it waits as any message does.
- **Stop and send:**
  - The header reads "Running · stopping the turn" until the turn ends.
  - The stopped turn ends with `stop` (14 px) and "You stopped this turn to send a message." Collapsed, its summary
    adds "stopped".
  - When the tool didn't stop within 5 seconds, the next turn begins with `info` and "Claude Code didn't stop within
    5 seconds, so E6 Code started it again. The conversation goes on."
- **A message after a turn has ended:**
  - A repository folder task on another branch than the last turn: at the top of the new turn, `git-branch` (12 px)
    and "factory-app's folder is on feature-x now. The last turn worked on main."
  - With no session for the task: above the field, `warning` (14 px, attention-fg) and "Builder won't remember the
    earlier turns. Send starts a new session with the request, then your message."
  - When the tool no longer has the session, the failure table's line shows, then the warning above.
  - A turn that starts a new session begins with `info` and "A new session: Builder got the request again, then
    your message, and doesn't remember the earlier turns." After Retry turn it reads "then this turn's message"
    ("this turn's messages" for several).

**Checkpoints, phase 3 words** (decided by the Designer; where a task can go back is decided by the maintainer,
2026-12-13, and marked so; "(a proposal)" marks a choice that the behaviour description doesn't make). The examples
use Builder on Codex in factory-app, on the branch e6/rate-limit-export.
- **The track** shows once the first turn starts: Start with its time, then each turn's number and name, and "· now"
  after the newest name, as screen 2 draws it. A task with no turn yet has no track. A turn that ended before E6 Code
  kept checkpoints shows no size in its summary.
- **More turns than fit** (a proposal): the points spread evenly across the card, never further apart than drawn.
  When they would come closer than 96 px, the track scrolls sideways inside its card, opening at the newest point.
  - A label is as wide as the space between points. The turn's number always shows; its name is cut with an
    ellipsis, but "· now" never is. The tooltip and VoiceOver give the full name.
  - Moving the focus scrolls its point into view. At a cut edge, a 24 px fade shows that more points lie that way.
  - The popover stays inside the window, pointing at its point. Narrow windows (§3) follow the same rule.
- **The popover** opens on a past point; the newest point opens none.
  - For a turn: "Go back to after Turn 1?" and "The worktree's files and Builder's conversation return to this
    point." Then the turns that leave: "Turn 2 leaves the task.", "Turns 2 and 3 leave the task." or "Turns 2 to 5
    leave the task."
  - For Start (decided by the maintainer, 2026-12-13): "Go back to Start?" and "The worktree's files return to how
    they were when Turn 1 started. Turns 1 to 3 leave the task, and Builder will start over from the request." With
    one turn, it reads "Turn 1 leaves the task, and …".
  - When files in the worktree changed outside Builder's turns after that point, a line follows, with `warning`
    (14 px, attention-fg): "Files changed outside Builder's turns since then, by you or another app, are lost too."
    There is no Undo (decided by the maintainer, 2026-12-13). No line can name a change made by hand during a turn:
    it looks like Builder's.
  - Go back (small default, with its icon) and Cancel (small ghost), in the drawn order. The popover opens with the
    focus on Cancel, so Return cancels. Go back takes a click, or Tab and then Return or Space. Esc and a click
    outside cancel too, and the focus returns to the point.
- **When Go back is off**, the reason, with `info` (14 px), takes the text's place, and Go back shows off. VoiceOver
  reads the reason as Go back's description. When several hold, the first in this table shows:

| When | The line |
|---|---|
| Builder was removed | "Builder was removed, so this task can't go back." |
| The task works in the repository folder (decided by the maintainer, 2026-12-13) | "A task in the repository folder can't go back: your own changes and other tasks' work are there too." |
| The turn ended before E6 Code kept checkpoints | "This turn ended before E6 Code kept checkpoints." For Start: "This task started before E6 Code kept checkpoints." |
| E6 Code couldn't save the checkpoint | "E6 Code couldn't save a checkpoint here." |
| Claude Code would have to cut its conversation (decided by the maintainer, 2026-12-13) | "Claude Code can't take Turns 2 and 3 out of Builder's conversation, so this task can't go back here." When Start can go back, it adds "You can go back to Start." The turns follow the popover's number rule. |
| Setting up or Running | "Builder is working. You can go back once the turn ends, or after Stop." |
| Waiting for you, on Builder's request or question | "Builder waits for your answer. You can go back once the turn ends, or after Stop." |
| Waiting for you, on a yes before the next turn | "This task waits for your yes before its next turn. You can go back after Stop." |
| Queued | "This task waits in the queue for its next turn. You can go back after Stop." |
| "Stopping…" | "This task is stopping. You can go back once it has stopped." |
| The task is going back | "This task is going back to after Turn 1." ("to Start") |
| The worktree isn't found | "This task's worktree wasn't found, so it can't go back." |
| The worktree is on another branch (decided by the maintainer, 2026-12-13) | "The worktree is on feature-x now. Switch it back to e6/rate-limit-export to go back." |
| Claude Code in use, and going back to this point has to start Codex, which can't start while a Claude Code run is up (one tool at a time, decided by the maintainer, 2026-12-13) | "Going back needs Codex, which waits while a Claude Code task is running. You can go back once its turn ends, or after you stop it." With a Claude Code task that waits for you: "Going back needs Codex, which waits while a Claude Code task is waiting for you. You can go back once you answer it and its turn ends, or after you stop it." With a program that a Claude Code task left running, also when E6 Code can't tell: "Going back needs Codex, which waits for a program that a Claude Code task left running. You can go back once that program ends, or after you restart your Mac." The first that holds shows, in the header's order (Agent at work, phase 3 words). |

- **While Claude Code is in use** (a proposal), the popover follows while it is open. When no Claude Code run is
  up any more, the popover's text comes back and Go back turns on. When one starts, Go back goes off with the table's
  last line, and the focus moves to Cancel if it was on Go back. Neither change announces. A run that comes up at the
  click gets the alert's cause (below). Going back to Start starts no tool, so the line never shows for Start.
- **Going back:** Go back closes the popover at once. Until the task is back, its state reads "Going back…", with
  `circle-notch` turning, in text-secondary, as "Stopping…" does (§2). The header reads
  "Going back to after Turn 1…" ("Going back to Start…"). It doesn't announce.
  - No turn can start meanwhile: Send, Retry turn and their keys are off. Text in the field stays.
  - Rows read "Going back…" too. Needs you and the dock counts don't change until the task is back.
- **After Go back to a turn,** the later turns leave, and the task reads the state its kept turn ended with, with that
  state's buttons: a Failed task shows its failure block again, with Retry turn. Changed files is read again. The
  focus stays on the point, now the newest. VoiceOver announces "Went back to after Turn 1: <title>", politely once,
  in place of "Failed: <title>" or "Finished: <title>".
- **After going back to Start**, the task reads Stopped, with Retry turn (decided by the maintainer, 2026-12-13), and
  the header "Stopped · went back to Start". The track shows Start alone, as "now" (a proposal).
  - In the turns' place, a block built like the failure block: `arrow-counter-clockwise` (17 px, text-secondary),
    "This task went back to Start." (13/600), "Its request stays. Retry turn sends it to Builder in a new session."
    (12.5, text-secondary), and Retry turn (small primary). Retry turn's tooltip and VoiceOver description read
    "Starts a new session with the request."
  - The steer box reads "You can message Builder once it starts" in place of its field, until that turn starts. The
    task never reads "This task stopped before Builder started."
  - VoiceOver announces "Went back to Start: <title>", politely once.
- **When Go back fails,** nothing changes, and a native alert opens: "The task couldn't go back to after Turn 1.
  Nothing changed." ("to Start"), with OK. The focus then returns to the point. The alert's text gives the cause:
  - the files: "E6 Code couldn't restore the worktree's files. Try again."
  - the conversation: "Codex couldn't take the later turns out of its conversation. Try again."
  - a check before Codex starts: that cause's line in the failure table, for example "Codex is signed out. Sign in,
    then retry."
  - Claude Code in use, since Codex can't start while a Claude Code run is up (one tool at a time, decided by the
    maintainer, 2026-12-13): "Going back needs Codex, which can't start while a Claude Code task is running. Try
    again when it ends." With a Claude Code task that waits for you: "Going back needs Codex, which can't start
    while a Claude Code task is waiting for you. Try again once you answer it and its turn ends, or after you stop
    it." With a program that a Claude Code task left running, also when E6 Code can't tell: "Going back needs Codex,
    which can't start until a program that a Claude Code task left running ends. Try again then, or after you
    restart your Mac."
- **Keys and VoiceOver:** the track is one tab stop. ← and → move between points, Home and End go to Start and the
  newest, and Return or Space opens the popover. A point reads "Start, 14:02", "Turn 1, Limiter middleware" or
  "Turn 3, Tests, now". Each point's target is at least 24 × 24 px, larger than its 18 px node.
- Lines name the task's own coding tool. Only a Claude Code task shows the line on cutting a conversation. Only a
  Codex task shows the line and the cause on Claude Code in use, since only Codex starts to take turns out of a
  conversation.

**Your shell, phase 3 words** (decided by the Designer; "(a proposal)" marks a rule that rests on a choice the
behaviour description leaves open or makes as a proposal). The examples use the task of screen 2, in the worktree
`~/E6CodeWorktrees/factory-app-rate-limit-export`.
- **The path** in the header is the folder's real path, with the home folder as `~`, and from `/` when the folder is
  outside it.
  - E6 Code names the folders inside E6CodeWorktrees (E6CodeWorktrees-dev in a development build), so a worktree's
    folder name can differ from its branch's. The drawn name is an example.
  - A repository folder task shows the repository folder. Its name can hold spaces and quotes; it shows as it is,
    as plain text.
  - When the header is short of room, the path gives way first: it is shortened in the middle with "…", keeping
    more of its end, down to `~/…` and its last 10 characters. The title, the hint and Open in Terminal never
    shrink. Hovering shows the whole path.
- **Before it starts** (a proposal): the shell starts the first time the user goes into the card. Until then the
  terminal holds two lines at its top left, in the UI font: "Click or press Return to start your shell." (12.5,
  text-secondary) and "Commands here run as you, outside the limits that hold agents." (12.5, text-tertiary). There
  is no start button and no prompt. Open in Terminal already works.
- **Going in and out** (the keys are a proposal, as in the behaviour description):
  - A click in the terminal, or Return on the card, puts the keyboard in the shell. The card shows the focus ring,
    and the cursor turns from text-secondary to iris-text.
  - A hint sits at the header's right, before Open in Terminal (11.5, text-tertiary): "Return to type here" while
    the card has the focus and the shell runs, and "⌃Tab to leave" while the keyboard is in the shell.
  - ⌃Tab goes to the next control and ⌃⇧Tab to the one before. Tab and Esc go to the shell.
  - The terminal's size never changes when the keyboard goes in or out, so no program redraws because of it.
- **When it ends,** a row follows the last output, in the UI font: "Shell ended" (12.5/600, text-secondary) and
  Restart (small default).
  - Restart starts a new shell under the row. The earlier output stays above, and a 1 px border-subtle line
    replaces the row.
  - When the keyboard was in the shell, it stays on the card, and Restart is the next Tab stop. Return on the card
    starts nothing.
- **When it can't start,** the same row shows, then a line under it (12.5, text-secondary): "Your shell couldn't
  start: <the shell's path>: <the reason macOS gives>. Restart tries again." For example: "Your shell couldn't
  start: /bin/zsh: No such file or directory. Restart tries again." The reason is macOS's own text.
- **When the folder is gone,** the row reads "Folder not found", with `warning` (14 px, attention-fg). Restart and
  Open in Terminal show off.
  - Before a start, the row takes the place of the two lines.
  - A shell that already runs goes on. When it ends, this row shows in place of "Shell ended".
- **Height** (a proposal): the terminal fills the right column under Changed files, as drawn. It is never shorter
  than 8 lines: 160 px, with 10 px of padding above and below.
  - At 600 × 400, 238 px lie between the space header (58 px, 28 from the top) and the steer box (58 px, 18 from
    the bottom). The whole card fits there: its header (about 47 px) and the terminal (180 px).
  - When the window is too short for the screen, the task's screen scrolls as one page under the space header, and
    the steer box stays at the bottom. Going into the shell scrolls the page until the card's header and the
    cursor's line are in view, clear of the steer box, also when the steer box has grown.
  - Scrolling over the terminal moves its output. At the top or the end of the output it moves the page, and over
    the card's header it always does.
  - When the right column is too narrow for the card's header, with the path at its shortest, Changed files and
    Your shell move below the turn, in that order, and take the full width. Nothing scrolls sideways.
- **Keys inside** (a proposal, as in the behaviour description): Tab, Esc and every ⌃ key but ⌃Tab and ⌃⇧Tab go to
  the shell. The app's ⌘ shortcuts still work, apart from ⌘., which does nothing there; Stop, clicked or chosen in
  the menu, still stops the task. A request or a question card that arrives leaves the keyboard in the shell.
- **Pasting and dropping** (the question's layout and words are decided by the Designer). A drop counts as a paste,
  with the same words.
  - On a card with no running shell, a paste or a drop does nothing, and a drag over it shows no ring. A drag over a
    running shell shows the focus ring, and a drop puts the keyboard in the shell first (a proposal). A dropped
    file gives its path as one word (a proposal).
  - E6 Code takes every escape character out of the text first. A paste of one plain line, tabs included, goes in
    with no question.
  - **The question:** a paste with a line end or a control character asks first, and so does one with a character
    that can't be seen or that changes the text's direction (a proposal when that is all it holds). It is a card
    on a solid bg-raised background, never glass, with a 1 px border-subtle line and radius 12. It rises from the
    terminal's bottom edge, 8 px in from its sides. The output above it stays in view, and the shell goes on.
    - The title (13/600): "Paste 2 lines into your shell?" ("Paste 1 line …"). A last line with no line end counts.
      With no line end: "Paste this text into your shell?"
    - Lines under it (12.5, text-secondary), each when it applies: "Each ⏎ is a line end, which can run the line
      before it." "Marks like ⌃C are control keys, which can act as if you pressed them." "E6 Code took out
      escape characters, which can control your terminal." Then the approval card's warning, with `warning`
      (14 px, attention-fg): "This text has hidden characters, shown as their codes."
    - The text as it will be sent, in a mono field (12 on 20 px lines, bg-sunken, radius 8), wrapped and never
      cut. Each line end shows ⏎ in a chip (text-secondary on bg-hover), and each control character its ⌃ key
      in the same chip ("⌃C"). Each character that can't be seen or that changes the direction, DEL and the C1
      control characters among them, shows as its code in the approval card's chip ("U+202E", attention-fg on
      attention-soft). A tab shows as blank space. Up to 6 lines show, then the field scrolls.
    - Paste (small default) and Cancel (small ghost) at the bottom right. The question opens with the focus on
      Cancel, so Return cancels, and Esc cancels too. Paste takes a click, or Tab and then Return or Space. While
      the question shows, the keys go to it, and ⌘V and drops do nothing.
    - After Paste or Cancel, the question closes and the keyboard is back in the shell. When the shell ends while
      the question shows, the question closes and nothing is sent.
    - The question is never taller than the terminal. When it doesn't fit, the field gives way first, down to one
      line, and then the part between the title and the buttons scrolls. The title and the buttons always show,
      also in the 180 px terminal at 600 × 400.
  - **Too long** (a proposal in the behaviour description): a paste over 64 KiB gets no question and sends nothing.
    A line takes the question's place, with `warning` (14 px, attention-fg): "That's too much to paste at once, so
    nothing went to your shell. Paste it in smaller parts." It goes away at the next key, the next paste, or when
    the keyboard leaves the shell.
- **VoiceOver:**
  - The card reads "Your shell", its whole path and its state: "Your shell,
    ~/E6CodeWorktrees/factory-app-rate-limit-export, running". The states read "not started", "running", "ended"
    and "folder not found". After a failed start it reads "ended", then the line under the row.
  - Its description is the hint: "Press Return to start your shell. Commands here run as you, outside the limits
    that hold agents." before a start, "Press Return to type in the shell." once it runs, and "Control-Tab leaves
    the shell. Control-Shift-Tab goes to the control before it." inside.
  - Inside, VoiceOver reads the output line by line and the line being typed. Output that arrives while the
    keyboard is outside isn't spoken.
  - The end announces politely once: "Shell ended: <title>", or "Your shell couldn't start: <title>". Restart reads
    "Restart your shell"; Open in Terminal has the whole path as its description.
  - The paste question reads as a dialog: its title and lines when it opens, then Cancel. Its field reads the marks
    as words: "line end", "control C", and each code as written. The line for a paste that is too long announces
    politely once.
- **Colours:** the terminal's colours, selection and cursor are in §5.2, under Terminal colours.

**Settings › Agents.** Agents are renamed, removed and added in an Agents section in Settings (decided). It keeps
the maintainer's decision of 2026-12-02 that the team is editable and that a user who starts with one agent
adds others when needed. The layout and the states below are proposals.
- One row per agent, in the order they were created: the Visor at rest (26 px), the name, the role and the coding
  tool. Each row has Rename, a menu of coding tools, and Remove…. Add an agent ends the list. Once the agent page
  ships, a row opens it.
- **Rename** makes the name editable in place. ↵ saves; Esc cancels the edit and leaves Settings open.
- **The tool menu** lists Claude Code and Codex when an agent can be given them (the coding tools' words above); a
  signed out one says "sign in". It never lists Gemini, Grok, OpenCode, a tool that is not found, or one that reads
  "can't run". A new tool applies from the agent's next task; a task keeps
  the tool it started with.
- **Remove…** asks first in a native alert: "Remove Fixer?", "Its tasks stay, with its name and look. It can't be
  given new work.", with Remove and Cancel; Cancel is the default.
- **Add an agent** adds a row in edit mode: a name and a role, filled with the first ready-made team member that no
  agent is named after (Reviewer, Fixer, Ops, Scout, with their roles; empty after those), and the tool menu, with
  Add and Cancel. ↵ adds; Esc cancels the new row and leaves Settings open. The row shows the look the agent will
  get by the picking rule (§5.1).
- Buttons name their agent for VoiceOver ("Rename Fixer", "Remove Fixer").

**States each slice must draw** (with each screen's "States" list in §4; where they differ, these apply in phase 3):
- **Coding tools:** every row of the coding tools' words above (decided by the Designer), and Check again, with each
  row reading "Checking…". "Found" with "Agents can still use it" is for a tool whose sign-in E6 Code can't read
  (§12); a run with it that then fails on sign-in is Failed, with the tool's message.
- **5b** (the first two replace screen 5b's "only one tool found" and "no tool found" in phase 3):
  - only one of Claude Code and Codex can be given to an agent: the team uses it for every role
  - neither can, even when Gemini, Grok or OpenCode is found: the options are off, with "Install a coding tool" and
    links to the own pages of Claude Code and Codex
  - before Claude Code and Codex both have a first result: their chips read "checking…", the action button is off,
    and "Install a coding tool" doesn't show
  - each tool chip reads as in the coding tools' words above, for example "Gemini · can't run yet"
  - creating the agents fails: an alert "The agents couldn't be created. Try again." with OK, and 5b stays
  - no choice made yet (E6 Code quit on 5b, or repositories from an earlier build): 5b shows at each start, naming
    the repository that opens. Once a choice is made, 5b never shows again, even after every agent is removed.
  - small windows: the checks under screen 5b
- **Agents in Settings:**
  - no agents: "No agents yet", with Add an agent
  - a name that is empty, or that another agent has (ignoring case): Save or Add stays off; a used name reads "An
    agent named Fixer exists"
  - one of the agent's tasks is Queued, Setting up, Running, Waiting for you or Failed: Remove… is off, with "Stop
    Fixer's tasks first"
  - neither Claude Code nor Codex can be given to an agent: Add an agent is off, with "Install Claude Code or Codex
    first", which opens Settings › Coding tools
  - the agent's tool is no longer found, or now can't run: its row reads "Codex · not found" or "Codex · can't run",
    and its dispatch card is off, with Set up
  - saving fails: an alert "The change couldn't be saved. Try again." with OK, and the row shows what was saved
  - a removed agent's tasks are read-only: no steer box, Retry, Retry turn or Start without it, and Go back is off
    with its line (Checkpoints, phase 3 words)
- **Dispatch:** screen 4's states, plus the ones below.
  - no agent (every agent was removed; it replaces screen 4's "no agent" in phase 3): the Agent field reads "No
    agent yet", with Add an agent, which opens Settings › Agents; the primary button stays off
  - What is empty: the primary button stays off
  - the new branch's name exists: "A branch with this name exists", and the primary button stays off
  - a typed name that a Queued task holds: "A queued task will use this name", and the primary button stays off.
    Both lines sit under the Branch row: `warning` (14 px, attention-fg) and the words in 12.5 text-secondary. They
    show as soon as the typed name matches. VoiceOver reads the line as the field's description. When both apply,
    the line says the branch exists.
  - the task can't be saved: "The task couldn't be saved. Try again." (above)
  - the repository folder is chosen: the task works on the folder's current branch, as the folder option says
    ("Works on main"). The Branch row shows that branch and can't be changed; the setup option is hidden.
  - Set up on an agent's card that is off (its tool signed out, not found or can't run) opens Settings › Coding tools
    at that tool
  - A new worktree is chosen in a repository whose own file filters have no yes: the file filter question (above)
  - small windows: the checks under screen 4
- **Worktree:**
  - Worktrees live in a folder of E6 Code's own in the home folder, with no space in its path (decided). The
    behaviour description names the folder. Screens show a worktree's path from `~`, shortened in the middle, as
    screen 2 draws it.
  - Setting up shows "Make the worktree" and "Run the setup script" as steps, with live output.
  - The setup script fails: Failed, with its output, Retry and Start without it.
  - The worktree can't be made: Failed, with the reason and Retry.
  - A repository's file filters change after a task was dispatched and before its worktree is made: no worktree is
    made and nothing runs. The task is Waiting for you, with the file filter card (Agent at work, phase 3 words).
  - Stop while Setting up ends the setup, and the task is Stopped. What stays on disk is for the behaviour
    description.
- **Agent at work:** screen 2's states, with these changes and additions:
  - an approval has Allow once and Deny only (decided), so each request asks each time, and only Claude Code's
    requests show one (decided by the maintainer, 2026-12-13); there is no MCP server case
  - Finished shows "Finished", with no Open PR and no PR state. In Finished and Stopped, the steer box sends the
    next message as a new turn.
  - Queued: the header says why ("4 tasks are running, the most at once", "6 tasks are running, more than your limit
    of 2", or "Fixer's task is using the repository folder"), and so does the row. A wait for the other coding tool:
    each of its lines, also with a busy folder or no free place. Stop takes the task out of the queue, and it becomes
    Stopped.
  - a tool that reports no steps: the turn shows the agent's messages, with "Working" and the elapsed time.
  - Waiting for a yes before its start: the file filter card and the repository files card, each first and after a
    change, then after Allow and after Deny
  - a refused step, closed and open; updates that E6 Code couldn't read; a tool newer than the versions E6 Code was
    checked with; the line on the tool's own record
  - Failed: each line of the failure table, with and without the tool's own text, and a removed agent's task
  - "Stopping…", Stopped before the first turn, and Stopped after going back to Start
  - after a restart: an opened step reads "The output isn't kept once E6 Code closes."
  - Changed files: "No files changed yet", "No files changed", "Folder not found", a repository folder task's line,
    and the file filter card in place of the list
  - quitting while tasks are Setting up, Running, or Waiting for you on the agent's request or question: the quit
    alert (words above). After Stop and quit, those tasks are Stopped at the next start, and queued tasks start in
    queue order as places free.
- **Needs you** (words under Needs you and steer, above):
  - each request line of the approval card, with and without a reason, a warning, hidden characters and a long
    command; asked today and yesterday
  - a question card with one choice, with many, with the own-words field, and with Send off and on
  - several requests on one task: the oldest card and "2 more wait after this one"
  - after Allow once, Deny and Send, and the tool stopped waiting: the step's words
  - a click that comes too late; a Codex request (a command, the network, a file outside its folder): a refused
    step, with no card and no row
  - the list: each kind of row, and the focus after an answer in it
  - an item answered, or its task stopped: it leaves the list and the counts at once
  - a task that waits for a yes before its start counts, and so does a task that Deny failed (decided by the
    maintainer, 2026-12-13)
  - a Failed task counts until Retry, Retry turn or a new message starts it again, or the user stops it with Stop
- **Steer** (words under Needs you and steer, above):
  - a waiting message shows under the live step, with "Sent after this step" and Take back; several wait in the
    order sent
  - a tool that can't take a message during a turn: Send reads "Send after this turn"
  - Running: the field, Send and Stop and send. While Stop and send stops the turn, Stop and send is off. While
    Stop ends the task ("Stopping…"), both buttons are off.
  - Waiting for you on the agent's request or question: the card takes the box's place
  - Queued, or waiting for a yes before a later turn: the field and Send, and waiting messages read "Sent when the
    next turn starts"
  - Finished, or Failed or Stopped after a turn: the field and Send, which starts a new turn
  - the folder is gone: Send is off, with "Folder not found"; a removed agent's task has no box
  - a message back in the field after a crash; no session for the task (the warning); a turn on another branch; a
    stopped turn, and the line when the tool was started again
  - a message that shows as Not sent, with Send again; the first line of a turn that starts a new session
  - before the first turn, the steer box has no field, and Send, Stop and send and their keys are off. These rules
    win over the Finished and Stopped rule under Agent at work.
    - Queued, Setting up, Waiting for a yes before its start, or Failed before its first turn: it reads "You can
      message Builder once it starts". Stop in the header works. The field appears when the first turn starts (after
      Retry, or Start without it for a failed setup).
    - Stopped before the first turn: it reads "This task stopped before Builder started." The task can't start
      again; a new task is dispatched instead.
    - Stopped after going back to Start: it reads "You can message Builder once it starts". The field appears when
      Retry turn starts the turn.
- **Parallel limit:** lowered below the number running: running tasks go on, new tasks wait, and the Queued header
  says "more than your limit of 2". A queued task starts by itself when a place frees. Raised: queued tasks start at
  once, in queue order. The dispatch footer: each of its six cases, with each coding tool's name in the first
  (Dispatch, phase 3 words). Settings › General at 1 and at 10, with one button off.
- **Checkpoints** (words under Checkpoints, phase 3 words, above):
  - the track once the first turn starts, with a point that has no checkpoint, with more turns than fit, and in a
    narrow window
  - the popover for one turn that leaves, for several and for Start, with and without the line on files changed
    outside the turns
  - Go back off, with each line of the reasons table, while the agent runs and while Claude Code is in use among
    them; Go back turning off and on with the popover open
  - "Going back…"; after Go back to a Finished, a Failed and a Stopped turn; after going back to Start
  - each cause of the failure alert, Claude Code in use among them, after which nothing has changed
- **Your shell** (words under Your shell, phase 3 words, above):
  - the shell ended: "Shell ended", with Restart. The folder or worktree is gone: "Folder not found"
  - before a start; the card with the focus; the keyboard in the shell, with its hint; a failed start, with its line
  - the folder gone before a start, and after a running shell ends
  - the quit alert with a shell alone, and with tasks; Remove from E6 Code… off for a program in a shell
  - the 16 colours, the selection and both cursors, in dark and in light; the card at 600 × 400
  - the paste question with two lines, a control key, hidden characters, escape characters taken out and a field
    that scrolls, also at 600 × 400; after Paste, after Cancel, and when the shell ends under it; a paste that is
    too long; a drop on a card with no running shell
- **Alerts** (words under Settings › Alerts, above): each switch on and off; notifications off for E6 Code in
  macOS, with the switch on and off, and Open System Settings; a build that can't tell; before E6 Code has asked.
  E6 Code asks macOS for permission when the first task starts.

### Phase 4 build
Written 2026-12-13, inside the phase 4 scope the maintainer approved that day. The rules marked "decided" are the
maintainer's, from the same day; those marked "decided by the Designer" fill in details within them. The rest are
proposals. Phase 4 builds code and pull requests in two parts. The first needs no GitHub: a user reads what a task
changed, sends notes on its lines to the agent, and browses the code with the lines that agents changed marked. Then
come the GitHub parts: the user signs in, opens a pull request from a task, and works through the pull requests that
wait for them, up to the merge.
- **The phase 2 rule holds:** what is not built is left out, never shown off. Approve on a pull request that is yours is
  no left-out part: it is built, and off in that state, with its reason (decided).
- **The first part names no pull request.** Where screens 1 and 3 name one, it names the task, its branch or a commit
  (Code, phase 4 words, below). No GitHub sign-in, Open PR, PR state or Review queue shows, and E6 Code makes no request
  to GitHub.
- **Phase 3's left-out parts:** Review changes, ⌘⇧R and opening a changed file ship in the first part; Open PR and the
  PR's state in the second. ⋯ on screen 2 stays out.
- **A repository with no GitHub remote** keeps the first part. Its pull request parts say that pull requests need a
  GitHub remote, as screen 0 does.
- **Out of phase 4** (decided): the CI failing and PRs waiting badges, the Overview, Branches and ⌘K.

| Part | First, with no GitHub | Then, with the GitHub parts | Left out until later |
|---|---|---|---|
| A task's changes (screen 1's layout) | Review changes on screen 2 (its header and Changed files), Review turn, a changed file and ⌘⇧R open it; the header with the back link, the task's state, its place and the turn menu; the files column; the diff, unified or split; Viewed; notes on lines; Your notes, with each note's code; Send notes to <agent> (⌘↵) and the question before a send; on Whole task, the line for a last turn whose end wasn't saved | — | Editing a file; comparing two turns that the user picks |
| Code (screen 3) | The Code place (⌘3): the header with the legend, its chips shown or hidden, and Go to file (⌘P); the tree with the branch picker, the file count and the dots; the file with its bars and change headers, which name the task; Agents in this file; History of commits; Copy path, Open in editor with the editor's name, Hand this file to an agent | The PR's number joins the change header, Agents in this file and History; E6 review notes join Agents in this file | — |
| GitHub connection | — | Sign in to GitHub; Settings › GitHub app; Install on each repository | — |
| Open PR (screen 2) | — | Open PR, its popover and its errors; the agent's request to open one or to push; Push changes after a later turn; the PR's state in the task's header and row; the second sentence of the dispatch form's Pushing line | — |
| Pull requests and Review queue | — | The Pull requests place; the pinned Review queue item and its list, in the suggested order | The CI failing and PRs waiting badges (decided); the Overview's hero (decided) |
| Pull request review (screen 1) | — | The header for someone else's pull request and for yours; Merge with its method and its question; Comment; the files, the diff and your comments; Checks; "Ready to merge?"; Send notes to <agent> on a task's pull request | Apply fix |
| Agent review | — | E6 review notes and the summary: by itself on your task pull requests, on others when you press; Reply and Resolve; Settings › Review agent | Apply fix |
| Dock | Phase 3's dock | The pinned Review queue item | Jump field and ⌘K (decided), the CI failing and PRs waiting badges (decided), Update |
| Space header and places | The Code place replaces its placeholder | The Pull requests place replaces its placeholder | Overview and Branches keep the placeholder (decided) |
| Settings | Phase 3's sections | Review agent and GitHub app, in the order below (decided by the Designer) | Updates |
| Keyboard shortcuts | Phase 3's, plus ⌘⇧R, ⌘P, and J K, N P, V, C and ⌘↵ in a task's changes (§3) | ⌘↵ and ⌘⇧↵ in a pull request (§3) | ⌘K (decided) |

**A task's changes, phase 4 words** (the turn menu is decided by the Designer, the rest are proposals; what each part
does is in the behaviour description):
- **Opening:** Review changes in screen 2's header and on Changed files, and ⌘⇧R, open the whole task. A changed file
  opens it at that file, on Whole task. Each ended turn on the task screen gets Review turn, a small button after the
  turn's size, which opens that turn. Review changes shows once the first turn starts.
- **Layout:** screen 1's three columns, in the task's place (Agents at work). Its pull request parts are left out, never
  shown off: Request changes, Approve, Merge, Checks, "Ready to merge?" and the E6 review.
- **Header:** the back link "← <task title>", to the task where you left it (a long title is cut with an ellipsis, whole
  in its tooltip); the task's title with its run state's glyph and word (§2); the agent's face (24 px), then "Builder ·
  e6/add-audit-log · Own worktree", or "Builder · main · Repository folder"; the turn menu; Send notes to Builder, the
  primary button.
- **The turn menu** (decided by the Designer): a menu button that reads "Whole task" or the chosen turn. It lists "Whole
  task" with its file count and size, then each turn, newest first: "Turn 3 · <name> · +40 −2", with "· now" on a
  running one. A turn with no saved start or end is off and reads "Changes not saved"; its tooltip gives the reason in
  the words of the Go back reasons ("This turn ended before E6 Code kept checkpoints.", "E6 Code couldn't save a
  checkpoint here.").
  - Weighed: a Whole task and This turn switch, which needs a second control to pick the turn; the checkpoint track as a
    picker, which mixes reading with Go back; and a menu, which holds any number of turns in one control that VoiceOver
    reads as a menu. The menu was chosen.
- **Files** (left): as on screen 1, with the Viewed checkbox on Whole task only, the notes count in the neutral tint
  (your notes, not a reviewer's), All and With notes ("No notes yet" when no file has one), and "Viewed 2 of 7" at the
  bottom on Whole task. A lockfile is folded.
- **Diff** (centre): the files one below the other, in the list's order. Each has a header that stays at the top while
  its file scrolls: the path, the counts and Viewed. A viewed file folds to its header; a click on the header, or ↵ on
  it, opens it again, and it stays viewed. When files changed after the last turn, a line under the header, with `info`
  (14 px), reads "Files changed after the last turn. This shows them as it ended."
  - On Whole task, when E6 Code has no saved copy of the files as the last turn ended, the line always shows, and reads
    "The last turn's end wasn't saved. This shows the files as they are now." The words follow the turn menu's "Changes
    not saved".
  - In a task's changes and the Code place, a hidden character is one that can't be seen, one that changes the order in
    which the text reads, or a control character other than a tab or a line end: DEL, the C1 control characters, and the
    others below U+0020, such as the escape character that starts a terminal's escape code. Each shows in its place as
    its code in a chip ("U+202E", or "U+001B" for the escape character; attention-fg on attention-soft), as on an
    approval card, so code can't look different from what it does. VoiceOver reads its code. A line end is a line feed
    that ends a line of a file, with or without a carriage return before it; it shows no chip, and neither does a tab.
    Nothing is taken out: after an escape character, the rest of its code shows as text and does nothing. The same chip
    shows wherever a note's code or file path shows, as in Your notes (also a note shown as plain text), the question
    before a send and the sent message in the task. A path that holds one is never cut in the middle; it wraps, so each
    chip shows (a proposal).
    - Weighed, for a control character: its code in the chip; a key chip, as the paste question in Your shell shows
      ("⌃C"); and a symbol, as in "␛". In a file, a control character is data, not a key that you press, and DEL and the
      C1 control characters have no key, so one file would show two kinds of chip. A symbol is hard to read at 12 px,
      and the C1 control characters have none. The code was chosen: one chip for every hidden character, which VoiceOver
      reads the same way (a proposal). The paste question keeps its key chips, because there a control character acts as
      a key.
- **A note:** C on a line, or the + at its number, opens the field "Note for Builder". ↵ adds the note, ⇧↵ starts a new
  line, Esc cancels. An added note is the Inline note's draft variant (§6), with Edit and Delete. A note whose code
  changed reads "This code has changed".
- **Your notes** (right): the count; the field "Message (optional)", sent with the notes; then a row for each note. A
  click on a row scrolls to its lines, and changes the turn menu's choice when it has to. Empty: "No notes yet". Below
  1280 px it is in the drawer (§3).
  - A row: the file (mono 11.5, cut in the middle with "…", whole in its tooltip; wrapped instead when it holds a hidden
    character), its lines ("lines 42–49", "line 12" or "lines 42–49, removed"), the note's first line, then the code
    that the note was written on.
  - Only a note that you wrote on lines carries code. On a task's pull request, a row that Send to Builder added from an
    E6 review note or a failing check has no code field, also when it is about certain lines: it shows where it came
    from ("E6 review", or the check's name, as in "build"), its file and lines when it has them, and its first line.
  - The code is exactly what a send carries (decided by the maintainer, 2026-12-13): the noted lines, with none around
    them. It shows as the agent gets it, as plain text with no syntax colours, in a mono field (12 on 20 px lines,
    bg-sunken, radius 8), wrapped and never cut sideways. Each line has its number in text-tertiary. A removed line has
    the diff-remove tint and the − sign, so the sign tells it apart, not only the colour. A hidden character shows as
    its code in a chip, as in the diff. The code can be selected and copied; line numbers and signs aren't copied.
  - Up to 6 lines show. Longer code ends with "Show all 40 lines" (small ghost), which opens it in full in place; "Show
    fewer lines" folds it again. When a line that doesn't show holds a hidden character, a line above the button reads
    "Hidden characters below" (12.5, attention-fg, with `warning` 14 px; a proposal). It goes when the code is open,
    where each chip shows in place. Wherever else a note's code folds, the same line shows.
  - A note whose code changed shows "This code has changed" (12.5, text-secondary, with `info` 14 px) above its code,
    which stays the code that the note was written on. It can be sent or deleted.
  - The rows of a waiting send keep their code.
  - Weighed: the code always in full; up to 6 lines with Show all; the code only on hover or on a chosen row. In full,
    one long note pushes the rest out of view, and hover hides the code that a send carries. Six lines with Show all was
    chosen. For a hidden character below the fold, a line above the button was chosen over longer words in the button,
    which a narrow drawer can't fit, and over opening such code in full, which brings the long note back.
- **Send notes to Builder** sends every note and the message as one message to the agent; ⌘↵ in a note's field adds that
  note first. The task shows the send as your message, "2 notes", which opens to each note.
  - Off with no note; its tooltip reads "Add a note to a line first."
  - While the send waits, Your notes shows it as the task does: "2 notes", "Sent after this step" and Take back. A
    Finished, Failed or Stopped task starts a new turn.
  - The other cases follow the steer box (phase 3 build): off with "Builder is waiting for you. Answer on the task
    first."; off while the task stops or goes back; off with "Folder not found"; for a removed agent, left out, with
    "Builder was removed, so notes can't be sent."
  - It asks first when a note's code is long or holds what looks like a key or token, or when its code or path holds a
    hidden character (below).
- **Asking before a send** (the words are proposals; when it asks follows the behaviour description): a send asks first
  when a note's code is over the size limit, whose size the behaviour description leaves open; when a noted line holds
  what looks like a key or token, of a kind that the failure block shows as "[key hidden]"; or when a noted line or the
  note's path holds a hidden character. It asks for Send notes to Builder and for ⌘↵, also when the message will wait.
  - A popover under Send notes to Builder, 320 wide, also when ⌘↵ came from a note's field. It opens with the focus on
    Cancel, as every popover does (§6).
  - The title: "Send this code to Builder as it is?"
  - One row for each note that asks, in the order of the files: the file (mono, cut in the middle with "…", or wrapped
    when it holds a hidden character), its lines and why, in text-secondary: "src/config/env.ts · line 12 · looks like a
    key or token", "src/util/slug.ts · line 8 · holds hidden characters" or "src/export/run.ts · lines 120–460 · long
    code". A note with more than one reason gives them in that order, joined by commas: "looks like a key or token,
    holds hidden characters, long code". The reasons wrap and are never cut. Up to 4 rows show, then the list scrolls.
  - A line under the rows (text-secondary) names the agent and its coding tool: "Builder gets every character, and
    Claude Code keeps a copy, as with any message."
  - Send (small default) and Cancel (small ghost) at the bottom right. Return, Esc and a click outside cancel; Esc
    closes only the question, never the review. Send takes a click, or Tab and then Return or Space. While the question
    shows, ⌘↵ does nothing.
  - Cancel closes the question and sends nothing. The notes stay drafts, also the one that ⌘↵ just added, and "Message
    (optional)" keeps its text. The focus returns to Send notes to Builder.
  - Send closes the question and sends every draft, as Send notes does: the message starts a turn, or waits with "Sent
    after this step". Each note's code goes as it is: a key isn't masked, and a hidden character goes as the character,
    not its chip.
  - When sending turns off while the question shows (the cases above), Send shows off, and where the case has words, its
    reason takes the line's place, as in Go back's popover. For a removed agent the question closes.
  - Send again and Retry turn don't ask: you already said yes to that message. Notes that Take back, Stop, a failed turn
    or Deny made drafts again ask again at the next send.
  - Weighed: a row for each note with its reason; only a count, as in "2 notes have code to check"; and the code itself
    in the question. A count doesn't say where to look, and the code would show a key a second time, larger. Rows were
    chosen. The button is Send, as the behaviour description names it; "Send anyway" reads as if something were wrong
    with your notes.
- **While the task runs,** the diff follows it, and the line you read stays where it is. When the agent asks something,
  the header reads "Waiting for you", with Open task.
- **The file filter card** (phase 3 build) takes the place of the files and the diff for Whole task and a running turn.
  Deny leaves its line, with Ask again.
- **States:** "No files changed yet" while a turn runs, and "No files changed" after it or for a turn that changed
  nothing; "Folder not found"; loading, with placeholder rows; "The changes couldn't be read." with Try again; and under
  a file's header, "Binary file" with its sizes, or Show anyway for a very large diff.

**Code, phase 4 words** (proposals; what each part does is in the behaviour description):
- **Header:** "Code", then "factory-app · files the agents touched in the last 7 days are marked"; the legend, one chip
  for each agent, each a toggle; Go to file (⌘P).
  - A shown chip has the agent's dot, filled in its colour, and its name. A hidden agent's chip shows the dot as a ring
    in the agent's colour and the name in text-tertiary, and that agent's dots and marks leave the tree and the file.
    The tooltip reads "Hide Builder's marks", or "Show Builder's marks" on a hidden chip.
  - Weighed: a ring for the dot, a struck-through name, and an eye-slash in the dot's place. A struck-through name reads
    as a removed agent, and the eye-slash drops the agent's colour. The ring was chosen: it keeps the colour and differs
    in shape, not only in colour.
- **Branch picker** (above the tree, `git-branch`): the repository folder's branch first, with "Repository folder"; then
  the tasks' branches, each with its agent's face and its task's title; then the other local branches.
- **Change header** above an agent's lines: "Builder · lines 42–49 · Add an audit log · 2 h ago", with Show change,
  which opens the task's changes at that turn and file. A long task title is cut with an ellipsis, whole in its tooltip.
  With the GitHub parts, "· #214" follows the title once the task has a pull request.
- **Agents in this file:** for each agent and task, the face (22 px), the name, "+12 −3", the task's title, its branch,
  the time and Show change. Empty: "No agent changed this file in the last 7 days."
- **History:** the shown branch's commits that changed the file, newest first. A row reads the commit's first line, its
  author, the time and the short id (mono). A row shows that commit's change to the file in the file's place, read-only,
  under a bar with "← <file name>" and "Commit a1b2c3d". The newest 50 show, then Show more. Empty: "No commits yet".
- **Hand this file to an agent** opens the dispatch form over the Code place, with the file's path in What on a line of
  its own, after any draft text. Nothing is dispatched.
- **Go to file:** a field over the place, with the matching paths below it and the matched part in bold. Empty: "No
  files match".
- **Copy path** copies the path from the repository's top folder. The button reads "Copied" for 2 s, and VoiceOver says
  "Path copied".
- **Open in editor** (`arrow-square-out`) opens the file in the Mac's text editor (decided by the maintainer,
  2026-12-13). Its label names that editor (a proposal): "Open in TextEdit". The name is the app's name as macOS shows
  it, as plain text; one over 24 characters is cut with an ellipsis. When E6 Code can't learn the name, the button reads
  "Open in editor". The tooltip and the VoiceOver name always hold the whole label.
  - It is left out, not shown off, where the behaviour description leaves it out: a folder, an app among them; a pipe, a
    socket or a device; a link that points outside; and a branch with no folder.
  - When the file's header is short of room, the path gives way first: it is cut in the middle with "…", down to the
    file name. A path that holds a hidden character wraps instead (below). Then the language and line count leave. Then
    Copy path and Open in TextEdit show only their icons, and their labels stay in the tooltips and as their VoiceOver
    names. The file name never shrinks, and nothing scrolls sideways. A long app name at full width follows the same
    order.
  - When the check at the click fails, nothing opens and E6 Code reads the file again. The file's place shows what is
    there now, with its state's words, such as "This file isn't on this branch." or "This link points outside the
    repository." When the new reading has no such words, or the editor can't start, a line under the file's header, with
    `warning` (14 px, attention-fg), reads "The file couldn't be opened." (12.5, text-secondary). It goes when another
    file or branch shows, or at the next press of Open in TextEdit. VoiceOver says what shows, politely, once.
  - Weighed: icons only; the app's name alone ("TextEdit"); and a "…" menu that holds both buttons. The name alone reads
    as a label, not an action, and the menu hides both behind a click. Icons only was chosen. "Open in editor" is never
    the narrow form: it says that the name isn't known.
- **Hidden characters** (as in a task's changes, above): each shows as its code in a chip, "U+202E" or "U+001B", in the
  file, in file and branch names wherever they show, in the path in the file's header and in History rows. VoiceOver
  reads its code. Where a name or path would be cut, one that holds a hidden character wraps instead, so each chip shows
  (a proposal).
  - Weighed: wrapping; a cut that keeps the chip in view; and a warning in place of the "…". A cut that keeps the chip
    still hides the text around it, and a warning says that something is there without showing what. Wrapping was
    chosen, as for a note's path.
- **States** (with screen 3's): "No files yet"; "Folder not found"; "This file isn't on this branch."; "Deleted on this
  branch"; "This link points outside the repository."; a binary or large file with Show anyway.

**Open PR, phase 4 words** (proposals, inside the rules decided by the maintainer; what each part does is in the
behaviour description). A point marked "(GitHub connection not settled)" depends on how E6 Code signs in to GitHub and
keeps the sign-in, what E6's GitHub app may do, how E6 Code commits and pushes, runs the repository's git hooks and file
filters and learns of changes on GitHub, and what it does when GitHub can't be reached or asks it to wait. Its words may
change once that is settled.
- **Where:** Open PR (`git-pull-request`) sits in screen 2's header, in Stop's place, once no turn runs. It is the
  primary button on a Finished task, and a default one on a Failed or Stopped task. Nothing is committed or pushed until
  you press it or say yes to the agent's request (decided).
- **It asks first,** in a popover with the focus on Cancel, as every popover does (§6). Return, Esc and a click outside
  change nothing. The popover is 320 wide, to fit its fields. It holds:
  - the title "Open a pull request"
  - "Title", a field with the task's title. Open PR is off while it is empty, with "Add a title first."
  - "Into", a menu of the repository's branches on GitHub, starting at the branch that the task's branch came from
    (GitHub connection not settled)
  - the line "E6 Code commits 7 files as you, pushes e6/add-audit-log to acme/factory-app and opens a pull request into
    main."
  - "Description" and its one line, read-only: "Builder's task: Add audit log page". That it is one line with no local
    path is decided; its words are a proposal.
  - when files changed after the last turn: "3 files changed after the last turn. They go in too."
  - on a repository folder task: "This commits every changed file in the repository folder, yours too."
  - Cancel, and Open PR, the primary button.
  - Weighed: a popover, like Merge and Go back; a sheet with the whole file list and an editable description; and no
    question, with an Undo bar. An opened pull request notifies people at once, so Undo can't take it back, and the
    sheet repeats Review changes. The popover was chosen: it names the scope in one line and works like the other
    popovers.
- **While it works,** the popover closes and the button reads each step, off: "Committing…", "Pushing…", "Opening…". A
  message sent in the steer box meanwhile starts its turn after the commit is made.
- **Once it opens,** the PR button (below) takes Open PR's place, and VoiceOver announces "Pull request #214 opened"
  once. The run state doesn't change.
- **The commit:** one commit for each Open PR or push, with you as its author (decided). Its message is one line with no
  body: the Title for the first commit, then "Add audit log page (turn 4)" or "(turns 4–5)" for the turns that a later
  one holds. The name and email it carries, and whether it is signed, come from your git settings or your GitHub account
  (GitHub connection not settled).
  - Weighed: a message that the agent writes, which could carry local paths or what the agent remembers into the
    history; one that you type each time, which also holds up a yes to the agent's request; and one built from the title
    and the turns. The built one was chosen, and Push's popover lets you edit it.
- **Asking the agent** (the Pushing line's "ask Builder to open one"): agents don't change git data (§2), so the agent
  asks E6 Code, and E6 Code acts on your yes (decided). The request is a card built like the approval card (§6), at the
  end of the turn: the eyebrow "Pull request", the agent's face and "Builder asks to open a pull request", then the
  popover's fields and lines, with Open PR (small primary) and Not now (small ghost). It has no Always.
  - The task stays Finished and doesn't join Needs you: you asked for the pull request, and the agent doesn't wait on
    the answer.
  - Open PR on the card is off while the turn runs: "Builder is still working. Open PR when the turn ends."
  - No shortcut answers the card. ⌘↵ and Esc keep their meaning in the steer box.
  - Not now folds the card to "You said not now". Open PR in the header still works.
  - How the agent sends the request, and what it learns of the answer, is for the behaviour description.
  - Weighed: an approval card that holds the turn (Waiting for you) and counts under Needs you; a card that waits at the
    end of the turn; and no card, opening at once because you asked, which skips the yes (decided). The waiting card was
    chosen.
- **Later turns:** notes that you send start new turns (decided: only when you press). When a turn leaves files that
  aren't pushed, the header reads "3 files not pushed" next to the PR button, and Push changes (`cloud-arrow-up`) is the
  primary button. Nothing is pushed until you press it or say yes to "Builder asks to push to #214", a card like the one
  above (decided).
  - Push asks first, in a popover with the focus on Cancel: "Push 3 files to #214?", the field "Commit message" with the
    built message, the line "E6 Code commits them as you and pushes e6/add-audit-log.", then Cancel and Push. It works
    and fails as Open PR does. VoiceOver announces "3 files pushed to #214" once.
  - Weighed: Push changes, a button that shows when files aren't pushed; a push after each finished turn; and a push
    sent with Send notes. The last two push work that you haven't seen, and the next push waits for your press
    (decided). The button was chosen.
  - After a merge, Push changes is off: "#214 is merged. Dispatch a new task for more changes." After a close, Open PR
    shows again and opens a new pull request from the same branch.
- **The PR's state** (§2), once the pull request is open; how soon it follows GitHub (GitHub connection not settled).
  - In the header, the PR button (default, `git-pull-request`): "#214" and its checks, "✓ Checks pass", "✕ 1 check
    fails", "Checks running" (`circle-notch`) or "No checks". It opens the pull request (screen 1). Merged: `git-merge`
    and "#214 merged" in iris-text. Closed: "#214 closed" in text-secondary.
  - In the task's row, after the run state: "· #214" with its checks glyph, "· #214 merged" or "· #214 closed".
- **Errors and states:** a case that holds before the press turns Open PR off, with its reason in the tooltip. When one
  press can fix it, Open PR stays on, and the popover shows the reason and its action in place of the line. A failure
  after the press shows under the header, with `warning` (14 px) and its action, and VoiceOver announces its first
  sentence once. Its second line says how far it got: "Nothing committed", "Committed, not pushed" or "Pushed, pull
  request not opened". Retry goes on from there and never makes a second commit or a second pull request. E6 Code never
  overwrites commits on GitHub.

| Case | What shows |
|---|---|
| Not signed in to GitHub | The popover: "Sign in to GitHub to open a pull request.", with Sign in to GitHub, which opens Settings › GitHub app (GitHub connection not settled) |
| E6's GitHub app isn't on the repository | The popover: "E6's GitHub app isn't installed on factory-app.", with Install (GitHub connection not settled) |
| No GitHub remote | Off: "Pull requests need a GitHub remote." |
| No changed files | Off: "No files changed" |
| A repository folder task on the default branch | Off: "Pull requests can't come from main. Switch the repository folder to another branch first." |
| The folder is gone | Off: "Folder not found" |
| A turn runs, or the task stops or goes back | Open PR and Push changes leave the header until it ends. The request card's Open PR is off: "Builder is still working. Open PR when the turn ends." |
| GitHub can't be reached | "GitHub can't be reached.", with Retry (GitHub connection not settled) |
| The sign-in ended | "Your GitHub sign-in ended. Sign in again.", with Sign in to GitHub (GitHub connection not settled) |
| No push access | "Your GitHub account can't push to acme/factory-app." (GitHub connection not settled) |
| The branch on GitHub has commits that the task lacks | "e6/add-audit-log on GitHub has commits that this task doesn't have. E6 Code never overwrites them.", with Open on GitHub (GitHub connection not settled) |
| GitHub refused the push | "GitHub refused the push.", then GitHub's reason as plain text, in full, and Retry (GitHub connection not settled) |
| A git hook stopped it | "factory-app's pre-commit hook stopped the commit." or "factory-app's pre-push hook stopped the push.", its output in a mono field, and Try again (GitHub connection not settled) |
| GitHub asks E6 Code to wait | "GitHub asks E6 Code to wait. It tries again at 14:32." (GitHub connection not settled) |
| Pushed, but the pull request didn't open | "GitHub didn't open the pull request.", with Try again, which only opens it |
| The branch already has an open pull request | No failure: "#214 was already open. It's this task's pull request now." (GitHub connection not settled) |

**Pull requests, phase 4 words** (proposals, inside the rules decided by the maintainer; screen 1 has the rest):
- **Merge asks first,** in a popover with the focus on Cancel: "Merge #214 into main?" and "Squash: its 3 commits become
  one." Return, Esc and a click outside change nothing. Its method menu lists the methods that the repository allows on
  GitHub.
- **Merge off:** its tooltip and the "Ready to merge?" card give the first reason that holds: "Checks are running", "1
  check fails", "Needs 1 approval from someone else" on yours or "Needs 1 approval" on someone else's, "Conflicts with
  main", then "GitHub doesn't allow this merge yet." for any other branch rule. A repository with no checks reads "No
  checks", and Merge counts them as passed.
- **Send notes to Builder** on a task's pull request: your notes on its lines, as in a task's changes. Each E6 review
  note and each failing check also has Send to Builder, which adds it to Your notes as a row with no code, also when it
  is about certain lines (Your notes, above). Nothing goes to the agent until you press Send notes, and its next push
  waits for your press too (decided).
- **The review agent** on any pull request that isn't from one of your tasks: the E6 review card offers "Ask Reviewer to
  review", with "Its notes post on this pull request as you." With no review agent, it reads "No review agent", with
  Open Settings. On your task pull request, after a later push, it reviews again when you press.
  - A review counts under Tasks that run at once and runs only while E6 Code is open. While it waits, the card shows a
    Queued task's words (phase 3 build).
  - It posts comments only, never an approval or a request for changes. On GitHub each comment starts with "E6 review:",
    so that readers can tell it from yours.
- **Not signed in:** the Pull requests place and Review queue read "Sign in to GitHub to see your pull requests.", with
  Sign in to GitHub, which opens Settings › GitHub app.

**Review queue and the Pull requests place** (a proposal):
- **Pinned item:** `git-pull-request`, "Review queue" and the total across repositories, under Needs you. The total
  hides at zero.
- **The list** opens in the content area: the pull requests that wait for you (PRs waiting, §2) in every repository, in
  the suggested order (§3). Each is a "List row · pull request" (§6) with its rank and its repository glyph. Its reason
  line says why it is there: "Ready to merge · #215 builds on it", "jlee · one file · waiting 2 days", "Yours · needs 1
  approval from someone else". A row opens the pull request (screen 1). Drafts sit behind Show drafts.
- **The Pull requests place** shows this repository's rows in the same order, then "Other open pull requests", newest
  first.
- **States:** not signed in (above); "E6's GitHub app isn't installed on billing-api." with Install, as on screen 0; in
  the place, "Pull requests need a GitHub remote."; "Nothing waits for you", with the Loop; offline, the cached rows
  with "Updated 6 min ago · Retry"; loading, placeholder rows. How E6 Code learns of new pull requests and checks with
  no server is for the behaviour description.

**Settings sections in phase 4** (decided by the Designer): Appearance, General, Agents, Review agent, Coding tools,
GitHub app, Alerts, Keyboard shortcuts.
- Review agent follows Agents because it names one of them. GitHub app follows Coding tools: both are outside programs
  that E6 Code works through. The rules of the phase 3 order hold.
- Row icons: Review agent `eyeglasses`, GitHub app `git-pull-request`.

**Settings › GitHub app** (a proposal):
- **Signed out:** Sign in to GitHub, primary, with the line "E6 Code acts on GitHub as you: it opens your pull requests,
  posts your reviews and merges when you say so." While GitHub's page is open in the browser, the row reads "Finish
  signing in on GitHub…", with Cancel.
- **Signed in:** "Signed in as @rk-codes", with Sign out. Sign out asks nothing; the pull request parts then show the
  signed-out state.
- **Repositories:** a row for each repository in E6 Code, with its tile, its name and its GitHub name (mono,
  `acme/factory-app`); "Installed", or Install, which opens GitHub's page for E6's GitHub app; and "Merge with", a menu
  of the methods that the repository allows, Squash to start (decided). A repository with no GitHub remote reads "No
  GitHub remote" and has no menu.
- **States:** "Signing in didn't finish. Try again."; "Your GitHub sign-in ended. Sign in again."; offline, "GitHub
  can't be reached." with Retry; a repository whose access was removed offers Install again.

**Settings › Review agent** (a proposal):
- **Review agent:** a menu of the agents, each with its face, and "No review agent". At the start it is Reviewer when
  screen 5b added it, and otherwise Builder, which "Builds, fixes and reviews".
- Its lines: "Reviews your task pull requests when they open, and other pull requests only when you ask." "Its notes
  post on GitHub as you, as comments." "A review counts under Tasks that run at once and runs only while E6 Code is
  open."
- **States:** no agents, "Add an agent first." with Add an agent; the chosen agent removed, the menu reads No review
  agent, with "Reviewer was removed. Choose another agent."; its coding tool can't run, "Reviewer's coding tool can't
  run, so reviews wait." with Set up.

### Decided, not designed yet
- **Branches.**
- **The agent page:** role, coding tool and model, memory (shared and per repository), skills, MCP servers,
  permissions, history across repositories.
- **Settings › Updates** (listed under screen 7).
- **Agent teamwork:** agent-to-agent messages and delegation, channels, routines, and the embedded
  browser for agents.

## 5. Visual system

### 5.1 Art (decided: E6 keeps its own art)
- **Files:** `art/`, factory export 1, 70 files. Each has a SHA-256 in `art/SHA256SUMS`; `art/README.md` lists them.
- **Approval:** approved by the maintainer on 2026-12-01 and spot-checked by Security. It holds:
  - the Loop mark (idle pose) and the in-app tile
  - the app icon: an Icon Composer project, the Tauri icon set, `.icns`, and a 1024 px source for `tauri icon`
  - the menu bar template
  - the installer background, drawn for Tauri's default installer layout
  - the Visor art: 8 shapes, 4 accessories, 8 resting faces, the 5 moods of §2, and the small variants, with 7
    presets and 8 automatic hues
- **The Loop's colours:** body and pupil in the factory ink `#18191f`, a paper tile, a white sclera and an Iris iris.
  On dark backgrounds (maintainer, 2026-12-10): a paper body, and the same eye inside an ink `#18191f` rim.
- **E6 Iris** is one colour, `#655ce4`. Its other roles are in §5.2.
- **Still to write:** new Loop poses (look, blink, surprise), designed fresh.

**Visor looks (proposal, 2026-12-13).** An agent's look is its head, accessory, resting face and head colour. E6
picks it when the agent is created, from a fixed list, the way it picks repository colours (§3). Nothing is random
and nothing comes from the name: the same agents, created in the same order, always get the same looks. A look's
head, accessory and resting face always go together; together they are its character.

| Look | Head | Accessory | Resting face | Colour | Partner |
|---|---|---|---|---|---|
| 1 | tile | antenna | neutral | hue-250 `#4697e4` | 6 |
| 2 | circle | ears | attentive | hue-325 `#d084d5` | 5 |
| 3 | hex | tuft | curious | hue-50 `#e9884d` | 4 |
| 4 | shield | earmuffs | shy | hue-130 `#87b651` | 3 |
| 5 | bubble | none | excited | hue-175 `#00c0a0` | 2 |
| 6 | arch | ears | surprised | hue-85 `#e4b750` | 1 |
| 7 | oct | earmuffs | proud | hue-215 `#00b8d6` | 8 |
| 8 | pill | antenna | excited | hue-15 `#ef7d88` | 7 |

- **Why this list:**
  - The colours are the 8 automatic hues of `art/visor/colours.json`. The first four are at least ΔE 18.0 apart
    (OKLab × 100). The closest pair, hue-15 and hue-50 (ΔE 8.4), comes last and has different heads.
  - The first 8 agents differ in both colour and head.
  - The happy face is not used: it is drawn the same as the finished mood, so a resting agent would look finished.
- **Picking a new agent's look:**
  1. **Colour:** the first colour in the table's order that no agent has. With all 8 in use, the least-used colour,
     first in order.
  2. **Character:**
     - If no agent of that colour has the row's head, use the colour's own row.
     - Else use the partner row's character, if no agent of that colour has its head.
     - Else use the character fewest agents have, among those whose head no agent of that colour has; on a tie, the
       first in look order.
     - If every head is taken in that colour, use the character fewest agents have, first in look order.
  - So two agents share a colour only when all 8 colours are in use, and then they differ in head. When no agent
    was removed, two agents share a head and a colour only from the 65th agent on.
- **Saved, not recomputed:**
  - The look is saved with the agent when it is created. Renaming the agent or changing its role, coding tool or
    model keeps the look, and so does a restart.
  - Removing an agent frees its look for the next new agent, as removing a repository frees its colour. The removed
    agent's past tasks and pull requests keep its saved look and name, so a new agent can share a look with a
    removed one; the name next to it tells them apart (decided by the Manager, 2026-12-13).
- **The ready-made team** (screen 5b) does not go through the picking rule. Its looks are fixed: Builder 1, Reviewer
  2, Fixer 3, Ops 4, Scout 5. Each row shows its look before it is created. One agent alone is Builder, look 1.
  Removing a member later (Settings › Agents, §4) frees its look for the next new agent; the others keep theirs.
  Agents added later go through the picking rule.
- **The drawings:** 5b shows each member with its look's resting face. The dispatch and code drawings show every
  resting agent with the neutral face; the table above is the rule.
- **Presets:** the 7 presets of `colours.json` are for the user's own pick when they change a look, on the agent page
  (decided, not designed yet). The rule above uses only the 8 automatic hues. An agent with a preset colour holds
  none of them.
- **Moods (§2):** resting shows the look's resting face. Running, asking, blocked and finished replace the face with
  the mood's drawing.
- **Small sizes (16–24 px):** the small variant of the look's head (`art/visor/small/`) in its colour, with a plain
  visor and the eyes. It shows no face, mood or accessory, except the antenna, which the sheet keeps at 16 px. Here
  colour and head tell agents apart, and the name next to the avatar confirms it.
- **Part colours.** Every part takes its colour from the head colour: same hue, set in OKLCH with the lightness and
  chroma below. L, C and h are read from the head colour's hex.

  | Part | Lightness | Chroma |
  |---|---|---|
  | Accessory | max(L − 0.16, 0.45) | C × 0.95 |
  | Lower shade | max(L − 0.22, 0.30) | min(C, 0.14) |
  | Visor fill | 0.975 | C × 0.12 |
  | Visor edge | 0.86 | C × 0.35 |
  | Small visor fill | 0.94 | C × 0.30 |

  A colour outside sRGB is brought in by lowering its chroma in steps of 0.002, from the table's chroma, until each
  sRGB channel lies between −0.0005 and 1.0005. The channels are taken after the sRGB transfer curve, which is applied
  to a negative value's size with its sign kept. Each channel is then multiplied by 255, rounded and held within 0 to
  255. The art was drawn this way, so the rule gives the art's own colours, such as lagoon's accessory `#046262` and
  lower shade `#024d4d`. The table below holds every result for the 8 automatic hues and the 7 presets; E6 Code uses
  exactly these values (a proposal).

  | Head colour | Accessory | Lower shade | Visor fill | Visor edge | Small visor fill |
  |---|---|---|---|---|---|
  | hue-250 `#4697e4` | `#1266ab` | `#015593` | `#f1f8fe` | `#b9d4f1` | `#ddedff` |
  | hue-325 `#d084d5` | `#9a569f` | `#89428f` | `#fdf3fd` | `#e2c7e3` | `#fae2fb` |
  | hue-50 `#e9884d` | `#b0591d` | `#9b4804` | `#fef5ef` | `#edc8b5` | `#ffe5d7` |
  | hue-130 `#87b651` | `#5a8321` | `#497102` | `#f3f9ed` | `#c6d8b6` | `#e2f1d4` |
  | hue-175 `#00c0a0` | `#038871` | `#027560` | `#ecfbf6` | `#b1dccf` | `#d0f5e9` |
  | hue-85 `#e4b750` | `#ae851b` | `#9a7403` | `#fcf6eb` | `#dfcfb0` | `#f7eace` |
  | hue-215 `#00b8d6` | `#018399` | `#056f82` | `#ecfafd` | `#b1d9e3` | `#cff2fb` |
  | hue-15 `#ef7d88` | `#b54f5b` | `#a33949` | `#fef4f4` | `#f0c5c7` | `#ffe4e5` |
  | graphite `#5e636f` | `#515560` | `#292e38` | `#f6f7f8` | `#cfd1d6` | `#e9ebef` |
  | clay `#c3704f` | `#8c4324` | `#7b2f0b` | `#fef4f1` | `#e9c9bd` | `#fee5dc` |
  | moss `#77954d` | `#4b6521` | `#3a5403` | `#f4f9f0` | `#cad6bd` | `#e5f0d9` |
  | lagoon `#2b9191` | `#046262` | `#024d4d` | `#eff9f9` | `#bad8d7` | `#d7f1f1` |
  | denim `#4479a9` | `#275984` | `#013a64` | `#f1f8fe` | `#c1d4e6` | `#ddedfe` |
  | plum `#954e87` | `#7a396e` | `#520d48` | `#fdf3fb` | `#e3c7dc` | `#fbe3f5` |
  | ochre `#c49548` | `#906616` | `#7c5500` | `#fcf6ed` | `#dfceb5` | `#f8e9d3` |

- **Placement.** The face, mood and accessory files are drawn on the circle head (box 100 × 100). On another head,
  move them down by these amounts (a negative amount moves them up):
  - face, mood and earmuffs: the head's visor centre minus 54. Running's scan line is clipped to the head's own
    visor.
  - antenna, ears, tuft and the asking mood's badge dot: the head's top minus 19

  | Head | tile | circle | hex | shield | bubble | arch | oct | pill |
  |---|---|---|---|---|---|---|---|---|
  | Visor centre | 53 | 54 | 54 | 50 | 52 | 58 | 54 | 54 |
  | Top | 20 | 19 | 20 | 20 | 20 | 21 | 19 | 27 |

  Earmuffs sit only on shield and oct, whose sides match the circle's, so nothing moves sideways.
- **Test cases** (each starts with no agents):
  - The ready-made team gets looks 1–5. One agent alone gets look 1.
  - An agent added after the team gets look 6.
  - Remove Reviewer from the team, then add an agent: it gets look 2.
  - Remove Builder from the team, then add an agent: it gets look 1.
  - Create 16 agents, remove tile in hue-250, shield in hue-130 and shield in hue-50, then add an agent: it gets
    look 1 (tile, antenna, neutral, hue-250).
  - Agents 9 to 16 get, in order: arch in hue-250, bubble in hue-325, shield in hue-50, hex in hue-130, circle in
    hue-175, tile in hue-85, pill in hue-215, oct in hue-15. Each keeps its head's accessory and face from the table.
  - 64 agents have 64 different pairs of head and colour.

### 5.2 Colour
**How it was made:**
- **Designed fresh in OKLCH.** The only input is E6 Iris (OKLCH 0.560, 0.199, 280.8°).
- **Neutrals** lean toward Iris's hue at chroma 0.002 to 0.014, so the greys read slightly cool and E6's own.
- **Status hues:** green 152°, amber 72°, red 27°.
- **Every value** comes from a lightness and chroma rule, clipped into sRGB.
- **Files:** values, all 208 checked pairs and the 8 repository colours in `colour/palette.json`; preview in
  `colour/palette.html` and `colour/palette.png`.
- **Names** are role names. In code they take the `--e6-` prefix (for example `--e6-bg-canvas`).

**Neutrals**

| Role | Use | Dark | Light |
|---|---|---|---|
| bg-sunken | Terminal, code blocks, inset wells | `#0e0f13` | `#ececf0` |
| bg-base | Sidebar and title bar | `#121318` | `#f2f2f6` |
| bg-canvas | Content background | `#17171c` | `#f8f9fc` |
| bg-surface | Cards, workbench, review side panels | `#1b1c22` | `#fdfeff` |
| bg-raised | Sheets, menus, popovers, neutral status badges (light: same as surface, separated by border and shadow) | `#1f2026` | `#fdfeff` |
| bg-hover | Row and control hover | `#23242a` | `#e8e9ee` |
| bg-pressed | Pressed controls (never under an Iris fill) | `#2c2d34` | `#dddde4` |
| border-subtle | Dividers (decorative) | `#2e2e35` | `#dedfe5` |
| border-strong | Input and control boundaries | `#797a81` | `#7a7b83` |
| text-primary | Body and titles | `#eff0f4` | `#18191f` |
| text-secondary | Metadata, labels | `#c1c2c9` | `#4b4c55` |
| text-tertiary | Hints, section labels, timestamps | `#9d9ea6` | `#5f6068` |
| text-disabled | Disabled controls only | `#68686f` | `#97989e` |

**Iris roles**

| Role | Use | Dark | Light |
|---|---|---|---|
| iris | Filled action, checked controls, current turn node | `#655ce4` | `#655ce4` |
| iris-hover | Hover of a labelled Iris button (darker in both themes) | `#5b4fd6` | `#5447ce` |
| iris-text | Links, Iris text, the focus ring | `#9da1ff` | `#4b3cbb` |
| iris-ink | Text and icons on the Iris fill | `#ffffff` | `#ffffff` |
| iris-soft | Selected row and scope: Iris at 16% (dark) or 12% (light) over the background | on base `#1f1f39`, canvas `#23223c`, surface `#272641`, raised `#2a2a44` | on base `#e1e0f4`, canvas `#e6e6f9`, surface and raised `#ebebfc` |

**Status and diff** (each status always comes with its glyph and word; Running has no colour)

| Role | Use | Dark | Light |
|---|---|---|---|
| success-fg / success-soft | Checks pass, Merged, the + sign | `#65d68a` / `#182d1e` | `#0a6d37` / `#def6e3` |
| attention-fg / attention-soft | Waiting for you, the Needs you badge, checks running too long | `#fcb452` / `#362713` | `#8a5900` / `#ffedd8` |
| danger-fg / danger-soft | Failed, failing check, the CI badge, the − sign | `#fb8276` / `#3d1d1a` | `#b12d29` / `#ffe9e6` |
| diff-add / diff-add-word | Added line / changed words in it | `#15281a` / `#173f24` | `#e4f8e8` / `#c0edcb` |
| diff-remove / diff-remove-word | Removed line / changed words in it | `#321a17` / `#562420` | `#ffebe8` / `#ffd2cc` |

**Contrast (WCAG 2.x).** 104 pairs per theme, all pass. Every selection wash is composited over base, canvas,
surface and raised, and checked like a background. The lowest pair in each group:

| Group | Minimum | Dark: lowest | Light: lowest |
|---|---|---|---|
| Text (primary, secondary, tertiary on every background and selection) | 4.5 | 5.20: tertiary on iris-soft over raised | 4.81: tertiary on iris-soft over base |
| Iris text and links (all backgrounds and selections) | 4.5 | 5.93: on iris-soft over raised | 6.07: on iris-soft over base |
| Iris fill against base, canvas, surface, raised, hover | 3.0 | 3.10: on bg-hover | 4.12: on bg-hover |
| Focus ring and selected-row control ring (iris-text), all backgrounds and selections | 3.0 | 5.93: on iris-soft over raised | 6.07: on iris-soft over base |
| Control border (border-strong), all backgrounds and selections | 3.0 | 3.25: on iris-soft over raised | 3.24: on iris-soft over base |
| White ink on iris and iris-hover | 4.5 | 4.99: on iris | 4.99: on iris |
| Status text on every background, selection and its own soft tint; primary text on the tints | 4.5 | 5.65: danger on iris-soft over raised | 4.61: attention on iris-soft over base |
| Diff: primary text on the four tints; + and − signs on their tints | 4.5 | 6.60: − on diff-remove | 5.58: − on diff-remove |

**Status badges** (solid fills, so the glows behind them do not change the ratio):

| Badge | Dark | Light |
|---|---|---|
| Needs you: attention-fg on attention-soft | 8.09 | 5.23 |
| CI: danger-fg on danger-soft | 6.16 | 5.51 |
| PRs, at work: text-secondary on bg-raised | 9.15 | 8.44 |

**Rules that follow from the checks:**
1. The Iris fill sits on base, canvas, surface, raised or hover, never on pressed (2.74:1 dark).
2. **A checked control inside a selected row gets a 1 px iris-text ring.** In dark, the Iris fill on a selection
   wash falls to 2.78:1; the ring holds 5.93:1 or more. Light passes without it, but one rule covers both themes.
3. Checkboxes, switches and radios keep the Iris fill on hover. Only labelled buttons darken to iris-hover, because
   the dark hover fill is 2.60:1 against bg-hover.
4. The focus ring is 2 px of iris-text with a 2 px gap, so it always sits on the background. Against the Iris fill
   itself it is only 2.13:1 (dark) and 1.58:1 (light).
5. Disabled text (3.23:1 dark, 2.73:1 light) is exempt from WCAG. It is never the only sign of a state.
6. border-subtle is decorative (1.33:1 dark). Every boundary that identifies a control uses border-strong.
7. **Status colours are told apart by glyph and word first.** Amber and red differ by ΔE 13.7 (dark) and 12.1
   (light), OKLab × 100. Every status colour is at least ΔE 22 from iris-text.
8. Syntax colours, when the visual spec defines them, must hold 4.5:1 on all four diff tints.

**Repository colours** (8, in the order they are given; the same values in both themes):

| Order | Name | Fill (top) | Deep (bottom) | OKLCH of the fill | White letter on fill / deep | Tile against surfaces, lowest: dark / light |
|---|---|---|---|---|---|---|
| 1 | Ocean | `#008096` | `#007a8f` | 0.552, 0.098, 215° | 4.64 / 5.02 | 3.08 / 3.83 |
| 2 | Copper | `#ba5928` | `#b45320` | 0.575, 0.140, 45° | 4.62 / 5.00 | 3.09 / 3.81 |
| 3 | Olive | `#607f00` | `#5b7900` | 0.552, 0.139, 125° | 4.63 / 5.02 | 3.08 / 3.82 |
| 4 | Orchid | `#a758a2` | `#a1529b` | 0.580, 0.141, 330° | 4.60 / 5.01 | 3.09 / 3.80 |
| 5 | Bronze | `#956f00` | `#8e6a00` | 0.564, 0.116, 85° | 4.61 / 4.99 | 3.10 / 3.81 |
| 6 | Teal | `#008560` | `#007f5b` | 0.547, 0.114, 165° | 4.64 / 5.02 | 3.08 / 3.83 |
| 7 | Rose | `#bd5167` | `#b74b62` | 0.579, 0.140, 10° | 4.63 / 5.00 | 3.09 / 3.82 |
| 8 | Cobalt | `#2478c4` | `#1c72bd` | 0.562, 0.141, 250° | 4.61 / 5.01 | 3.09 / 3.80 |

- **How they were made:**
  - Every fill has the same luminance: the highest lightness at which a white letter reaches 4.6:1.
  - Chroma is 0.14, or the sRGB maximum where that is lower (Ocean, Bronze, Teal).
  - Deep is the fill 0.02 darker in lightness, with the same chroma and hue.
  - The hues were spread for the largest smallest difference between any two, leaving Iris's hue (281°) free.
- **The letter is white on all 8,** at 4.60:1 or more on both stops; it is small text, so the target is 4.5:1.
  At this lightness the darkest text role (`#18191f`) would reach only 3.8:1.
- **The tile** is a 145° gradient from fill to deep with solid stops: no transparency, so the letter's ratio is the
  same in both themes.
- **The tile edge** holds 3.08:1 or more against base, canvas, surface, raised and hover in dark, and 3.80:1 in light.
  On a selection wash it falls to 2.76:1 (dark). So a glyph never sits on a selected row: the open space shows it
  on its glass card, not on a wash.
- **Repositories are told apart by letter and name first, colour second.**
  - The closest pair is Ocean and Cobalt, ΔE 8.3 (OKLab × 100).
  - The first four in the order are at least ΔE 17.0 apart. Cobalt, the nearest to Iris (ΔE 10.6), comes last.
  - The nearest status colour is Bronze against light attention-fg (ΔE 6.4). A tile never shows a status; statuses
    are badges with a glyph and a word.
  - The nearest agent colour is Cobalt against the denim Visor preset (ΔE 4.7). A tile colour never stands for an
    agent; agents are told apart by their Visor and name. The names of the two sets do not overlap.
- **The open repository's colour** also tints its glow (§5.3) and its dock card: border at 33%, shadow at 20% (dark) or
  13% (light).

**Terminal colours** (Your shell; decided by the Designer). These values aren't in `colour/palette.json`. Their pairs
(34 in dark, 32 in light) aren't among the 104 above.

| # | Name | Dark | On bg / selection | Light | On bg / selection |
|---|---|---|---|---|---|
| 0 | black | `#46474e` | a fill: 2.07 / 1.56 | `#18191f` | 14.88 / 11.26 |
| 1 | red | `#fb8276` | 7.80 / 5.87 | `#9b1014` | 7.19 / 5.44 |
| 2 | green | `#65d68a` | 10.52 / 7.92 | `#006430` | 6.22 / 4.71 |
| 3 | yellow | `#fcb452` | 10.75 / 8.09 | `#724800` | 6.74 / 5.10 |
| 4 | blue | `#60b0ff` | 8.35 / 6.28 | `#005494` | 6.61 / 5.00 |
| 5 | magenta | `#df86d7` | 7.78 / 5.85 | `#82207e` | 7.25 / 5.49 |
| 6 | cyan | `#44d4e2` | 10.73 / 8.07 | `#005e66` | 6.38 / 4.83 |
| 7 | white | `#c1c2c9` | 10.79 / 8.12 | `#cfd0d8` | a fill: 1.30 / 1.01 |
| 8 | bright black | `#9d9ea6` | 7.18 / 5.40 | `#51525a` | 6.59 / 4.99 |
| 9 | bright red | `#ffaba1` | 10.57 / 7.96 | `#810009` | 9.20 / 6.96 |
| 10 | bright green | `#88efa6` | 13.63 / 10.26 | `#005126` | 8.08 / 6.12 |
| 11 | bright yellow | `#ffd29b` | 13.63 / 10.26 | `#5d3a00` | 8.61 / 6.51 |
| 12 | bright blue | `#95c9ff` | 11.01 / 8.29 | `#004479` | 8.48 / 6.41 |
| 13 | bright magenta | `#f4a5ec` | 10.43 / 7.85 | `#70006c` | 9.35 / 7.08 |
| 14 | bright cyan | `#80ebf7` | 13.81 / 10.39 | `#004c53` | 8.26 / 6.25 |
| 15 | bright white | `#eff0f4` | 16.82 / 12.66 | `#f9fafd` | a fill: 1.13 / 1.49 |
| | default text | `#eff0f4` | 16.82 / 12.66 | `#18191f` | 14.88 / 11.26 |
| | background (bg-sunken) | `#0e0f13` | | `#ececf0` | |
| | selection | `#26254e` | | `#cecced` | |
| | cursor, keyboard in / out | `#9da1ff` / `#c1c2c9` | 8.19 / 10.79 on bg | `#4b3cbb` / `#4b4c55` | 6.69 / 7.23 on bg |

- **The background** is bg-sunken, solid. The drawing's well is a translucent wash that comes close (sampled
  `#101217` to `#14141f` in dark). The ratios hold only on the solid colour.
- **How they were made** (OKLCH, chroma clipped into sRGB):
  - Dark: red, green and yellow are danger-fg, success-fg and attention-fg. Blue (250°), magenta (330°) and cyan
    (205°) follow their lightness and chroma. The bright ones are 0.08 lighter. White, bright black and bright white
    are text-secondary, text-tertiary and text-primary; black is a grey at lightness 0.40.
  - Light: the six colours sit at lightness 0.44 and the bright ones at 0.38, darker than the status colours. On the
    selection the status colours would fall to 3.84:1. Black is text-primary, bright black a grey at 0.44, and white
    and bright white are greys near the background (0.86 and 0.985).
  - The closest two different hues are cyan and bright blue in dark (ΔE 8.8) and bright blue and bright cyan in
    light (ΔE 7.7, OKLab × 100).
- **Default text** is text-primary. Bold is a heavier weight, never a brighter colour.
- **Selection:** Iris at 28% (dark) or 22% (light) over bg-sunken. Text keeps its colour on it.
- **Cursor:** a steady block that never blinks. It is iris-text while the keyboard is in the shell, and
  text-secondary otherwise, as drawn. The character under it takes bg-sunken. A program can change its shape, not its
  colour.
- **Contrast:** every colour holds 4.5:1 on bg-sunken and on the selection, apart from the three near the
  background. Lowest: 5.40:1 in dark (bright black on the selection) and 4.71:1 in light (green on the selection).
  Each cursor holds 3:1 against bg-sunken, and the character on it 4.5:1.
- **Near the background** (a proposal, as it rests on the renderer the implementer chooses): black in dark, and
  white and bright white in light, are for fills. Text that would fall under 4.5:1 against its own cell's background
  is drawn lighter or darker, with its hue kept, until it reaches 4.5:1. That holds also for colours that a program
  sets from the 256-colour set or by exact value, which otherwise show as set.

### 5.3 The look of direction A
- **Layers.** The window background is the factory base with a soft gradient. Behind the panels sit 1–3 blurred colour
  glows: Iris, plus the open repository's or agent's colour. The glows use a 90 px blur, at 55% opacity in dark and
  35% in light.
  - Panels are glass: a vertical gradient of the panel colour, 1 px border, a 1 px inner top highlight, a soft shadow
    and a 28 px backdrop blur.
  - Popovers and menus are solid (`bg-raised`), never glass, so they read over busy content.
- **Glass values:**

  | Value | Dark | Light |
  |---|---|---|
  | Panel top | `rgba(35,36,44,.72)` | `rgba(255,255,255,.84)` |
  | Panel bottom | `rgba(27,28,34,.66)` | `rgba(250,250,253,.76)` |
  | Border | white at 7% | ink at 9% |
  | Top highlight | white at 6% | white at 95% |
  | Shadow | `0 20px 50px` black at 35% | `0 18px 40px` violet-grey at 12% |
- **Colour use.**
  - **Iris** marks what E6 suggests, the primary action, links and selection.
  - **Agent colours** (their Visor head colour) mark everything an agent did: progress bars, file dots, the change
    bar in code, the glow behind an agent's header.
  - **Repository colours** mark spaces.
  - **Status colours** are only for status.
- **Shape.**
  - Radii: 18 cards, 22 the dispatch form, 16 the dispatch and steer bars, 14 dock items and option cards, 12 fields,
    popovers and code wells, 10 buttons and theme tiles, 8 small buttons, 6 keycaps, full pills for chips and badges.
  - Rounded and playful in the avatars and glows; precise in the grid, the 1 px lines and the monospace.
- **Type:** system fonts (SF Pro, SF Mono through `system-ui` and `ui-monospace`). No font file is bundled.

  | Use | Size and weight |
  |---|---|
  | First-run title | 34/780 (step 5b: 30/780) |
  | Space title | 28/750, tracking −0.025em |
  | Screen title | 24–27/750 |
  | Hero PR title | 21/720 |
  | Form title | 19/750 |
  | Card title | 15/700 |
  | Fields | 14 |
  | Body | 13/1.45 |
  | Rows | 12.5 |
  | Meta | 12 |
  | Eyebrow labels | 11/650, uppercase, +0.04em |
  | Status badges | 11/650 |
  | Code | 12.5 on a 21 px line |
  | Mono labels | 11–12 |

  The visual spec should fold these into a 7-step scale.
- **Syntax colours** (used in the renders; they pass 4.5:1 on the code well, the surfaces and both diff tints, lowest
  5.83:1 dark and 5.08:1 light):

  | Role | Dark | Light |
  |---|---|---|
  | keyword | `#ab9cff` | `#5b3fc4` |
  | string | `#8fdca9` | `#0a6d37` |
  | function | `#7cc8ff` | `#0b5cad` |
  | number | `#f6c07a` | `#8a5900` |
  | comment (italic) | `#9d9ea6` | `#5f6068` |
  | type | `#ff9fc9` | `#a3306f` |
  | punctuation | `#c1c2c9` | `#4b4c55` |
- **Buttons on colour.** White text on the primary button is 4.99:1 at its Iris top and 5.94:1 at its iris-hover
  bottom. On Stop it is 4.72:1 at the top (`#c9473d`) and 5.93:1 at the bottom (`#b23a31`).
- **Icons:** Phosphor, regular weight, 11–20 px, `currentColor` (decided).

## 6. Component inventory

Every component is drawn on `directions/a/components-dark.png` and `components-light.png`, and in use on the screens,
except where its row names another drawing or says "Not drawn".
Sizes are in CSS pixels at 1x.

| Component | Anatomy | Sizes | Variants and states | Colours and notes |
|---|---|---|---|---|
| **Window** | Overlay title bar with macOS controls at (20, 20); background gradient; colour glows | 1440×900 design; minimum per BD-001 | dark, light | Glows never sit under text without a panel, except the first-run hero's title and subtitle (each at least 4.5:1 over the glow at its worst point, §8) |
| **Glass card** | Panel gradient, border, top highlight, shadow, blur | radius 18; padding 18×20 (16 compact) | default; **hero** (Iris gradient, Iris border at 25%, Iris shadow); **attention** (attention-soft fill, amber border) | One hero per screen at most |
| **Dock** | Jump field and pinned lists (once a repository exists); "Repositories" eyebrow; repository items; open space; "Add a repository"; footer | width 264; padding 56 top, 14 sides; gap 10 | first run: the Add card instead of the list | Lives on the window background, not in a panel |
| Dock · jump field | magnifier, "Jump to anything", ⌘K keycap | height 36, radius 11 | focus: Iris ring | Glass |
| Dock · pinned list | icon 16 (◆ in attention-fg for Needs you; PR icon for Review queue), label 13/550 in text-secondary, count badge on the right | height 30, radius 9 | hover fill; selected fill; count hidden at 0 | Needs you uses the attention badge; Review queue the neutral badge |
| Dock · repository item | glyph 30 (radius 9), name 13.5/650, badge row (gap 4) or the branch (mono 11.5, text-secondary) | padding 10×12, radius 14 | hover fill; narrow window: glyph only, with one corner badge (the most urgent status) | One target; the badges are not buttons |
| Dock · open space | glass card in the repository colour (border at 33%, coloured shadow); glyph 34 (radius 10); name 14/650; badge row; places | places: rows 30 high, radius 9, icon 16, count right | place: plain, selected (fill 10%, 600 weight); phase 2: no counts | — |
| Dock · Add card | dashed Iris border, plus icon, "Add a repository", one line of help | radius 14, padding 12×14 | first run only; after that a plain row "Add a repository" | — |
| Dock · footer | Loop 24, "E6 Code", Update pill (when available), theme chip, settings chip | chips 24 high | theme chip: the moon in dark, the sun in light; opens System / Light / Dark. Settings chip: selected (fill, Iris ring) while Settings is open | The Loop's idle loop pauses when the window is not focused |
| **Status badge** | ◆ and count; ✕ and "CI"; PR icon 11 and count; lightning 11 and count | height 18, pill, padding 0 6, 11/650 | need (attention-fg on attention-soft); ci (danger-fg on danger-soft); neutral (text-secondary on bg-raised, 1 px border at 7% white or 12% ink) | Contrast in §5.2. Order: need, ci, PRs, at work. Zero counts are hidden (decided) |
| **Space header** | glyph 52 (radius 15), title, the remote (mono) and the badge row, place tabs, New task | height 58, 28 from top | sub-screens: a back button, then the title and a meta row | — |
| **Tabs** (segmented) | glass container, tabs | container radius 12, padding 4; tab height 28, padding 0 12, radius 9 | selected: fill 10%, inner highlight | Tab labels never wrap |
| **Button** | label, optional icon (14–15) and keycap | height 32, radius 10, padding 0 14, 13/600; small: 26, radius 8, 12 | primary (Iris gradient, white ink, Iris shadow); default (fill 6%, border); ghost; stop (red gradient, white ink); disabled (55% opacity) | One filled button per area |
| **Chip / badge** | optional icon 12–14, text | height 24 (18–22 compact), pill, 12/500 | ok, warn, bad (status soft fill and fg); iris (also the Update pill); neutral; mono (branches, paths); count | Status chips always carry a glyph |
| **Keycap** | glyphs | height 20, radius 6, 11/600 | on fill; inside primary and stop buttons (white at 18%) | — |
| **Avatar · agent (Visor)** | head, accessory, face, mood | 16–24 (small variant), 26–52, 76, 96 | moods: running (scan line), asking (badge dot), blocked, finished, resting | Look, part colours and placement in §5.1. Name text uses the name lightness rule (`art/visor/colours.json`) |
| **Avatar · PR author** | agent Visor + 13 px paper badge with the Loop, bottom right | 18–40 | — | Marks a task's pull request, which is yours on GitHub. Reads as "yours, from Builder's task" |
| **Avatar · person** | initials on a grey or Iris circle | 22–40 | — | People never get a Visor face |
| **Repository glyph** | white letter (800 weight, 0.46 × size) on a 145° gradient from the repository colour's fill to its deep (§5.2, solid stops); inner top highlight white at 25%; shadow `0 4px 14px` in the fill at 33% | 16–52, radius ≈ 0.3 × size | — | One of the 8 repository colours (§5.2). Never placed on a selected row |
| **E6 eye** | the Loop's eye alone | 12–16 | — | Marks E6's suggestions and the E6 review |
| **List row · pull request** | rank, author avatar 24, title 13/600 + number (mono), reason line 12, checks chip | padding 11×4; 1 px divider | hover fill; selected fill | The reason line is required |
| **List row · agent at work** | avatar 42 in its mood, task, live step, 6 px progress bar in the agent's colour | padding 12, radius 14, fill + border | asking: attention row with Answer | — |
| **List row · task** (phase 3) | Visor 36 in the state's mood; title 13.5/650 on one line, cut with an ellipsis; agent name 12/600 in its colour, "·", the place (`git-branch` 12 and the branch in mono 11.5, or `folder` 12 and "Repository folder"); the run state's glyph 14 and word 12.5/600 (§2); Stop on a Queued row | height 62, padding 0 14, radius 12; 1 px dividers; inside a glass card | hover fill; selected (fill 10%, 1.5 px Iris ring); Queued: Stop (small default, `stop-circle` 14) with the title in its tooltip | Drawn on `8-task-list` (dark), not on the components sheet. This is the first slice's row: the live step and Answer (§4) come later, and once rows open their task, Stop leaves the row |
| **List row · needs you** (phase 3) | repository glyph 20; Visor 36 in its mood (asking, or blocked for a failed task); title 13.5/650 on one line, cut with an ellipsis; agent name 12/600 in its colour, "·", the place; the line 12.5 in text-secondary ("Asks you:" and the question's first line, a start question's line, or the failure line); Answer or Open (small default) on the right | as List row · task; an approval row grows to hold its approval card, 12 under the first line | hover fill; selected: the 1.5 px Iris ring only, with no fill, so the glyph never sits on a selection wash (§5.2) | Built from List row · task and the approval card. The list is in §4. Not drawn |
| **List row · file** | checkbox 15, name (mono 11.5), notes chip in the reviewer's colour, size | height ≈ 30, radius 9 | viewed, selected | — |
| **List row · step** | result glyph 17 (ok, failed, running), text, duration (mono 11) | padding 8×0, divider | running: 650 weight, spinner in the agent's colour; refused: the failed glyph and "E6 Code said no" in place of the duration (§4); after a card: "You allowed it" before the duration, or "You said no", "You answered" or "Claude Code stopped waiting" in its place (§4) | Agent commands are steps |
| **List row · history** | avatar 22, message 12.5/600, short id (mono), PR once there is one · time | padding 7×0, divider | — | — |
| **Dispatch bar** | lightning (Iris), placeholder 14, agent chips (avatar 18), Dispatch ⌘↵ | height 54, radius 16, full content width, 18 from the bottom | collapsed; focused (⌘N); **expanded into the task form** | Glass with an Iris border at 25% and a 4 px Iris halo |
| **Task form** | title row; What field; mentions; agent cards; model line; where-it-runs options (none preselected); the file filter question when needed (an attention card built like the approval card, with the eyebrow "File filters", §4); branch; setup toggle; the push line; footer | radius 22; two columns 1.25 : 1; footer divider | draft kept on Esc; primary off until where-it-runs is chosen and any file filter question is answered | Rises from the dispatch bar over a dimmed space |
| **Option card** | radio 16, title 13/650, explanation 12.5, optional tag (Recommended, Ready-made) | radius 14, padding 12×14 | selected: 1.5 px Iris border, iris-soft fill, Iris halo | Agent cards: avatar 44, name in the agent's colour, load line. Team card (5b): agent rows with avatar 30, name, role, tool chip |
| **Approval card** | eyebrow "Approval", avatar 24 and the request ("Builder asks to use the network"), the command in a mono field, what it does, Allow once (small primary), Always for <agent> (small default), Deny (small ghost). Phase 3 (§4): the time on the request line's right; warnings with `warning` 14 above the mono field; the folder line; the tool's reason under its label; the line on what Allow once lets through in place of what it does; no Always for | radius 18, padding 16×18 | network, a command, a search, a file outside the folder; with a warning, hidden characters or a reason; MCP server change (no "Always") | Attention card. Appears in the steer area and the Needs you list. The phase 3 form is not drawn |
| **Question card** (phase 3) | eyebrow "Question", avatar 24 in its asking mood, "Builder asks you" and the time; each question 13/600 with its choices as chips (neutral; chosen: iris with `check` 12) and "Choose one" or "Choose any" 12; the own-words field when the tool allows it; Send (small primary) | as the approval card; chips wrap, 8 apart | Send off until each question has an answer; one choice or many; with or without the field | Attention card, in the steer area. In the Needs you list it shows only "Asks you:" and its first line. Not drawn |
| **Repository files card** (phase 3) | eyebrow "Repository files", repository glyph 24 and the title, what each coding tool reads and a line to read them first, one row per file (path in mono 11.5, mark chip, Show in Finder), the question, Allow for <repository> (small primary), Deny (small ghost) | as the approval card | first ask; changed since the yes (marks "new", "changed", "deleted") | Attention card, in the turn (§4). E6 Code asks, so no Visor. Not drawn |
| **Failure block** (phase 3) | `x-circle` 17 in danger-fg, the line 13/600, the tool's own text in a mono field, small buttons | ends the turns; no card | with or without the tool's text; a removed agent's task (no buttons); the Start block after going back to Start (`arrow-counter-clockwise` in text-secondary, a second line in 12.5, no mono field) | Retry or Retry turn is the one primary. Words in §4. Not drawn |
| **Steer box** | agent avatar 26, message, "Sent after this step", Stop and send, Send ↵ | as the dispatch bar, height 58; grows with ⇧↵ lines up to 6, then scrolls (a proposal) | waiting for you: the question card or the approval card in its place; the other states in §4 | A waiting message shows in the turn, under the live step, with its label and Take back (small ghost); a message whose turn the tool started by itself shows Not sent and Send again (small ghost) |
| **Checkpoint track** | eyebrow, 3 px line in the agent's colour, nodes, labels | card height 104; node 18 with a 2.5 px ring and a target of at least 24; labels 12.5/650 + 11.5 | past, current (filled, 6 px halo, glow), selected (popover "Go back"); phase 3 (§4): more points than fit (closer spacing, then a sideways scroll with edge fades), Start alone after going back to it | Go back is off while the agent runs. Words and keys in §4 (Checkpoints, phase 3 words). The phase 3 states are not drawn |
| **Popover** | title 12.5/650, text 11.5, actions | width ≈ 256, radius 12, solid raised background | phase 3 (§4): Go back off with its reason in place of the text; the warning line on files changed outside the turns | Never glass. Opens with the focus on Cancel (§4) |
| **Code block** | line numbers (44 col), sign (16 col), code 12.5 on 21 px lines | well radius 12 | hunk row; added and removed tints with + and −; **agent change bar** (3 px in the agent's colour plus a faint tint); change header (author badge, range, task and PR, time); a hidden character, a control character among them, as its code in a chip ("U+202E", "U+001B", attention-fg on attention-soft), never a key chip (§4, phase 4 build) | Syntax colours in §5.3 |
| **Inline note** | avatar 24, name, chips ("E6 review", kind), line and "on GitHub", text, actions | radius 14, padding 12×14, indented to the code column | E6 review (posted as you; the reviewer's colour tint); your draft (neutral), also a note for the agent | Apply fix / Reply / Resolve; a draft: Edit / Delete; on a task's PR: Send to <agent> |
| **Form controls** | field (well, border, radius 12); radio 16; toggle 34×20; checkbox 15 (radius 4) | — | on: Iris; off: fill 10% | A checked control in a selected row gets a 1 px iris-text ring (§5.2 rule 2) |
| **Your shell** | header (terminal icon, "Your shell", path, hint, Open in Terminal), mono output 12 on 20 px lines | inside a glass card; the terminal at least 8 lines (a proposal) | not started; focused; keyboard in; ended; couldn't start; folder not found; the paste question; a paste that is too long (§4) | Solid sunken background and the terminal colours (§5.2); the user's shell only. The paste question is solid raised, never glass, and opens with the focus on Cancel |
| **Tool chip** (5b) | check icon and the tool's name, or the name, "·" and its state ("not found", "sign in", "can't run", "can't run yet") | height 22, pill | can be used (ok colours); signed out (warn); can't run, can't run yet, not found (neutral) | Words as in the phase 3 build's coding tools' words (§4) |
| **Settings · section list** | card with rows: icon 16, label 13 | width 220, rows 30, radius 9 | selected: fill 10%, 600 weight | — |
| **Settings · theme tile** | a small preview of the window (sidebar and card) in that theme; radio and label below | 168×98, radius 10 | selected: 1.5 px Iris border and halo; System shows half light, half dark | The line under the tiles says what System follows now |
| **Settings · shortcut row** | name 13, keycaps on the right; group eyebrow; divider | row height 37 | — | Built from the app's menu |
| **Settings · switch row** | label 13, line 12.5 (text-secondary), toggle 34×20 on the right; a second line with its icon and Open System Settings when macOS's setting needs it | padding 10×0, divider | on; off; off in macOS; can't tell | The label flips it too; target at least 24 px high (§4, Settings › Alerts) |

## 7. Motion (rules as behaviour)
- **M1 Short transitions.** A transition or feedback animation lasts at most 300 ms; a repeated one counts all its runs.
- **M2 Loops show live state only.** A looping animation plays only while its state lasts (a running step, setting
  up, loading) and stops when that state ends. Idle loops belong only to the Loop mark and Visor avatars.
- **M3 Pause and stillness.**
  - Idle loops pause when the window is not focused and when they are off screen.
  - Under Reduce Motion every loop shows a still, and transitions become instant or a short fade.
  - Nothing flashes more than 3 times a second.
- **M4 3D only for hero moments** (first run, About), after the maintainer approves a viewable prototype. Never on
  daily screens.
- **Where motion appears in direction A:**
  - switching spaces: the open space's card morphs from the dock item, and the content crossfades
  - the dispatch bar rising into the task form
  - the running step's spinner and the agent's running face
  - the current checkpoint's halo (a status loop while running)
  - progress bars filling
  - a new PR or agent row arriving; a badge count changing (a 150 ms fade, no bounce)
  - switching the theme: a 200 ms crossfade
  - the glows drifting very slowly: an idle loop, paused like the others
- Nothing moves on merge or success beyond the state change.

## 8. Accessibility
- **Keyboard:**
  - Every action has a keyboard path. Focus order: dock → space header → cards in reading order → dispatch bar.
  - The task form traps focus and returns it to the bar. Settings returns focus to where it was opened.
  - Lists are single-tab-stop with arrow keys.
  - Your shell is the one place that keeps Tab and Esc: inside it they go to the shell, and ⌃Tab or ⌃⇧Tab leave
    (a proposal). The card shows the way out and VoiceOver reads it (§4).
- **VoiceOver:**
  - A dock item reads its name and every status present, in order: "billing-api: 1 needs you, 2 pull requests wait";
    "infra: CI failing on main, 1 pull request waits"; "docs-site, on main, nothing waits". In a narrow window the
    glyph reads the same.
  - A pinned list reads "Needs you, 2" and "Review queue, 8".
  - A PR row reads "rank, title, number, author, reason, checks".
  - Running steps do not announce. Waiting for you, Failed and Finished announce politely once: "Waiting for you:
    <title>", "Failed: <title>", "Finished: <title>". "Stopping…" doesn't announce.
  - A refused step reads "git commit, failed, E6 Code said no".
  - An approval or question card reads the agent, the request, the time, any warning, the command or question, and
    its buttons; in the Needs you list it also reads the repository and the task. A new one announces politely once,
    "Builder asks to run a command: <title>", in place of "Waiting for you: <title>" (§4).
  - The steer box's field reads "Message to Builder". A waiting message reads its text and when it will be sent;
    Take back reads with the message's first words (§4). A message that turns Not sent announces politely once,
    "Your message wasn't sent: <first words>", and Send again reads with the same words.
  - The diff reads line numbers and "added" or "removed"; an inline note reads as a comment on its line.
  - Approve, off on a pull request that is yours, reads as dimmed, with its description: "This pull request is yours.
    GitHub doesn't let its author approve it."
  - A task's changes: the turn menu reads "Changes, Whole task, menu". Send notes to Builder reads "Send 2 notes to
    Builder". A send announces politely once: "2 notes sent to Builder", or "2 notes wait until after this step". A row
    in Your notes reads its file, its lines and the note's first line, then "8 lines of code"; its field reads the code
    line by line, a removed line with "removed". When the fold hides a hidden character, its button reads "Show all 40
    lines, hidden characters below". A row with no code reads where it came from, its file and lines when it has them,
    and its first line. The question before a send reads as a dialog: its title, its rows and its line when it opens,
    then Cancel. A hidden character's chip reads its code, as in "U+202E" or "U+001B".
  - Code: a tree row reads its name and the agents that touched it; a marked line reads its number, "changed by Builder"
    and its text; a legend chip reads "Builder, shown" or "Builder, hidden"; a hidden character's chip reads its code.
    Open in TextEdit reads its whole label, also when only its icon shows. When nothing opens, what shows is announced
    politely once, as in "The file couldn't be opened."
  - Open PR: the agent's request card reads as the approval card does. The PR button reads "Pull request #214, checks
    pass". Open PR and Push announce politely once: "Pull request #214 opened", "3 files pushed to #214", or a failure's
    first sentence.
  - A theme tile reads "System, follows macOS, now dark, selected".
  - Removing a repository announces "factory-app removed from E6 Code" (phase 2, §4).
  - A task row reads "title, agent, state, place": "Retry failed exports with backoff, Fixer, Queued, Repository
    folder". Its Stop reads Stop “Retry failed exports with backoff”. A Queued row reads why it waits after its
    state, once rows show it (§4).
  - Dispatching announces "Queued for Builder: <title>", and Stop "Stopped: <title>", each politely once.
  - The parallel limit reads "Tasks that run at once, 4", then the new number after a change. Its buttons read
    "Fewer tasks at once" and "More tasks at once". The dispatch footer's line is read with the form and doesn't
    announce its changes.
  - The checkpoint track is one tab stop, with arrow keys. A point reads "Turn 1, Limiter middleware" or "Turn 3,
    Tests, now". Go back's description is the popover's text, or the reason it is off. Going back announces politely
    once when it is done: "Went back to after Turn 1: <title>" or "Went back to Start: <title>". "Going back…"
    doesn't announce (§4).
  - Your shell reads "Your shell", its whole path and its state. Its end announces politely once, "Shell ended:
    <title>"; output that arrives while the keyboard is outside isn't spoken (§4). The paste question reads its
    title and lines, then Cancel, and its marks as words (§4).
  - An Alerts switch reads its label, "on" or "off", and its line. The second line about macOS follows it, and
    doesn't announce when it comes or goes (§4).
- **Colour is never alone:** states, checks, diff lines and agent changes all have a glyph, sign, bar or word. Status
  badges carry ◆, ✕ CI, or an icon with a number. Agent dots in the file tree also have a text label in the legend and
  the file's details. A repository's glyph carries its first letter, and its name sits beside it (in a
  narrow window, in the tooltip and the VoiceOver label).
- **Contrast targets:** 4.5:1 text and 3:1 non-text and focus, in both themes (§5.2, §5.3).
- **Glass:**
  - Text inside panels sits on glass at least 66% opaque.
  - Text outside panels uses the primary or secondary roles only, or a solid status badge (measured in the headers: at
    least 4.93:1 on the glows).
  - **First-run hero.** Its title (primary role) and subtitle (secondary role) sit on its glow without a panel, the
    one exception to the Window rule (§6). Each keeps at least 4.5:1 against the glow at its worst point.
    Measured on the built screen at 1x, in windows 600, 1000 and 1440 px wide: title 8.2:1 dark and 9.3:1 light;
    subtitle 5.7:1 dark and 4.73:1 light. The light subtitle is close to the floor: re-measure after any change to
    the glow or the subtitle's colour.
  - Under Reduce Transparency the panels become solid surfaces and the glows switch off.
- **Targets:** at least 24×24 px (WCAG 2.5.8); controls are 26–32 px. A dock item is one target of at least 236×48;
  badges are never targets.
- **Text zoom:** ⌘+ and ⌘− for the UI, with a separate size for code and the terminal.
- **Time:** nothing that holds an action auto-dismisses.

## 9. Copy
- **Case and voice:** sentence case. Buttons are verbs that name the object: "Review changes", "Hand this file to an
  agent", "Dispatch and write another", "Choose folder…", "Start with this team".
- **States** use the vocabulary in §2 and nothing else.
- **E6's suggestions say why**, in plain words: "Checks pass, the agent review found nothing blocking, and #215 builds on
  it."
- **Errors** say what happened, then what to do. No "Oops", no blame.
- **Destructive dialogs** name the scope: "The worktree's files and Builder's conversation return to this point. Turns
  2 and 3 leave the task."
- **Pushing is the user's:** "Nothing is pushed until you say so. When the task is done, press Open PR or ask Builder
  to open one."
- **Example data:** the screens use invented repositories, people and code. Final strings come with the screen specs.
  The phase 2 placeholders are internal and not reviewed copy.

## 10. Notes for implementers and QA
**Implementers (clean room):**
- Build from this document, `colour/` and `art/`. The HTML in `directions/` is a drawing aid; its markup and CSS are
  not code to port.
- Colour tokens are the role names in §5.2 with the `--e6-` prefix. The glass, syntax and button values are in §5.3.
- Run state and PR state are two fields (§2). The four repository statuses are defined in §2; each is counted once.
- **Repository colours:** the 8 in §5.2, also in `colour/palette.json` under `repository_colours`. A repository saves
  its colour when it is added (§3).
- **Icons:** Phosphor, regular weight, as a dependency (decided). Ship its MIT notice.
- **Task pull requests** (decided by the maintainer, 2026-12-13): the user signs in to GitHub, so a task's pull request
  and its commits are the user's own. It is labelled with the agent's name. The PR author avatar is the agent with the
  Loop badge (§6). On every pull request that is the user's, Approve is off and says why (screen 1). Agent reviews post
  as the user, as comments.
- **Phase 2** builds only what the table in §4 lists. Left-out parts are absent, not disabled. The keyboard shortcut
  list is built from the menu, so it never shows a shortcut that the build lacks.
- **Phase 3** builds only what its table in §4 lists, in the same way. Gemini, Grok and OpenCode are the one
  exception: listed with no version, never used by an agent. Worktrees go in E6 Code's own folder in the home folder,
  with no space in its path (decided). The file filter question shows each command as plain text, in full; nothing
  in it is a link.
- **Phase 4** builds only what its table in §4 lists, in the same way: first the parts with no GitHub, then the GitHub
  parts. The first part makes no request to GitHub and names no pull request. A pull request's description is one line
  that names the task, with no local path and no agent memory (decided).
  E6 Code commits and pushes only after the user presses Open PR or Push, or says yes to the agent's request
  (decided).

**QA:**
- Each screen's "States" list in §4 is a set of test cases.
- Dock badges: order (needs you, CI, PRs, at work), zero counts hidden, the branch when nothing waits, and every
  "needs you" item counted on its repository and in the pinned total.
- Phase 2: first run shows only the folder card; no jump field, pinned lists, badges, New task or dispatch bar
  anywhere; the theme choice survives a quit and a new start.
- First run in short windows: the checks under screen 5's "Short windows".
- Phase 3: the states under "States each slice must draw" (§4). No Review changes, Open PR, PR state, ⌘K, Review
  queue, model choice or "Always for" shows anywhere. Gemini, Grok and OpenCode are never offered to an agent, in
  5b or in Settings › Agents, and show no version. A task keeps its agent, state and steps after a restart. A
  worktree's path has no space. Removing every agent never brings 5b back. Quitting with tasks Setting up, Running
  or Waiting for you on the agent's request asks first (§4), and so does a program running in a task's shell
  (a proposal); a shell that only waits doesn't. After Stop and quit they are Stopped at the next start;
  Queued tasks and tasks that wait for a yes before their start are still there.
- Questions before a start (§4): the task reads Waiting for you, holds no place, so another task can start, and
  counts in Needs you. After Allow the task goes on without making the worktree again, or it is Queued ahead of later
  tasks. Deny gives Failed with its line, and Retry asks again. A new, changed or deleted repository file asks again,
  with its mark.
- Failure block: each line of the failure table (§4) shows with its buttons; a removed agent's task shows none. Keys
  in the tool's own text show as "[key hidden]".
- Agents' requests (§4, Needs you and steer): only Claude Code shows approval cards. Each Codex request to run a
  command, use the network or change a file outside its folder is a refused step, with no card and no Needs you row.
  A card shows its time, its command in full, wrapped, and hidden characters as codes. A new card takes no focus; ⌘↵
  and Esc never answer it. A late click says the request no longer waits. A macOS notification shows only the task's
  title and "Needs you".
- Steer (§4): ↵ sends, ⇧↵ adds a line, and composed text that ↵ finishes sends nothing. Take back puts a waiting
  message back in the field. Each label of a waiting message shows in its state. Stop and send marks the turn
  stopped, not failed. A message whose turn the tool started by itself shows Not sent, and Send again sends it once.
- Phase 3 Settings: the sections the build ships, in the order Appearance, General, Agents, Coding tools, Alerts,
  Keyboard shortcuts. Each coding tools row has the chip, line and action of the coding tools' words (§4), and 5b's
  tool chips match them. The Alerts rows have the labels and lines of §4; with notifications off in macOS, the
  second line and Open System Settings show with the switch on and off.
- File filter question: it shows only for A new worktree in a repository with filters of its own that have no yes.
  Deny gives no worktree and keeps nothing; the next form asks again. After Allow, no form asks again until a
  command changes. ⌘↵ never answers it. A long command wraps and is never cut off. In the form it never counts in
  Needs you.
- Repository colours: added repositories take Ocean, Copper, Olive, Orchid… in order; a removed repository frees its
  colour for the next one; a repository keeps its colour after a restart and when others are removed.
- Visor looks: the test cases under "Visor looks" (§5.1). An agent keeps its look after a rename, a role or tool
  change and a restart. Resting shows the look's face; the other moods replace it.
- Remove a repository: both entry points reach the alert; Cancel, Return and Esc change nothing; after Remove the
  folder, its files and its git data are unchanged, the next item opens (first run after the last one), and the item
  stays gone after a restart. Show in Finder is off for a missing folder.
- Pull requests: a task's PR shows the agent with the Loop badge and "Builder's task"; on every pull request that is
  yours, Approve is off with its reason and Merge leads. Merge stays off, with the first reason that holds, until checks
  pass and any required approval is in, and it asks before it merges. The review agent comments by itself only on your
  task pull requests.
- Phase 4, first part: no pull request number, Open PR, PR state, Review queue or GitHub sign-in shows anywhere, and E6
  Code makes no request to GitHub. A task's changes and the Code place: the words and states under the phase 4 build
  (§4), from the keyboard and with VoiceOver.
- Sending notes: Your notes shows each note's code, only its lines, as plain text, with Show all on long code and "This
  code has changed" on changed code. A row from an E6 review note or a failing check has no code. A note over the size
  limit, one on a line that looks like a key or token, and one whose code or path holds a hidden character each make the
  send ask first, also with ⌘↵ and while a turn runs, and the question names each such note's file, lines and reasons.
  Cancel, Return, Esc and a click outside send nothing and keep the drafts and the message; Esc doesn't leave the
  review, and ⌘↵ does nothing while it shows. Send sends the code as it is, each hidden character as the character. Send
  again and Retry turn don't ask; after Take back, Stop, a failed turn or Deny, the next send asks again.
- Hidden characters: a file with characters that can't be seen, characters that reorder text and control characters
  shows each as its code in a chip, never a key chip, in the diff, in Your notes (also a note shown as plain text) and
  in the Code place, also in file and branch names and History rows, and so do a note's path, the question before a send
  and the sent message in the task. An escape code shows "U+001B" and the rest of the code as text, and nothing acts. A
  tab and a line end, CR LF included, show no chip, and a note on a line with them sends without the question. A path
  with one wraps and is never cut, also in the Code place's file header when it is short of room, and a fold over one
  reads "Hidden characters below".
- Open in editor names the Mac's text editor and reads "Open in editor" when no name is found. When the file's header is
  short of room, after the path is cut and the language and line count leave, it shows only its icon, with the whole
  label in its tooltip and as its VoiceOver name. When the check at the click fails, nothing opens and the view shows
  what is there now, as in "This link points outside the repository."; with no such words, and when the editor can't
  start, a line reads "The file couldn't be opened."
- Open PR and Push: nothing is committed or pushed before the press or the yes to the agent's request. Cancel, Return,
  Esc and a click outside change nothing. Each case in the errors table shows its words. A failure says how far it got,
  and Retry never makes a second commit or a second pull request. No commit on GitHub is overwritten. The description is
  one line with no local path. The points marked "(GitHub connection not settled)" are tested once that is settled.
- Check keyboard-only paths for adding a folder, settings, dispatch, review and steer.
- Check that Go back and Stop name their scope before they act. A Queued row's Stop names it in its tooltip and
  its VoiceOver name.
- Checkpoints (§4): Go back is off with each line of the reasons table, the first that holds shown. The popover opens
  with the focus on Cancel; Return, Esc and a click outside change nothing. After Go back to a turn and to Start: the
  state, the buttons, the row and Needs you. A failed Go back changes nothing, and its alert gives the cause, also
  while Claude Code is in use. The track with more turns than fit,
  from the keyboard and with VoiceOver, also in a narrow window. While Claude Code is in use, Go back turns off and
  on with the popover open, Start's Go back stays on, and a run that comes up at the click gets the alert.
- Parallel limit: each of the dispatch footer's six cases, with each coding tool's name in the first, also at
  600 × 400, where a long line wraps and is never cut; the Queued header at the limit, over it, with a busy folder,
  and in each case of a wait for the other coding tool, which comes first; the stepper at 1 and at 10, from the
  keyboard and with VoiceOver.
- Task list (phase 3, while rows open nothing): the order of §4, the glyph, word and mood of §2 in each state, Stop
  only on Queued rows, a long title cut with an ellipsis, as `8-task-list` draws it.
- Your shell (§4): the card before a start; going in and out from the keyboard, with the hint and VoiceOver; the
  end row, a failed start and a gone folder; the quit alert with shells alone and with tasks. In dark and light,
  the 16 colours, the selection and both cursors match §5.2. At 600 × 400 nothing in the header is cut off, and
  the terminal shows at least 8 lines. The paste question opens with the focus on Cancel, Return and Esc send
  nothing, and its field shows each mark; at 600 × 400 its title and buttons show. A paste that is too long sends
  nothing and shows its line.
- Check that Reduce Transparency removes the glass and the glows.

**Next design steps:**
1. Screen specs for what is decided but not designed (§4), and every state above.
2. A viewable prototype of the space, the dispatch form and the PR review, for approval before production work.

## 11. Finish gate (anti-ui-slop, new-work playbook)

| Check | Result |
|---|---|
| Primary user, main task and the one action per area named | Pass: §4 table and each screen |
| One coherent direction | Pass: direction A, picked by the maintainer |
| Reading order | Pass: dock → header → hero → secondary cards → dispatch |
| Reuses the existing system | Pass: E6 palette, art and motion rules; new components listed in §6 |
| Familiar controls kept familiar | Pass: macOS window, tabs, buttons, checkboxes, diff conventions, a settings page with sections |
| States that can occur | Pass for the drawn screens: listed per screen in §4. Not drawn as images |
| Narrow windows | Defined structurally in §3; the corner badge is drawn on the components sheet |
| Motion only for transitions, state or feedback | Pass: §7 |
| Rendered and fixed | Pass: all 11 renders re-rendered with the repository colours and viewed after that last render. Draft 4 fixes: <ul><li>the header's text status line wrapped onto a third line; it is now the badge row</li><li>header tab labels wrapped; they no longer wrap</li><li>the dock sample on the components sheet was clipped</li><li>the theme chip showed the other theme; it now shows the one in use</li><li>the palette sheet's repository letters rendered grey; they are now white</li></ul> |

## 12. Not verified
- These are still images: no interaction, hover, focus ring, real text wrapping or animation was built or tested.
- Light theme: only the overview and the components sheet are drawn. Settings, first run, step 5b and the task list
  (`8-task-list`) are drawn dark only.
- The task list draws Queued and Stopped rows only, with phase 2's dock and no badges in the header. The other five
  states' glyphs (§2) were not drawn in a row.
- The dispatch footer is drawn with its short line only. Its other lines, and a line that wraps, are not drawn.
- `2-agent-at-work` draws the popover with Go back on while the task runs, and with no focus ring. In phase 3, Go back
  is off while the agent runs, and the popover opens with the focus on Cancel (§4). The checkpoint words of phase 3
  are not drawn: Go back off with its reason, the Start popover, the line on files changed outside the turns, "Going
  back…", the Start block, and a track with more turns than fit.
- `2-agent-at-work` draws Your shell running, with the keyboard elsewhere, on a translucent well. Its phase 3 states
  are not drawn: before a start, the keyboard in the shell with its hint, the end row, a failed start, a gone
  folder, the selection, the 16 colours, light, and a small window. The terminal colours were checked as numbers
  and on a swatch, not on a screen.
- The words for a wait on the other coding tool are not drawn: in the header, in a row, in the dispatch footer and
  in the Go back popover and alert. Nor are the paste question and the line for a paste that is too long.
- **Contrast on glass:**
  - Measured from the renders for text outside panels (headers), lowest 4.93:1.
  - The first-run hero's title and subtitle on its glow were measured on the built screen at three window widths
    (§8), lowest 4.73:1. Other widths and the scrolled view were not measured.
  - The compact first run for short windows (screen 5) was measured on a static copy of the layout only. There the
    title and subtitle kept their contrast within 2% of the full layout. It was not measured on the built screen.
  - Text inside panels was not sampled; it relies on the 66% panel opacity and the palette roles.
  - Status badges are solid; their ratios come from the palette values.
- **Repository tiles on glass:** the tile edge ratios in §5.2 are against solid surfaces. On a glass panel over a glow
  in the same hue they were not measured. The letter's ratio does not change, because the tile has no transparency.
- Agent colours as text (names) follow the Visor name rule, checked on the factory backgrounds. They were not
  measured on the hero gradient.
- **Visor looks (§5.1):**
  - Checked by eye on a static drawing built from the art files with the part colours and placement of §5.1: the 8
    looks with their resting faces in both themes, and agents 9 to 16 in dark only. They were not drawn in the app.
  - The placement rule matches every avatar with a face or mood in the screen drawings. The moods drawn on heads
    other than the circle are: running on tile and bubble, finished on tile, asking on hex, blocked on shield. No
    mood was drawn on the arch, oct or pill heads, and no asking badge next to ears. The small variants of those
    three heads were not drawn either.
  - The part colour rule is the one the art was drawn with. Checked by script, it gives every part colour drawn in
    the art files and on the art sheet exactly. Four accessories are drawn nowhere (graphite, plum, hue-15 and
    hue-215); their values come from the rule alone.
  - At 16 px some heads are close in outline (circle and oct, hex and oct); colour tells them apart there.
- Whether coding tools can report steps as structured events (step rows), accept a message mid-turn (the steer box),
  or undo their conversation (Go back): not checked. The phase 3 states for a tool that can't are proposals (§4).
- Whether E6 Code can tell that a coding tool is signed in without starting a run: not checked.
- Whether E6 Code can read macOS's notification setting, and whether the Dock icon badge depends on it: not
  checked. §4 has the Alerts lines for each answer.
- 5b and the dispatch form in small windows (screens 5b and 4), Settings › Agents, the Settings sections added in
  phase 3, the coding tools' rows and the file filter question were not drawn or measured. Screen 2's phase 3 parts
  were not drawn either: the repository files card, the file filter card on a task, the failure block, the refused
  step and the quit alert. Nor were the approval card's phase 3 form, the question card, the Needs you list, a
  waiting message with Take back, and the steer box's other states.
- `1-pr-review`, the Overview drawings and `4-dispatch` were redrawn for the maintainer's decision of 2026-12-13 on task
  pull requests: only their words, their buttons and the approval row's icon changed. `1-pr-review` now draws a task's
  pull request, which is yours.
- `3-code` was redrawn for the editor's name: "Open in TextEdit" takes the room that the path had, so the path reads
  "src / … / csv.ts". Only the file's header changed.
- Not drawn: a task's changes, with Your notes' code, a row with no code, a hidden character's chip, the fold's warning
  and the question before a send; the Code place without pull request names or with a hidden character's chip; a hidden
  legend chip; Open in editor in a narrow window or with no name, and "The file couldn't be opened."; Review queue's
  list; the Pull requests place; Settings › Review agent and Settings › GitHub app; the header of someone else's pull
  request; Merge's question; Comment; and Your notes on a task's pull request. No part of Open PR is drawn: its popover,
  the agent's request card, its errors, Push changes, and the PR's state in a task's header and row.
- Not checked, and to be checked against GitHub's documentation: that GitHub doesn't let an author request changes on
  their own pull request, as it doesn't let them approve it. Screen 1 leaves Request changes out on a pull request that
  is yours.
- Not checked: how E6 Code learns of new pull requests and checks with no server. Open PR's points marked "(GitHub
  connection not settled)" (§4) wait on how E6 Code talks to GitHub. How commits that are on GitHub but not in the task
  come into the task is not designed.
- **Proposals, not decisions:** the CI-failing definition, the team's members and tools, the pinned lists' place, the
  phase 2 placeholders, "Always for <agent>" as the way to widen an agent's permissions once it comes, the repository
  colour order with its least-used rule (§3), the Visor look rule (§5.1), the small-window rules of screens 4 and 5b,
  the run state glyphs (§2), the phase 3 and phase 4 builds' parts with no drawing and their added states (§4),
  apart from the rules marked "decided" or "decided by the Designer".
