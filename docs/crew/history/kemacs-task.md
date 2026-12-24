# kemacs: the Emacs client after the move of editing logic into the engine
Worktree: ~/.cache/ksav-crew/w-kemacs, branch work/kemacs. Many services moved from TypeScript into the engine lately (linked, lists, brackets, tables, insertion, note index). Check ksav/editors/emacs against the engine's service table: services Emacs should call but does not, old elisp copies of logic the engine now owns (delete them and call the service; keymaps and commands stay the same), and UTF-16 versus character offset mistakes between Emacs buffer positions and the engine (Hebrew, nikud, astral characters). Tests in ert; batch emacs may be run on one small test file.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kemacs-report.md; when finished, create ~/.cache/ksav-crew/pi/kemacs-done.
