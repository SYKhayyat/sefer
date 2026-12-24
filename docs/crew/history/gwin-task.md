# gwin: hunt bugs in Girsa's window code (girsa/app/src, TypeScript) and its shell commands
Worktree: ~/.cache/ksav-crew/w-gwin, branch work/gwin. Look for stale async answers applied to the wrong sefer or tab, offset mistakes on Hebrew, events that leak or double-register, errors swallowed so the reader sees nothing, keyboard handling and window-manager-like pane behaviour (focus, scroll position lost). Read earlier pi/g*-report.md in ~/.cache/ksav-crew/pi first. A failing test and a fix per bug. Other writers have persistence (gsave) and the Rust crates (ghunt3).

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/gwin-report.md; when finished, create ~/.cache/ksav-crew/pi/gwin-done.
