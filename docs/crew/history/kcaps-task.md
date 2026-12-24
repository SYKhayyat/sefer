# Task kcaps (repo: this worktree, Ksav under ksav/)

Issue #484, the other caps (headings are another writer's job, do not touch heading levels). The owner ruled: nesting is unlimited everywhere. Find every depth or nesting limit in engine/src, engine/typst/ksav.typ and app/src (known: include.rs MAX_DEPTH=8, app/src/parts.ts MAX_DEPTH=8, ksav.typ _ch_walk_max=16 which silently truncates notes on notes; search for more: lists, tables, boxes, note tiers, recursion guards, level name arrays). Replace each with a real cycle or size guard: cycles must still be refused, and a runaway must still stop with a diagnostic the writer sees, never silently. Where Typst itself imposes a limit, find the largest safe behaviour and report the limit. Write tests deeper than every old limit.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kcaps-report.md
