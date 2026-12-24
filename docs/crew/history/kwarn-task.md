# kwarn: Ksav #386 and #387, warn about the two Typst note-placement limits
Worktree: ~/.cache/ksav-crew/w-kwarn, branch work/kwarn. Owner decision: leave the layout behaviour, and warn the writer around it (several notes on a line carried to the next page; notes in a run of headings landing a page early). First check the tree does not already warn. Detect the condition in the engine (from the compiled layout if possible, else from the source shape) and report it through the existing diagnostics path, so no new UI is needed. Tests.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kwarn-report.md; when finished, create ~/.cache/ksav-crew/pi/kwarn-done.
