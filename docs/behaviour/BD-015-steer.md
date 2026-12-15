# BD-015: steer a task

Version 2.3, final (2026-12-13). The maintainer ruled on the three open items of version 1, and that a Claude Code run
and a Codex run are never up at the same time (BD-013). Spec: [Core
flows](../SPEC.md#core-flows-release-1) 3, feature RUN-2. Design: [direction A](../design/DIRECTION.md) §3 (keyboard),
§4 (screen 2 and "Phase 3 build"), §6 (Steer box), §8 (accessibility) and §9 (copy). Decision: 0010, running coding
tools. Feature: sending an agent more messages, while it works and after it ends.

## Goal

The user can tell a working agent something without stopping the task. A message reaches the agent after its current
step, or at once if the user chooses **Stop and send**. After a task ends, a message carries the work on. Where this
description and the design disagree, this description wins. Tell the Manager.

This slice builds on BD-013 and BD-014.

## Words used here

- The **request** is the text that the user dispatched the task with.
- A **message** is text that the user sends from the steer box. The agent's own messages are always called the agent's
  messages.
- A **waiting message** is one that the user sent and the tool doesn't have yet.
- A **turn** is one round of work. It starts when the tool gets the request or a message, and ends when the tool reports
  its end or the turn is stopped.
- A **run** is the tool at work, from its start until its processes have ended. One run can hold several turns.
- A **session** is the tool's own saved record of the task's conversation.

## What depends on decision 0010

This description follows decision 0010 with the maintainer's rulings of 2026-12-13 (round 4). Round 4 is commit 3ebc62b,
and nobody has approved or merged it. The decision's facts about the tools come from their public documentation. Nobody
has run the tools for it.

If the approved decision differs, these parts change:

| Part of this description | What it takes from decision 0010 |
|---|---|
| A message during a turn | both tools take one. When the agent reads it is not known until a real run |
| A message after a run | both tools can continue a saved session |
| Stop and send | a turn can be stopped without ending the run. For Claude Code this is not known until a real run |
| When the tool can't stop a turn | E6 Code ends the run and continues the session in a new one |
| Limits | 1 GiB of output and 24 hours count for each run, not for each turn |
| The conversation | the session stays in the user's home folder |

The decision's rulings D2 and D9 give the rest. They cover when the role goes, the session's identity, the 5 seconds to
stop a turn, the checks before each turn, a turn that a tool starts by itself, and **Retry turn**.

## What the user sees

### The steer box

The box sits at the bottom of the task screen. It has the agent's face, a field, **Stop and send** and **Send**.

- ↵ sends. ⇧↵ starts a new line. ⌘↵ is **Stop and send**. These keys work while the cursor is in the field.
- While the user composes text with an input method, such as for Japanese, ↵ only finishes that text.
- **Send** is off while the field is empty or holds only spaces.
- **Stop and send** is off then too, and while no turn is running.
- Typed text that isn't sent stays with its task while E6 Code is open. It isn't stored. A message that returned to the
  field is stored, as "What happens to a waiting message" says.

### The box in each state

| The task | The box |
|---|---|
| Queued, Setting up, Waiting for you or Failed, before its first turn | no field. "You can message Builder once it starts" |
| Stopped before its first turn | "This task stopped before Builder started." |
| Running | field, **Send**, **Stop and send** |
| Running, while **Stop and send** stops the turn | field, **Send**. **Stop and send** is off |
| Stopping, after **Stop** | field. Both buttons are off |
| Waiting for you, for the agent's request or question | the card takes the box's place (BD-014) |
| Queued, or waiting for a yes before a later turn | field, **Send** |
| Finished, or Failed or Stopped after a turn | field, **Send**, which starts a new turn |
| Its folder is gone | field, **Send** off, "Folder not found" |
| Its agent was removed | no box. A returned message shows as plain text under the turns |

### A message while a turn runs

- **Send** empties the field. The message waits under the live step with "Sent after this step" and **Take back**.
- E6 Code holds it until the steps that ran when the user sent it have ended. Then it gives it to the tool. With no live
  step, it gives it at once.
- Several messages can wait. They show in the order sent and reach the tool in that order. The agent may answer them as
  one.
- Once the tool has a message, the message shows in the turn at that point, marked as the user's. **Take back** is gone.
  E6 Code can't tell when the agent reads it.
- If the tool can't take a message during a turn, **Send** reads "Send after this turn", and the message starts the next
  turn. A message that the tool refuses, or that E6 Code still holds as the turn ends, does the same, unless the
  tool starts a turn by itself.
- When a turn succeeds with messages waiting, they start the next turn in the same run. The task stays Running and keeps
  its place and folder. It doesn't announce Finished.
- E6 Code doesn't let a turn run that a tool starts by itself, for example for a message that reached it as its turn
  ended. It ends the run before it answers anything from that turn. A message that went into that turn stays in the
  ended turn, marked as not sent, with **Send again**. It doesn't return to the field. **Send again** sends it in a new
  turn.
- After that, the task reads as its last turn ended. Other waiting messages, which the tool never had, return to the
  field.

### Checks before a turn that follows in the same run

- Before E6 Code gives a tool the messages that start the next turn, it makes BD-013's checks of file filters and
  repository files. This holds also after **Stop and send**.
- If one needs a yes, the run ends. The task is Waiting for you and holds no place and no folder, as in BD-013. The
  messages keep waiting.
- After **Allow**, a new run continues the session. With no free place, with its folder busy, or while a run of the
  other tool is up (BD-013), the task is Queued first. After **Deny**, the task is Failed and the messages return to the
  field.
- E6 Code takes its new look at the tool before each run, not before each turn.

### What happens to a waiting message

| What comes first | The waiting message |
|---|---|
| The step ends | goes to the tool, in this turn |
| The turn succeeds | starts the next turn |
| The agent asks for an approval or an answer | keeps waiting. It goes when the card has gone and the step ends |
| **Take back** | returns to the field |
| **Stop and send** with a new message | goes with the new one, before it |
| **Stop** | returns to the field |
| The tool starts a turn by itself for it | stays in the ended turn as not sent, with **Send again** |
| The tool starts a turn by itself for another message | returns to the field |
| The turn fails | returns to the field |
| The next turn needs a yes for a filter or repository file | keeps waiting, while the task waits for you |
| **Stop and quit** or a crash, while a turn runs | is back in the field at the next start |
| Quit or a crash, while the task is Queued or waits for a yes before its start | keeps waiting, as the task does |

- A message that returns to the field goes before anything typed since, each message on its own lines. It is sent only
  when the user sends it again.
- Typed text that was never sent isn't stored. A field that holds a returned message is stored, with the user's changes
  to it, until the user sends it or empties the field.
- After a crash, E6 Code may not know whether the tool got a message. It then says so beside the text.

### Stop and send

- It stops the turn, not the task. The task stays Running and keeps its place and folder. The state says that the turn
  is stopping.
- The stopped turn is marked as stopped, not failed. Its steps, messages and file changes stay.
- Then the waiting messages and the new one start the next turn, in the same session.
- If the turn hasn't ended after 5 seconds, E6 Code ends the run as **Stop** does. It starts a new run that continues
  the session, sends the messages, and the turn says that the tool was started again.
- A command that the agent left running in the background can go on until the run ends.
- **Stop** during this time wins. The task is Stopped, and the messages return to the field.

### A message after a turn has ended

This covers a task that is Finished, or Failed or Stopped after a turn.

- **Send** starts a new turn in the same folder, in a new run that continues the session. The agent has the earlier
  turns.
- E6 Code notes the session when a turn starts, not when it ends. So a task that stopped or failed during its first turn
  can go on.
- A worktree task stays on its branch. A repository folder task works on the branch that the folder is on then. If that
  is another branch than before, the turn says so.
- BD-013's start rules apply. The turn needs a free place and its folder, a tool that can start, and a yes for any new
  filter or repository file. The setup script doesn't run again.
- With no free place, with its folder busy, or while a run of the other tool is up, the task is Queued, ahead of tasks
  that were dispatched later. BD-013, "One coding tool at a time", says when "up" ends and which later tasks can start
  first. The message shows as waiting, with **Take back**. With all messages taken back, the task returns to the state
  it had.
- If the turn can't start, or the user chooses **Deny**, the task is Failed and says why. No turn is added. The text
  returns to the field, and **Send** tries again.
- When E6 Code has no session for the task, the box says that the agent won't remember the earlier turns. **Send** then
  starts a new session with the request and then the message, at the first try. The turn says that it started a new
  session, and that the agent doesn't remember the earlier turns.
- When E6 Code has a session and the tool no longer does, the first **Send** shows it. The task is Failed and says so,
  the message returns to the field, and E6 Code has no session for the task from then on.
- **Retry turn** on a turn that a message started sends that message again, in the same session. When several waiting
  messages started the turn, it sends them all, in their order. Messages that joined the turn later aren't sent again.
  The first turn works as in BD-013.
- With no session for the task, that **Retry turn** starts a new one with the request and then the message. When the
  tool no longer has the session, that **Retry turn** fails and the task says so. E6 Code then has no session, and the
  next **Retry turn** starts a new one in the same way.
- The agent's role goes with the request, and again only when a new session starts. It is the role that the agent has
  then. No slice changes a role yet (BD-010).

### Cards and the box

- When a card takes the box's place, the typed text stays in the field. The card doesn't take the focus.
- A ↵ or ⌘↵ typed as the card arrives answers nothing and sends nothing.
- When the last card has gone, the box is back with its text. The cursor returns to the field if it was there and the
  user hasn't moved the focus since.
- Text in the field and a sent message never answer a request or a question.
- A request waits until the user answers it, up to the run's limit of 24 hours (BD-014). A tool can still stop waiting
  by itself. Then the card leaves, the box is back, and a waiting message goes when the step ends.
- A Codex task shows no approval card, so only a question takes its box (BD-014).

### Turns, changed files and Needs you

- A turn shows the request or the message that started it. Messages that joined it show where they went in.
- Changed files are still counted from the start of the first turn. For a repository folder task, changes made between
  turns show too, and the screen's line about the folder says so.
- A Failed task leaves the Needs you list when a message starts it or puts it in the queue.

### Keyboard and VoiceOver

- The empty field reads "Message Builder", and VoiceOver names it "Message to Builder", each with the agent's name. The
  field and every button work from the keyboard. Each target is at least 24 × 24 px.
- A waiting message reads its text and when it will be sent. **Take back** reads with its message.
- A message is announced once when it starts to wait, once when the tool has it, and once if it shows as not sent.

## What the app guarantees

- **Only what the user sends.** A message goes to a tool only after **Send**, **Send again**, **Stop and send** or
  **Retry turn**.
- **Nothing lost without a word.** A sent message is in a turn, is waiting, is back in the field, or shows as
  not sent.
- **Never twice by itself.** E6 Code doesn't send a message a second time unless the user asks.
- **As typed.** The tool gets the whole message, and it shows as plain text.
- **A message gives no permission.** It never answers a request and never widens what a run can reach.
- **One task, one session.** A message goes only to the session of its own task.
- **Kept safe.** Sent messages are stored under BD-001's guarantees, readable by the user alone. None of them goes into
  a log or a crash report.
- BD-013's and BD-014's guarantees hold for every turn and run.

## What later slices may rely on

- **BD-016:** a message can put an ended task back in the queue.
- **BD-017:** a turn can start from a message, and a turn can end stopped.
- **BD-019:** a task can leave Finished or Failed and reach it again.

## Changes to earlier slices

- **BD-001:** messages and waiting messages are new stored data, with a new data version and BD-001's copy before the
  upgrade.
- **BD-013:** Finished and Stopped tasks can go on. A task has several turns also without **Retry turn**. **Retry turn**
  on a later turn keeps the session. A later turn that never started has no **Retry**, because **Send** tries again.
- **BD-014:** the box gives way to a card and returns after it. A waiting message stays through a request.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and temporary repositories, and never run
the user's tools. Only QA runs the real tools, on a scratch repository. For the live criteria, QA may use the
maintainer's signed-in Claude Code and Codex, as the maintainer allowed for phase 3 on 2026-12-13. Nobody signs the
maintainer's tools in or out for a check.

1. (test) For each row of "The box in each state", the box shows what the row says.
2. (test) ↵ sends, ⇧↵ adds a line, and ↵ that finishes composed text sends nothing. An empty field or one with only
   spaces can't be sent.
3. (test) While a stand-in holds a step open, it gets no message. When the step ends, it gets the message once, as
   typed. With no live step, it gets it at once.
4. (test) Two waiting messages show in order and reach the stand-in in order.
5. (test) **Take back** returns the text, and the stand-in never gets it. A message that the stand-in has offers no
   **Take back**.
6. (test) When a turn succeeds with a message waiting, the next turn starts with it. The task stays Running, keeps its
   place and announces no Finished.
7. (test) With a stand-in that can't take a message during a turn, **Send** reads "Send after this turn" and the message
   starts the next turn. A message that a stand-in refuses does the same.
8. (test) A message that E6 Code still holds as a turn ends starts the next turn, unless the tool starts a turn by
   itself (criterion 34). It isn't lost or sent twice.
9. (test) **Stop**, a failed turn, **Stop and quit** and a crash each leave a message that waited for a step back in the
   field, unsent. A message of a Queued task still waits after a restart and starts its turn.
10. (test) A message that waits when a card appears still waits. It goes when the card has gone and the step ends.
11. (test) Typed text stays when a card takes the box's place. ↵ and ⌘↵ typed as the card arrives send and answer
    nothing. The text is back after the card.
12. (test) **Stop and send** stops the stand-in's turn, then sends the waiting messages and the new one, in order, in
    the same session. The turn reads as stopped, and the task keeps its place and folder.
13. (test) With a stand-in that ignores the request to stop its turn, the run and its processes end after 5 seconds. A
    new run continues the session and gets each message once.
    With a run of the other tool up when the new run is due, the new run starts only after that run is no longer up.
14. (test) **Stop** while a turn is stopping leaves the task Stopped and the messages in the field.
15. (test) **Send** on a Finished, a Failed and a Stopped task starts a turn that continues the session, in the same
    folder, without the setup script.
16. (test) With 4 tasks running, the folder busy or a run of the other tool up, the message waits and the task is Queued
    ahead of later tasks. With the other tool's run up, no tool starts for the task until that run is no longer up.
    **Take back** returns the task to the state it had.
17. (test) A new turn asks again for a changed repository file or filter. **Deny**, and a signed-out stand-in, leave the
    task Failed with the reason, no new turn and the text in the field. **Send** tries again.
18. (test) With a session that the stand-in no longer has, the task is Failed, the message is in the field and the box
    says that the agent won't remember. The next **Send** gives a new session the request and then the message. A task
    with no session does that at the first **Send**.
19. (test) **Retry turn** on a later turn sends again, in the same session, the messages that started the turn, and no
    message that joined it. With no session it sends the request and then those messages to a new one. On the first turn
    it works as in BD-013.
20. (test) A repository folder task whose branch changed says so in the new turn. Changed files still count from the
    first turn.
21. (test) A task of a removed agent has no box. A task whose folder is gone can't send.
22. (test) A message on a Failed task removes it from the Needs you list.
23. (test) Typed text stays per task while the app is open and is gone after a restart. A message that returned to the
    field is still there, and sent messages are still in their turns. No log holds a message.
24. (test) The box and **Take back** work from the keyboard, the VoiceOver names are as above, and each announcement
    comes once.
25. (live) With each real tool, a message sent during a long command reaches the agent in the same turn or the next. QA
    records when the agent acted on it.
26. (live) With each real tool, **Stop and send** ends the turn and the next turn remembers the first. QA records
    whether the tool stayed up, what happened to commands it had left running, and whether it acted on a message that it
    had before the stop.
27. (live) With each real tool, a message after Finished, after a **Stop** during the first turn and after a restart
    starts a turn that remembers the earlier ones.
28. (live) QA records what each real tool does with a message that starts with "/". A tool that treats it as its own
    command goes to the Manager. That tool also blocks the release until E6 Code sends such a message so that the tool
    reads it as text, or until the guarantee "A message gives no permission" names the exception.
29. (live) The pull request has screenshots of the box while a turn runs, with a waiting message, after Finished and
    before the first turn, at 1440 × 900 in dark and in light and at the minimum size. They may use stand-in tools.
30. (live) VoiceOver reads the box and a waiting message.
31. (test) With a message waiting and a repository file changed during the turn, the next turn doesn't start. The run
    ends, the task waits for a yes with no place or folder, and the message still waits. After **Allow**, a new run
    continues the session and gets the message once.
32. (test) A card that leaves because the tool stopped waiting gives the box back with its text. A waiting message goes
    when the step ends.
33. (test) A stand-in gets the agent's role with the request and with the first turn of a new session, and with no other
    message.
34. (test) A stand-in that starts a turn by itself, with or without a late message, has its run ended before any request
    of that turn is answered. A late message stays in the ended turn as not sent and isn't in the field. **Send again**
    sends it once, after the start checks. Another waiting message, which the stand-in never had, is back in the field.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-015.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- How E6 Code holds a waiting message and learns that a step has ended.
- How E6 Code learns whether a message that arrived as a turn ended was taken in.
- How a task's session is noted, so that a later run can continue it.
- How stand-in tools take, refuse and ignore messages.
- The longest message that E6 Code accepts, and what the box says past it.

How a message reaches a tool follows decision 0010. Each choice must pass the licence policy. Prefer tools that are
widely used and well documented.

## Words on the screen

The exact words are in design §4, "Needs you and steer, phase 3 words" and "Agent at work, phase 3 words". Where this
description and the design disagree, this description wins. Tell the Manager.

## Not in this slice

| What | Where it comes |
|---|---|
| Files, images or mentions in a message | later |
| Changing a waiting message in place | later. **Take back** and send again does it |
| Checkpoints and **Go back** | BD-017 |
| Your shell | BD-018 |
| Choosing another model or agent for a task | later |
