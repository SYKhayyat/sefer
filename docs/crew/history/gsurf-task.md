# Task
Cwd: ~/.cache/ksav-crew/w-gsurf, branch merge-surface. Merge plan step 3 (~/ksav/decisions/2026-12-22-merge-plan.md): move Girsa's Tauri commands onto Ksav's service registry, a family at a time, no behaviour change, with the surface test covering both sets; emit the Rust-TypeScript pairings from one source (Girsa #37 / Ksav #38). Delete each hand-written copy you replace. Another writer (branch merge-session) is changing settings/session wiring: leave that family to them.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
- No visible UI change: build the engine/data side, and describe the UI it needs in the report.
- Report to ~/.cache/ksav-crew/pi/gsurf-report.md, then create ~/.cache/ksav-crew/pi/gsurf-done.
