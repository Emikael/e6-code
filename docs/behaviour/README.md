# Behaviour descriptions

Each file here describes one slice of E6 Code: what the user sees, what the app guarantees, its limits and error cases,
and the acceptance criteria. It never says how the code is built. The implementer chooses the design and proposes the
open choices in the pull request.

A description is **released** when it is merged here. Its version goes up when its behaviour changes. Build only from
released descriptions, under the [clean-room rules](../clean-room-rules.md).

| Id | Slice | Version | Status |
|---|---|---|---|
| [BD-000](BD-000-foundation.md) | Project foundation: an empty app, tests, checks and CI | 2 | released |
| [BD-001](BD-001-local-data.md) | Local data: the window's size and place, and the storage guarantees | 2 | released |
| [BD-002](BD-002-shell.md) | App shell and visual system: the window, its columns and menus, light and dark, the released colours and art | 1 | released |
