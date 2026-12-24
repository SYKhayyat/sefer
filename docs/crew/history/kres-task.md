# kres: resolve the merge of work/kedit into work/kmerge
Worktree: ~/.cache/ksav-crew/w-kmerge. A `git merge work/kedit` is in progress there with conflicts in 13 files (git diff --name-only --diff-filter=U). Resolve every one keeping BOTH sides' intent: kedit3 moved five editing services to the engine and deleted brackets/lists/table TS (see ~/.cache/ksav-crew/pi/kedit3-report.md); the batch side moved other services (numbering, deferred, notes, queries) to the engine. Never bring back a deleted TS copy. Recompute fence numbers from the merged tree (test/rules/{owners,readers,expected,ownership}.mjs; run node test/rules/readers.mjs). Also add the two missing test/asyncaction.test.mjs INVENTORY rows the report names (src/main.ts:renderOutline, src/tagselect.ts:askTag) and fix the out-of-date mutant writer-note-typed-collapses if it is clear how. Then check no import names a deleted module, node --check the changed files, and commit the merge.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kres-report.md; when finished, create ~/.cache/ksav-crew/pi/kres-done.
