# Task: trust and provenance (Girsa issue #67)

You work in ~/.cache/ksav-crew/w-gtrust, a git worktree of the merged Girsa+Ksav repo on branch merge-gtrust. Girsa code is under girsa/.
The issue's full checklist is in ~/.cache/ksav-crew/pi/otzar-issue.md, and the long review is girsa/docs/otzar-habina-review.md.

Do the engine side of these items, in this order: I1 (proof status per page and per book), A4 and A5/I5 (a sefer's own identity, edition, provenance, licence and credits record), A8 (duplicate warning on import and book status).

Audit first: much may already exist. Do not rebuild it, and say so in the report. One commit per item.
No guessed data: show only what the corpus or the reader's own files record. No corpus downloads.
Keep the data model in the existing personal layer and corpus records; no new store without a reason stated.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- No visible UI change: build the engine/data side, and describe the UI it needs in the report.
- Report to ~/.cache/ksav-crew/pi/gtrust-report.md (what changed, commits, what is unbuilt, the UI each item needs).
