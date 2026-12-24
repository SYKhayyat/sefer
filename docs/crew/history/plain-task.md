# Task: finish GitHub issue #373 — retire app/src/plaintext.ts

You work in ~/.cache/ksav-crew/w-plain, a git worktree of Ksav on branch work/ds9-plaintext.
The issue is in ~/.cache/ksav-crew/pi/plain-issue.md. The engine already answers "the words of a range" (commit
2f09cba9, held to plaintext.ts over the corpus). Make the callers use the engine's answer, delete
plaintext.ts and move its long-way test definition to the engine, and lower the ratchets. The nested
argument sentence in the issue must come back whole. Follow how 0608c407 and 1d7ea8b7 moved the view's
copies. Callers that are synchronous and on the typing path must not get a round trip per keystroke:
say in the report how each was handled.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Report to ~/.cache/ksav-crew/pi/plain-report.md (what changed, commits, what is unbuilt, what is unsure).
