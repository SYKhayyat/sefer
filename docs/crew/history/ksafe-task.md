# Task ksafe (repo: this worktree, Ksav under ksav/)

Hunt for ways a writer can lose work, and fix them: save, autosave, crash recovery, closing a tab or the window with unsaved text, two views of one file, a file changed on disk underneath, multi-file documents with includes, undo after a structural edit, failed writes (disk full, permissions) reported as success. Test first, then fix. No new UI; list UI needs in the report.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/ksafe-report.md
