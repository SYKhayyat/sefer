# ghunt4: hunt real bugs in the shared crates (sefer-crates)
Worktree: ~/.cache/ksav-crew/w-ghunt4, branch work/ghunt4. Read sefer-crates (ref parser, packet, settings, hebrew helpers) for wrong results, panics on real input, UTF-8/nikud offset mistakes, data loss in saved settings. A failing test and a fix per bug. Read earlier pi/g*-report.md in ~/.cache/ksav-crew/pi so you do not repeat fixed ones. Another writer (ghunt3) has Girsa's corpus/search crates.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/ghunt4-report.md; when finished, create ~/.cache/ksav-crew/pi/ghunt4-done.
