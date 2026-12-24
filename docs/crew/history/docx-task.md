# Task: Word import moves into the engine (#442)
Cwd: ~/.cache/ksav-crew/w-docx, branch work/ds7-docx. See ~/.cache/ksav-crew/pi/view-report.md, decisions 1 and 2. Move app/src/docx.ts (zip + XML reading) into the Rust engine so 'format' answers docx -> ksav, switch the app's import to it, delete docx.ts, and carry its tests over to the engine. Also collapse the two mostly-Hebrew rules (docmodel.rs, docformat.rs) into one. Check what crates the engine already has before adding any (offline only). Keep the wasm build working. Update the ownership fences the same way commit 0608c407 did.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- 'node --check' and the node tools/test rules that need no build are allowed.
- Report to ~/.cache/ksav-crew/pi/docx-report.md, then create ~/.cache/ksav-crew/pi/docx-done.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
