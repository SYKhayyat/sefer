# Task kvac (repo: this worktree, Ksav under ksav/)

Audit of the app tests. Editing rules and document questions moved from TypeScript to the engine (#442, #443, #444), and answers now arrive asynchronously (bracketAnalysis and friends return null until then). Find tests in app/test that now pass vacuously or assert nothing because no engine answer ever arrives (for example 'returns null / refuses / shows nothing' assertions, or logs like 'a surface could not redraw on an editing answer'). Read ksav/app/test/harness.mjs first. Fix each so it really obtains an answer and can fail; where the test then exposes a product bug, fix the bug. The logged TypeErrors in refreshAlignState and updateContextBar during the test run are part of this: find out whether they are only a test without a DOM or a real crash. Do not touch app/test/fold.test.mjs (another writer has it).

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kvac-report.md
