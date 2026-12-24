# kutf16: audit every user of the shared lexer's positions for UTF-16 vs byte mixups
Worktree: ~/.cache/ksav-crew/w-kutf16, branch work/kutf16. The shared lexer (ksav/lex, issue #443) records positions in UTF-16 code units; Rust slices by bytes. words.rs converts with scan::to_byte_offsets; linked.rs did not (see ~/.cache/ksav-crew/pi/kheads-report.md), which misplaced every range on Hebrew text. Check EVERY caller of scan_pass/scan and every consumer of their offsets, in Rust and at the Rust/TypeScript boundary (app expects UTF-16, engine slices bytes). For each mixup: a test with Hebrew+nikud and an astral character, and the fix. If cheap, make the two units distinct types so the compiler catches the next one.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kutf16-report.md; when finished, create ~/.cache/ksav-crew/pi/kutf16-done.
