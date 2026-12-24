# Task kproof

Work only in ~/.cache/ksav-crew/w-kproof (branch work/kproof).
About fourteen branches written without any build were just merged here: `git log --merges f601ea73..HEAD` and `git diff f601ea73..HEAD`. A build pass is coming and each compile round is slow. Proofread the diff as the compiler would: Rust (signatures against every call site, imports, borrows, duplicate test names or items left by conflict resolution, exhaustive matches, clippy -D warnings habits), TypeScript (types, imports), Typst in ksav/engine/typst/ksav.typ (arity, variables in scope in loops and closures). Also check that tests from one branch still state what is true after another branch's change. Fix what you find. Do not reformat or refactor.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kproof-report.md
