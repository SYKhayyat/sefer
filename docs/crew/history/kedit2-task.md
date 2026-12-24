# Task: finish #444 (branch work/kedit, this worktree)
Read ~/.cache/ksav-crew/pi/kedit-report.md and ~/.cache/ksav-crew/pi/kedit-issues.md. The engine answers all eight editing services. Now make the view call them and delete each TypeScript copy, one commit per service, with tests updated. The owner rule: no TS copy survives. Report to ~/.cache/ksav-crew/pi/kedit2-report.md.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
