# Task: make the in-editor Rust lexer as fast as TypeScript, then delete the TS scanner (#443)
Cwd: ~/.cache/ksav-crew/w-scan, branch work/ds5-scan. Read ~/.cache/ksav-crew/pi/wasmlex-report.md. 
1. Decode the wasm binary answer straight into the Scan facts (no intermediate wire objects, no second validate/copy pass), or keep the facts in typed arrays read lazily. Re-run npm run measure:lex.
2. Only if the full synchronous path (snippet and sefer) is no slower than TS 'scan': switch every caller, delete the TypeScript scanner and its duplicate wire code, and wire build:lex into the app build, the npm test run and CI. Otherwise stop and report the numbers.
No visible change.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
- Exception to the no-build rule: you may run build:lex, measure:lex, tsc and node tests, and cargo test for ksav/lex and the engine's scan tests. Use CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target nice; wait while another cargo/ld runs or under 3G RAM is free; stop if df shows under 20G.
- Report to ~/.cache/ksav-crew/pi/wasmlex2-report.md, then create ~/.cache/ksav-crew/pi/wasmlex2-done.
