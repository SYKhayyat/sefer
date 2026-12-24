# Break the footnote fix (#480)

Worktree: ~/.cache/ksav-crew/w-knote3 (branch work/knote3). Work only there.

The owner reports: the notes box shows only a note's first line and is not WYSIWYG, and the body box still shows part of the note text at its bottom. Fixes are on this branch (see git log, app/test/rules/noteswriter.mjs, ~/.cache/ksav-crew/pi/notes-report.md and ~/.cache/ksav-crew/pi/knote2-report.md). Assume it is still broken. Read the rendering code and find inputs and states the check does not cover: every view and layout, both boxes, all note commands and aliases, long notes wrapping across lines, notes with blank lines, notes after scrolling, undo, paste, typing while the engine index is pending. Fix each real hole and extend noteswriter.mjs for it.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/knote3-report.md; when finished, create ~/.cache/ksav-crew/pi/knote3-done.
