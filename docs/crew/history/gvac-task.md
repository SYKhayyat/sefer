# Task gvac (repo: this worktree, Girsa)

Audit Girsa's tests for ones that pass while checking nothing: assertions over empty sets or loops that never run, skipped-when-missing tools or data that report success, stubs that answer conservatively so both sides agree, errors swallowed inside a test. Make each one check something real, and fix any product bug that then shows.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/gvac-report.md
