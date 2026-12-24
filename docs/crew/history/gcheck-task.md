# gcheck: find compile and test errors in the unbuilt Girsa batch, before anyone builds it
Worktree: ~/.cache/ksav-crew/w-gcheck, branch work/gcheck (from work/gmerge). Many writers' commits were merged here and NEVER compiled. Read every file changed since the last pushed base (git log / git diff against origin's main of this tree) and fix what would fail: Rust types, borrows, missing imports, changed signatures with stale callers, clippy -D warnings, TypeScript types, stale test imports, test counts that no longer match. Fix only real breakage; no new features, no UI changes. Commit by path, one commit per fix. Report each fix.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/gcheck-report.md; when finished, create ~/.cache/ksav-crew/pi/gcheck-done.
