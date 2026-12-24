# gpacket: Girsa issue #64, a Source Packet carries a range and no words
Worktree: ~/.cache/ksav-crew/w-gpacket, branch work/gpacket. /quote regenerates different words under the same citation. It was blocked on sefer-crates; this is now one repository, so it is unblocked. Make the packet carry the quoted words (with a backward-compatible format), make both readers use them, regenerate fixtures that need no cargo (note the ones that do). Tests.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/gpacket-report.md; when finished, create ~/.cache/ksav-crew/pi/gpacket-done.
