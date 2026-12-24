# Task
Cwd: ~/.cache/ksav-crew/w-kbatch, branch work/ds8-batch. Batch build. Merge work/ds5-view and work/ds6-shem into this branch (it starts at work/ds4-ruled), build, and make everything pass: cargo fmt --check, clippy --all-targets -D warnings, cargo test, cargo build --release, npm run fixtures and node tools/emit-emacs.mjs (git clean), tsc, eslint src, node test/run.mjs (whole suite). Fix what fails; never weaken a test.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
- Exception to the no-build rule: you are the builder. Use CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target-kbatch PATH=~/.cache/ksav-crew/texlive/bin:$PATH nice; wait while another cargo/ld runs or under 3G RAM is free; stop if df shows under 20G.
- No visible UI change: build the engine/data side, and describe the UI it needs in the report.
- Report to ~/.cache/ksav-crew/pi/kbatch-report.md, then create ~/.cache/ksav-crew/pi/kbatch-done.

## Restart note (23 Dec, second)
The last run hit its time limit with no report. Continue from your commits (git log). Run every cargo command as `flock ~/.cache/ksav-crew/build.lock <cargo cmd>`. Check ps for your own orphan cargo processes first. Start the report file now and add to it after each step; done file last.
