# kdebt: pay down the debt left by the engine move (Ksav app)
Worktree: ~/.cache/ksav-crew/w-kdebt, branch work/kdebt. Services moved from TypeScript to the engine: look for what was left behind in ksav/app and ksav/tools - dead exports and imports, TypeScript copies of logic the engine now owns, stale comments and docs that describe the old place, fences/ratchets whose ceilings can now be lowered, duplicated shelf/remembered key building. Delete and simplify; behaviour must not change. A later tsc run must not break: check every importer before removing anything. Other writers are active in the engine; stay in app/ and tools/.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kdebt-report.md; when finished, create ~/.cache/ksav-crew/pi/kdebt-done.
