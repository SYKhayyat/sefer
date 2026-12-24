# Task: merge plan step 2 — fences and three builds
Cwd: ~/.cache/ksav-crew/w-merge2, branch merge-fences. Plan: ~/ksav/decisions/2026-12-22-merge-plan.md (step 2) and the proposal beside it (read-only).
Make the feature/crate boundaries real: a girsa-only build links no typst or fonts; a ksav-only build links no girsa corpus, search, lane or link; wasm names no file system and no Girsa; the combined build runs with no corpus and says so. Add a 'cargo tree' check per build to CI, and for each a way to show it fails when the rule is broken. 'cargo tree' and 'cargo metadata' are allowed (--offline). Report what is already true, what you changed, and what still needs the one-window work.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Other tasks are editing sefer-crates and Girsa's Source Packet code (#64): stay out of those.
- Another agent is verifying step 1 in ~/sefer-merge: do not touch that directory.
- Report to ~/.cache/ksav-crew/pi/merge2-report.md (per item DONE|PARTIAL|SKIPPED, commit, what is unsure to compile, decisions for the owner), then create ~/.cache/ksav-crew/pi/merge2-done.
