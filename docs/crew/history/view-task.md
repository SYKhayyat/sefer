# Task: the editor view asks the Rust engine, and each TypeScript copy is deleted (ksav #442, #444; owner approved)
Cwd: ~/.cache/ksav-crew/w-view, branch work/ds5-view. Issues: ~/.cache/ksav-crew/pi/view-issues.md; earlier work and report: ~/.cache/ksav-crew/pi/core*-report.md (the engine already answers these: docmodel.rs, edits.rs, docformat.rs, docnodes.rs). Go area by area: switch the view to the engine, delete that TypeScript copy and its tests in the same commit; never leave two answers. Where a caller is synchronous and cannot await, leave that area and say so: another task is prototyping an in-editor Rust module for that. Do not touch spans.ts, scanmirror.ts, noteindex.ts or notes.ts (another task owns them).

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Other tasks are editing sefer-crates and Girsa's Source Packet code (#64): stay out of those.
- Report to ~/.cache/ksav-crew/pi/view-report.md (per item DONE|PARTIAL|SKIPPED, commit, what is unsure to compile, decisions for the owner), then create ~/.cache/ksav-crew/pi/view-done.
