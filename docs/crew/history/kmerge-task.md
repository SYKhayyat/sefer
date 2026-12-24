# Task: merge the finished Ksav writer branches into one batch branch

Work in this worktree (branch work/kmerge). Merge these branches, one at a time, with
`git merge --no-ff`: work/ds14-docxout, work/ds14-settings, work/ds15-uat2, work/kmisc, work/klink, work/kgen, work/kquery.
None of them has been compiled. Resolve conflicts keeping both sides' intent.
After each merge read what it changed for errors a compiler would report
(signatures, imports, missing match arms, duplicate definitions, stale callers
across branches) and fix them in their own commits, so the one batch build that
follows has as little to find as possible. Each branch's report is in ~/.cache/ksav-crew/pi/.
Collect every "UI needed" item from those reports into your report.
No UI changes, no push.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kmerge-report.md; when finished, create ~/.cache/ksav-crew/pi/kmerge-done.
