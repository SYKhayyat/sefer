# ksave: hunt data loss in saving, opening, autosave and recovery
Worktree: ~/.cache/ksav-crew/w-ksave, branch work/ksave. Ksav is a sefer editor: losing a writer's words is the worst bug it can have. Read every path that writes or reads a document (app TS, the engine's file code, the Emacs client) and find ways to lose or corrupt text: races between autosave and switching documents, partial writes, failed writes reported as saved, encoding and newline changes, recovery files, two windows on one file. Read earlier pi/khunt*-report.md in ~/.cache/ksav-crew/pi first. A failing test and a fix per bug. Another writer (khunt2) is hunting general bugs; stay on persistence.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/ksave-report.md; when finished, create ~/.cache/ksav-crew/pi/ksave-done.
