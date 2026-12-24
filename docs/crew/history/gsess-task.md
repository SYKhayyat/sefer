# Task: one session store (window migration step 1)
Cwd: ~/.cache/ksav-crew/w-gsess, branch merge-session. Read ~/.cache/ksav-crew/w-window/decisions/one-window-survey.md, section 4 step 1 and the sections it relies on. Do step 1 only: one Rust schema for Ksav's settings fields and Girsa's Session/Look, keeping Girsa's quarantine-on-unreadable, sane() clamping and atomic save. Existing Ksav settings blobs and Girsa sessions must load with the same effective values; test that. No visible change. Delete each TypeScript copy you replace (defaults, clamps, migration) instead of keeping two. If wiring a shell needs a visible or behaviour change, stop there and describe it in the report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- 'node --check' and node tests that need no build are allowed.
- Report to ~/.cache/ksav-crew/pi/gsess-report.md, then create ~/.cache/ksav-crew/pi/gsess-done.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
