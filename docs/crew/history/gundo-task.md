# Task: undoing a rejection must not delete a drawn link
Cwd: ~/.cache/ksav-crew/w-gfin, branch merge-finish. The links panel's "Undo the rejection" calls link_repair("undo") -> Repairs::undo_named, which removes every record under the pair's key including the Drawn record, so undoing a rejection on a link the reader drew also deletes the link (see ~/.cache/ksav-crew/pi/gfin-report.md). Fix in the engine so the existing call does the right thing without a UI change: an undo of a judgement removes only the judgement; undrawing stays a separate, explicit path. Check every caller of undo_named and the MCP tool. Write the regression test first.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Other tasks are editing sefer-crates and Girsa's Source Packet code (#64): stay out of those.
- Report to ~/.cache/ksav-crew/pi/gundo-report.md, then create ~/.cache/ksav-crew/pi/gundo-done.
