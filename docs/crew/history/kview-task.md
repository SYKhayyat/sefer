# Task kview (repo: this worktree, Ksav under ksav/)

Bug hunt and fix in the writing view and note boxes (ksav/app). The owner keeps hitting this: a note box showed only its first line and was not WYSIWYG, while note text leaked into the bottom of the body box (#480, partly fixed). Hunt every related state: several notes per line, long multi-line notes, notes on notes, deferred notes, notes in headings, lists and tables, box opened, closed, resized, undo, paste. Write rule tests under ksav/app/test for each and fix what fails. Add no new UI; list UI needs in the report.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kview-report.md
