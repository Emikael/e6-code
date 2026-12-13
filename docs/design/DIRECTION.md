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

It goes with:
- `directions/a/`: the high-fidelity set, 1440×900. Start with `index.html`.
- `colour/`: palette values, every checked contrast pair, a preview page
- `art/`: E6's art files, each with its SHA-256

**Release:** this file, `directions/a/`, `colour/` and `art/` are written so the sanitiser can release them. They name
no earlier app, file, token or component, and they point to no file outside themselves except `SPEC.md` and the
behaviour descriptions.

**Decided:**
- **Icons (maintainer, 2026-12-03):** Phosphor icons, regular weight (MIT).
- **Task pull requests (maintainer, 2026-12-02):** a task's pull request is authored by E6 Code's GitHub app and
  labelled with the agent's name.
- **Folders without git (maintainer, 2026-12-03):** a folder that is not a git repository gets "Initialize git"
  (screen 5).
- **Dock (maintainer, 2026-12-03):** a status whose count is zero is hidden (§3).
- **Remove a repository (maintainer, 2026-12-03):** "Remove from E6 Code" is in phase 2; the folder stays on the Mac
  (§3, phase 2 build). Its details were decided by the Manager on 2026-12-04 (§4).
- **Phase 3 (maintainer, 2026-12-13):** Claude Code and Codex run; Gemini, Grok and OpenCode are found and listed
  only. Agents are edited in an Agents section in Settings. "Always for <agent>" waits, so a risky command asks each
  time. Agents use their coding tool's default model. Worktrees live in a folder of E6 Code's own in the home folder,
  with no space in its path. A repository's own file filters are asked about in the dispatch form, once for each
  repository, before its worktrees are made; without a yes it gets no worktree (§4, phase 3 build).
