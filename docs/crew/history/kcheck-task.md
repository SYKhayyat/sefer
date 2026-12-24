# Read the merged Ksav batch for compile errors before the build

Work in ~/.cache/ksav-crew/w-kcheck/ksav (branch work/kcheck). This branch merges many writers' work that has never
been compiled. Compare with origin/main (git diff b98acdc7 --stat) and read the changed code as the
Rust compiler and tsc would: missing or removed names still imported or called, wrong signatures,
a sync call of a function that became async (missing await), duplicate definitions left by merges,
exhaustive matches, borrow errors, unused items that clippy -D warnings would reject. Also tests that
import deleted modules or call deleted functions. Start with the places two branches touched the same
file (git log --merges). Fix what you find, one commit per fix group. Do not refactor.
In the report, list what you fixed and what you are unsure of.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kcheck-report.md; when finished, create ~/.cache/ksav-crew/pi/kcheck-done.

## Resume
The machine crashed and your process died. Your commits and any uncommitted changes are still in the worktree: look at git log and git status first, continue from there, do not redo finished work. (Ksav review tasks: your branch was fast-forwarded to the latest work/kmerge, which now includes the merged editing services.)
