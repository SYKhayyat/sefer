# Task: finish #444 — the five editing services still duplicated in TypeScript

Work only in ~/.cache/ksav-crew/w-kedit (branch work/kedit, now on top of the whole Ksav batch, which also moved tags, moved marks, headings queries and places to Rust: check what exists before writing).
Read ~/.cache/ksav-crew/pi/kedit2-report.md first; its section "Where the other five stand" is your task list: brackets, headings, listedit, tableedit, structure, plus the mode.ts/alignment.ts leftovers. Do them all, one commit each, delete each TypeScript copy, lower each fence in its commit.

For enablement arriving a frame late: redraw the surfaces when the shelf's answer lands (no visible design change).
For the dropped-ask status sentence: leave it, list it under UI needed.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kedit3-report.md; when finished, create ~/.cache/ksav-crew/pi/kedit3-done.