- **First run in short windows (maintainer, 2026-12-13):** a window at most 600 px tall gets a compact hero, so first
  run needs no scrolling at the minimum size, 600 × 400 (screen 5). It replaces the rule that first run scrolls there.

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
| Pull request | A GitHub PR. It comes from an E6 task (authored by E6 Code's app, labelled with the agent; decided) or from elsewhere: a person or a bot. | A repository |
| Agent | A persistent worker: name, role, coding tool and model (Claude Code, Codex, Gemini or Antigravity, Grok, OpenCode), memory in two layers (preferences shared across repositories, notes per repository), skills, MCP servers, permissions, colour, Visor avatar | The user |

**Agent permissions.** By default an agent reads and changes only its task's folder or worktree, and
asks before network access or a risky command. The user can widen this per agent. Adding or changing an MCP server
always asks.

**Task status has two fields.**
- A task keeps working after its PR opens: a failing check or a review note sends it back to the agent. So the
  **run state** (what the agent does) and the **PR state** (what its pull request is) are separate.
- A row shows the run state word and, when there is one, the PR number with its checks ("Running · #214 · ✕ 1 check
  fails").
- Each state has a glyph **and** a word, so it never depends on colour.

| Run state | Means | Avatar mood | Glyph (proposal) |
|---|---|---|---|
| Queued | Waits for a free place under the parallel limit (1–10, 4 to start), or for a busy folder | resting | `hourglass`, text-secondary |
| Setting up | Making the worktree, running the setup script | running | `wrench`, text-secondary |
| Running | The agent is working on a turn | running | `circle-notch`, turning, iris-text |
| Waiting for you | The agent asks a question or an approval (network, a risky command, an MCP server) | asking | ◆, attention-fg |
| Failed | The run stopped with an error | blocked | `x-circle`, danger-fg |
| Stopped | The user stopped it; the changes so far stay | resting | `stop` (a square), text-secondary |
| Finished | The last turn ended | finished | `check-circle`, success-fg |

The parallel limit counts tasks that are Setting up, Running or Waiting for you.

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
| Needs you | Agent questions, approvals and failures in this repository | ◆ and the count, attention colours |
| CI failing | The latest checks on the default branch fail. A PR's own failing checks show on its row, not here. | ✕ CI, danger colours |
| PRs waiting | Open pull requests, not drafts, that you have not approved since their last push, whoever opened them (an agent, a person or a bot). Drafts sit behind a filter. | PR icon and the count, neutral |
| Agents at work | Tasks that are Setting up or Running. A task waiting for you counts under Needs you instead. | lightning and the count, neutral |

No item is counted twice. A finished task is not a "needs you" item; its pull request counts as waiting once it opens.

**"Needs you"** shows in these places:
- the repository's badge in the dock
- the pinned "Needs you" list in the dock, across repositories
- the space's cards (an amber row with the question and Answer)
- the alerts the user keeps on: the macOS notification, the Dock icon badge with the total, and a sound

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
- The counts hide at zero (decided, as for the status badges). Review queue is decided but not designed yet; Needs
  you has a proposal under the phase 3 build (§4).

**Across repositories:** ⌘K finds anything in any repository; the pinned lists gather what waits; the badge rows show
where it waits.

**Keyboard** (proposal):

| Where | Keys |
|---|---|
| Everywhere | ⌘K jump · ⌘N new task (focuses the dispatch bar) · ⌘O add a repository folder · ⌘1–⌘5 places · ⌃⌘↑/↓ previous/next repository · ⌘, settings |
| Lists | ↑ ↓ move · ↵ open · Space preview |
| Pull request | J K next/previous change · N P next/previous file · V viewed · C comment · ⌘↵ approve · ⌘⇧↵ request changes |
| Agent at work | ⌘. stop · ↵ send after this step · ⌘↵ stop and send · ⌘⇧R review changes |
| Settings | Esc close |

**Narrow windows** (structural):
- Below 1280 px, the right-hand column of the PR review and the Code screen becomes a drawer.
- Below 1120 px, the dock collapses to glyphs only, and the open space's places move into the header tabs. Each glyph
  carries one corner badge: the most urgent status present (◆, ✕, or the PR or work count). Its tooltip and its
  VoiceOver label give all four.
- Minimum window: the implementer's choice (BD-001). The layout and the rules above must hold down to it.

## 4. Screens and flows

How the seven SPEC flows map to direction A:

| # | Flow | Screen | Primary action |
|---|---|---|---|
| 1 | Pick a repository | `5-first-run`; then "Add a repository" in the dock (⌘O). Adding a local folder is the only way in release 1; cloning comes later. | Choose folder… |
| 2 | Dispatch work | `4-dispatch` | Choose where it runs, then Dispatch ⌘↵ |
| 3 | Watch and steer | `2-agent-at-work` | Stop (while running); Send in the steer box |
| 4 | Review the code | `1-pr-review`; `3-code`; a task's changes open the same review layout | Approve; for a task: send notes to the agent |
| 5 | Open a PR | The user decides per task: Open PR on the agent screen once finished, or ask the agent. Nothing is pushed without the user. | Open PR |
| 6 | PR queue | Overview hero and "Also waiting"; the Pull requests place; the pinned Review queue across repositories | Review changes ↵ |
| 7 | Persistent agents | First run step "Who works for you?" (`5b-choose-agents`); avatars everywhere; an agent page (not drawn) from any avatar | Start with this team |

### Screen 0 · Overview (`0-overview-dark.png`, `6-overview-light.png`)
- **Header:** the remote (`acme/factory-app`) and the repository's badge row, as in the dock.
- **Hero card:** "E6 suggests you review this first", with "1 of 5 waiting".
  - The PR's author (agent with the app badge), title, number, time and branch.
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
  - "Builder via E6 Code app wants to merge 7 files into main from e6/add-audit-log".
  - Request changes, Approve (⌘↵), and Merge (with the method; off until approved and green).
- **Files (left):** a Viewed checkbox, name, notes count in the reviewer's colour, size. "With notes" filter.
  Viewed progress at the bottom. The lockfile is folded.
- **Diff (centre):** unified or split, with a hunk header and line numbers. Signs and tints mark changes.
  - **E6 review notes:** the chosen review agent comments on every new PR automatically, so its notes are
    already on GitHub. Each sits at its line: reviewer avatar, "E6 review" chip, kind (Suggestion or Risk), "line 49 ·
    on GitHub", text, and Apply fix / Reply / Resolve.
  - **Your comments** are drafts until you submit.
- **Right column:**
  - E6 review summary: notes, blocking or not, and why the PR was suggested first ("Posted on the PR when it opened.
    Suggested first: #215 builds on it, and it can merge once you approve.").
  - Checks, with durations.
  - "Ready to merge?": approval, checks, conflicts, merge method.
- **A PR you opened yourself** (not from a task): Approve is off with the reason, because GitHub does not let an
  author approve their own PR, and Merge leads.
- **States:**
  - checks running or failing (the failing check opens its log)
  - the review agent still reviewing ("Reviewer is reading 7 files")
  - conflicts with the base
  - PR merged or closed elsewhere (read-only banner)
  - submit failed (drafts kept, Retry)
  - a very large diff (files load as you reach them)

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
  run in it.
- **Steer box:** the agent's face; your message; "Sent after this step"; Stop and send; Send (↵).
- **States:**
  - Setting up
  - Waiting for you, a question: it replaces the steer placeholder, with answer chips
  - Waiting for you, an approval: the approval card (§6) with Allow once, Always for <agent> and Deny. An MCP
    server change has no "Always".
  - Failed: the failing step expanded with its output; Retry turn, Go back
  - Finished: Open PR, or the PR's state once it is open
  - Stopped

### Screen 3 · Code (`3-code.png`)
- **Header:** "Code", the legend of agents who touched files in the last 7 days (each a toggle), and Go to file (⌘P).
- **Tree:** branch picker, file count. Each touched file has a dot in the agent's colour.
- **File:** breadcrumb path, language and line count, Copy path, Open in editor.
  - Lines an agent changed have a 3 px bar in its colour and a faint tint.
  - The change header names the agent, the line range, the PR and the time, with "Show change".
- **Right column:**
  - Agents in this file: what each changed or noted.
  - History: change, PR, time.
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
- **Footer:** what happens on start ("Starts at once. Then 4 of your 4 parallel tasks run."), Dispatch and write
  another, and the primary button. The primary reads "Choose where it runs" and stays off until a choice is made; then
  it reads "Dispatch ⌘↵". Dispatch from the collapsed bar opens the form at this question.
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
  - parallel limit reached: the footer says "Starts when one finishes", and the task is Queued
  - folder busy: the folder option says which task uses it; Start when it finishes, or Use a worktree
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
  - no tool found: the options are off; "Install a coding tool" with the five tools' own pages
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
  section, the Designer its place in the list), Coding tools (found, signed in), Alerts (four toggles: Needs you
  list, macOS notification, Dock icon badge, sound; proposed defaults: on, on, on, off).
- **Release 1 adds** (not drawn): Review agent (which agent reviews new PRs), Updates (E6 Code checks for a new
  version, shows "Update available", and installs only when the user clicks), GitHub app (where E6's GitHub app is
  installed).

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
| Settings | `7-settings`: Appearance, Keyboard shortcuts | The phase 3 and release 1 sections above |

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
| Agent at work | `2-agent-at-work`: the header with Stop ⌘., the current turn with its steps, the agent's messages, earlier turns, Changed files as a list with sizes | Review changes and ⌘⇧R, Open PR, the PR's state, ⋯, opening a changed file |
| Needs you | An agent's question or approval on screen 2, under the default permissions (§2); the Needs you badge; the pinned Needs you list | Always for <agent>, widening an agent's permissions (decided: it waits, which postpones the maintainer's decision of 2026-12-02); approvals for MCP servers |
| Steer while running | The steer box: Send (↵), "Sent after this step", Stop and send (⌘↵) | — |
| Parallel limit and queue | The Queued state; the dispatch footer's line; Settings › General | — |
| Checkpoints | The checkpoint track and "Go back to after Turn N?", as drawn | — |
| Your shell | The shell card with Open in Terminal | — |
| Alerts | Settings › Alerts: Needs you list, macOS notification, Dock icon badge, sound | — |
| Dock | Phase 2's dock, plus the pinned Needs you item, the Needs you and Agents at work badges, and the count on Agents at work | Jump field and ⌘K, Review queue, the CI failing and PRs waiting badges, Update |
| Space header and places | New task ⌘N and the two badges above; Agents at work holds the task list and screen 2 | Overview, Pull requests, Code and Branches keep the phase 2 placeholder |
| Settings | Appearance, General, Agents, Coding tools, Alerts, Keyboard shortcuts, in this order (decided by the Designer) | Review agent, Updates, GitHub app |
| Keyboard shortcuts | Phase 2's, plus ⌘N new task, ⌘↵ dispatch, ⌘. stop, ↵ send after this step, ⌘↵ stop and send | ⌘K, ⌘⇧R and the pull request keys |

**Copy in phase 3:**
- The dispatch form's Pushing line reads only "Nothing is pushed until you say so." The drawing's second sentence
  names Open PR, which comes in a later phase.
- 5b's team line reads "Five agents, one role each. Rename, remove or change any of them later in Settings." The
  drawing's "now or later" promised edits on 5b itself, which phase 3 doesn't build.

**Parts with no drawing** (proposals):
- **Where a space opens:** on Agents at work while Overview is a placeholder (decided by the maintainer,
  2026-12-13). A click on a dock item still goes to the most urgent item first (§3).
- **Task list** (the Agents at work place):
  - One row per task in this repository; an agent with two tasks has two rows. Each row shows the agent's Visor in
    its mood, the task title (the first line of What), the agent's name, the run state's glyph and word, the live
    step (the agent's last message line once the turn ended), and where it runs (the worktree's branch, or
    "Repository folder").
  - Order: Waiting for you and Failed first, then Setting up and Running, then Queued in queue order, then Finished
    and Stopped, newest first.
  - A row opens the task (screen 2). A row waiting for you has Answer. No progress bar: nothing measures progress
    yet.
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
- **Pinned Needs you item:** ◆, "Needs you" and the total across repositories, at the top of the dock. The total
  hides at zero. The item opens a list in the content area: every question, approval and failed task, oldest first.
  Each row has the repository glyph and the agent's Visor.
  - An approval shows its approval card (§6), with Allow once and Deny, so it can be answered in the list.
  - A question shows its line and Answer, which opens the task (screen 2) at the question.
  - A failed task shows its failure line and Open.
  - Empty: "Nothing needs you".
- **Settings › General:** "Tasks that run at once", a stepper from 1 to 10, 4 to start, with "More tasks wait in the
  queue."
- **Settings › Alerts:** the four toggles, each with a short line. Proposed defaults: on, on, on, off.
  - The macOS notification and the sound come only while E6 Code is in the background. A notification opens its
    task.
  - The Needs you list toggle shows or hides the pinned item. The dock badges stay.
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

**The file filter question** (the maintainer decided where it is asked, that it is asked once for each repository,
and that a no gives no worktree; the layout and words are decided by the Designer). A file filter is a program that
git runs on a repository's files when it writes them into a worktree. A filter that the repository's own git
settings define runs only after the user's yes.
- **When:** the question shows when A new worktree is chosen and the repository has filters of its own with no yes,
  or with a command that changed since the yes. It is never asked for the repository folder, and never before Where
  it runs is answered. Use a worktree, on a busy folder, chooses the worktree, so it shows the question too.
- **Where:** an attention card (§6) right under the two Where it runs options, before Branch. It is built like the
  approval card, but it is not an agent's approval: it has no Allow once or Always, shows only in the open form, and
  never counts in Needs you or the dock badges. It holds:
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
  - a removed agent's tasks are read-only: no steer box, Retry turn or Go back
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
    made and nothing runs. What the task shows then is for the behaviour description.
  - Stop while Setting up ends the setup, and the task is Stopped. What stays on disk is for the behaviour
    description.
- **Agent at work:** screen 2's states, with these changes and additions:
  - an approval has Allow once and Deny only (decided), so every network access or risky command asks each time;
    there is no MCP server case
  - Finished shows "Finished", with no Open PR and no PR state. In Finished and Stopped, the steer box sends the
    next message as a new turn.
  - Queued: the header says why (the parallel limit, or the folder is busy with another task). Stop takes the task
    out of the queue, and it becomes Stopped.
  - a tool that reports no steps: the turn shows the agent's messages, with "Working" and the elapsed time.
  - quitting while tasks are Setting up, Running or Waiting for you (a proposal; it depends on how E6 Code runs the
    coding tools, which is decided separately): E6 Code asks first ("2 tasks are running. Quit and stop them?").
    After the next start those tasks are Stopped, and queued tasks start in queue order as places free.
- **Needs you:**
  - a question; an approval for network access or a risky command, with Allow once and Deny
  - an item answered, or its task stopped: it leaves the list and the counts at once
  - a Failed task counts until a new turn starts (Retry turn or a new message) or the user stops it with Stop
- **Steer:**
  - a waiting message shows under the live step, with "Sent after this step"
  - a tool that can't take a message during a turn: Send reads "Send after this turn"
  - before the first turn, the steer box has no field, and Send, Stop and send and their keys are off. These rules
    win over the Finished and Stopped rule under Agent at work.
    - Queued, Setting up, or Failed in setup: it reads "You can message Builder once it starts". Stop in the header
      works. The field appears when the first turn starts (after Retry or Start without it, for a failed setup).
    - Stopped before the first turn: it reads "This task stopped before Builder started." The task can't start
      again; a new task is dispatched instead.
- **Parallel limit:** lowered below the number running: running tasks go on, and new tasks wait. A queued task
  starts by itself when a place frees.
- **Checkpoints:** Go back is off while the agent runs. A tool that can't undo its conversation: the popover says so,
  and nothing changes. Restoring the files fails: an alert, and nothing changes.
- **Your shell:** the shell ended: "Shell ended", with Restart. The folder or worktree is gone: "Folder not found".
- **Alerts:** macOS notifications are off for E6 Code: the row says so, with Open System Settings. E6 Code asks
  macOS for permission when the first task starts.

### Decided, not designed yet
- **Review queue**, the pinned list. Needs you has a proposal under the phase 3 build.
- **Branches.**
- **The agent page:** role, coding tool and model, memory (shared and per repository), skills, MCP servers,
  permissions, history across repositories.
- **Settings, release 1 sections** (listed under screen 7).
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
- **Part colours.** Every part takes its colour from the head colour: same hue, set in OKLCH (L and C are the head
  colour's), then clipped into sRGB by lowering chroma.

  | Part | Lightness | Chroma |
  |---|---|---|
  | Accessory | max(L − 0.16, 0.45) | C × 0.95 |
  | Lower shade | L − 0.22 | C |
  | Visor fill | 0.975 | C × 0.12 |
  | Visor edge | 0.86 | C × 0.35 |
  | Small visor fill | 0.94 | C × 0.30 |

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
except where its row names another drawing.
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
| **Avatar · PR author** | agent Visor + 13 px paper badge with the Loop, bottom right | 18–40 | — | Reads as "agent via E6 Code app" |
| **Avatar · person** | initials on a grey or Iris circle | 22–40 | — | People never get a Visor face |
| **Repository glyph** | white letter (800 weight, 0.46 × size) on a 145° gradient from the repository colour's fill to its deep (§5.2, solid stops); inner top highlight white at 25%; shadow `0 4px 14px` in the fill at 33% | 16–52, radius ≈ 0.3 × size | — | One of the 8 repository colours (§5.2). Never placed on a selected row |
| **E6 eye** | the Loop's eye alone | 12–16 | — | Marks E6's suggestions and the E6 review |
| **List row · pull request** | rank, author avatar 24, title 13/600 + number (mono), reason line 12, checks chip | padding 11×4; 1 px divider | hover fill; selected fill | The reason line is required |
| **List row · agent at work** | avatar 42 in its mood, task, live step, 6 px progress bar in the agent's colour | padding 12, radius 14, fill + border | asking: attention row with Answer | — |
| **List row · task** (phase 3) | Visor 36 in the state's mood; title 13.5/650 on one line, cut with an ellipsis; agent name 12/600 in its colour, "·", the place (`git-branch` 12 and the branch in mono 11.5, or `folder` 12 and "Repository folder"); the run state's glyph 14 and word 12.5/600 (§2); Stop on a Queued row | height 62, padding 0 14, radius 12; 1 px dividers; inside a glass card | hover fill; selected (fill 10%, 1.5 px Iris ring); Queued: Stop (small default, `stop-circle` 14) with the title in its tooltip | Drawn on `8-task-list` (dark), not on the components sheet. This is the first slice's row: the live step and Answer (§4) come later, and once rows open their task, Stop leaves the row |
| **List row · file** | checkbox 15, name (mono 11.5), notes chip in the reviewer's colour, size | height ≈ 30, radius 9 | viewed, selected | — |
| **List row · step** | result glyph 17 (ok, failed, running), text, duration (mono 11) | padding 8×0, divider | running: 650 weight, spinner in the agent's colour | Agent commands are steps |
| **List row · history** | avatar 22, message 12.5/600, PR · time | padding 7×0, divider | — | — |
| **Dispatch bar** | lightning (Iris), placeholder 14, agent chips (avatar 18), Dispatch ⌘↵ | height 54, radius 16, full content width, 18 from the bottom | collapsed; focused (⌘N); **expanded into the task form** | Glass with an Iris border at 25% and a 4 px Iris halo |
| **Task form** | title row; What field; mentions; agent cards; model line; where-it-runs options (none preselected); the file filter question when needed (an attention card built like the approval card, with the eyebrow "File filters", §4); branch; setup toggle; the push line; footer | radius 22; two columns 1.25 : 1; footer divider | draft kept on Esc; primary off until where-it-runs is chosen and any file filter question is answered | Rises from the dispatch bar over a dimmed space |
| **Option card** | radio 16, title 13/650, explanation 12.5, optional tag (Recommended, Ready-made) | radius 14, padding 12×14 | selected: 1.5 px Iris border, iris-soft fill, Iris halo | Agent cards: avatar 44, name in the agent's colour, load line. Team card (5b): agent rows with avatar 30, name, role, tool chip |
| **Approval card** | eyebrow "Approval", avatar 24 and the request ("Builder asks to use the network"), the command in a mono field, what it does, Allow once (small primary), Always for <agent> (small default), Deny (small ghost) | radius 18, padding 16×18 | network, risky command; MCP server change (no "Always") | Attention card. Appears in the steer area and the Needs you list |
| **Steer box** | agent avatar 26, message, "Sent after this step", Stop and send, Send ↵ | as the dispatch bar, height 58 | waiting for you: the agent's question with answer chips, or the approval card | — |
| **Checkpoint track** | eyebrow, 3 px line in the agent's colour, nodes, labels | card height 104; node 18 with a 2.5 px ring; labels 12.5/650 + 11.5 | past, current (filled, 6 px halo, glow), selected (popover "Go back") | Go back is off while the agent runs |
| **Popover** | title 12.5/650, text 11.5, actions | width ≈ 256, radius 12, solid raised background | — | Never glass |
| **Code block** | line numbers (44 col), sign (16 col), code 12.5 on 21 px lines | well radius 12 | hunk row; added and removed tints with + and −; **agent change bar** (3 px in the agent's colour plus a faint tint); change header (author badge, range, PR, time) | Syntax colours in §5.3 |
| **Inline note** | avatar 24, name, chips ("E6 review", kind), line and "on GitHub", text, actions | radius 14, padding 12×14, indented to the code column | E6 review (posted; the reviewer's colour tint); your draft (neutral) | Apply fix / Reply / Resolve |
| **Form controls** | field (well, border, radius 12); radio 16; toggle 34×20; checkbox 15 (radius 4) | — | on: Iris; off: fill 10% | A checked control in a selected row gets a 1 px iris-text ring (§5.2 rule 2) |
| **Your shell** | header (terminal icon, "Your shell", path, Open in Terminal), mono output 12 on 20 px lines | inside a glass card | — | Sunken background; the user's shell only |
| **Tool chip** (5b) | check icon and the tool's name, or the name, "·" and its state ("not found", "sign in", "can't run", "can't run yet") | height 22, pill | can be used (ok colours); signed out (warn); can't run, can't run yet, not found (neutral) | Words as in the phase 3 build's coding tools' words (§4) |
| **Settings · section list** | card with rows: icon 16, label 13 | width 220, rows 30, radius 9 | selected: fill 10%, 600 weight | — |
| **Settings · theme tile** | a small preview of the window (sidebar and card) in that theme; radio and label below | 168×98, radius 10 | selected: 1.5 px Iris border and halo; System shows half light, half dark | The line under the tiles says what System follows now |
| **Settings · shortcut row** | name 13, keycaps on the right; group eyebrow; divider | row height 37 | — | Built from the app's menu |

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
- **VoiceOver:**
  - A dock item reads its name and every status present, in order: "billing-api: 1 needs you, 2 pull requests wait";
    "infra: CI failing on main, 1 pull request waits"; "docs-site, on main, nothing waits". In a narrow window the
    glyph reads the same.
  - A pinned list reads "Needs you, 2" and "Review queue, 8".
  - A PR row reads "rank, title, number, author, reason, checks".
  - Running steps do not announce. Waiting for you, Failed and Finished announce politely once.
  - The diff reads line numbers and "added" or "removed"; an inline note reads as a comment on its line.
  - A theme tile reads "System, follows macOS, now dark, selected".
  - Removing a repository announces "factory-app removed from E6 Code" (phase 2, §4).
  - A task row reads "title, agent, state, place": "Retry failed exports with backoff, Fixer, Queued, Repository
    folder". Its Stop reads Stop “Retry failed exports with backoff”.
  - Dispatching announces "Queued for Builder: <title>", and Stop on a row "Stopped: <title>", each politely once.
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
- **Task pull requests** (decided): E6 Code's GitHub app authors them and labels them with
  the agent's name. The PR author avatar is the agent with the Loop badge (§6). On a PR the user opened, Approve is
  off and says why (screen 1).
- **Phase 2** builds only what the table in §4 lists. Left-out parts are absent, not disabled. The keyboard shortcut
  list is built from the menu, so it never shows a shortcut that the build lacks.
- **Phase 3** builds only what its table in §4 lists, in the same way. Gemini, Grok and OpenCode are the one
  exception: listed with no version, never used by an agent. Worktrees go in E6 Code's own folder in the home folder,
  with no space in its path (decided). The file filter question shows each command as plain text, in full; nothing
  in it is a link.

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
  worktree's path has no space. Removing every agent never brings 5b back. Once the quit proposal (§4) is approved:
  a task Setting up, Running or Waiting for you is Stopped after a restart.
- Phase 3 Settings: the sections the build ships, in the order Appearance, General, Agents, Coding tools, Alerts,
  Keyboard shortcuts. Each coding tools row has the chip, line and action of the coding tools' words (§4), and 5b's
  tool chips match them.
- File filter question: it shows only for A new worktree in a repository with filters of its own that have no yes.
  Deny gives no worktree and keeps nothing; the next form asks again. After Allow, no form asks again until a
  command changes. ⌘↵ never answers it. A long command wraps and is never cut off. It never counts in Needs you.
- Repository colours: added repositories take Ocean, Copper, Olive, Orchid… in order; a removed repository frees its
  colour for the next one; a repository keeps its colour after a restart and when others are removed.
- Visor looks: the test cases under "Visor looks" (§5.1). An agent keeps its look after a rename, a role or tool
  change and a restart. Resting shows the look's face; the other moods replace it.
- Remove a repository: both entry points reach the alert; Cancel, Return and Esc change nothing; after Remove the
  folder, its files and its git data are unchanged, the next item opens (first run after the last one), and the item
  stays gone after a restart. Show in Finder is off for a missing folder.
- Pull requests: a task's PR shows the agent with the Loop badge and "via E6 Code app"; on a PR you opened, Approve
  is off with its reason and Merge leads.
- Check keyboard-only paths for adding a folder, settings, dispatch, review and steer.
- Check that Go back and Stop name their scope before they act. A Queued row's Stop names it in its tooltip and
  its VoiceOver name.
- Task list (phase 3, while rows open nothing): the order of §4, the glyph, word and mood of §2 in each state, Stop
  only on Queued rows, a long title cut with an ellipsis, as `8-task-list` draws it.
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
  - The part colour rule was fitted to the art sheet. It matches within ΔE 0.3, except graphite's lower shade
    (ΔE 2.1).
  - At 16 px some heads are close in outline (circle and oct, hex and oct); colour tells them apart there.
- Whether coding tools can report steps as structured events (step rows), accept a message mid-turn (the steer box),
  or undo their conversation (Go back): not checked. The phase 3 states for a tool that can't are proposals (§4).
- Whether E6 Code can tell that a coding tool is signed in without starting a run: not checked.
- 5b and the dispatch form in small windows (screens 5b and 4), Settings › Agents, the Settings sections added in
  phase 3, the coding tools' rows and the file filter question were not drawn or measured.
- **Proposals, not decisions:** the CI-failing definition, the team's members and tools, the alert defaults, the
  pinned lists' place, the phase 2 placeholders, "Always for <agent>" as the way to widen
  an agent's permissions once it comes, the repository colour order with its least-used rule (§3), the Visor look
  rule (§5.1), the small-window rules of screens 4 and 5b, the run state glyphs (§2), and the phase 3 build's parts
  with no drawing and its added states (§4), apart from the rules marked "decided" or "decided by the Designer".
