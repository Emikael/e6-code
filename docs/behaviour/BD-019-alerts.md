# BD-019: alerts

Version 1.1, final (2026-12-13): the maintainer's choices for all eight open items (card bd019-open-items) and the
Designer's words are in. Spec: [Core flows](../SPEC.md#core-flows-release-1) 3, feature RUN-5. Design: [direction
A](../design/DIRECTION.md) §2 (run states and badges), §3 (dock and pinned lists), §4 ("Phase 3 build": "Settings ›
Alerts", "Settings sections" and the Alerts states) and §8 (accessibility). Feature: telling the user that something
needs them, also while they work in another app.

## Goal

A user hands a task to an agent and turns to other work. When the task needs them, E6 Code says so with a macOS
notification, a number on its Dock icon and, if they want it, a sound. The user chooses each alert in Settings. Where
this description and the design disagree, this description wins. Tell the Manager.

This slice builds on BD-005 (Settings), BD-013 (tasks run) and BD-014 (the Needs you list).

## Words used here

- An **item** is one row of BD-014's Needs you list. It is a request, a question, a question before a start, or a failed
  task.
- The **total** is the number of items.
- An **alert** is one of four: the Needs you list, the macOS notification, the Dock icon badge and the sound.
- The **Dock icon badge** is the number that macOS shows on E6 Code's icon in the macOS Dock.
- The **dock** is E6 Code's own panel on the left of its window. It holds the repositories and the pinned lists.
- E6 Code is **in the background** when it isn't the app in front, or when its window is minimised or hidden.

## Decided rulings

| | Ruling | Where it is decided |
|---|---|---|
| G1 | There are four alerts: Needs you list, macOS notification, Dock icon badge and sound | maintainer, 2026-12-02, RUN-5 |
| G2 | The user can switch each of the four on or off in Settings | maintainer, 2026-12-02, RUN-5 |
| G3 | A finished task isn't something that needs the user | design §2, with the decided statuses |
| G4 | An alert shows that something waits. Nothing is approved from a notification | Security's threat model, R-APR-10 |
| G5 | Alerts is a Settings section before Keyboard shortcuts, with the `bell` icon | Designer, design §4 |
| G6 | A finished task doesn't alert | maintainer, 2026-12-13 |
| G7 | At the start, the Needs you list, macOS notifications and the Dock icon badge are on, and the sound is off | maintainer, 2026-12-13 |
| G8 | The notification and the sound come only while E6 Code is in the background | maintainer, 2026-12-13 |
| G9 | E6 Code asks macOS for permission when the first task starts with the macOS notifications switch on | maintainer, 2026-12-13 |
| G10 | The sound may play during a macOS Focus. It is separate from the notification | maintainer, 2026-12-13 |
| G11 | If E6 Code can't learn which notification was clicked, the slice ships. A click only brings E6 Code to the front | maintainer, 2026-12-13 |
| G12 | If E6 Code can't ask for permission or read it, the slice ships. macOS asks when it chooses, so G9 doesn't apply | maintainer, 2026-12-13 |
| G13 | The maintainer does the live checks that need the screen or a macOS prompt, in one short session. QA does the rest | maintainer, 2026-12-13 |

R-APR-10 says "dock badge". This description reads that as the Dock icon badge.

The design also proposes these, and doesn't mark them as decided. This description uses them:

- A notification shows the task's title and "Needs you", and nothing more.
- The Dock icon badge shows the total.

- The Needs you list switch shows or hides the pinned item. The repository badges stay.

## Before this slice is built

The design relies on four things that nobody has checked. The implementer checks each against public documentation and
records the answer in `docs/decisions/`. The notification library that the app's framework offers may not cover the
first two on a Mac.

1. macOS can tell E6 Code which notification the user clicked.
2. E6 Code can ask macOS for permission to notify, and can read whether notifications are off for it.
3. The build that the live checks use can post a notification and set the Dock icon badge. BD-002 left app signing out.
4. Whether the Dock icon badge needs the same macOS permission as a notification.

If the first can't be done, G11 says what ships instead. If the second can't be done, G12 does. If the
third can't be done, the live criteria wait for a build that can, and the pull request says so. If the fourth is yes,
the permission rules below also cover the badge.

## What the user sees

### Settings › Alerts

The section has four switches, each with a short line of explanation. Design §4, "Settings › Alerts", gives the words.

| Switch | On a new install (G7) | What it does |
|---|---|---|
| Needs you list | on | shows the pinned Needs you item in the dock |
| macOS notifications | on | posts a notification for a new item |
| Dock icon badge | on | shows the total on the Dock icon |
| Sound | off | plays a short sound for a new item |

- Each change applies at once and is kept after a restart.
- A user who updates E6 Code gets the same starting positions.
- The section follows the order in G5. A build shows only the sections that it has.
- Each switch works from the keyboard and is at least 24 × 24 px. VoiceOver reads its name, its line, whether it is on
  and, when there is one, the second line under "Permission from macOS".

### When an alert happens

A notification and a sound mark a new item. An item is new when it arrives while E6 Code runs. Examples are an agent
that asks to run a command, an agent that asks a question, and a task that fails.

Both come only while E6 Code is in the background (G8). In front, the dock, the list and the badges show the
new item, and VoiceOver announces as it did before this slice.

These give no notification and no sound:

- items that are already there when E6 Code starts, such as a task that failed because E6 Code crashed
- items that are already there when the user turns a switch on
- a task that finishes (G6)
- a task that is Stopped, also after **Stop and quit**, or that is Queued
- a step that says E6 Code said no
- with BD-017 in the app, a task that goes back to a failed turn, because no run changed its state
- with BD-018 in the app, anything that happens in the user's shell

With BD-015 in the app, a task can fail, run again and fail again. The second failure is a new item.

E6 Code alerts only while it runs. Closing its window quits it (BD-002).

### The macOS notification

- Its title is the task's title, as the task list shows it. Its text is "Needs you".
- It never shows a command, a question, a path, a repository, an agent or the agent's words. A notification can show on
  a locked screen.
- It has no buttons and no reply field.
- Each new item gets one notification. A task with two new requests gets two.
- A click brings E6 Code to the front and opens the task, as a click on its row in the task list does. If E6 Code
  can't learn which notification was clicked, a click only brings it to the front (G11). It
  answers nothing, and the focus lands on no answer button.
- A click opens the task as it is now. If the request no longer waits, the task shows that. If the task was removed, E6
  Code comes to the front and shows the task list.
- While a dialog is open, a click brings E6 Code to the front and leaves the dialog as it is.
- E6 Code need not take a notification back once its task no longer needs the user. This slice promises nothing for a
  click after E6 Code quit.

### The Dock icon badge

- It shows the total, the same number as the pinned Needs you item. It changes as items arrive and leave, with E6 Code
  in front or in the background.
- At zero there is no badge. E6 Code leaves no badge when it quits.
- It shows the total as soon as E6 Code has started.
- Switching it off removes it at once.
- It stays when the Needs you list switch is off.

### The sound

- It is a short sound that macOS already has. It plays at a volume that the user's Mac controls.
- It doesn't depend on the **macOS notifications** switch. With both on, the user hears one sound and not two.
- A sound within 2 seconds of the last one doesn't play (a proposal).
- E6 Code plays it itself, so a macOS Focus, such as Do Not Disturb, may not silence it (G10).

### The Needs you list switch

- Off removes the pinned Needs you item from the dock. On brings it back with the current total.
- The repository badges, the **Answer** button on a task's row and the cards on a task stay as they are.
- If the user opened Settings from the list and switched it off, the back button shows the task list.

### Permission from macOS

- macOS decides whether an app may notify. E6 Code asks the first time a task starts
  while the **macOS notifications** switch is on (G9).
- With the switch off, E6 Code doesn't ask. It asks when the user turns the switch on, if it never asked before.
- The task starts without waiting for the user's answer.
- When notifications are off for E6 Code in macOS, the **macOS notifications** row has a second line, "Notifications
  are off for E6 Code in macOS.", and **Open System Settings**. Both show with the switch on or off, and the switch
  stays where the user put it.
- If E6 Code can't ask for permission or read it (G12), the row always has **Open System Settings** and the line "E6
  Code can't tell if its notifications are on in macOS. If none come, turn them on in System Settings."
- Before E6 Code has asked macOS, the row has no second line and no button, except in that case.
- E6 Code looks again when Settings opens and when it comes to the front.
- If the Dock icon badge needs the same permission (check 4), E6 Code also asks when the first task starts with that
  switch on. The badge row then has the same button and the line "Badges are off for E6 Code in macOS.", or "E6 Code
  can't tell if its badge is on in macOS. If none shows, turn badges on in System Settings"

## What the app guarantees

- **Two texts only.** A notification holds the task's title and "Needs you", and no other text from the
  task.
- **No answer from outside.** Neither a notification nor a click on one approves, denies or answers anything.
- **Alerts change no task.** A refused permission or a failed alert stops, delays and fails no task.
- **One source.** The list, the Dock icon badge, the notification and the sound follow the same items. They can't count
  different things.
- **The user's choice holds.** A switch that is off stays off after a restart and an update. If E6 Code can't read the
  stored switches, it uses the starting positions and BD-001 keeps the unreadable data.

## What later slices may rely on

- **A new kind of item** in the Needs you list gets the same four alerts with no new setting.
- **Review and pull request slices:** nothing in them alerts unless their description says so.
- **The Settings › Alerts section,** where a later alert setting goes.

## Changes to earlier slices

- **BD-005:** Settings gets the Alerts section.
- **BD-014:** the pinned Needs you item can be switched off. Its repository badges stay.
- **BD-013:** the first task that starts may bring up the macOS permission prompt.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use a stand-in for macOS notifications, the Dock icon, sound
and the app being in front or behind. They use stand-in tools and temporary repositories, and never run the user's
tools. Only QA runs the real tools, on a scratch repository. For the live criteria, QA may use the maintainer's
signed-in Claude Code and Codex, as the maintainer allowed for phase 3 on 2026-12-13. Nobody signs the maintainer's
tools in or out for a check. The maintainer clicks the macOS prompts and looks at the screen, in one short session
(G13). As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-019.md` exists with the implementer's part filled in.

1. (test) Settings has an Alerts section in the order of G5, with the four switches at the starting positions of the
   table. That holds on a new install and after an update from data without them.
2. (test) Each switch applies at once and keeps its position after a restart. With unreadable stored switches, E6 Code
   uses the starting positions and keeps the data.
3. (test) With the Needs you list switch off, the dock has no pinned item, and the repository badges, the **Answer**
   buttons and the cards are as before. On again, the item shows the current total.
4. (test) With Settings opened from the list, switching the list off and going back shows the task list.
5. (test) In the background, a new request, a new question, a new question before a start and a new failure each post
   one notification with the task's title and "Needs you", and no other text.
6. (test) With E6 Code in front, a new item posts no notification and plays no sound. A minimised window and a hidden
   window count as the background.
7. (test) Items that are there at start, after a restart, a crash or an update, post nothing and play nothing. The list
   and the badge count them.
8. (test) Turning a switch on posts and plays nothing for items already there. With a switch off, a new item gets
   nothing from that alert.
9. (test) A finished task, a stopped task, **Stop and quit**, a queued task and a refused step post nothing and play
   nothing.
10. (test) A notification is posted with no buttons and no reply field. A click brings E6 Code to the front and opens
    the task, sends no answer and puts the focus on no answer button. If check 1 fails, a click only brings E6 Code to
    the front, and it still sends no answer (G11).
11. (test) A click for an answered request opens the task. A click for a removed task shows the task list. A
    click while a dialog is open leaves the dialog. If check 1 fails, only the part about the dialog applies (G11).
12. (test) The Dock icon badge equals the total through each arrival and each leaving, is absent at zero, shows the
    total after a start, and goes away when switched off and when E6 Code quits. The list switch doesn't change it.
13. (test) A new item in the background plays one sound with the Sound switch on, with the notification switch on or
    off. A second item within 2 seconds plays none (a proposal). A posted notification carries no sound of its own.
14. (test) With BD-015 in the app, a task that fails a second time alerts again. With BD-017, going back to a failed
    turn posts and plays nothing. With BD-018, a shell that ends posts and plays nothing. A slice that merges later adds
    its test.
15. (test) E6 Code asks for permission the first time a task starts with the switch on, and never twice. With the switch
    off it doesn't ask until the user turns it on. The task starts without the answer. If check 2 fails, this criterion
    doesn't apply (G12).
16. (test) With notifications off in macOS, the row has the line and **Open System Settings**, the switch keeps its
    position, and the list and the sound work. If check 2 fails, the row has the can't-tell line and the button. The
    badge works too, unless check 4 finds that it needs the permission. Then its row says so. E6 Code looks again when
    Settings opens and when it comes to the front.
17. (test) When macOS refuses a notification, a badge or a sound, no task changes and no dialog opens.
18. (test) The four switches work from the keyboard, and VoiceOver reads each name, line and position.
19. (live) With the real Claude Code and another app in front, a request posts a notification with the title and "Needs
    you" only. It has no buttons. A click opens the task, or only brings E6 Code to the front if check 1 fails. On a
    locked screen it shows nothing more.
20. (live) The Dock icon badge shows the number of real items, goes away when they are answered, and goes away when
    switched off.
21. (live) The sound plays once for a new item and not at all with the switch off. The pull request says what happens
    with a macOS Focus on.
22. (live) On a Mac where E6 Code never asked, the first task brings up the macOS prompt. After notifications are turned
    off in System Settings, the row says so and its button opens the page. If check 2 fails, no prompt is promised, and
    the row has the can't-tell line and the button.
23. (test) Each label, line and second line of the section reads as design §4, "Settings › Alerts", gives it.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- How E6 Code reaches macOS notifications and the Dock icon, with a dependency or a small piece of native code.
- Which macOS sound plays. E6 Code ships no sound file.
- How E6 Code learns that it is in front or in the background.
- Whether E6 Code takes back a notification whose task no longer needs the user.
- How the tests stand in for macOS.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

| Left out | Where it comes |
|---|---|
| Alerts for a finished task | not planned (G6) |
| Alerts for pull requests and failing checks | a later phase |
| Settings for one repository, agent or task | not planned |
| Quiet hours and a choice of sound | not planned |
| Buttons or a reply field on a notification | not planned (G4) |
| Alerts while E6 Code is not running | not planned |
| A menu bar icon | not planned |
