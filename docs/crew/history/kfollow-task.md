# Task kfollow (repo: this worktree, Ksav under ksav/)

Three small items. (1) app/test/fold.test.mjs, the #87 foldLength block, now has 5 failures: since #444 'unclosed' is judged by the engine (edits.ts bracketAnalysis returns null until the answer is in) and the test never obtains an answer. Make the test obtain it the way other tests do (see test/exports.test.mjs and test/harness.mjs); keep every assertion, and check the two 'refuses' assertions can actually fail. Running 'node test/run.mjs' is allowed for this one item if it needs only an already built engine; do not build one. (2) app/src/narrowing.ts: two notes boxes with scope {depth:1, under:'caret'} share one LISTS cache key and thrash it; key on the scope plus the anchoring note. (3) Make sure two such boxes cannot show each other's cached list; add tests.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kfollow-report.md
