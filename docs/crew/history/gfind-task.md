# Task: links and saved result sets (Girsa issue #67)

You work in ~/.cache/ksav-crew/w-gfind, a git worktree of the merged Girsa+Ksav repo on branch merge-gfind. Girsa code is under girsa/.
The issue's full checklist is in ~/.cache/ksav-crew/pi/otzar-issue.md, and the long review is girsa/docs/otzar-habina-review.md.

Do the engine side of these items, in this order: E3 (group links by corpus class from the work's taxonomy), D2 (classes, then sefarim, then words, with counts), D4 (pinned commentary), F5 and G5 (save a result set as a folder), F4 (scope search to a folder or saved set), F1 (group hits by sefer).

Audit first: much may already exist. Do not rebuild it, and say so in the report. One commit per item.
No guessed data: show only what the corpus or the reader's own files record. No corpus downloads.
Keep the data model in the existing personal layer and corpus records; no new store without a reason stated.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- No visible UI change: build the engine/data side, and describe the UI it needs in the report.
- Report to ~/.cache/ksav-crew/pi/gfind-report.md (what changed, commits, what is unbuilt, the UI each item needs).
