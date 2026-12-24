# kparse: hunt bugs in the parser and lexer on real sefer input
Worktree: ~/.cache/ksav-crew/w-kparse, branch work/kparse. Read ksav/lex and the engine's parser/scan for panics, wrong spans, lost text and mis-nesting on realistic and malformed input: unclosed brackets, brackets inside strings and comments, RTL marks, nikud and te'amim, gershayim and geresh in abbreviations (they look like quotes), very deep nesting, huge documents (quadratic paths). A failing test and a fix per bug. Another writer (kutf16) is auditing offset units; leave that to them.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kparse-report.md; when finished, create ~/.cache/ksav-crew/pi/kparse-done.
