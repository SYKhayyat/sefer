# Task: fix the two UAT issues in ~/.cache/ksav-crew/pi/uat2-issues.md (#481 and #483)
Worktree is here, branch work/ds15-uat2. For #483 remove the pasted footer and add a check that would have caught it. For #481 add the watch the issue asks for. Commit each separately. Report to ~/.cache/ksav-crew/pi/uat2-report.md.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
