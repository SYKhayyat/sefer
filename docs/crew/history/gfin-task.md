# Task: finish half-built Girsa features that need no window and no ruling
Cwd: ~/.cache/ksav-crew/w-gfin, branch merge-finish. Read cluster C of girsa/docs/PLAN-2026-12-17.md. Do the parts startable now without UI: #47 a link the reader drew can be rejected, not only undrawn; #52 an author with no register entry can still be asked about, and the biography file is not re-read on every call; #45 tests for both sides of a fork; #21/F19 a link import stopped part way must not leave the old graph's caches (every write atomic). Verify each is still real before changing it. Recent commits on this branch may already cover some.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Other tasks are editing sefer-crates and Girsa's Source Packet code (#64): stay out of those.
- Report to ~/.cache/ksav-crew/pi/gfin-report.md (per item DONE|PARTIAL|SKIPPED, commit, what is unsure to compile, decisions for the owner), then create ~/.cache/ksav-crew/pi/gfin-done.
