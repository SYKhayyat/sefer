# Task: move the whole-document note index to the engine (Ksav #238, #443)

Work in this worktree (branch work/knotes).
notes.ts wholeIndex / notesOf rebuilds the note index on the typing path, though the engine already sends one. See ~/.cache/ksav-crew/pi/kquery-report.md and ~/.cache/ksav-crew/pi/scan-task.md. Owner preference: as much Rust as possible. Delete the TS copy. Touch only what the notes index needs; another writer is editing the other query rows.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- No UI changes, no push. Report to ~/.cache/ksav-crew/pi/knotes-report.md; when finished, create ~/.cache/ksav-crew/pi/knotes-done.
