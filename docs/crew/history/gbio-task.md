# Task: work the issues in ~/.cache/ksav-crew/pi/gbio-issues.md (branch work/gbio, this worktree)
Girsa. Commentator register and biography lookup. Open data only, with the source shown. See ~/.cache/ksav-crew/research/bio/report.md and treat its licence claims as unverified.
Report to ~/.cache/ksav-crew/pi/gbio-report.md.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
