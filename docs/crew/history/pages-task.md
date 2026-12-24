# Task
Cwd: ~/.cache/ksav-crew/w-pages, branch work/ds8-pages. Ksav #65 and #43: commentary wrapped around a central block (Vilna wrap), and top/bottom independent streams set as two half-page documents merged page-aligned. See what exists (git log --grep '#65', BACKENDS.md step 6d) and finish it in the engine, saying plainly per engine what each can and cannot set.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
- No visible UI change: build the engine/data side, and describe the UI it needs in the report.
- Report to ~/.cache/ksav-crew/pi/pages-report.md, then create ~/.cache/ksav-crew/pi/pages-done.
