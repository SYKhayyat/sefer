# Audit the batch merges for lost behaviour

Worktree: ~/.cache/ksav-crew/w-kaudit (branch work/kaudit). Work only there.

work/kmerge is many branches merged without ever being compiled; type, lint and compile errors were then fixed by hand. Find behaviour that a merge lost or doubled: for each merge commit in `git log --merges origin/main..HEAD`, compare what the merged branch changed (`git diff <base> <branch-tip>`) with what is in HEAD now. Look for dropped hunks, functions left with no caller, duplicated handlers, tests that vanished, and both sides of a conflict kept. Also review the hand fixes in commits 39913792 and a59a0573. Fix what you find and add a test for each. Report what you checked and what you did not.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kaudit-report.md; when finished, create ~/.cache/ksav-crew/pi/kaudit-done.
