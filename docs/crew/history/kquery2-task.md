# Task: finish Ksav #442, the rows still answered in TypeScript

Work in this worktree (branch work/kquery2).
An earlier writer (see ~/.cache/ksav-crew/pi/kquery-report.md) moved marks, headings, tags and others to the Rust engine. Move the rest it lists: narrowing, numbering, deferred, style-classes, diagnostics. Delete each TS copy once the engine answers. Another writer is moving the notes index (notes.ts): leave notes.ts alone.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- No UI changes, no push. Report to ~/.cache/ksav-crew/pi/kquery2-report.md; when finished, create ~/.cache/ksav-crew/pi/kquery2-done.

## Resume
You were interrupted by a connection error. There are commits and uncommitted edits in this worktree: keep them, finish the step in progress, commit, then write the report and done file.
