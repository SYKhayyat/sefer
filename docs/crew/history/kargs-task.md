# Task kargs (repo: this worktree, Ksav under ksav/)

Bug hunt and fix. Issue #485 was an edit that rebuilt a command call from its command name and body and so dropped every other argument (see commit 'fix(app): a note move rewrites only the destination arguments' on branch work/kfix2). Sweep every operation that rewrites existing document text (move, convert, retarget, promote/demote, cut/paste, list/table ops, style apply/remove, find-replace, export round trips, engine edits.rs) for the same class: lost arguments, lost tier command, changed spelling language, lost labels or comments. For each real one: a test that shows the loss, then the fix, rewriting only the part that changes. Report what you checked and found clean.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kargs-report.md
