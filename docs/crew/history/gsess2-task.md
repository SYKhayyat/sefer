# Task: wire the one session store and delete the TypeScript copies
Cwd: ~/.cache/ksav-crew/w-gsess, branch merge-session (commit 646f968a is the schema). Read ~/.cache/ksav-crew/pi/gsess-report.md, its "wiring plan". Do it:
1. Move the schema into its own crate with no corpus/search/lane/link dependency, so the Ksav-only build may link it; keep the builds fence honest if tools/builds.mjs exists on this branch.
2. Ksav's desktop shell loads it and injects the boot snapshot; settings.ts becomes a thin view; the browser build gets the same Rust rules through wasm, not a second TS copy.
3. A reader's existing localStorage settings must carry over once, with the same effective values. Never lose a preference; an unreadable store is quarantined and reported.
4. Delete the TS defaults, migration and clamps the report lists; move their tests.
Nothing the reader sees may change. If something must, stop and describe it.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
- 'node --check' and node tests that need no build are allowed.
- Report to ~/.cache/ksav-crew/pi/gsess2-report.md, then create ~/.cache/ksav-crew/pi/gsess2-done.
