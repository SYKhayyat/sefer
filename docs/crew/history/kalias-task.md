# Task kalias (repo: this worktree, Ksav under ksav/)

Bug hunt and fix. Issue #486 was a check that compared a command's Hebrew name only, so the English spelling slipped past (fix: docmodel::hebrew_name, see commit 'fix(engine): resolve an English container name' on branch work/kfix2). Every Ksav command has a Hebrew and an English name. Sweep engine/src and app/src for every place that matches a command name against a literal or a set in one language only (structure ops, legality, exports to docx/html/latex/context/org, outline, search, word count, note handling, hiding, folding). For each real one: a test that fails on the English spelling, then the fix at one shared resolver, not a second list. Report what you checked and found clean.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kalias-report.md
