# Task
Cwd: ~/.cache/ksav-crew/w-gdesk, branch merge-desk. Girsa #44 and #46, engine side only: one base text with any chosen set of commentary classes per corpus, and a commentators register (identity, era, corpora, attribution status) with timeline data. Read girsa docs and git log --grep '#46'. Invent no facts about people: every value needs a source already in the corpus, else empty.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
- No visible UI change: build the engine/data side, and describe the UI it needs in the report.
- Report to ~/.cache/ksav-crew/pi/gdesk-report.md, then create ~/.cache/ksav-crew/pi/gdesk-done.
