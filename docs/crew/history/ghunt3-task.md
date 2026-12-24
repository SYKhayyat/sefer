# ghunt3: hunt real bugs in Girsa's Rust crates (corpus, search, updater, packets)
Worktree: ~/.cache/ksav-crew/w-ghunt3, branch work/ghunt3. Read the Rust crates (not the window; another writer did that) for data loss, wrong results, panics on real input, offset/UTF-8 mistakes with Hebrew and nikud. Read earlier pi/g*-report.md in ~/.cache/ksav-crew/pi so you do not repeat fixed ones. For each bug: a failing test (written, unrun) and the fix. Do not touch files only to tidy. Another writer (gcheck) fixes compile errors; leave those. No UI changes.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/ghunt3-report.md; when finished, create ~/.cache/ksav-crew/pi/ghunt3-done.

## Resume
The machine crashed and your process died. Your commits and any uncommitted changes are still in the worktree: look at git log and git status first, continue from there, do not redo finished work. (Ksav review tasks: your branch was fast-forwarded to the latest work/kmerge, which now includes the merged editing services.)
