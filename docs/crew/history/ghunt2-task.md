# Task: find and fix real bugs in the Girsa window and desktop shell

Work in this worktree (branch work/ghunt2).
Hunt by reading girsa/app (TypeScript and src-tauri) for bugs a user would hit: stale async answers overwriting newer ones, lost state, errors swallowed, right-to-left and niqqud handling, keyboard traps. Another writer covers the Rust crates, shelf, import and citations: stay out of them. Confirm each by tracing the path, write a test that fails without the fix, fix it, commit.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- No UI changes, no push. Report to ~/.cache/ksav-crew/pi/ghunt2-report.md; when finished, create ~/.cache/ksav-crew/pi/ghunt2-done.
