# Task gquote (repo: this worktree)

Girsa issue #64, text in ~/.cache/ksav-crew/pi/gquote-issue.md (read it first). It was marked blocked on sefer-crates: a Source Packet carries a range and no words, so /quote regenerates different words under the same citation. Girsa and Ksav are now one application in one repository, so check whether the block is gone. If it is, fix it on both sides with tests (including old packets without words, which must still be read and must say they were regenerated). If it is still blocked, say exactly on what, and change nothing.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/gquote-report.md
