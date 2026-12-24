# Task kperf (repo: this worktree, Ksav under ksav/)

Speed hunt and fix for sefer-size documents (hundreds of pages, thousands of notes, deep nesting). Find work done on every keystroke or repeatedly that grows with document size, and quadratic loops, in the app typing path and in the Rust engine services it calls (issue #238 and #443: the owner wants as much as possible in Rust; check what is already moved before changing anything). Fix what you can without changing behaviour or UI. For each fix add a test that counts the work, not one that times it. List in the report what still needs measuring.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kperf-report.md
