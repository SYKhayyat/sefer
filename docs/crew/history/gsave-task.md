# gsave: hunt data loss in Girsa's saved user data (notes, highlights, corrections, settings, backups, updates)
Worktree: ~/.cache/ksav-crew/w-gsave, branch work/gsave. Read every path that writes or reads what the user made (crates and girsa/app) and find ways to lose or corrupt it: partial writes, failed writes reported as saved, concurrent writers, migrations, a corrupt file silently replaced by an empty one, update/reimport of texts orphaning anchors. Read earlier pi/g*-report.md in ~/.cache/ksav-crew/pi first. A failing test and a fix per bug. Another writer (ghunt3) is hunting general bugs; stay on persistence.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/gsave-report.md; when finished, create ~/.cache/ksav-crew/pi/gsave-done.
