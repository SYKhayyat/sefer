# Task: Girsa debt first — startable defects
Cwd: ~/.cache/ksav-crew/w-gdebt, branch merge-debt. Fix (a) Girsa main red on macOS: an archive that fails to unpack completely is accepted; (b) every startable defect in cluster B of girsa/docs/PLAN-2026-12-17.md that is still present. Verify each is still real before fixing.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Other tasks are editing sefer-crates and Girsa's Source Packet code (#64): stay out of those.
- Report to ~/.cache/ksav-crew/pi/gdebt-report.md (per item DONE|PARTIAL|SKIPPED, commit, what is unsure to compile, decisions for the owner), then create ~/.cache/ksav-crew/pi/gdebt-done.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
