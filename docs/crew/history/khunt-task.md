# Task: find and fix real bugs in Ksav (ksav/engine, ksav/app)

Work in this worktree (branch work/khunt). Hunt, by reading code, for bugs a user
would hit: lost or corrupted text, saves and undo, importers, right-to-left and
niqqud handling, search giving wrong or missing results, errors swallowed
silently. The acceptance test in the repo (UAT) says what a writer does first; start there.
For each: confirm it by tracing the code path, write a test that would fail
without the fix, fix it, commit. Report anything you found but did not fix.
Skip what open issues and other writers' task files in ~/.cache/ksav-crew/pi/ already cover.
No UI changes, no push.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/khunt-report.md; when finished, create ~/.cache/ksav-crew/pi/khunt-done.
