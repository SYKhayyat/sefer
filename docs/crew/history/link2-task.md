# Task: linked commentary moves into the engine

You work in ~/.cache/ksav-crew/w-link, branch work/ds8-linked. Commits f3a53bff and a55d1e32 put linked commentary
ordering and heading transfer in app/src/linked.ts, and raised the boundary ratchet 84 -> 85.
The owner's ruling is as much Rust as possible, and #442 moves document questions into the engine
(see how engine/src/docformat.rs and the format service do it). Port linked.ts and its tests to a
Rust module answered by an engine service, delete the TypeScript and its test, and put the ratchet
back to 84. Reuse the engine's own parser, not a second one. Behaviour stays the same. Also do the
follow-up your report named: deferred-footnote references rank at their marker's position.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Report to ~/.cache/ksav-crew/pi/link2-report.md (what changed, commits, what is unbuilt).
