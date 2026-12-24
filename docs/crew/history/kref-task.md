# kref: Ksav issue #66, the Girsa side
Worktree: ~/.cache/ksav-crew/w-kref, branch work/kref. Read pi/features-report.md "#66" in ~/.cache/ksav-crew/pi. Owner decided the writer chooses the insertion shape each time. Build only the parts with no UI: a Girsa service that returns the text of a resolved ref (single segment, whole chapter/daf, or range), a shared lexicon accessor, and a clear "ambiguous" answer for a bare 2a listing the candidates. Tests; list the chooser UI in the report.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kref-report.md; when finished, create ~/.cache/ksav-crew/pi/kref-done.
