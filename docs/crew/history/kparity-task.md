# Task kparity (repo: this worktree, Ksav under ksav/)

Bug hunt and fix across the three print engines (Typst: engine/typst/ksav.typ; LaTeX and ConTeXt: engine/src/model). The owner ruled: each engine may use its own unique features (parallel texts, notes on notes such as reledmac), but none may silently drop or flatten what the writer asked for. Sweep every command and argument in the registry (engine/src/commands.rs, capability facts) and find the ones an engine accepts and ignores, or renders as plain text, with no diagnostic. For each: a test, then either implement it in that engine or make it say clearly what it could not do. Also check notes on notes at depth 5 and more, parallel texts and multiple note series in each engine (a nesting-limit writer and a heading-level writer are working elsewhere: leave depth caps and heading levels to them). Put a parity table in the report.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kparity-report.md
